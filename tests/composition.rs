use arbiter_synthesis::{
    bundles::{synthesize, Bundle, Profile},
    composition::{compose, Composition},
};
use std::process::Command;

fn profile(codes: [u8; 4]) -> Profile {
    Profile::new(codes.map(|c| Bundle::from_code(c).unwrap()))
}

fn blocks(product: &Composition) -> Vec<u8> {
    product.components().map(|p| p.profile().active()).collect()
}

#[test]
fn two_independent_pairs_keep_separate_turns() {
    let profile = profile([1, 1, 8, 8]); // A and B on X, C and D writing Y.
    let product = compose(profile);
    assert_eq!(blocks(&product), [3, 12]);
    assert_eq!(product.states(), 4);
    assert_eq!(synthesize(profile).states(), 2);
    let mut phase = 0;
    // First AB tie, then CD tie. Each leaves the other pair untouched.
    for (request, expected) in [(3, 2), (12, 8), (15, 5), (15, 10)] {
        let edge = product.edge(phase, request).unwrap();
        assert_eq!(edge.grant, expected);
        phase = edge.next;
    }
    assert_eq!(product.edge(product.states(), 0), None);
    assert_eq!(product.edge(0, 16), None);
}

#[test]
fn only_minimal_conflicts_bind_clients_together() {
    let three = profile([2, 2, 2, 0]);
    for split in 1..7 {
        assert!(three.feasible(split) && three.feasible(7 ^ split));
    }
    assert!(!three.feasible(7));
    assert_eq!(blocks(&compose(three)), [7]);

    // All three still need slots, but A and B now conflict on X.
    // This already rules out overflowing the pool. C can act alone.
    let product = compose(profile([3, 3, 2, 0]));
    assert_eq!(blocks(&product), [3, 4]);
    for state in 0..product.states() {
        assert_eq!(product.edge(state, 7).unwrap().grant & 4, 4);
    }
    assert_eq!(product.edge(0, 8), None);
}

#[test]
fn separate_device_decisions_can_waste_an_atomic_bundle() {
    let p = profile([1, 9, 4, 2]); // B needs X and write access to Y.
    let product = compose(p);
    assert_eq!(blocks(&product), [7, 8]);

    // With full demand, X choosing B and Y choosing C would leave B
    // unable to commit. Dropping partial awards would admit just C and D.
    let survivors = 0b1100;
    assert!(p.feasible(survivors | 1)); // A could also use X.
    for state in 0..product.states() {
        assert!(matches!(
            product.edge(state, 15).unwrap().grant,
            0b1101 | 0b1010
        ));
    }
}

#[test]
fn exhaustive_partition_and_product_checks_reproduce_the_census() {
    let run = Command::new(env!("CARGO_BIN_EXE_composition"))
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert_eq!(
        String::from_utf8(run.stdout).unwrap(),
        include_str!("../results/composition.txt")
    );
}
