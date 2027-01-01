//! Standalone cross-check for the two-client issue-cap sweep. The
//! --variants mode also tests alternatives outside the production API.
//! Uses only the standard library. Each client tracks its own outstanding
//! work, so revocation and failure need not imply a free device.
#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::io::{self, Write};

#[derive(Clone, Copy, Debug)]
enum Command {
    Configure(u8),
    Submit(u8),
    Dispatch,
    Complete(usize, u8),
    Fail(usize),
    Fence(usize, u8),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Reports {
    None,
    Standard,
    HolderOnly,
}

#[derive(Clone, Copy, Debug)]
struct Protocol {
    limit: [u8; 2],
    rotate: bool,
    reports: Reports,
}

fn original(cap: u8, failure: bool) -> Protocol {
    Protocol {
        limit: [cap; 2],
        rotate: true,
        reports: if failure {
            Reports::Standard
        } else {
            Reports::None
        },
    }
}

fn alphabet(protocol: Protocol) -> Vec<Command> {
    use Command::*;
    let mut commands: Vec<_> = (0..4).map(Configure).collect();
    commands.extend((0..4).map(Submit));
    commands.push(Dispatch);
    for (i, cap) in protocol.limit.into_iter().enumerate() {
        commands.extend((0..=cap + 1).map(|n| Complete(i, n)));
    }
    if protocol.reports != Reports::None {
        commands.extend((0..2).map(Fail));
        for (i, cap) in protocol.limit.into_iter().enumerate() {
            commands.extend((0..=cap + 1).map(|n| Fence(i, n)));
        }
    }
    commands
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Error {
    OutsideDomain,
    Busy,
    SerialLimit,
    StaleCompletion,
    NotFailed,
    StaleFence,
}

type Reply = Result<Option<(usize, u8)>, Error>;

fn compact(reply: Reply) -> Result<Option<usize>, ()> {
    reply.map(|grant| grant.map(|(i, _)| i)).map_err(|_| ())
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Access {
    Excluded,
    Admitted,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Work {
    Idle,
    Waiting,
    Running,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct State {
    access: [Access; 2],
    work: [Work; 2],
    last: [u8; 2],
    preferred: usize,
}

impl State {
    const START: Self = Self {
        access: [Access::Excluded; 2],
        work: [Work::Idle; 2],
        last: [0; 2],
        preferred: 1,
    };

    fn revoke(&mut self, i: usize) {
        if self.access[i] == Access::Admitted {
            self.access[i] = Access::Excluded;
            self.preferred = 1;
            if self.work[i] == Work::Waiting {
                self.work[i] = Work::Idle;
            }
        }
    }

    fn step(&mut self, input: Command, protocol: Protocol) -> Reply {
        use Access::*;
        use Command::*;
        use Error::*;
        use Work::*;

        let clients = |mask: u8| (0..2).filter(move |&i| mask & (1 << i) != 0);
        match input {
            Configure(mask) => {
                if clients(mask).any(|i| self.access[i] == Failed) {
                    return Err(OutsideDomain);
                }
                for i in 0..2 {
                    if mask & (1 << i) == 0 {
                        self.revoke(i);
                    } else if self.access[i] == Excluded {
                        self.access[i] = Admitted;
                        self.preferred = 1;
                    }
                }
            }
            Submit(mask) => {
                // Check the whole request at each priority before enqueuing.
                if mask == 0 || clients(mask).any(|i| self.access[i] != Admitted) {
                    return Err(OutsideDomain);
                }
                if clients(mask).any(|i| self.work[i] != Idle) {
                    return Err(Busy);
                }
                if clients(mask).any(|i| self.last[i] == protocol.limit[i]) {
                    return Err(SerialLimit);
                }
                for i in clients(mask) {
                    self.work[i] = Waiting;
                }
            }
            Dispatch => {
                if self.work.contains(&Running) {
                    return Ok(None);
                }
                let Some(i) = [self.preferred, 1 - self.preferred]
                    .into_iter()
                    .find(|&i| self.work[i] == Waiting)
                else {
                    return Ok(None);
                };
                if protocol.rotate && self.work[1 - i] == Waiting {
                    self.preferred = 1 - i;
                }
                self.work[i] = Running;
                self.last[i] += 1;
                return Ok(Some((i, self.last[i])));
            }
            Complete(i, n) => {
                if self.work[i] != Running || self.last[i] != n {
                    return Err(StaleCompletion);
                }
                self.work[i] = Idle;
            }
            Fail(i) => {
                if self.access[i] == Failed
                    || (self.work[i] != Running
                        && (self.access[i] == Excluded || protocol.reports == Reports::HolderOnly))
                {
                    return Err(OutsideDomain);
                }
                self.revoke(i);
                self.access[i] = Failed;
            }
            Fence(i, n) => {
                if self.access[i] != Failed {
                    return Err(NotFailed);
                }
                if self.last[i] != n {
                    return Err(StaleFence);
                }
                self.access[i] = Excluded;
                self.work[i] = Idle;
            }
        }
        Ok(None)
    }
}

// Each column holds one command's transitions indexed by source state.
type Column = Vec<(Reply, usize)>;

fn explore(protocol: Protocol) -> (Vec<State>, Vec<Column>) {
    let inputs = alphabet(protocol);
    let mut columns = vec![Column::new(); inputs.len()];
    let mut states = vec![State::START];
    let mut indices = HashMap::from([(State::START, 0)]);
    let mut source = 0;
    while source < states.len() {
        for (&input, col) in inputs.iter().zip(&mut columns) {
            let mut next = states[source];
            let reply = next.step(input, protocol);
            if reply.is_err() {
                assert_eq!(next, states[source], "changed state on {input:?}");
            }
            let target = indices.entry(next).or_insert_with(|| {
                states.push(next);
                states.len() - 1
            });
            col.push((reply, *target));
        }
        source += 1;
    }
    (states, columns)
}

// Split each existing block one command at a time. Freeze all successor
// labels for an entire pass so a pass increases the word length by just
// one, independent of the order of the input columns.
fn partition<T: Ord>(
    columns: &[Column],
    observe: impl Fn(Reply) -> T,
) -> (Vec<usize>, usize, usize) {
    let n = columns[0].len();
    let mut order: Vec<_> = (0..n).collect();
    let mut blocks = Vec::with_capacity(n);
    blocks.push(0..n);
    let mut label = vec![0; n];
    let mut depth = 0;
    loop {
        let before = blocks.len();
        for col in columns {
            let key = |&s: &usize| {
                let (reply, target) = col[s];
                (observe(reply), label[target])
            };
            for i in 0..blocks.len() {
                let mut part = blocks[i].clone();
                if part.len() < 2 {
                    continue;
                }
                order[part.clone()].sort_unstable_by_key(key);
                for j in part.start + 1..part.end {
                    if key(&order[j - 1]) != key(&order[j]) {
                        blocks.push(part.start..j);
                        part.start = j;
                    }
                }
                blocks[i] = part;
            }
        }
        if blocks.len() == before {
            return (label, before, depth);
        }
        depth += 1;
        for (id, part) in blocks.iter().enumerate() {
            for &s in &order[part.clone()] {
                label[s] = id;
            }
        }
    }
}

fn refine<T: Ord>(columns: &[Column], observe: impl Fn(Reply) -> T) -> (usize, usize) {
    let (_, count, depth) = partition(columns, observe);
    (count, depth)
}

fn variants(mut out: impl Write) -> io::Result<()> {
    writeln!(
        out,
        "p,q,rotate,reports,reachable,compact,detailed,transitions,compact_depth,detailed_depth"
    )?;
    for p in 1..=8 {
        for q in 1..=8 {
            for rotate in [false, true] {
                for reports in [Reports::None, Reports::Standard, Reports::HolderOnly] {
                    let protocol = Protocol {
                        limit: [p, q],
                        rotate,
                        reports,
                    };
                    let (states, columns) = explore(protocol);
                    let n = states.len();
                    let (compact_ids, c, cd) = partition(&columns, compact);
                    let (detailed_ids, d, dd) = partition(&columns, std::convert::identity);
                    #[cfg(test)]
                    predictions::check(
                        protocol,
                        &states,
                        (&compact_ids, c, cd),
                        (&detailed_ids, d, dd),
                    );
                    let _ = (compact_ids, detailed_ids);
                    let edges = n * columns.len();
                    writeln!(
                        out,
                        "{p},{q},{rotate},{reports:?},{n},{c},{d},{edges},{cd},{dd}"
                    )?;
                }
            }
        }
    }
    out.flush()
}

// Only the optional CSV export needs the production checker's wire encoding.
fn encode(reply: Reply) -> i32 {
    match reply {
        Ok(None) => 0,
        Ok(Some((i, n))) => 2 * i32::from(n) + i as i32,
        Err(Error::OutsideDomain) => -1,
        Err(Error::Busy) => -2,
        Err(Error::SerialLimit) => -3,
        Err(Error::StaleCompletion) => -4,
        Err(Error::NotFailed) => -5,
        Err(Error::StaleFence) => -6,
    }
}

fn main() {
    let dump = match std::env::args().skip(1).collect::<Vec<_>>().as_slice() {
        [] => false,
        [flag] if flag == "--transitions" => true,
        [flag] if flag == "--variants" => {
            return variants(io::BufWriter::new(io::stdout().lock())).unwrap()
        }
        _ => {
            eprintln!("usage: audit_reference [--transitions | --variants]");
            std::process::exit(2)
        }
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    if dump {
        writeln!(out, "cap,failure,source,event,reply,target").unwrap();
    } else {
        writeln!(out, "cap,failure,reachable,acceptance_and_grant,detailed,transitions,compact_depth,detailed_depth").unwrap();
    }
    for cap in 1..=8 {
        for failure in [false, true] {
            let (states, columns) = explore(original(cap, failure));
            let n = states.len();
            if dump {
                for s in 0..n {
                    for (event, col) in columns.iter().enumerate() {
                        let (response, target) = col[s];
                        let code = encode(response);
                        writeln!(out, "{cap},{failure},{s},{event},{code},{target}").unwrap();
                    }
                }
                continue;
            }
            let (c, cd) = refine(&columns, compact);
            let (d, dd) = refine(&columns, std::convert::identity);
            let transitions = n * columns.len();
            writeln!(out, "{cap},{failure},{n},{c},{d},{transitions},{cd},{dd}").unwrap();
        }
    }
    out.flush().unwrap();
}

#[cfg(test)]
#[path = "audit_reference/predictions.rs"]
mod predictions;

#[cfg(test)]
mod tests {
    use super::{Command::*, Error::*, *};

    #[test]
    fn submission_errors_have_mask_wide_priority() {
        let mut s = State::START;
        for input in [Configure(3), Submit(1), Dispatch, Complete(0, 1), Submit(2)] {
            s.step(input, original(1, true)).unwrap();
        }
        assert_eq!(s.step(Submit(3), original(1, true)), Err(Busy));
        assert_eq!(s.step(Submit(1), original(1, true)), Err(SerialLimit));
        s.step(Configure(1), original(1, true)).unwrap();
        assert_eq!(s.step(Submit(3), original(1, true)), Err(OutsideDomain));
    }

    #[test]
    fn fence_checks_failure_before_serial_and_preserves_issue_count() {
        let mut s = State::START;
        for input in [Configure(3), Submit(3), Dispatch, Configure(1)] {
            s.step(input, original(2, true)).unwrap();
        }
        assert_eq!(s.step(Fence(1, 0), original(2, true)), Err(NotFailed));
        s.step(Fail(1), original(2, true)).unwrap();
        assert_eq!(s.step(Fence(1, 0), original(2, true)), Err(StaleFence));
        assert_eq!(s.step(Dispatch, original(2, true)), Ok(None));
        s.step(Fence(1, 1), original(2, true)).unwrap();
        assert_eq!(
            s.step(Complete(1, 1), original(2, true)),
            Err(StaleCompletion)
        );
        s.step(Configure(2), original(2, true)).unwrap();
        s.step(Submit(2), original(2, true)).unwrap();
        assert_eq!(s.step(Dispatch, original(2, true)), Ok(Some((1, 2))));
    }

    #[test]
    fn compact_grants_hide_only_the_serial() {
        let grant = |i, n| compact(Ok(Some((i, n))));
        assert_eq!(grant(0, 1), grant(0, 2));
        assert_ne!(grant(0, 1), grant(1, 1));
        assert_ne!(grant(0, 1), compact(Ok(None)));
        assert_ne!(compact(Ok(None)), compact(Err(Busy)));
    }

    #[test]
    fn splitting_uses_previous_depth_even_when_columns_are_reordered() {
        // Only the last state reports a different error. Walking forward
        // twice and asking for the error separates the first two states.
        let probe = vec![
            (Err(Busy), 0),
            (Err(Busy), 1),
            (Err(Busy), 2),
            (Err(SerialLimit), 3),
        ];
        let advance = vec![(Ok(None), 1), (Ok(None), 2), (Ok(None), 3), (Ok(None), 3)];
        let mut graph = [probe, advance];
        for _ in 0..2 {
            assert_eq!(refine(&graph, compact), (1, 0));
            assert_eq!(refine(&graph, std::convert::identity), (4, 3));
            graph.reverse();
        }
    }
}
