//! Explore every bounded asynchronous history up to state equivalence.
//! Compare two implementations and compute the minimum observable state.
#[path = "persistence/circuit.rs"]
mod circuit;
#[path = "persistence/reference.rs"]
mod reference;

use arbiter_synthesis::{
    bundles::Profile,
    ownership::{Error, Runtime, Ticket},
};
use reference::State;
use std::collections::{BTreeMap, BTreeSet};

type Key = [u8; 7];

fn initial() -> Runtime {
    Runtime::with_limit(Profile::from_id(13).unwrap(), 2)
}

fn key(rt: &Runtime) -> Key {
    let [a, b, c, d] = rt.issued();
    assert!(a <= 2 && b <= 2 && c == 0 && d == 0);
    assert_eq!(rt.phase().is_some(), rt.admitted() == 3);
    assert_eq!(rt.pending() & !rt.admitted(), 0);
    assert_eq!(rt.failed() & rt.admitted(), 0);
    assert_eq!(rt.pending() & rt.held(), 0);
    assert!(rt.held().count_ones() <= 1);
    [
        rt.admitted(),
        rt.pending(),
        rt.held(),
        rt.failed(),
        rt.phase().unwrap_or(0),
        a as u8,
        b as u8,
    ]
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Output {
    Reject(u8),
    Accept,
    Issue(u8, u8),
}

impl Output {
    // The smaller interface reports only success or rejection and the
    // grant mask. It hides all diagnostics and the issued ticket number.
    fn project(self) -> Option<u8> {
        match self {
            Self::Reject(_) => None,
            Self::Accept => Some(0),
            Self::Issue(mask, _) => Some(mask),
        }
    }
}

fn step(rt: &mut Runtime, event: u8) -> Output {
    let result = match event {
        0..=3 => rt.configure(event),
        4..=7 => rt.submit(event - 4),
        8 => {
            let batch = rt.dispatch();
            let mut answer = Output::Accept;
            for (i, t) in batch.into_iter().enumerate() {
                if let Some(ticket) = t {
                    assert_eq!(answer, Output::Accept);
                    assert_eq!(ticket.client as usize, i);
                    assert_eq!(ticket.serial, rt.issued()[i]);
                    answer = Output::Issue(1 << i, ticket.serial as u8);
                }
            }
            return answer;
        }
        9..=16 => rt.complete(Ticket {
            client: (event - 9) / 4,
            serial: u64::from((event - 9) % 4),
        }),
        17..=18 => rt.fail(event - 17),
        19..=26 => rt.confirm_fence((event - 19) / 4, u64::from((event - 19) % 4)),
        _ => unreachable!(),
    };
    match result {
        Ok(()) => Output::Accept,
        Err(Error::OutsideDomain) => Output::Reject(1),
        Err(Error::Busy) => Output::Reject(2),
        Err(Error::SerialLimit) => Output::Reject(3),
        Err(Error::StaleCompletion) => Output::Reject(4),
        Err(Error::NotFailed) => Output::Reject(5),
        Err(Error::StaleFence) => Output::Reject(6),
        Err(e) => panic!("unexpected error {e:?}"),
    }
}

fn replay(events: &[u8]) -> Runtime {
    let mut rt = initial();
    for &e in events {
        assert!(step(&mut rt, e).project().is_some());
    }
    rt
}

struct Graph {
    keys: Vec<Key>,
    rows: Vec<Vec<(Output, usize)>>,
}

fn explore(events: u8) -> Graph {
    let start = State::default();
    assert_eq!(start.view(), key(&initial()));
    let mut paths = vec![(start, Vec::new())];
    let mut ids = BTreeMap::from([(start.view(), 0)]);
    let mut rows = Vec::new();
    while rows.len() < paths.len() {
        let (state, trace) = paths[rows.len()].clone();
        let mut row = Vec::new();
        for e in 0..events {
            let mut next = state;
            let mut rt = replay(&trace);
            assert_eq!(key(&rt), state.view());
            let expected = next.step(e);
            let actual = step(&mut rt, e);
            assert_eq!(actual.project(), expected, "after {trace:?}, event {e}");
            assert_eq!(key(&rt), next.view(), "after {trace:?}, event {e}");
            if expected.is_none() {
                assert_eq!(next, state);
            }
            let id = *ids.entry(next.view()).or_insert_with(|| {
                let mut path = trace.clone();
                path.push(e);
                paths.push((next, path));
                paths.len() - 1
            });
            assert_eq!(paths[id].0, next);
            row.push((actual, id));
        }
        rows.push(row);
    }
    let keys = paths.iter().map(|(state, _)| state.view()).collect();
    Graph { keys, rows }
}

// At depth d the classes distinguish outputs for all suffixes of length
// at most d. Stable classes induce a deterministic quotient machine.
fn minimize<O: Ord>(graph: &Graph, observe: impl Fn(Output) -> O) -> Vec<usize> {
    let mut class = vec![0; graph.rows.len()];
    loop {
        let mut ids = BTreeMap::new();
        let mut next = Vec::new();
        for row in &graph.rows {
            let signature: Vec<_> = row
                .iter()
                .map(|&(out, target)| (observe(out), class[target]))
                .collect();
            let fresh = ids.len();
            next.push(*ids.entry(signature).or_insert(fresh));
        }
        if next == class {
            return class;
        }
        class = next;
    }
}

fn count(classes: &[usize]) -> usize {
    1 + classes.iter().max().unwrap()
}

fn report(events: u8) {
    let graph = explore(events);
    let coarse = minimize(&graph, Output::project);
    let detailed = minimize(&graph, |x| x);
    let rejected = graph
        .rows
        .iter()
        .flatten()
        .filter(|(o, _)| o.project().is_none())
        .count();
    let empty: BTreeSet<_> = graph
        .keys
        .iter()
        .zip(&coarse)
        .filter(|(k, _)| k[0] == 0)
        .map(|(_, c)| c)
        .collect();
    let drained: BTreeSet<_> = graph
        .keys
        .iter()
        .zip(&coarse)
        .filter(|(k, _)| k[..4] == [0; 4])
        .map(|(_, c)| c)
        .collect();
    println!(
        "events={events} reachable={} transitions={} rejected={rejected}",
        graph.rows.len(),
        graph.rows.len() * events as usize
    );
    println!(
        "minimum classes for acceptance and grants {} with tickets and errors {}",
        count(&coarse),
        count(&detailed)
    );
    println!(
        "acceptance and grant classes with no admissions {} fully drained and healthy {}",
        empty.len(),
        drained.len()
    );
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => (),
        [mode] => return circuit::emit(mode),
        _ => return circuit::emit("invalid"),
    }
    report(17);
    report(27);
    // The only difference after retiring the arbiter is B's live ownership.
    let mut active = replay(&[3, 7, 8, 1, 1]);
    let mut done = replay(&[3, 7, 8, 1, 14]);
    assert_eq!(key(&active), [1, 1, 2, 0, 0, 0, 1]);
    assert_eq!(key(&done), [1, 1, 0, 0, 0, 0, 1]);
    assert_eq!(step(&mut active, 8), Output::Accept);
    assert_eq!(step(&mut done, 8), Output::Issue(1, 1));
    println!("same admission, queue and issue numbers after retirement");
    println!("B still owns X -> wait, B finished -> issue A");
}

#[cfg(test)]
mod tests {
    use super::*;

    // Independent table filling. A pair is separated by a single response
    // or by an event leading to a previously separated pair.
    fn distinguish<O: Eq + Ord>(g: &Graph, observe: impl Fn(Output) -> O + Copy, expected: usize) {
        let n = g.rows.len();
        let mut marked = vec![false; n * n];
        loop {
            let mut changed = false;
            for i in 0..n {
                for j in 0..i {
                    if marked[i * n + j] {
                        continue;
                    }
                    if g.rows[i]
                        .iter()
                        .zip(&g.rows[j])
                        .any(|(&(a, s), &(b, t))| observe(a) != observe(b) || marked[s * n + t])
                    {
                        marked[i * n + j] = true;
                        marked[j * n + i] = true;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        let classes = minimize(g, observe);
        assert_eq!(count(&classes), expected);
        for i in 0..n {
            for j in 0..n {
                assert_eq!(marked[i * n + j], classes[i] != classes[j]);
            }
        }
    }

    #[test]
    fn every_class_pair_has_a_distinguishing_continuation() {
        for (events, states, coarse, detailed) in [(17, 152, 101, 138), (27, 277, 263, 263)] {
            let g = explore(events);
            assert_eq!(g.rows.len(), states);
            distinguish(&g, Output::project, coarse);
            distinguish(&g, |o| o, detailed);
        }
    }
}
