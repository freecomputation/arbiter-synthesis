//! Check the generated table without relying on the search order, the
//! greedy extension rule, or a particular rotation discipline.
use super::{Plan, Profile, CLIENTS, MASKS};

#[derive(Debug, PartialEq, Eq)]
pub enum Violation {
    InvalidCover,
    SmallerCover,
    InvalidGrant { phase: u8, request: u8 },
    SpareCapacity { phase: u8, request: u8 },
    InvalidSuccessor { phase: u8, request: u8 },
    PhaseLost { phase: u8, request: u8 },
    Starvation { client: u8 },
}

// Reachability of unions after at most k-1 arbitrary feasible grants.
// This checks the lower bound without the synthesizer's maximal-group pruning.
fn smaller(profile: Profile, k: u8) -> bool {
    let mut reachable = 1u16; // only the empty union
    for _ in 1..k {
        let previous = reachable;
        for union in 0..MASKS {
            if previous & (1 << union) == 0 {
                continue;
            }
            for grant in 0..MASKS {
                if profile.feasible(grant) {
                    reachable |= 1 << (union | grant);
                }
            }
        }
    }
    reachable & (1 << profile.active()) != 0
}

fn check_cover(plan: &Plan) -> Result<(), Violation> {
    let p = plan.profile();
    if !plan.mediated() {
        return if p.feasible(p.active()) {
            Ok(())
        } else {
            Err(Violation::InvalidCover)
        };
    }
    if !(2..=CLIENTS as u8).contains(&plan.states()) {
        return Err(Violation::InvalidCover);
    }
    let mut union = 0;
    for &grant in plan.groups() {
        if !p.feasible(grant) {
            return Err(Violation::InvalidCover);
        }
        union |= grant;
    }
    if union != p.active() {
        return Err(Violation::InvalidCover);
    }
    if smaller(p, plan.states()) {
        return Err(Violation::SmallerCover);
    }
    Ok(())
}

/// Verify every phase, including all input continuations that can keep
/// one client waiting. No allocation, clock, or external workload is used.
pub fn check(plan: &Plan) -> Result<(), Violation> {
    check_cover(plan)?;
    let p = plan.profile();
    let states = plan.states();
    // denied[i][s] is the set of successors reachable by one round
    // in which client i requests and loses from phase s.
    let mut denied = [[0u8; CLIENTS]; CLIENTS];
    for phase in 0..states {
        for request in 0..MASKS {
            if !p.admits(request) {
                continue;
            }
            let edge = plan.edge(phase, request).expect("admitted");
            if edge.grant & !request != 0 || !p.feasible(edge.grant) {
                return Err(Violation::InvalidGrant { phase, request });
            }
            if edge.next >= states {
                return Err(Violation::InvalidSuccessor { phase, request });
            }
            if edge.grant == request && edge.next != phase {
                return Err(Violation::PhaseLost { phase, request });
            }
            for (i, edges) in denied.iter_mut().enumerate() {
                let bit = 1 << i;
                if request & !edge.grant & bit != 0 {
                    if p.feasible(edge.grant | bit) {
                        return Err(Violation::SpareCapacity { phase, request });
                    }
                    edges[phase as usize] |= 1 << edge.next;
                }
            }
        }
    }
    for (client, edges) in denied.iter().enumerate() {
        let mut phases = (1u8 << states) - 1;
        for _ in 0..states {
            let mut successors = 0;
            for (i, &endpoints) in edges.iter().enumerate() {
                if phases & (1 << i) != 0 {
                    successors |= endpoints;
                }
            }
            phases = successors;
        }
        if phases != 0 {
            return Err(Violation::Starvation {
                client: 1 << client,
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bundles::synthesize;

    #[test]
    fn rejects_invalid_edges_and_unfair_safe_cycles() {
        let two = Profile::from_id(13).unwrap(); // A and B, each on X
        let mut plan = synthesize(two);
        let entry = plan.edge(0, 3).unwrap();
        for (grant, next, expected) in [
            (
                3,
                1,
                Violation::InvalidGrant {
                    phase: 0,
                    request: 3,
                },
            ),
            (
                0,
                1,
                Violation::SpareCapacity {
                    phase: 0,
                    request: 3,
                },
            ),
            (
                entry.grant,
                2,
                Violation::InvalidSuccessor {
                    phase: 0,
                    request: 3,
                },
            ),
            (2, 0, Violation::Starvation { client: 1 }),
        ] {
            let edge = &mut plan.controller.as_mut().unwrap().rows[0][3];
            edge.grant = grant;
            edge.next = next;
            assert_eq!(check(&plan), Err(expected));
        }
        let mut plan = synthesize(two);
        plan.controller.as_mut().unwrap().rows[1][0].next = 0;
        assert_eq!(
            check(&plan),
            Err(Violation::PhaseLost {
                phase: 1,
                request: 0
            })
        );
    }

    #[test]
    fn rejects_incomplete_and_unnecessarily_large_covers() {
        let mut plan = synthesize(Profile::from_id(13).unwrap());
        plan.controller.as_mut().unwrap().groups[0] = 0;
        assert_eq!(check(&plan), Err(Violation::InvalidCover));
        let mut plan = synthesize(Profile::from_id(13).unwrap());
        plan.controller.as_mut().unwrap().phases = 3;
        assert_eq!(check(&plan), Err(Violation::SmallerCover));
    }
}
