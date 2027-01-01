use arbiter_synthesis::bundles::{Access::*, Bundle, Profile, MASKS, PROFILES};

fn profile(codes: [u8; 4]) -> Profile {
    Profile::new(codes.map(|c| Bundle::from_code(c).unwrap()))
}

#[test]
fn all_bundles_round_trip_and_invalid_codes_fail() {
    for code in 0..=u8::MAX {
        assert_eq!(
            Bundle::from_code(code).map(Bundle::code),
            (code < 12).then_some(code)
        );
    }
    assert_eq!(
        Bundle::from_code(11).unwrap(),
        Bundle {
            exclusive: true,
            slot: true,
            access: Write
        }
    );
    assert_eq!(Profile::from_id(PROFILES), Option::None);
    assert_eq!(Profile::from_id(u16::MAX), Option::None);
    assert_eq!(
        Profile::from_id(1 + 12 * 2 + 144 * 4 + 1728 * 8),
        Some(profile([1, 2, 4, 8]))
    );
}

#[test]
fn pairwise_compatibility_does_not_imply_joint_feasibility() {
    let pool = profile([2, 2, 2, 0]);
    assert!([3, 5, 6].into_iter().all(|p| pool.feasible(p)));
    assert!(pool.admits(7));
    assert!(!pool.feasible(7));
    assert!(!pool.direct());
    assert!(profile([2, 2, 0, 0]).direct());
}

#[test]
fn identical_population_can_need_different_mediation() {
    let read = profile([4, 4, 4, 4]);
    let mixed = profile([4, 4, 4, 8]);
    assert_eq!(read.active(), mixed.active());
    assert!(read.direct() && read.feasible(15));
    assert!(mixed.feasible(7) && mixed.feasible(8));
    assert!(!mixed.feasible(9) && !mixed.direct());
    assert!(!profile([8, 8, 0, 0]).feasible(3));
    let chain = profile([1, 9, 4, 0]);
    assert!(chain.feasible(5));
    assert!(!chain.feasible(3) && !chain.feasible(6));
}

#[test]
fn domain_and_feasibility_are_downward_closed() {
    for id in 0..PROFILES {
        let p = Profile::from_id(id).unwrap();
        assert!(p.feasible(0));
        assert!(!p.admits(MASKS));
        assert!(!p.feasible(255));
        for m in 0..MASKS {
            assert_eq!(p.admits(m), m & p.active() == m);
            if p.feasible(m) {
                assert!(p.admits(m));
                for i in 0..4 {
                    assert!(p.feasible(m & !(1 << i)));
                }
            } else if p.admits(m) {
                assert!(m.count_ones() >= 2);
            }
        }
    }
}
