//! Exact counts for rotating arbitration in one pass over the client records.
//! No event graph is built. See docs/ring-counting.md for the bijections.
//! Usage: ring_counts [positive-budget ...] (client 0 has first priority).
#![forbid(unsafe_code)]
use std::{collections::HashMap, fmt};

// The recurrence only needs nonnegative addition and scaling by a local
// multiplicity. Store little-endian base 10^9 limbs, with no high zeros.
#[derive(Default, Clone, Debug)]
struct Count(Vec<u32>);

impl Count {
    fn add_scaled(&mut self, other: &Self, factor: u64) {
        const BASE: u128 = 1_000_000_000;
        let mut carry = 0;
        let mut i = 0;
        while i < other.0.len() || carry != 0 {
            if self.0.len() == i {
                self.0.push(0);
            }
            let digit = other.0.get(i).copied().unwrap_or_default();
            let t = u128::from(digit) * u128::from(factor) + u128::from(self.0[i]) + carry;
            self.0[i] = (t % BASE) as u32;
            carry = t / BASE;
            i += 1;
        }
    }
}

impl fmt::Display for Count {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some((hi, rest)) = self.0.split_last() {
            write!(f, "{hi}")?;
            for part in rest.iter().rev() {
                write!(f, "{part:09}")?;
            }
            Ok(())
        } else {
            write!(f, "0")
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Mode {
    None,
    Standard,
    Holder,
}

#[derive(Default)]
struct Totals {
    reachable: Count,
    compact: Count,
    detailed: Count,
}

#[derive(Clone, Copy, Debug)]
struct Record {
    admitted: bool,
    held: bool,
    queued: bool,
    count: u64,
    left: u64,
}

// Counts are compared only to 0, 1, cap-1 and cap. The interior bucket
// [2,cap-2] can be arbitrarily large and needs one representative.
fn records(cap: u64, mode: Mode) -> Vec<(Record, u64)> {
    let mut out = Vec::new();
    let mut cuts = vec![0, 1, cap - 1, cap];
    if cap >= 4 {
        cuts.push(2);
    }
    cuts.sort_unstable();
    cuts.dedup();
    for c in cuts {
        let weight = if c == 2 && cap >= 4 { cap - 3 } else { 1 };
        for held in [false, true] {
            if held && c == 0 {
                continue;
            }
            let excluded = Record {
                admitted: false,
                held,
                queued: false,
                count: c,
                left: cap - c,
            };
            out.push((excluded, weight));
            // A failed record is distinct but has the same effect on the scan.
            if mode == Mode::Standard || (mode == Mode::Holder && c > 0) {
                out.push((excluded, weight));
            }
            let admitted = Record {
                admitted: true,
                ..excluded
            };
            out.push((admitted, weight));
            if !held && c < cap {
                out.push((
                    Record {
                        queued: true,
                        ..admitted
                    },
                    weight,
                ));
            }
        }
    }
    out
}

// Each bit records one kind of possible loser of a last contested issue.
// Either kind suffices when the final record has no holder. A non-winning
// holder forces a subsequent issue, while a winner holding ticket 1 forces
// a loser to stay queued.
const QUEUE: u8 = 1;
const ISSUE: u8 = 2;
const BOTH: u8 = QUEUE | ISSUE;

impl Record {
    fn loss(self, already_issued: u64) -> u8 {
        let mut v = 0;
        if self.queued {
            v |= QUEUE;
        }
        if self.admitted && self.count > already_issued {
            v |= ISSUE;
        }
        v
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Future {
    #[default]
    ForcedPrefix,
    OneLast,
    OneRepeatable,
    TwoFirstLast,
    Visible,
}

impl Future {
    // Only called for admitted clients with positive remaining budget.
    fn extend(self, r: Record) -> Self {
        use Future::*;
        match self {
            ForcedPrefix if r.queued && r.left == 1 => ForcedPrefix,
            ForcedPrefix if r.left == 1 => OneLast,
            ForcedPrefix => OneRepeatable,
            OneLast => TwoFirstLast,
            OneRepeatable | TwoFirstLast | Visible => Visible,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Holding {
    #[default]
    Free,
    Admitted,
    Retired,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Scan {
    holding: Holding,
    seen: u8,
    pair: u8,
    suffix: u8,
    seen_live: bool,
    gap: bool,
    future: Future,
    spent_admitted: bool,
}

#[derive(Default)]
struct Weight {
    words: Count,
    pointers: Count,
    turns: Count,
}

impl Weight {
    fn extend(&mut self, prev: &Self, factor: u64, pointer: bool, turn: bool) {
        self.words.add_scaled(&prev.words, factor);
        self.pointers.add_scaled(&prev.pointers, factor);
        self.turns.add_scaled(&prev.turns, factor);
        if pointer {
            self.pointers.add_scaled(&prev.words, factor);
        }
        if turn {
            self.turns.add_scaled(&prev.words, factor);
        }
    }
}

fn pass(limits: &[u64], mode: Mode, expect_holder: bool, totals: &mut Totals) {
    let mut layer = HashMap::new();
    for suffix in 0..=BOTH {
        layer.insert(
            Scan {
                suffix,
                ..Scan::default()
            },
            Weight {
                words: Count(vec![1]),
                ..Weight::default()
            },
        );
    }
    for (i, &cap) in limits.iter().enumerate() {
        let choices = records(cap, mode);
        let mut next: HashMap<Scan, Weight> = HashMap::new();
        for (scan, weight) in &layer {
            for &(r, factor) in &choices {
                if r.held && (!expect_holder || scan.holding != Holding::Free) {
                    continue;
                }
                let mut dest = *scan;
                if r.held {
                    dest.holding = if r.admitted {
                        Holding::Admitted
                    } else {
                        Holding::Retired
                    };
                }
                let live = r.admitted && r.left > 0;
                let turn = live && scan.seen_live && scan.gap;
                if live {
                    dest.gap = false;
                    dest.seen_live = true;
                    dest.future = scan.future.extend(r);
                }
                dest.spent_admitted |= r.admitted && r.left == 0;
                let mask = if !expect_holder {
                    BOTH
                } else if !r.held {
                    ISSUE
                } else if r.count == 1 {
                    QUEUE
                } else {
                    BOTH
                };
                if r.admitted && r.count > u64::from(r.held) {
                    dest.pair |= scan.seen | r.loss(1);
                }
                dest.seen |= r.loss(0);
                // The final empty suffix makes the guess unique for each word.
                for after in 0..=BOTH {
                    if after | r.loss(0) != scan.suffix {
                        continue;
                    }
                    let pointer = i + 1 < limits.len()
                        && r.admitted
                        && r.count > 0
                        && ((scan.pair | after) & mask) != 0;
                    let to = Scan {
                        suffix: after,
                        gap: dest.gap || pointer,
                        ..dest
                    };
                    next.entry(to)
                        .or_default()
                        .extend(weight, factor, pointer, turn);
                }
            }
        }
        layer = next;
    }
    for (s, w) in layer {
        if s.suffix != 0 || expect_holder != (s.holding != Holding::Free) {
            continue;
        }
        totals.reachable.add_scaled(&w.words, 1);
        totals.detailed.add_scaled(&w.words, 1);
        if mode == Mode::Standard || !s.spent_admitted || s.future == Future::Visible {
            totals.compact.add_scaled(&w.words, 1);
        }
        if s.holding != Holding::Retired {
            totals.reachable.add_scaled(&w.pointers, 1);
            totals.detailed.add_scaled(&w.turns, 1);
            totals.compact.add_scaled(&w.turns, 1);
        }
    }
}

fn count(limits: &[u64], mode: Mode) -> Totals {
    assert!(!limits.is_empty() && !limits.contains(&0));
    let mut total = Totals::default();
    pass(limits, mode, false, &mut total);
    pass(limits, mode, true, &mut total);
    total
}

fn main() {
    let mut limits: Vec<u64> = std::env::args()
        .skip(1)
        .map(|s| {
            s.parse().ok().filter(|&x| x > 0).unwrap_or_else(|| {
                eprintln!("expected one positive u64 budget per client");
                std::process::exit(2)
            })
        })
        .collect();
    if limits.is_empty() {
        limits = vec![1, 2, 1];
    }
    println!("clients,mode,reachable,compact,detailed");
    for (mode, name) in [
        (Mode::None, "none"),
        (Mode::Standard, "standard"),
        (Mode::Holder, "holder"),
    ] {
        let t = count(&limits, mode);
        println!(
            "{},{name},{},{},{}",
            limits.len(),
            t.reachable,
            t.compact,
            t.detailed
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previous_two_client_grid_is_a_special_case() {
        let mut checked = 0;
        for line in include_str!("../../results/variants.csv").lines().skip(1) {
            let f: Vec<_> = line.split(',').collect();
            if f[2] != "true" {
                continue;
            }
            let mode = match f[3] {
                "None" => Mode::None,
                "Standard" => Mode::Standard,
                "HolderOnly" => Mode::Holder,
                _ => unreachable!(),
            };
            // The earlier study calls the first-priority client B.
            let totals = count(&[f[1].parse().unwrap(), f[0].parse().unwrap()], mode);
            assert_eq!(totals.reachable.to_string(), f[4], "{line}");
            assert_eq!(totals.compact.to_string(), f[5], "{line}");
            assert_eq!(totals.detailed.to_string(), f[6], "{line}");
            checked += 1;
        }
        assert_eq!(checked, 192);
    }

    #[test]
    fn large_weights_and_carries_preserve_exact_results() {
        // For equal budgets m the standard two-client minimum is
        // 48m² + 28m + 15. This result exceeds a 128-bit unsigned integer.
        let t = count(&[u64::MAX; 2], Mode::Standard);
        assert_eq!(
            t.detailed.to_string(),
            "16333553612205046244987602559712624640035"
        );
        assert_eq!(t.compact.to_string(), t.detailed.to_string());
        assert_eq!(
            t.reachable.to_string(),
            "16333553612205046245172070000449720156179"
        );
    }

    #[test]
    fn each_total_is_affine_in_each_budget_above_the_breakpoints() {
        for mode in [Mode::None, Mode::Holder, Mode::Standard] {
            let values = |a: u64| {
                let t = count(&[2, a, 3, 1], mode);
                [t.reachable, t.compact, t.detailed].map(|v| v.to_string().parse::<u128>().unwrap())
            };
            let (x, y, z) = (values(3), values(4), values(17));
            for i in 0..3 {
                assert_eq!(z[i], x[i] + 14 * (y[i] - x[i]));
            }
        }
    }
}
