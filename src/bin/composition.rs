//! Exhaustive synchronous composition checks over all Milestone 2 profiles.
use arbiter_synthesis::{
    bundles::{check, synthesize, Profile, MASKS, PROFILES},
    composition::{compose, Composition},
};

// Visit each partition once by choosing the block containing the first
// remaining client. This search makes no use of the conflict hypergraph.
fn partitions(left: u8, blocks: &mut Vec<u8>, visit: &mut impl FnMut(&[u8])) {
    if left == 0 {
        return visit(blocks);
    }
    let first = 1 << left.trailing_zeros();
    for block in 1..MASKS {
        if block & first != 0 && block & !left == 0 {
            blocks.push(block);
            partitions(left ^ block, blocks, visit);
            blocks.pop();
        }
    }
}

fn factors(profile: Profile, blocks: &[u8]) -> bool {
    (0..MASKS)
        .filter(|&g| profile.admits(g))
        .all(|g| profile.feasible(g) == blocks.iter().all(|&part| profile.feasible(g & part)))
}

fn verify_product(profile: Profile, product: &Composition, global_states: u8) -> u32 {
    let mut union = 0;
    let mut max_states = 1;
    for plan in product.components() {
        let local = plan.profile();
        assert_ne!(local.active(), 0);
        assert_eq!(union & local.active(), 0);
        union |= local.active();
        assert_eq!(plan.mediated(), local.active().count_ones() > 1);
        for grant in 0..MASKS {
            assert_eq!(
                local.feasible(grant),
                local.admits(grant) && profile.feasible(grant)
            );
        }
        check(plan).unwrap(); // includes the local continuous-service bound
        max_states = max_states.max(plan.states());
    }
    assert_eq!(union, profile.active());
    assert_eq!(max_states, global_states);

    let mut rows = 0;
    let mut full_grants = Vec::new();
    let mut reachable = vec![0];
    for state in 0..product.states() {
        let full = product.edge(state, union).unwrap().grant;
        assert!(!full_grants.contains(&full));
        full_grants.push(full);
        for request in 0..MASKS {
            let edge = product.edge(state, request);
            assert_eq!(edge.is_some(), profile.admits(request));
            let Some(edge) = edge else { continue };
            rows += 1;
            assert!(edge.next < product.states());
            assert_eq!(edge.grant & !request, 0);
            assert!(profile.feasible(edge.grant));
            for larger in 0..MASKS {
                if larger != edge.grant
                    && larger & edge.grant == edge.grant
                    && larger & !request == 0
                {
                    assert!(!profile.feasible(larger));
                }
            }
            // Identify each local phase by its full-demand output rather
            // than decoding the product's state number. Check both grant
            // and successor under every possible external request.
            let next_full = product.edge(edge.next, union).unwrap().grant;
            for part in product.components() {
                let mask = part.profile().active();
                let phase = (0..part.states())
                    .find(|&s| part.edge(s, mask).unwrap().grant == full & mask)
                    .unwrap();
                let local = part.edge(phase, request & mask).unwrap();
                assert_eq!(edge.grant & mask, local.grant);
                assert_eq!(next_full & mask, part.edge(local.next, mask).unwrap().grant);
            }
        }
    }
    let mut cursor = 0;
    while cursor < reachable.len() {
        for request in 0..MASKS {
            if let Some(edge) = product.edge(reachable[cursor], request) {
                if !reachable.contains(&edge.next) {
                    reachable.push(edge.next);
                }
            }
        }
        cursor += 1;
    }
    assert_eq!(reachable.len(), usize::from(product.states()));
    rows
}

fn main() {
    let mut partition_count = 0;
    let mut independent = 0;
    let mut by_arbiters = [0; 3];
    let mut rows = 0;
    let mut larger = 0;
    for id in 0..PROFILES {
        let profile = Profile::from_id(id).unwrap();
        let product = compose(profile);
        let global_states = synthesize(profile).states();
        rows += verify_product(profile, &product, global_states);
        partitions(profile.active(), &mut Vec::new(), &mut |blocks| {
            let legal = factors(profile, blocks);
            let coarsening = product.components().all(|plan| {
                let mask = plan.profile().active();
                blocks.iter().any(|&block| mask & !block == 0)
            });
            assert_eq!(legal, coarsening, "profile {id} partition {blocks:?}");
            partition_count += 1;
            independent += u32::from(legal);
        });
        let arbiters = product.components().filter(|p| p.mediated()).count();
        by_arbiters[arbiters] += 1;
        larger += u32::from(product.states() > global_states);
    }
    println!("profiles {PROFILES}");
    println!("client partitions checked {partition_count}");
    println!("independent partitions {independent}");
    for (n, count) in by_arbiters.iter().enumerate() {
        println!("local arbiters {n} profiles {count}");
    }
    println!("profiles with more product states than the global minimum {larger}");
    println!("verified product state/request pairs {rows}");
}
