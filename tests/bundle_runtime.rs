use arbiter_synthesis::bundles::{Bundle, Change, Error, Profile, Runtime, Stats, MASKS, PROFILES};

fn profile(codes: [u8; 4]) -> Profile {
    Profile::new(codes.map(|c| Bundle::from_code(c).unwrap()))
}

#[test]
fn reconfiguration_preserves_work_and_resets_only_on_actual_change() {
    let profiles = [
        [0; 4],
        [1, 0, 0, 0],
        [4; 4],
        [1, 9, 4, 2],
        [2, 2, 2, 0],
        [8, 8, 8, 0],
        [1; 4],
        [11; 4],
    ]
    .map(profile);
    for from in profiles {
        for to in profiles {
            let mut rt = Runtime::default();
            rt.configure(from).unwrap();
            rt.step(from.active()).unwrap();
            let previous = rt.phase();
            let mut expected = rt.stats();
            let change = if from == to {
                Change::Unchanged
            } else {
                expected.deployments += u64::from(!to.direct());
                expected.retirements += u64::from(!from.direct());
                match (from.direct(), to.direct()) {
                    (true, true) => Change::Direct,
                    (true, false) => Change::Deployed,
                    (false, true) => Change::Retired,
                    (false, false) => Change::Replaced,
                }
            };
            assert_eq!(rt.configure(to), Ok(change));
            assert_eq!(rt.stats(), expected);
            assert_eq!(rt.plan().profile(), to);
            let phase = if from == to {
                previous
            } else {
                (!to.direct()).then_some(0)
            };
            assert_eq!(rt.phase(), phase);
            let mut served = 0;
            for _ in 0..rt.plan().states() {
                served |= rt.step(to.active()).unwrap();
                assert_eq!(rt.configure(to), Ok(Change::Unchanged));
            }
            assert_eq!(served, to.active());
        }
    }
}

#[test]
fn all_profiles_and_every_request_byte_obey_the_live_contract() {
    let mut rt = Runtime::default();
    let mut expected = Stats::default();
    for id in 0..PROFILES {
        let p = Profile::from_id(id).unwrap();
        let was_mediated = rt.phase().is_some();
        rt.configure(p).unwrap();
        expected.deployments += u64::from(!p.direct());
        expected.retirements += u64::from(was_mediated);
        assert_eq!(rt.phase(), (!p.direct()).then_some(0));
        assert_eq!(rt.stats(), expected);
        assert_eq!(rt.plan().profile(), p);
        for request in 0..=u8::MAX {
            let phase = rt.phase();
            if request & !p.active() != 0 {
                assert_eq!(rt.step(request), Err(Error::OutsideDomain));
                assert_eq!(rt.phase(), phase);
                assert_eq!(rt.stats(), expected);
                continue;
            }
            let edge = rt.plan().edge(phase.unwrap_or(0), request).unwrap();
            let actual = rt.step(request).unwrap();
            assert_eq!(actual, edge.grant);
            assert_eq!(rt.phase(), phase.map(|_| edge.next));
            expected.rounds += 1;
            expected.arbiter_calls += u64::from(!p.direct());
            for (i, n) in expected.grants.iter_mut().enumerate() {
                *n += u64::from((actual >> i) & 1);
            }
            assert_eq!(rt.stats(), expected);
        }
    }
    assert_eq!(expected.rounds, 23u64.pow(4)); // 1 inactive + 11 active codes with two inputs each
    assert_eq!(expected.deployments, 19636);
}

#[test]
fn quiet_rounds_and_identical_contracts_cannot_skip_a_turn() {
    let mut rt = Runtime::default();
    let p = profile([1; 4]);
    rt.configure(p).unwrap();
    let mut served = 0u8;
    for _ in 0..4 {
        served |= rt.step(MASKS - 1).unwrap();
        let phase = rt.phase();
        for _ in 0..100 {
            assert_eq!(rt.step(0), Ok(0));
            assert_eq!(rt.step(1), Ok(1));
            assert_eq!(rt.try_retire(), Err(Error::RequiresArbitration));
            assert_eq!(rt.configure(p), Ok(Change::Unchanged));
            assert_eq!(rt.phase(), phase);
        }
    }
    assert_eq!(served, MASKS - 1);
    assert_eq!(rt.stats().arbiter_calls, 804);
    assert_eq!(rt.configure(profile([4; 4])), Ok(Change::Retired));
    assert_eq!(rt.try_retire(), Ok(Change::Unchanged));
    assert_eq!(rt.step(15), Ok(15));
    assert_eq!(rt.stats().arbiter_calls, 804);
}

#[test]
fn lifecycle_replays_and_inspector_checks_its_input() {
    let run = |args: &[&str]| {
        std::process::Command::new(env!("CARGO_BIN_EXE_bundles"))
            .args(args)
            .output()
            .unwrap()
    };
    let demo = run(&[]);
    assert!(demo.status.success());
    assert_eq!(
        String::from_utf8(demo.stdout).unwrap(),
        include_str!("../results/bundle-lifecycle.txt")
    );
    for (id, rows) in [("0", 1), ("13", 8), ("7540", 16), ("20735", 64)] {
        let table = run(&[id]);
        assert!(table.status.success());
        assert_eq!(
            String::from_utf8(table.stdout).unwrap().lines().count(),
            rows + 2
        );
    }
    for args in [&["-1"][..], &["20736"], &["99999"], &["0", "1"], &["bad"]] {
        let rejected = run(args);
        assert_eq!(rejected.status.code(), Some(2));
        assert!(rejected.stdout.is_empty());
    }
}
