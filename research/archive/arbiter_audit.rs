//! Parameter sweep for the two-client X protocol, external to the repository.
//! With the repository at 265729b, build its library in release mode, then run
//! rustc --edition=2021 -O --extern arbiter_synthesis=target/release/libarbiter_synthesis.rlib arbiter_audit.rs
//! ./arbiter_audit
#![forbid(unsafe_code)]
use arbiter_synthesis::{
    bundles::Profile,
    ownership::{Error, Runtime, Ticket},
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug)]
enum Event {
    Admit(u8),
    Submit(u8),
    Dispatch,
    Complete(u8, u64),
    Fail(u8),
    Fence(u8, u64),
}

fn events(cap: u64, faults: bool) -> Vec<Event> {
    let mut list: Vec<_> = (0..4)
        .map(Event::Admit)
        .chain((0..4).map(Event::Submit))
        .collect();
    list.push(Event::Dispatch);
    for client in 0..2 {
        for s in 0..=cap + 1 {
            list.push(Event::Complete(client, s));
        }
        if faults {
            list.push(Event::Fail(client));
            for s in 0..=cap + 1 {
                list.push(Event::Fence(client, s));
            }
        }
    }
    list
}

// Acceptance is encoded by zero, grants by a positive number and errors by
// a negative number. On dispatch, the magnitude also records the serial.
fn apply(rt: &mut Runtime, e: Event) -> i64 {
    let outcome = match e {
        Event::Admit(m) => rt.configure(m),
        Event::Submit(m) => rt.submit(m),
        Event::Dispatch => {
            let tags = rt.dispatch();
            let mut issued = tags.into_iter().flatten();
            let Some(t) = issued.next() else { return 0 };
            assert!(issued.next().is_none() && t.client < 2);
            return 2 * t.serial as i64 + i64::from(t.client);
        }
        Event::Complete(client, serial) => rt.complete(Ticket { client, serial }),
        Event::Fail(i) => rt.fail(i),
        Event::Fence(i, n) => rt.confirm_fence(i, n),
    };
    match outcome {
        Ok(()) => 0,
        Err(Error::OutsideDomain) => -1,
        Err(Error::Busy) => -2,
        Err(Error::SerialLimit) => -3,
        Err(Error::StaleCompletion) => -4,
        Err(Error::NotFailed) => -5,
        Err(Error::StaleFence) => -6,
        Err(other) => panic!("unexpected error {other:?}"),
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug)]
struct Key {
    allowed: u8,
    queued: u8,
    owner: u8,
    failed: u8,
    turn: u8,
    count: [u64; 2],
}

fn key(rt: &Runtime) -> Key {
    let [a, b, c, d] = rt.issued();
    assert_eq!([c, d], [0; 2]);
    assert_eq!(rt.admitted() == 3, rt.phase().is_some());
    Key {
        allowed: rt.admitted(),
        queued: rt.pending(),
        owner: rt.held(),
        failed: rt.failed(),
        turn: rt.phase().unwrap_or(0),
        count: [a, b],
    }
}

type Row = Vec<(i64, usize)>;

// Reach a representative via its event history, using the actual Rust API.
fn graph(cap: u64, faults: bool) -> (Vec<Key>, Vec<Row>) {
    let start = || Runtime::with_limit(Profile::from_id(13).unwrap(), cap);
    let mut keys = vec![key(&start())];
    let mut ids = BTreeMap::from([(keys[0], 0)]);
    let mut paths: Vec<Vec<Event>> = vec![vec![]];
    let mut rows = Vec::new();
    let alphabet = events(cap, faults);
    while rows.len() < paths.len() {
        let i = rows.len();
        let mut row = Vec::new();
        for &e in &alphabet {
            let mut rt = start();
            for &p in &paths[i] {
                assert!(apply(&mut rt, p) >= 0);
            }
            assert_eq!(key(&rt), keys[i]);
            let out = apply(&mut rt, e);
            let next = key(&rt);
            if out < 0 {
                assert_eq!(next, keys[i]);
            }
            let to = *ids.entry(next).or_insert_with(|| {
                let mut path = paths[i].clone();
                path.push(e);
                paths.push(path);
                keys.push(next);
                keys.len() - 1
            });
            row.push((out, to));
        }
        rows.push(row);
    }
    (keys, rows)
}

fn quotient(rows: &[Row], detail: bool) -> (Vec<usize>, usize) {
    let mut depth = 0;
    let mut classes = vec![0; rows.len()];
    loop {
        let mut ids = BTreeMap::new();
        let mut updated = Vec::new();
        for row in rows {
            let sig: Vec<_> = row
                .iter()
                .map(|&(o, j)| {
                    let response = if detail {
                        o
                    } else if o > 0 {
                        1 + o % 2
                    } else {
                        o.signum()
                    };
                    (response, classes[j])
                })
                .collect();
            let fresh = ids.len();
            updated.push(*ids.entry(sig).or_insert(fresh));
        }
        if updated == classes {
            return (classes, depth);
        }
        classes = updated;
        depth += 1;
    }
}

// This predicts exactly which information can be forgotten. Verify that
// the predicted partition and the computed one correspond in both directions.
fn check(keys: &[Key], rows: &[Row], cap: u64, faults: bool, detail: bool) -> (usize, usize) {
    let (classes, depth) = quotient(rows, detail);
    let mut forward = BTreeMap::new();
    let mut backward = BTreeMap::new();
    for (&k, c) in keys.iter().zip(classes) {
        let mut canonical = k;
        for (i, issued) in k.count.into_iter().enumerate() {
            if issued == cap {
                canonical.turn = 0;
                if !detail && !faults {
                    canonical.allowed &= !(1 << i);
                }
            }
        }
        assert_eq!(*forward.entry(canonical).or_insert(c), c, "{k:?}");
        assert_eq!(*backward.entry(c).or_insert(canonical), canonical, "{k:?}");
    }
    (forward.len(), depth)
}

fn main() {
    println!("cap,failure,reachable,acceptance_and_grant,detailed,transitions,compact_depth,detailed_depth");
    for m in 1usize..=8 {
        for f in [false, true] {
            let (keys, rows) = graph(m as u64, f);
            let (small, ds) = check(&keys, &rows, m as u64, f, false);
            let (full, df) = check(&keys, &rows, m as u64, f, true);
            let n = keys.len();
            println!(
                "{m},{f},{n},{small},{full},{},{ds},{df}",
                rows.len() * rows[0].len()
            );
            let expected = if f {
                (
                    48 * m * m + 38 * m + 9,
                    48 * m * m + 28 * m + 15,
                    48 * m * m + 28 * m + 15,
                )
            } else {
                (
                    29 * m * m + 16 * m + 4,
                    29 * m * m - 10 * m + 5,
                    29 * m * m + 6 * m + 10,
                )
            };
            assert_eq!((n, small, full), expected);
            if m >= 2 {
                assert_eq!((ds, df), if f { (3, 3) } else { (5, 4) });
            }
        }
    }
}
