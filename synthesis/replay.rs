//! Run only on the fresh output of the compiler, after certificate verification.
//! Compare the compiled Rust with the source table and certificate independently
//! of the compiler's parser, minimizer and emitter. See check.sh.

#![forbid(unsafe_code)]

mod emitted {
    include!(env!("HANDOFF_MODULE"));
}
use emitted::*;

fn num(field: &str) -> usize {
    field.parse().unwrap()
}

fn main() {
    let mut args = std::env::args_os().skip(1);
    let table = std::fs::read_to_string(args.next().unwrap()).unwrap();
    let report = std::fs::read_to_string(args.next().unwrap()).unwrap();
    let mut rows = table
        .lines()
        .map(|s| s.split('#').next().unwrap().trim())
        .filter(|s| !s.is_empty());
    let header: Vec<_> = rows.next().unwrap().split_whitespace().collect();
    let (states, commands, start) = (num(header[1]), num(header[2]), num(header[3]));
    let mut lines = report.lines().skip(1);
    let summary: Vec<_> = lines.next().unwrap().split_whitespace().collect();
    assert_eq!(
        (CLASSES, BITS, START_CODE),
        (num(summary[3]), num(summary[5]), num(summary[7]))
    );
    assert_eq!(encode(start), Some(START_CODE));
    let mut expected = Vec::new();
    for s in 0..states {
        let row: Vec<_> = lines.next().unwrap().split_whitespace().collect();
        assert_eq!(num(row[1]), s);
        let code = if row[2] == "unreachable" {
            None
        } else {
            let c = num(row[3]);
            assert_eq!(decode(c), Some(num(row[5])));
            Some(c)
        };
        assert_eq!(encode(s), code);
        expected.push(code);
    }
    let mut checked = 0usize;
    for row in rows {
        let mut fields = row.split_whitespace();
        let s = num(fields.next().unwrap());
        for (a, entry) in fields.enumerate() {
            if let Some(c) = expected[s] {
                let (to, reply) = entry.split_once('/').unwrap();
                let (t, o) = (num(to), num(reply));
                assert_eq!(step(s, a), Some((t, o)));
                assert_eq!(step_code(c, a), Some((expected[t].unwrap(), o)));
                checked += 1;
            } else {
                assert_eq!(step(s, a), None);
            }
        }
        assert_eq!(step(s, commands), None);
        assert_eq!(step(s, usize::MAX), None);
    }
    assert_eq!(checked, num(summary[1]) * commands);
    for c in 0..CLASSES {
        assert_eq!(encode(decode(c).unwrap()), Some(c));
        assert_eq!(step_code(c, commands), None);
        assert_eq!(step_code(c, usize::MAX), None);
    }
    // Exercise every unused code in the minimum width, including the first
    // out-of-range value even at a power of two.
    for c in (CLASSES..=1usize.checked_shl(BITS as u32).unwrap_or(usize::MAX)).chain([usize::MAX]) {
        assert_eq!(decode(c), None);
        for a in 0..commands {
            assert_eq!(step_code(c, a), None);
        }
    }
    for s in [states, usize::MAX] {
        assert_eq!(encode(s), None);
        for a in 0..commands {
            assert_eq!(step(s, a), None);
        }
    }
    println!("compiled Rust: {checked} reachable transitions, {CLASSES} codes, {BITS} bits");
}
