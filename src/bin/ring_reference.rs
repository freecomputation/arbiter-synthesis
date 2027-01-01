//! Standalone finite-state oracle for a rotating one-device arbiter.
//! Run without arguments for the main sweep, --five for the larger graphs,
//! or use --states to print
//! the two class identifiers of every reachable concrete state.
//! No reachability criterion or proposed equivalence is used here.
#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::io::{self, Write};

// The finite experiment uses one decimal digit per client, in ID order.
const CASES: [&str; 19] = [
    "1", "2", "11", "12", "21", "22", "111", "112", "121", "122", "211", "212", "221", "222",
    "1111", "1121", "123", "431", "2111",
];
const FIVE: [&str; 2] = ["11111", "11211"];
const WIDTH: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    None,
    Standard,
    Holder,
}

impl Mode {
    fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Standard => "standard",
            Self::Holder => "holder",
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Input {
    Configure(u8),
    Submit(u8),
    Dispatch,
    Complete(usize, u8),
    Fail(usize),
    Fence(usize, u8),
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Error {
    OutsideDomain,
    Busy,
    SerialLimit,
    StaleCompletion,
    NotFailed,
    StaleFence,
}

// The result distinguishes errors, acceptance without a grant, and tickets.
type Reply = Result<Option<(u8, u8)>, Error>;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
struct State {
    admitted: u8,
    waiting: u8,
    held: u8,
    failed: u8,
    pointer: u8,
    issued: [u8; WIDTH],
}

struct Protocol {
    budgets: Vec<u8>,
    mode: Mode,
}

impl Protocol {
    fn new(digits: &str, mode: Mode) -> Self {
        assert!((1..=WIDTH).contains(&digits.len()));
        assert!(digits.bytes().all(|b| (b'1'..=b'9').contains(&b)));
        Self {
            budgets: digits.bytes().map(|b| b - b'0').collect(),
            mode,
        }
    }

    fn inputs(&self) -> Vec<Input> {
        use Input::*;
        let n = self.budgets.len();
        let mut out = Vec::new();
        out.extend((0..1 << n).map(Configure));
        out.extend((0..1 << n).map(Submit));
        out.push(Dispatch);
        for (i, cap) in self.budgets.iter().enumerate() {
            out.extend((0..=cap + 1).map(|s| Complete(i, s)));
        }
        if self.mode != Mode::None {
            out.extend((0..n).map(Fail));
            for (i, cap) in self.budgets.iter().enumerate() {
                out.extend((0..=cap + 1).map(|s| Fence(i, s)));
            }
        }
        out
    }

    fn step(&self, s: &mut State, input: Input) -> Reply {
        use Error::*;
        use Input::*;
        match input {
            Configure(mask) => {
                if mask & s.failed != 0 {
                    return Err(OutsideDomain);
                }
                if mask != s.admitted {
                    s.pointer = 0;
                }
                s.admitted = mask;
                s.waiting &= mask;
            }
            Submit(mask) => {
                if mask == 0 || mask & !s.admitted != 0 {
                    return Err(OutsideDomain);
                }
                if mask & (s.waiting | s.held) != 0 {
                    return Err(Busy);
                }
                for (i, &cap) in self.budgets.iter().enumerate() {
                    if mask & (1 << i) != 0 && s.issued[i] == cap {
                        return Err(SerialLimit);
                    }
                }
                s.waiting |= mask;
            }
            Dispatch => {
                if s.held != 0 || s.waiting == 0 {
                    return Ok(None);
                }
                let n = self.budgets.len();
                let i = (0..n)
                    .map(|offset| (usize::from(s.pointer) + offset) % n)
                    .find(|i| s.waiting & (1 << i) != 0)
                    .unwrap();
                s.held = 1 << i;
                s.waiting &= !s.held;
                if s.waiting != 0 {
                    // At least one other request lost a tie.
                    s.pointer = ((i + 1) % n) as u8;
                }
                s.issued[i] += 1;
                return Ok(Some((i as u8, s.issued[i])));
            }
            Complete(i, serial) => {
                if s.held != 1 << i || s.issued[i] != serial {
                    return Err(StaleCompletion);
                }
                s.held = 0;
            }
            Fail(i) => {
                let bit = 1 << i;
                let eligible = match self.mode {
                    Mode::None => 0,
                    Mode::Standard => s.admitted | s.held,
                    Mode::Holder => s.held,
                };
                if s.failed & bit != 0 || eligible & bit == 0 {
                    return Err(OutsideDomain);
                }
                if s.admitted & bit != 0 {
                    s.pointer = 0;
                }
                s.admitted &= !bit;
                s.waiting &= !bit;
                s.failed |= bit;
            }
            Fence(i, serial) => {
                let bit = 1 << i;
                if s.failed & bit == 0 {
                    return Err(NotFailed);
                }
                if s.issued[i] != serial {
                    return Err(StaleFence);
                }
                s.failed &= !bit;
                s.held &= !bit;
            }
        }
        Ok(None)
    }
}

// Flat rows in breadth-first discovery order. Each row uses the same alphabet.
struct Graph {
    states: Vec<State>,
    edges: Vec<(Reply, usize)>,
    width: usize,
}

impl Graph {
    fn explore(protocol: &Protocol) -> Self {
        let inputs = protocol.inputs();
        let mut states = vec![State::default()];
        let mut indices = HashMap::from([(states[0], 0)]);
        let mut edges = Vec::new();
        let mut source = 0;
        while source < states.len() {
            for &input in &inputs {
                let mut next = states[source];
                let reply = protocol.step(&mut next, input);
                if reply.is_err() {
                    assert_eq!(next, states[source], "rejection changed state: {input:?}");
                }
                let target = indices.entry(next).or_insert_with(|| {
                    states.push(next);
                    states.len() - 1
                });
                edges.push((reply, *target));
            }
            source += 1;
        }
        Self {
            states,
            edges,
            width: inputs.len(),
        }
    }

    // Pass j groups states agreeing on all words through length j. A row's
    // successor labels always come from the previous, fully completed pass.
    fn refine(&self, detailed: bool) -> Partition {
        let mut ids = vec![0; self.states.len()];
        let mut depth = 0;
        loop {
            let mut blocks = HashMap::new();
            let mut next = Vec::with_capacity(ids.len());
            for row in self.edges.chunks_exact(self.width) {
                let signature: Vec<_> = row
                    .iter()
                    .map(|&(reply, target)| {
                        let visible = if detailed {
                            reply
                        } else {
                            // All rejections share one code. A grant keeps its client.
                            reply
                                .map_err(|_| Error::OutsideDomain)
                                .map(|ticket| ticket.map(|(i, _)| (i, 0)))
                        };
                        (visible, ids[target])
                    })
                    .collect();
                let fresh = blocks.len();
                next.push(*blocks.entry(signature).or_insert(fresh));
            }
            // First-occurrence class IDs make equal partitions identical.
            if next == ids {
                return Partition {
                    ids,
                    count: blocks.len(),
                    depth,
                };
            }
            ids = next;
            depth += 1;
        }
    }
}

struct Partition {
    ids: Vec<usize>,
    count: usize,
    depth: usize,
}

fn sweep(mut out: impl Write, cases: &[&str], states: bool) -> io::Result<()> {
    if states {
        writeln!(
            out,
            "budgets,mode,admitted,waiting,held,failed,pointer,issued,compact,detailed"
        )?;
    } else {
        writeln!(
            out,
            "budgets,mode,reachable,compact,detailed,transitions,compact_depth,detailed_depth"
        )?;
    }
    for &digits in cases {
        for mode in [Mode::None, Mode::Standard, Mode::Holder] {
            let graph = Graph::explore(&Protocol::new(digits, mode));
            let compact = graph.refine(false);
            let detailed = graph.refine(true);
            let name = mode.name();
            if states {
                for (id, s) in graph.states.iter().enumerate() {
                    let issued: String = s.issued[..digits.len()]
                        .iter()
                        .map(|&n| char::from(b'0' + n))
                        .collect();
                    writeln!(
                        out,
                        "{digits},{name},{},{},{},{},{},{issued},{},{}",
                        s.admitted,
                        s.waiting,
                        s.held,
                        s.failed,
                        s.pointer,
                        compact.ids[id],
                        detailed.ids[id]
                    )?;
                }
            } else {
                writeln!(
                    out,
                    "{digits},{name},{},{},{},{},{},{}",
                    graph.states.len(),
                    compact.count,
                    detailed.count,
                    graph.edges.len(),
                    compact.depth,
                    detailed.depth
                )?;
            }
        }
    }
    out.flush()
}

fn main() -> io::Result<()> {
    let (cases, states) = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => (&CASES[..], false),
        [flag] if flag == "--states" => (&CASES[..], true),
        [flag] if flag == "--five" => (&FIVE[..], false),
        [flag, states] if flag == "--five" && states == "--states" => (&FIVE[..], true),
        _ => {
            eprintln!("usage: ring_reference [--five] [--states]");
            std::process::exit(2)
        }
    };
    sweep(io::BufWriter::new(io::stdout().lock()), cases, states)
}

#[cfg(test)]
mod tests {
    use super::{Input::*, *};

    #[test]
    fn pointer_wraps_on_ties_and_ignores_solo_grants() {
        let protocol = Protocol::new("222", Mode::None);
        let mut s = State::default();
        for e in [Configure(7), Submit(6), Dispatch] {
            protocol.step(&mut s, e).unwrap();
        }
        assert_eq!((s.held, s.waiting, s.pointer), (2, 4, 2));
        for e in [Complete(1, 1), Configure(7), Submit(1), Dispatch] {
            protocol.step(&mut s, e).unwrap();
        }
        assert_eq!((s.held, s.waiting, s.pointer), (4, 1, 0));
        for e in [Complete(2, 1), Dispatch] {
            protocol.step(&mut s, e).unwrap();
        }
        assert_eq!((s.held, s.waiting, s.pointer), (1, 0, 0));
    }

    #[test]
    fn spent_client_changes_the_winner_nine_commands_later() {
        for mode in [Mode::None, Mode::Holder] {
            let protocol = Protocol::new("1121", mode);
            let mut left = State::default();
            for e in [Configure(15), Submit(1), Dispatch, Submit(2)] {
                protocol.step(&mut left, e).unwrap();
            }
            let mut right = left;
            protocol.step(&mut right, Configure(14)).unwrap();
            assert_eq!(left.pointer, right.pointer);
            // Both dispatch 1, then 2. Reaffirmation on the right becomes
            // an admission change on the left. Only the last grant differs.
            for e in [
                Complete(0, 1),
                Dispatch,
                Complete(1, 1),
                Submit(12),
                Dispatch,
                Configure(14),
                Complete(2, 1),
                Submit(4),
            ] {
                let a = protocol.step(&mut left, e).unwrap();
                let b = protocol.step(&mut right, e).unwrap();
                assert_eq!(a, b);
            }
            assert_eq!(protocol.step(&mut left, Dispatch), Ok(Some((2, 2))));
            assert_eq!(protocol.step(&mut right, Dispatch), Ok(Some((3, 1))));
        }
    }

    #[test]
    fn failure_of_a_revoked_holder_requires_the_correct_fence() {
        let protocol = Protocol::new("121", Mode::Holder);
        let mut s = State::default();
        for e in [Configure(7), Submit(7), Dispatch, Configure(6), Fail(0)] {
            protocol.step(&mut s, e).unwrap();
        }
        assert_eq!(protocol.step(&mut s, Fail(2)), Err(Error::OutsideDomain));
        assert_eq!(protocol.step(&mut s, Fence(0, 0)), Err(Error::StaleFence));
        assert_eq!(protocol.step(&mut s, Dispatch), Ok(None));
        protocol.step(&mut s, Fence(0, 1)).unwrap();
        assert_eq!(protocol.step(&mut s, Dispatch), Ok(Some((1, 1))));
    }
}
