//! Finest independent client partition for a fixed synchronous bundle profile.
//! Each component observes only its own request and maintains its own phase.
use crate::bundles::{synthesize, Edge, Plan, Profile, CLIENTS, MASKS};

/// The projections of a minimal infeasible grant onto any proper split
/// all fit. Independent components would have to grant them simultaneously.
fn minimal_conflict(p: Profile, mask: u8) -> bool {
    p.admits(mask)
        && !p.feasible(mask)
        && (0..CLIENTS).all(|i| mask & (1 << i) == 0 || p.feasible(mask & !(1 << i)))
}

/// Construct one local plan per connected component of the hypergraph
/// of minimal conflicts. Isolated clients have direct plans.
pub fn compose(profile: Profile) -> Composition {
    let mut blocks: [u8; CLIENTS] = core::array::from_fn(|i| profile.active() & (1 << i));
    for conflict in (1..MASKS).filter(|&m| minimal_conflict(profile, m)) {
        // Keep each component in the slot of its lowest-numbered client.
        let mut merged = 0;
        for block in &mut blocks {
            if *block & conflict != 0 {
                merged |= *block;
                *block = 0;
            }
        }
        blocks[merged.trailing_zeros() as usize] = merged;
    }
    Composition {
        profile,
        plans: blocks.map(|mask| (mask != 0).then(|| synthesize(profile.restrict(mask)))),
    }
}

#[derive(Debug)]
pub struct Composition {
    profile: Profile,
    plans: [Option<Plan>; CLIENTS],
}

impl Composition {
    /// Ordered by lowest client bit. These plans can be run separately.
    pub fn components(&self) -> impl Iterator<Item = &Plan> {
        self.plans.iter().flatten()
    }

    /// Number of phase tuples. With four clients the product is at most
    /// four (one four-client component, or two independent pairs).
    pub fn states(&self) -> u8 {
        self.components().map(Plan::states).product()
    }

    /// Evaluate the product for testing or simulation. State zero starts
    /// every component at phase zero. The first component is the least
    /// significant digit of the mixed-radix state number.
    pub fn edge(&self, mut state: u8, request: u8) -> Option<Edge> {
        if !self.profile.admits(request) {
            return None;
        }
        let (mut grant, mut next, mut weight) = (0, 0, 1);
        for plan in self.components() {
            let local = request & plan.profile().active();
            let edge = plan.edge(state % plan.states(), local)?;
            grant |= edge.grant;
            next += weight * edge.next;
            weight *= plan.states();
            state /= plan.states();
        }
        (state == 0).then_some(Edge { grant, next })
    }
}
