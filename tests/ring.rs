//! Compare the analytic result with a graph built without any predictions.
use std::{collections::HashMap, process::Command};

const ORACLE: &str = env!("CARGO_BIN_EXE_ring_reference");
const COUNTER: &str = env!("CARGO_BIN_EXE_ring_counts");

fn run(path: &str, args: &[&str]) -> String {
    let r = Command::new(path).args(args).output().unwrap();
    assert!(r.status.success(), "{}", String::from_utf8_lossy(&r.stderr));
    String::from_utf8(r.stdout).unwrap()
}

fn digits(s: &str) -> Vec<u8> {
    s.bytes().map(|x| x - b'0').collect()
}

fn depth(caps: &[u8], standard: bool) -> (usize, usize) {
    let n = caps.len();
    let repeat = caps.iter().any(|&x| x > 1);
    if n <= 2 && !repeat {
        return (2, 2);
    }
    if standard {
        return (3, 3);
    }
    if n == 1 {
        return (4, 3);
    }
    let detailed = if repeat { 4 } else { 3 };
    let compact = if n >= 3 && (caps[n - 3] > 1 || caps[n - 2] > 1) {
        2 * n + 1
    } else if n >= 4 {
        2 * n - 1
    } else if repeat {
        5
    } else {
        3
    };
    (compact, detailed)
}

#[test]
fn independent_graphs_agree_with_counts_and_sharp_depths() {
    let csv = run(ORACLE, &[]);
    assert_eq!(csv, include_str!("../results/ring.csv"));
    check_summary(&csv, 57);
    check_summary(include_str!("../results/ring-five.csv"), 6);
}

fn check_summary(csv: &str, expected: usize) {
    let mut lines = csv.lines().skip(1);
    let mut graphs = 0;
    while let Some(first) = lines.next() {
        let caps = digits(first.split(',').next().unwrap());
        let args: Vec<_> = caps.iter().map(u8::to_string).collect();
        let answer = run(
            COUNTER,
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        let mut predicted = answer.lines().skip(1);
        for line in [first, lines.next().unwrap(), lines.next().unwrap()] {
            let z: Vec<_> = line.split(',').collect();
            assert_eq!(digits(z[0]), caps);
            let row = format!("{},{}", caps.len(), z[1..5].join(","));
            assert_eq!(predicted.next(), Some(row.as_str()), "{line}");
            let (c, d) = depth(&caps, z[1] == "standard");
            assert_eq!(z[6], c.to_string(), "{line}");
            assert_eq!(z[7], d.to_string(), "{line}");
            graphs += 1;
        }
        assert!(predicted.next().is_none());
    }
    assert_eq!(graphs, expected);
}

#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct Record {
    admitted: u8,
    waiting: u8,
    held: u8,
    failed: u8,
    issued: Vec<u8>,
}

fn bit(mask: u8, i: usize) -> bool {
    mask & (1 << i) != 0
}

impl Record {
    // Literal quantified predicate. No scan flags from the analytic binary.
    fn reachable_pointers(&self) -> u8 {
        let n = self.issued.len();
        let mut mask = 1;
        if self.held & !self.admitted != 0 {
            return mask;
        }
        for w in 0..n - 1 {
            if !bit(self.admitted, w) || self.issued[w] == 0 {
                continue;
            }
            let loser = |j: usize, used: u8| {
                let waits = bit(self.waiting, j);
                let drains = self.issued[j] > used;
                bit(self.admitted, j)
                    && if self.held != 0 && !bit(self.held, w) {
                        drains
                    } else if bit(self.held, w) && self.issued[w] == 1 {
                        waits
                    } else {
                        waits || drains
                    }
            };
            if (w + 1..n).any(|j| loser(j, 0))
                || (0..w).any(|v| {
                    bit(self.admitted, v)
                        && self.issued[v] > u8::from(bit(self.held, v))
                        && (0..=v).any(|j| loser(j, u8::from(j == v)))
                })
            {
                mask |= 1 << (w + 1);
            }
        }
        mask
    }

    fn keys(&self, caps: &[u8], pointer: usize, standard: bool) -> [Key; 2] {
        let mut compact = self.clone();
        let live: Vec<_> = (0..caps.len())
            .filter(|&i| bit(self.admitted, i) && self.issued[i] < caps[i])
            .collect();
        let first = live
            .iter()
            .copied()
            .find(|&i| i >= pointer)
            .or_else(|| live.first().copied());
        let residual = |i: usize| caps[i] - self.issued[i];
        let rest: Vec<_> = live
            .iter()
            .copied()
            .skip_while(|&i| bit(self.waiting, i) && residual(i) == 1)
            .collect();
        let latent = rest.len() >= 3 || (rest.len() == 2 && residual(rest[0]) >= 2);
        if !standard && first == live.first().copied() && !latent {
            for i in 0..caps.len() {
                if residual(i) == 0 {
                    compact.admitted &= !(1 << i);
                }
            }
        }
        [(compact, first), (self.clone(), first)]
    }
}

type Key = (Record, Option<usize>);

#[derive(Default)]
struct Bijection {
    forward: HashMap<Key, usize>,
    reverse: HashMap<usize, Key>,
}

impl Bijection {
    fn check(&mut self, key: Key, class: usize) {
        assert_eq!(
            *self.forward.entry(key.clone()).or_insert(class),
            class,
            "{key:?}"
        );
        assert_eq!(
            self.reverse.entry(class).or_insert_with(|| key.clone()),
            &key
        );
    }
}

#[test]
fn every_reachable_record_has_exactly_the_predicted_pointers_and_response_classes() {
    check_records(
        &run(ORACLE, &["--states"]),
        include_str!("../results/ring.csv"),
    );
}

// These six graphs alone have over 30 million edges. Keep debug builds
// lightweight while always checking the saved counts above.
#[cfg(not(debug_assertions))]
#[test]
fn five_clients_agree_on_all_pointers_and_both_partitions() {
    let five = include_str!("../results/ring-five.csv");
    assert_eq!(run(ORACLE, &["--five"]), five);
    check_records(&run(ORACLE, &["--five", "--states"]), five);
}

fn check_records(states: &str, summary: &str) {
    let mut lines = states.lines().skip(1);
    for row in summary.lines().skip(1) {
        let cols: Vec<_> = row.split(',').collect();
        let caps = digits(cols[0]);
        let mut bijections = [Bijection::default(), Bijection::default()];
        let mut masks = HashMap::<Record, u8>::new();
        for _ in 0..cols[2].parse().unwrap() {
            let z: Vec<_> = lines.next().unwrap().split(',').collect();
            assert_eq!(z[..2], cols[..2]);
            let record = Record {
                admitted: z[2].parse().unwrap(),
                waiting: z[3].parse().unwrap(),
                held: z[4].parse().unwrap(),
                failed: z[5].parse().unwrap(),
                issued: digits(z[7]),
            };
            let ptr: usize = z[6].parse().unwrap();
            let keys = record.keys(&caps, ptr, z[1] == "standard");
            for (j, key) in keys.into_iter().enumerate() {
                bijections[j].check(key, z[8 + j].parse().unwrap());
            }
            let mask = masks.entry(record).or_default();
            assert!(!bit(*mask, ptr));
            *mask |= 1 << ptr;
        }
        for (record, seen) in masks {
            assert_eq!(seen, record.reachable_pointers(), "{row} {record:?}");
        }
        for (j, b) in bijections.iter().enumerate() {
            assert_eq!(b.forward.len().to_string(), cols[3 + j]);
        }
    }
    assert!(lines.next().is_none());
}

#[test]
fn zero_or_malformed_budgets_are_rejected() {
    for arg in ["0", "-1", "1.5", "18446744073709551616"] {
        let r = Command::new(COUNTER).args(["1", arg]).output().unwrap();
        assert_eq!(r.status.code(), Some(2));
        assert!(r.stdout.is_empty());
    }
}
