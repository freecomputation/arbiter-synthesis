use super::{verify, Edge, Machine};
use std::collections::{BTreeSet, VecDeque};

#[test]
fn malformed_tables_are_rejected() {
    for bad in [
        "",
        "# empty",
        "machine 1 1 0\n0 0/1",
        "mealy 0 1 0",
        "mealy 1 0 0\n0",
        "mealy 1 1 1\n0 0/0",
        "mealy 1 2 0\n0 0/0",
        "mealy 1 1 0\n0 0/0 0/1",
        "mealy 2 1 0\n0 0/0\n0 0/0",
        "mealy 1 1 0\n0 1/0",
        "mealy 2 1 0\n0 0/0",
        "mealy 1 1 0\n0 0/+1",
        "mealy 1 1 0\n0 0/4294967296",
        "mealy 1 1 0\n0 0/١",
        "mealy 4294967295 4294967295 0",
        "mealy 1 1 0\n0 0/0/0",
        "mealy 1 1 0\n1 0/0",
        "mealy 1 1 0\n0 0",
        "mealy 1 1 0\n0 -1/0",
        "mealy 1 1 0\n0 /0",
    ] {
        assert!(Machine::parse(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn constant_behavior_takes_zero_bits_and_nonzero_start_is_respected() {
    let m = Machine::parse("mealy 3 1 2\n2 1/0\n0 0/4294967295\n1 2/0").unwrap();
    let q = m.minimize(true);
    assert_eq!(q.bits(), 0);
    assert_eq!(q.code, [None, Some(0), Some(0)]);
    assert_eq!(q.reps, [1]);
    assert_eq!(verify::check(&m, &q.report(&m)), Ok(0));

    let a = Machine::parse("# unordered\r\nmealy 2 1 1 # start on 1\r\n1 0/2\r\n0 0/0").unwrap();
    let b = Machine::parse("mealy 2 1 1\n0 0/0\n1 0/2").unwrap();
    let report = a.minimize(true).report(&a);
    assert!(report.contains("bits 1 start_code 1\n"));
    assert_eq!(report, b.minimize(true).report(&b));
    assert_eq!(verify::check(&a, &report), Ok(1));
}

#[test]
fn reject_false_certificates() {
    let m = Machine::parse(include_str!("../../../synthesis/delayed.mealy")).unwrap();
    let report = m.minimize(true).report(&m);
    for (from, to) in [
        ("bits 3", "bits 2"),
        ("bits 3", "bits 4"),
        ("bits 3", "bits 999"),
        ("reachable 16", "reachable 17"),
        ("classes 5", "classes 4"),
        ("start_code 0", "start_code 1"),
        ("raw 16 unreachable", "raw 16 code 0 representative 0"),
        (
            "raw 0 code 0 representative 0",
            "raw 0 code 0 representative 1",
        ),
        (
            "raw 3 code 1 representative 2",
            "raw 3 code 0 representative 0",
        ),
        ("class 0 0/0", "class 0 0/1"),
        ("class 0 0/0", "class 0 1/0"),
        ("witness 1 4 1", "witness 1 4 0 1"),
        ("witness 0 1 0 0 0 1", "witness 0 1 0 0 1"),
        ("witness 0 1 0 0 0 1", "witness 0 1 0 0 0 0"),
        ("witness 3 4 1\n", ""),
        ("witness 2 3 0 1", "witness 2 3 99 1"),
    ] {
        let bad = report.replacen(from, to, 1);
        assert_ne!(report, bad);
        assert!(verify::check(&m, &bad).is_err(), "{from} to {to}");
    }
    assert!(verify::check(&m, &(report + "extra\n")).is_err());
    // Both rotor commands separate the pair. The canonical witness uses 0.
    let rotor = Machine::parse(include_str!("../../../synthesis/rotor.mealy")).unwrap();
    let noncanonical = rotor
        .minimize(true)
        .report(&rotor)
        .replace("witness 0 1 0", "witness 0 1 1");
    assert!(verify::check(&rotor, &noncanonical).is_err());
    // A forward-compatible partition can still be too fine.
    let identical = Machine::parse("mealy 2 1 0\n0 1/0\n1 0/0").unwrap();
    let fake="states 2 commands 1 start 0\nreachable 2 classes 2 bits 1 start_code 0\nraw 0 code 0 representative 0\nraw 1 code 1 representative 1\nclass 0 1/0\nclass 1 0/0\nwitness 0 1 0\n";
    assert!(verify::check(&identical, fake).is_err());
}

// Independent oracle. Visit ordered raw pairs in breadth-first, command order.
fn distinguish(m: &Machine, x: usize, y: usize) -> Option<Vec<usize>> {
    let mut seen = BTreeSet::from([(x, y)]);
    let mut todo = VecDeque::from([(x, y, Vec::new())]);
    while let Some((x, y, prefix)) = todo.pop_front() {
        for (a, (u, v)) in m.rows[x].iter().zip(&m.rows[y]).enumerate() {
            let mut word = prefix.clone();
            word.push(a);
            if u.reply != v.reply {
                return Some(word);
            }
            if seen.insert((u.next, v.next)) {
                todo.push_back((u.next, v.next, word));
            }
        }
    }
    None
}

#[test]
fn all_three_state_binary_tables_and_starts() {
    let (mut merged, mut separate, mut longest) = (0usize, 0usize, 0usize);
    let mut histogram = [0usize; 4];
    for table in 0..6usize.pow(6) {
        let mut z = table;
        let mut m = Machine {
            start: 0,
            rows: vec![vec![Edge { next: 0, reply: 0 }; 2]; 3],
        };
        // Compute transitive closure by Boolean matrix operations.
        let mut reach = [[false; 3]; 3];
        for (s, row) in m.rows.iter_mut().enumerate() {
            reach[s][s] = true;
            for e in row {
                *e = Edge {
                    next: z % 3,
                    reply: (z / 3) % 2,
                };
                reach[s][e.next] = true;
                z /= 6;
            }
        }
        for via in 0..3 {
            for x in 0..3 {
                for y in 0..3 {
                    reach[x][y] |= reach[x][via] && reach[via][y];
                }
            }
        }
        for (start, live) in reach.iter().enumerate() {
            m.start = start;
            let q = m.minimize(true);
            histogram[q.reps.len()] += 1;
            let compact = m.minimize(false);
            assert!(compact.history.is_empty());
            assert_eq!(q.code, compact.code);
            assert_eq!(q.reps, compact.reps);
            assert_eq!(
                verify::check(&m, &q.report(&m)).unwrap(),
                q.reps.len() * (q.reps.len() - 1) / 2
            );
            for x in 0..3 {
                assert_eq!(q.code[x].is_some(), live[x]);
                if !live[x] {
                    continue;
                }
                for (y, &present) in live.iter().enumerate().skip(x + 1) {
                    if !present {
                        continue;
                    }
                    if let Some(word) = distinguish(&m, x, y) {
                        separate += 1;
                        longest = longest.max(word.len());
                        assert_ne!(q.code[x], q.code[y]);
                        assert_eq!(q.witness(&m, x, y), word);
                    } else {
                        merged += 1;
                        assert_eq!(q.code[x], q.code[y]);
                    }
                }
            }
        }
    }
    assert_eq!(histogram.iter().sum::<usize>(), 139_968);
    assert_eq!(histogram, [0, 31_104, 40_752, 68_112]);
    assert_eq!((merged, separate), (35_568, 254_736));
    assert_eq!(longest, 2);
    println!("three-state sweep: histogram={histogram:?} merged={merged} separated={separate} longest={longest}");
}
