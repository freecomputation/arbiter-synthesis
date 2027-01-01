use arbiter_synthesis::{
    direct::{find, Policy},
    model::{Domain, Grant, Request},
};

#[test]
fn local_truth_tables_are_complete_and_distinct() {
    let mut seen = [false; 16];
    for policy in Policy::all() {
        let mut reconstructed = 0;
        for input in Request::ALL {
            let mask = policy.output(input).map_or(3, |g| g as u8);
            reconstructed |= (mask & 1) << (input as u8 & 1);
            reconstructed |= (mask >> 1) << (2 + (input as u8 >> 1));
            assert_eq!(mask & 1, (policy.id() >> (input as u8 & 1)) & 1);
            assert_eq!(mask >> 1, (policy.id() >> (2 + (input as u8 >> 1))) & 1);
        }
        assert_eq!(reconstructed, policy.id());
        assert!(!seen[reconstructed as usize]);
        seen[reconstructed as usize] = true;
    }
    assert!(seen.iter().all(|&x| x));
}

#[test]
fn each_rejection_has_a_witness() {
    for (domain, expected) in [
        (Domain::SoloA, &[2, 10][..]),
        (Domain::SoloB, &[8, 10]),
        (Domain::Disjoint, &[10]),
        (Domain::Shared, &[]),
    ] {
        let mut accepted = Vec::new();
        for p in Policy::all() {
            if let Some(r) = p.counterexample(domain) {
                assert!(domain.admits(r));
                assert!(!matches!(
                    (r, p.output(r)),
                    (Request::Idle, Some(Grant::None))
                        | (Request::A, Some(Grant::A))
                        | (Request::B, Some(Grant::B))
                        | (Request::Both, Some(Grant::A | Grant::B))
                ));
            } else {
                accepted.push(p.id());
            }
        }
        assert_eq!(accepted, expected);
        assert_eq!(find(domain).map(Policy::id), expected.first().copied());
    }
}

#[test]
fn identical_local_views_force_collision() {
    let forced = find(Domain::Disjoint).unwrap();
    assert_eq!(forced.output(Request::Both), None);
    assert_eq!(forced.counterexample(Domain::Shared), Some(Request::Both));
}
