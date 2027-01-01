use arbiter_synthesis::{
    bundles::{synthesize, Bundle, Profile, MASKS, PROFILES},
    model::Request,
    synthesis,
};
use std::process::Command;

fn run(binary: &str, args: &[&str]) -> String {
    let output = Command::new(binary).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn independent_censuses_match_profile_by_profile() {
    let bin = env!("CARGO_BIN_EXE_bundle_census");
    let actual = run(bin, &["--csv"]);
    let reference = run(env!("CARGO_BIN_EXE_bundle_reference"), &[]);
    assert_eq!(actual.lines().count(), usize::from(PROFILES));
    for (id, (a, b)) in actual.lines().zip(reference.lines()).enumerate() {
        assert_eq!(a, b, "profile {id}");
    }
    assert!(actual == reference);
    assert_eq!(run(bin, &[]), include_str!("../results/bundle-census.txt"));
}

#[test]
fn reservations_and_rotation_hold_on_every_row() {
    for id in 0..PROFILES {
        let p = Profile::from_id(id).unwrap();
        let plan = synthesize(p);
        assert_eq!(plan.mediated(), !p.direct());
        assert_eq!(plan.groups().is_empty(), p.direct());
        assert_eq!(plan.edge(plan.states(), 0), None);
        for phase in 0..plan.states() {
            let group = plan
                .groups()
                .get(phase as usize)
                .copied()
                .unwrap_or(p.active());
            assert_eq!(plan.edge(phase, 255), None);
            for request in 0..MASKS {
                let edge = plan.edge(phase, request);
                assert_eq!(edge.is_some(), p.admits(request));
                if let Some(e) = edge {
                    assert_eq!(e.grant & group, request & group);
                    let contention = !p.feasible(request);
                    assert_eq!(e.next, (phase + u8::from(contention)) % plan.states());
                    if !contention {
                        assert_eq!(e.grant, request);
                    }
                }
            }
        }
    }
}

#[test]
fn two_exclusive_clients_reproduce_milestone_one_on_every_transition() {
    let original = synthesis::synthesize().unwrap();
    let plan = synthesize(Profile::from_id(13).unwrap());
    assert_eq!(plan.states(), original.width() as u8);
    for phase in 0..plan.states() {
        for request in Request::ALL {
            let a = original.edge(phase, request).unwrap();
            let b = plan.edge(phase, request as u8).unwrap();
            assert_eq!((a.grant as u8, a.next), (b.grant, b.next));
        }
    }
}

#[test]
fn maximal_service_may_require_a_smaller_grant() {
    // B needs X and write access to Y. A and C can run together.
    // Maximizing the number of grants every round would starve B.
    let p = Profile::new([1, 9, 4, 0].map(|c| Bundle::from_code(c).unwrap()));
    let plan = synthesize(p);
    assert_eq!(plan.groups(), &[5, 2]);
    assert_eq!(plan.edge(0, 7).unwrap().grant, 5);
    assert_eq!(plan.edge(1, 7).unwrap().grant, 2);
    assert_eq!(plan.edge(1, 5).unwrap().grant, 5);
}
