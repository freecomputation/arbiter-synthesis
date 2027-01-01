//! Minimum covers of feasible simultaneous grants.
use super::{Profile, CLIENTS, MASKS};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edge {
    pub grant: u8,
    pub next: u8,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Controller {
    pub groups: [u8; CLIENTS],
    pub phases: u8,
    pub rows: [[Edge; MASKS as usize]; CLIENTS],
}

/// Direct plans own no transition table. A controller has at most four
/// phases. State zero is the entry point for every fresh contract.
#[derive(Debug, PartialEq, Eq)]
pub struct Plan {
    pub(super) profile: Profile,
    pub(super) controller: Option<Controller>,
}

impl Plan {
    pub fn profile(&self) -> Profile {
        self.profile
    }
    pub fn mediated(&self) -> bool {
        self.controller.is_some()
    }

    /// Reserved groups of a mediated plan. The slice is empty on the direct path.
    pub fn groups(&self) -> &[u8] {
        match &self.controller {
            Some(c) => &c.groups[..c.phases as usize],
            None => &[],
        }
    }

    pub fn minimum_groups(&self) -> u8 {
        match &self.controller {
            Some(c) => c.phases,
            None => u8::from(self.profile.active() != 0),
        }
    }

    /// Direct execution has one implicit state, even with no active client.
    pub fn states(&self) -> u8 {
        self.minimum_groups().max(1)
    }

    pub fn edge(&self, phase: u8, request: u8) -> Option<Edge> {
        if !self.profile.admits(request) || phase >= self.states() {
            return None;
        }
        Some(match &self.controller {
            Some(c) => c.rows[phase as usize][request as usize],
            None => Edge {
                grant: request,
                next: 0,
            },
        })
    }
}

// Include the promised clients first, then greedily fill any residual
// capacity. Feasibility is downward closed, so rejected additions cannot
// become possible after other clients have been added.
fn extend(profile: Profile, mut grant: u8, request: u8) -> u8 {
    for i in 0..CLIENTS {
        let bit = 1 << i;
        if request & bit != 0 && profile.feasible(grant | bit) {
            grant |= bit;
        }
    }
    grant
}

// Search subsets of maximal groups in descending mask order. Every
// feasible group can be extended to a maximal one without losing coverage.
fn cover(candidates: &[u8], remaining: u8, output: &mut [u8]) -> bool {
    if output.is_empty() {
        return remaining == 0;
    }
    if candidates.len() < output.len() {
        return false;
    }
    for (i, &group) in candidates.iter().enumerate() {
        if group & remaining == 0 {
            continue;
        }
        output[0] = group;
        if cover(&candidates[i + 1..], remaining & !group, &mut output[1..]) {
            return true;
        }
    }
    false
}

/// Synthesize from the contract, with no preselected scheduler or table.
/// There is always a cover because every active singleton is feasible.
pub fn synthesize(profile: Profile) -> Plan {
    if profile.direct() {
        return Plan {
            profile,
            controller: None,
        };
    }

    let mut candidates = [0; MASKS as usize];
    let mut count = 0;
    for group in (1..MASKS).rev() {
        if profile.feasible(group) && extend(profile, group, profile.active()) == group {
            candidates[count] = group;
            count += 1;
        }
    }
    let mut groups = [0; CLIENTS];
    let k = (2..=CLIENTS)
        .find(|&k| cover(&candidates[..count], profile.active(), &mut groups[..k]))
        .expect("each singleton extends to a maximal group");
    let mut rows = [[Edge::default(); MASKS as usize]; CLIENTS];
    for phase in 0..k {
        for request in 0..MASKS {
            if !profile.admits(request) {
                continue;
            }
            let grant = extend(profile, groups[phase] & request, request);
            // Idle and completely satisfied rounds preserve the phase.
            let next = if grant == request {
                phase
            } else {
                (phase + 1) % k
            };
            rows[phase][request as usize] = Edge {
                grant,
                next: next as u8,
            };
        }
    }
    Plan {
        profile,
        controller: Some(Controller {
            groups,
            phases: k as u8,
            rows,
        }),
    }
}
