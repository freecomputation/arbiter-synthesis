use arbiter_synthesis::{
    model::{Domain, Grant, Request},
    runtime::{Change, Error, Runtime, Stats},
};

#[test]
fn no_overlap_requires_no_arbiter_even_with_two_clients() {
    let mut r = Runtime::default();
    assert_eq!(r.configure(Domain::Disjoint), Ok(Change::Direct));
    for req in [Request::A, Request::B, Request::Idle] {
        assert!(req.permits(r.step(req).unwrap()));
    }
    let before = r.stats();
    assert_eq!(r.step(Request::Both), Err(Error::OutsideDomain));
    assert_eq!(r.stats(), before);
    assert_eq!(r.controller(), None);
    assert_eq!((before.arbiter_calls, before.deployments), (0, 0));
}

#[test]
fn quiet_is_not_revoked_and_readmission_is_idempotent() {
    let mut r = Runtime::default();
    assert_eq!(r.configure(Domain::Shared), Ok(Change::Deployed));
    let first = r.step(Request::Both).unwrap();
    for _ in 0..100 {
        assert_eq!(r.step(Request::Idle), Ok(Grant::None));
        assert_eq!(r.step(Request::A), Ok(Grant::A));
    }
    let before = (r.stats(), r.controller());
    assert_eq!(r.try_retire(), Err(Error::RequiresArbitration));
    assert_eq!(r.configure(Domain::Shared), Ok(Change::Unchanged));
    assert_eq!((r.stats(), r.controller()), before);
    assert_ne!(first, r.step(Request::Both).unwrap());
}

#[test]
fn every_admission_transition_and_input() {
    let domains = [
        Domain::SoloA,
        Domain::SoloB,
        Domain::Disjoint,
        Domain::Shared,
    ];
    for start in domains {
        for next in domains {
            let mut r = Runtime::default();
            r.configure(start).unwrap();
            let result = r.configure(next).unwrap();
            assert_eq!(
                result,
                match (start, next) {
                    (x, y) if x == y => Change::Unchanged,
                    (Domain::Shared, _) => Change::Retired,
                    (_, Domain::Shared) => Change::Deployed,
                    _ => Change::Direct,
                }
            );
            assert_eq!(r.domain(), next);
            assert_eq!(r.controller().is_some(), next == Domain::Shared);
            for input in Request::ALL {
                let before = (r.stats(), r.controller());
                let grant = r.step(input);
                if next.admits(input) {
                    assert!(input.permits(grant.unwrap()));
                    let stats = r.stats();
                    assert_eq!(stats.rounds, before.0.rounds + 1);
                    assert_eq!(
                        stats.arbiter_calls,
                        before.0.arbiter_calls + u64::from(next == Domain::Shared)
                    );
                } else {
                    assert_eq!(grant, Err(Error::OutsideDomain));
                    assert_eq!((r.stats(), r.controller()), before);
                }
            }
        }
    }
}

#[test]
fn repeated_deployment_preserves_work_and_has_no_retired_calls() {
    let mut r = Runtime::default();
    let mut sums = [0u64; 2];
    let mut progress = [0u64; 2];
    const EPOCHS: u64 = 1024;
    for _ in 0..EPOCHS {
        assert_eq!(r.configure(Domain::Shared), Ok(Change::Deployed));
        for req in [Request::Both, Request::B, Request::Both, Request::A] {
            let grant = r.step(req).unwrap();
            assert!(req.permits(grant));
            let i = grant as usize - 1;
            progress[i] += 1;
            sums[i] += progress[i];
        }
        assert_eq!(r.configure(Domain::SoloA), Ok(Change::Retired));
        let calls = r.stats().arbiter_calls;
        assert_eq!(r.controller(), None);
        assert_eq!(r.step(Request::B), Err(Error::OutsideDomain));
        for _ in 0..8 {
            assert_eq!(r.step(Request::A), Ok(Grant::A));
            progress[0] += 1;
            sums[0] += progress[0];
            assert_eq!(r.step(Request::Idle), Ok(Grant::None));
        }
        assert_eq!(r.stats().arbiter_calls, calls);
    }
    assert_eq!(progress, [10 * EPOCHS, 2 * EPOCHS]);
    assert_eq!(sums, progress.map(|n| n * (n + 1) / 2));
    assert_eq!(
        r.stats(),
        Stats {
            rounds: 20 * EPOCHS,
            grants_a: progress[0],
            grants_b: progress[1],
            deployments: EPOCHS,
            retirements: EPOCHS,
            arbiter_calls: 4 * EPOCHS
        }
    );
}

#[test]
fn published_lifecycle_replays_exactly() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_demo"))
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, include_bytes!("../results/lifecycle.txt"));
}

// Compare every possible eight-round trace with an independent specification.
// No implementation table, validity predicate, or input filter is consulted.
#[test]
fn live_grants_match_every_eight_round_word() {
    let mut rt = Runtime::default();
    rt.configure(Domain::Shared).unwrap();
    let mut next = None;
    for word in 0..65536 {
        for pos in 0..8 {
            let (input, expected) = match (word >> (pos * 2)) & 3 {
                0 => (Request::Idle, Grant::None),
                1 => (Request::A, Grant::A),
                2 => (Request::B, Grant::B),
                _ => {
                    let grant = rt.step(Request::Both).unwrap();
                    assert!(matches!(grant, Grant::A | Grant::B));
                    if let Some(expected) = next {
                        assert_eq!(grant, expected);
                    }
                    next = Some(if grant == Grant::A {
                        Grant::B
                    } else {
                        Grant::A
                    });
                    continue;
                }
            };
            assert_eq!(rt.step(input), Ok(expected));
        }
    }
    let stats = rt.stats();
    assert_eq!(stats.rounds, 524288);
    assert_eq!(stats.arbiter_calls, stats.rounds);
    assert_eq!((stats.grants_a, stats.grants_b), (196608, 196608));
}
