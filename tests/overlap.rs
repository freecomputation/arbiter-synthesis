//! Exhaustive cross-check of the Standard failure rule with overlapping
//! resources. A dispatch can start one new operation alongside live ones.
#![forbid(unsafe_code)]

use std::collections::HashMap;

// Bit h of this truth table tells whether client set h can hold together.
#[derive(Clone, Copy, Debug)]
struct Family(u16);

impl Family {
    fn fits(self, h: u8) -> bool {
        self.0 & (1 << h) != 0
    }

    fn valid(self, n: usize) -> bool {
        (0..n).all(|i| self.fits(1 << i))
            && (0..1 << n).all(|h| !self.fits(h) || (0..n).all(|i| self.fits(h & !(1 << i))))
    }

    fn rank(self, n: usize) -> usize {
        (0..1 << n)
            .filter(|&h| self.fits(h))
            .map(|h| h.count_ones() as usize)
            .max()
            .unwrap()
    }
}

#[derive(Clone, Copy, Debug)]
enum Command {
    Configure(u8),
    Queue(u8),
    Dispatch,
    Complete(usize, u8),
    Fail(usize),
    Fence(usize, u8),
}

fn alphabet<const N: usize>(caps: [u8; N]) -> Vec<Command> {
    use Command::*;
    let mut out: Vec<_> = (0..1 << N).map(Configure).collect();
    out.extend((0..1 << N).map(Queue));
    out.push(Dispatch);
    for (i, cap) in caps.into_iter().enumerate() {
        out.push(Fail(i));
        for serial in 0..=cap + 1 {
            out.push(Complete(i, serial));
            out.push(Fence(i, serial));
        }
    }
    out
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Record<const N: usize> {
    allowed: u8,
    queued: u8,
    holders: u8,
    failed: u8,
    start: usize,
    issued: [u8; N],
}

impl<const N: usize> Record<N> {
    const EMPTY: Self = Self {
        allowed: 0,
        queued: 0,
        holders: 0,
        failed: 0,
        start: 0,
        issued: [0; N],
    };

    fn admit(&mut self, mask: u8) {
        if self.allowed != mask {
            self.start = 0;
            self.allowed = mask;
            self.queued &= mask;
        }
    }

    // Negative replies distinguish the six rejection causes. Positive
    // replies encode (serial, client) as serial * N + client.
    fn step(&mut self, f: Family, caps: [u8; N], command: Command) -> i16 {
        use Command::*;
        match command {
            Configure(mask) => {
                if mask & self.failed != 0 {
                    return -1;
                }
                self.admit(mask);
            }
            Queue(mask) => {
                if mask == 0 || mask & !self.allowed != 0 {
                    return -1;
                }
                if mask & (self.queued | self.holders) != 0 {
                    return -2;
                }
                if (0..N).any(|i| mask & (1 << i) != 0 && self.issued[i] == caps[i]) {
                    return -3;
                }
                self.queued |= mask;
            }
            Dispatch => {
                let mut eligible = 0u8;
                for i in 0..N {
                    let bit = 1 << i;
                    if self.queued & bit != 0 && f.fits(self.holders | bit) {
                        eligible |= bit;
                    }
                }
                if eligible != 0 {
                    let suffix = eligible & (u8::MAX << self.start);
                    let first = if suffix == 0 { eligible } else { suffix };
                    let i = first.trailing_zeros() as usize;
                    if eligible.count_ones() >= 2 {
                        self.start = (i + 1) % N;
                    }
                    self.queued &= !(1 << i);
                    self.holders |= 1 << i;
                    self.issued[i] += 1;
                    return (self.issued[i] as usize * N + i) as i16;
                }
            }
            Complete(i, serial) => {
                if self.holders & (1 << i) == 0 || serial != self.issued[i] {
                    return -4;
                }
                self.holders &= !(1 << i);
            }
            Fail(i) => {
                let bit = 1 << i;
                if (self.allowed | self.holders) & bit == 0 || self.failed & bit != 0 {
                    return -1;
                }
                self.admit(self.allowed & !bit);
                self.failed |= bit;
            }
            Fence(i, serial) => {
                if self.failed & (1 << i) == 0 {
                    return -5;
                }
                if self.issued[i] != serial {
                    return -6;
                }
                self.failed &= !(1 << i);
                self.holders &= !(1 << i);
            }
        }
        0
    }

    fn prediction(mut self, caps: [u8; N]) -> Self {
        // Use N as a sentinel when no admitted client has remaining budget.
        self.start = (0..N)
            .map(|j| (self.start + j) % N)
            .find(|&i| self.allowed & (1 << i) != 0 && self.issued[i] < caps[i])
            .unwrap_or(N);
        self
    }
}

// Every block after pass d has a common response trace for each word of
// length at most d. The graph and this process never use the prediction.
fn refine<const N: usize>(edges: &[Vec<(i16, usize)>], detailed: bool) -> (Vec<usize>, usize) {
    let mut ids = vec![0; edges.len()];
    let mut depth = 0;
    loop {
        let mut blocks = HashMap::new();
        let new: Vec<_> = edges
            .iter()
            .map(|row| {
                let signature: Vec<_> = row
                    .iter()
                    .map(|&(code, dest)| {
                        let reply = if detailed {
                            code
                        } else if code > 0 {
                            1 + code % N as i16
                        } else {
                            code.signum()
                        };
                        (reply, ids[dest])
                    })
                    .collect();
                let next = blocks.len();
                *blocks.entry(signature).or_insert(next)
            })
            .collect();
        if new == ids {
            return (ids, depth);
        }
        ids = new;
        depth += 1;
    }
}

#[derive(Default, Debug)]
struct Totals {
    protocols: usize,
    reachable: usize,
    transitions: usize,
    classes: usize,
    max_depth: usize,
}

fn check<const N: usize>(family: Family, caps: [u8; N], totals: &mut Totals) {
    assert!(family.valid(N));
    let alphabet = alphabet(caps);
    let mut states = vec![Record::EMPTY];
    let mut index = HashMap::from([(states[0], 0)]);
    let mut rows = Vec::new();
    while rows.len() < states.len() {
        let source = states[rows.len()];
        assert!(family.fits(source.holders));
        let mut row = Vec::with_capacity(alphabet.len());
        for &cmd in &alphabet {
            let mut next = source;
            let response = next.step(family, caps, cmd);
            if response < 0 {
                assert_eq!(next, source);
            }
            let id = *index.entry(next).or_insert_with(|| {
                states.push(next);
                states.len() - 1
            });
            row.push((response, id));
        }
        rows.push(row);
    }

    // Both procedures assign IDs by first encounter in this state list,
    // so vector equality checks the partition in both directions.
    let mut blocks = HashMap::new();
    let predicted: Vec<_> = states
        .iter()
        .map(|s| {
            let next = blocks.len();
            *blocks.entry(s.prediction(caps)).or_insert(next)
        })
        .collect();
    for detailed in [false, true] {
        let (ids, depth) = refine::<N>(&rows, detailed);
        for (i, (&actual, &expected)) in ids.iter().zip(&predicted).enumerate() {
            assert_eq!(
                actual, expected,
                "{family:?} {caps:?} {detailed} {:?}",
                states[i]
            );
        }
        assert!(
            depth <= 3.max(family.rank(N) + 2),
            "{family:?} {caps:?}: {depth}"
        );
        totals.max_depth = totals.max_depth.max(depth);
    }
    totals.protocols += 1;
    totals.reachable += states.len();
    totals.transitions += states.len() * alphabet.len();
    totals.classes += blocks.len();
}

#[test]
fn all_three_client_families_and_selected_four_client_families() {
    let mut totals = Totals::default();
    // Exhaust the 8-bit truth tables over three clients.
    for table in 0..=255 {
        let family = Family(table);
        if family.valid(3) {
            check(family, [1; 3], &mut totals);
            check(family, [2; 3], &mut totals);
        }
    }
    assert_eq!(totals.protocols, 18);
    println!("three clients {totals:?}");

    // Four clients on a two-slot pool, then on independent devices.
    let pool = (0u8..16)
        .filter(|mask| mask.count_ones() <= 2)
        .fold(0, |table, mask| table | (1 << mask));
    check(Family(pool), [1; 4], &mut totals);
    check(Family(u16::MAX), [1; 4], &mut totals);
    println!("combined {totals:?}");
}

#[test]
fn a_and_c_can_hold_together_while_b_waits_for_both() {
    use Command::*;
    // A and C use disjoint resources, B requires both.
    let family = Family(0b0011_0111); // {}, A, B, C, AC
    assert!(family.valid(3));
    assert!(!family.fits(3) && !family.fits(6) && family.fits(5));
    let mut s = Record::<3>::EMPTY;
    let mut step = |cmd| s.step(family, [1; 3], cmd);
    assert_eq!(step(Configure(7)), 0);
    assert_eq!(step(Queue(7)), 0);
    assert_eq!(step(Dispatch), 3);
    assert_eq!(step(Dispatch), 5);
    assert_eq!(step(Dispatch), 0);
    assert_eq!(step(Fail(0)), 0);
    assert_eq!(step(Complete(2, 1)), 0);
    assert_eq!(step(Dispatch), 0);
    assert_eq!(step(Fence(0, 1)), 0);
    assert_eq!(step(Dispatch), 4);
}

#[test]
fn the_rank_bound_is_attained_with_two_independent_blockers() {
    use std::collections::{HashSet, VecDeque};
    use Command::*;

    // IDs 0 and 1 each require the entire pool. IDs 2 and 3 may run together.
    let family = Family(1 | (1 << 1) | (1 << 2) | (1 << 4) | (1 << 8) | (1 << 12));
    assert!(family.valid(4));
    let caps = [2, 2, 1, 1];
    let build = |tie: bool| {
        let mut s = Record::EMPTY;
        let mut apply = |event| assert!(s.step(family, caps, event) >= 0);
        apply(Configure(15));
        apply(Queue(if tie { 3 } else { 1 }));
        apply(Dispatch);
        apply(Complete(0, 1));
        if !tie {
            apply(Queue(2));
        }
        apply(Dispatch);
        apply(Complete(1, 1));
        for i in [2, 3] {
            apply(Queue(1 << i));
            apply(Dispatch);
        }
        s
    };
    let pair = (build(false), build(true));
    assert_eq!(pair.0.holders, 12);
    assert_eq!((pair.0.start, pair.1.start), (0, 1));
    assert_eq!(Record { start: 1, ..pair.0 }, pair.1);

    // Search the product to the first differing detailed reply. In this pair
    // the first difference already identifies two different winning clients.
    let inputs = alphabet(caps);
    let mut seen = HashSet::from([pair]);
    let mut frontier = VecDeque::from([(pair, 0)]);
    while let Some(((left, right), depth)) = frontier.pop_front() {
        for &event in &inputs {
            let (mut a, mut b) = (left, right);
            let ra = a.step(family, caps, event);
            let rb = b.step(family, caps, event);
            if ra != rb {
                assert_eq!((ra, rb), (8, 9));
                assert_eq!(depth + 1, family.rank(4) + 2);
                return;
            }
            if a != b && seen.insert((a, b)) {
                frontier.push_back(((a, b), depth + 1));
            }
        }
    }
    panic!("the two priorities never produced distinct replies");
}
