use arbiter_synthesis::{
    bundles::{Profile, MASKS, PROFILES},
    ownership::{Error, Runtime, Ticket},
};

fn two() -> Runtime {
    let mut rt = Runtime::new(Profile::from_id(13).unwrap());
    rt.configure(3).unwrap();
    rt
}

fn dispatch(rt: &mut Runtime) -> u8 {
    let mut mask = 0;
    for (i, tag) in rt.dispatch().iter().enumerate() {
        if let Some(t) = tag {
            assert_eq!(t.client as usize, i);
            assert_eq!(t.serial, rt.issued()[i]);
            mask |= 1 << i;
        }
    }
    mask
}

#[test]
fn revocation_preserves_a_live_operation_and_pending_successor() {
    let mut rt = two();
    rt.submit(3).unwrap();
    let b = rt.dispatch()[1].unwrap();
    assert_eq!(rt.phase(), Some(1));
    rt.configure(3).unwrap();
    assert_eq!(rt.phase(), Some(1));
    rt.configure(1).unwrap();
    assert_eq!((rt.phase(), rt.pending(), rt.held()), (None, 1, 2));
    for _ in 0..128 {
        assert_eq!(dispatch(&mut rt), 0);
    }
    assert_eq!(rt.submit(2), Err(Error::OutsideDomain));
    rt.complete(b).unwrap();
    assert_eq!(dispatch(&mut rt), 1);
    assert_eq!(rt.complete(b), Err(Error::StaleCompletion));
    assert_eq!(rt.held(), 1);
}

#[test]
fn busy_and_invalid_submissions_are_atomic_and_counters_do_not_wrap() {
    let mut rt = Runtime::with_limit(Profile::from_id(13).unwrap(), 1);
    rt.configure(3).unwrap();
    rt.submit(1).unwrap();
    assert_eq!(rt.submit(3), Err(Error::Busy));
    assert_eq!(rt.pending(), 1);
    let a = rt.dispatch()[0].unwrap();
    assert_eq!(rt.submit(3), Err(Error::Busy));
    assert_eq!(rt.configure(4), Err(Error::OutsideDomain));
    assert_eq!(
        rt.complete(Ticket {
            client: 255,
            serial: 1
        }),
        Err(Error::InvalidClient)
    );
    rt.complete(a).unwrap();
    assert_eq!(rt.submit(3), Err(Error::SerialLimit));
    assert_eq!(rt.pending(), 0);
    assert_eq!(rt.issued(), [1, 0, 0, 0]);
    rt.submit(2).unwrap();
    assert_eq!(dispatch(&mut rt), 2);
}

#[test]
fn fences_cannot_release_a_newer_operation() {
    let mut rt = two();
    rt.submit(1).unwrap();
    let old = rt.dispatch()[0].unwrap();
    rt.configure(2).unwrap(); // failure after revocation
    rt.fail(0).unwrap();
    assert_eq!(rt.configure(3), Err(Error::OutsideDomain));
    assert_eq!(rt.confirm_fence(1, 0), Err(Error::NotFailed));
    rt.confirm_fence(0, old.serial).unwrap();
    rt.configure(3).unwrap();
    rt.submit(1).unwrap();
    let new = rt.dispatch()[0].unwrap();
    rt.fail(0).unwrap();
    rt.submit(2).unwrap();
    assert_eq!(rt.confirm_fence(0, old.serial), Err(Error::StaleFence));
    assert_eq!(rt.complete(old), Err(Error::StaleCompletion));
    assert_eq!(dispatch(&mut rt), 0);
    assert_eq!(rt.held(), 1);
    rt.complete(new).unwrap(); // device completed despite client failure
    assert_eq!(dispatch(&mut rt), 2);
    assert_eq!(rt.failed(), 1);
    rt.confirm_fence(0, new.serial).unwrap();
    assert_eq!((rt.admitted(), rt.held(), rt.failed()), (2, 2, 0));
}

#[test]
fn concurrent_operations_can_finish_out_of_order_without_partial_release() {
    let mut rt = Runtime::new(Profile::from_id(4141).unwrap());
    rt.configure(15).unwrap();
    rt.submit(15).unwrap();
    let tags = rt.dispatch();
    assert_eq!(rt.held(), 13); // A on X, C reading Y, D on P
    rt.complete(tags[2].unwrap()).unwrap();
    assert_eq!(dispatch(&mut rt), 0); // B needs both X and Y
    assert_eq!(rt.phase(), Some(1));
    rt.complete(tags[0].unwrap()).unwrap();
    assert_eq!(dispatch(&mut rt), 2); // D is still using P
    assert_eq!(rt.held(), 10);
    rt.complete(tags[3].unwrap()).unwrap();
    assert_eq!(rt.held(), 2);
}

#[test]
fn every_old_and_new_disjoint_feasible_batch_is_checked_against_the_catalog() {
    let (mut blocked, mut admitted) = (0, 0);
    for id in 0..PROFILES {
        let p = Profile::from_id(id).unwrap();
        for old in (1..MASKS).filter(|&m| p.feasible(m)) {
            for new in (1..MASKS).filter(|&m| old & m == 0 && p.feasible(m)) {
                let mut rt = Runtime::new(p);
                rt.configure(old).unwrap();
                rt.submit(old).unwrap();
                let tickets = rt.dispatch();
                assert_eq!(rt.held(), old);
                rt.configure(new).unwrap();
                assert_eq!(rt.phase(), None);
                rt.submit(new).unwrap();
                if p.feasible(old | new) {
                    assert_eq!(dispatch(&mut rt), new);
                    admitted += 1;
                } else {
                    assert_eq!(dispatch(&mut rt), 0);
                    blocked += 1;
                }
                assert!(p.feasible(rt.held()));
                for tag in tickets.into_iter().flatten() {
                    rt.complete(tag).unwrap();
                }
                if rt.pending() != 0 {
                    assert_eq!(dispatch(&mut rt), new);
                }
                assert_eq!(rt.held(), new);
            }
        }
    }
    println!("immediate {admitted} blocked {blocked}");
    assert_eq!((admitted, blocked), (124790, 265112));
}

#[test]
fn retirement_trace_replays() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_ownership"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        include_str!("../results/ownership.txt")
    );
}
