//! Exercise the checked-in emitted Rust modules against independent contracts.

mod rotor {
    include!("../synthesis/generated/rotor.rs");
}
mod delayed {
    include!("../synthesis/generated/delayed.rs");
}

#[test]
fn rotor_every_raw_command_and_code() {
    use rotor::*;
    assert_eq!((CLASSES, BITS, START_CODE), (8, 3, 0));
    for raw in 0..16 {
        let pos = raw / 2;
        assert_eq!(encode(raw), Some(pos));
        assert_eq!(decode(pos), Some(2 * pos));
        for a in 0..2 {
            let next = (pos + 1 + a) % 8;
            assert_eq!(step(raw, a), Some((2 * next + a, pos)));
            assert_eq!(step_code(pos, a), Some((next, pos)));
            assert_eq!(step(decode(pos).unwrap(), a), step(raw, a));
        }
        assert_eq!(step(raw, 2), None);
        assert_eq!(step_code(pos, usize::MAX), None);
    }
    for bad in [8, 9, usize::MAX] {
        assert_eq!(decode(bad), None);
        assert_eq!(step_code(bad, 0), None);
    }
    assert_eq!(step(16, 0), None);
    assert_eq!(encode(usize::MAX), None);

    // Losing a cursor bit aliases sectors zero and four.
    let wrong = decode(encode(8).unwrap() & 3).unwrap();
    assert_eq!(step(8, 0).unwrap().1, 4);
    assert_eq!(step(wrong, 0).unwrap().1, 0);
}

fn delayed_code(raw: usize) -> usize {
    if raw & 2 == 0 {
        0
    } else {
        raw / 4 + 1
    }
}

#[test]
fn delayed_every_raw_command_and_code() {
    use delayed::*;
    assert_eq!((CLASSES, BITS, START_CODE), (5, 3, 0));
    for raw in 0..16 {
        let c = delayed_code(raw);
        let rep = decode(c).unwrap();
        assert_eq!(encode(raw), Some(c));
        assert_eq!(rep, [0, 2, 6, 10, 14][c]);
        assert_eq!(encode(rep), Some(c));
        let expected = [
            (if raw < 12 { raw + 4 } else { raw }, 0),
            (raw ^ 1, usize::from(raw >= 14)),
            (2, 0),
            (0, 0),
        ];
        for (a, (to, out)) in expected.into_iter().enumerate() {
            assert_eq!(step(raw, a), Some((to, out)));
            let projected = (delayed_code(to), out);
            assert_eq!(step_code(c, a), Some(projected));
            let (n, p) = step(rep, a).unwrap();
            assert_eq!((encode(n).unwrap(), p), projected);
        }
        assert_eq!(step(raw, 4), None);
        assert_eq!(step_code(c, 4), None);
    }
    for unused in [5, 6, 7, 8, usize::MAX] {
        assert_eq!(decode(unused), None);
        assert_eq!(step_code(unused, 0), None);
    }
    for invalid in [16, 17, usize::MAX] {
        assert_eq!(encode(invalid), None);
        assert_eq!(step(invalid, 0), None);
    }
}

#[test]
fn delayed_losing_a_pending_bit_is_silent_for_three_commands() {
    let reply = |mut raw| {
        [0, 0, 0, 1].map(|a| {
            let (next, output) = delayed::step(raw, a).unwrap();
            raw = delayed::decode(delayed::encode(next).unwrap()).unwrap();
            output
        })
    };
    assert_eq!(reply(0), [0, 0, 0, 0]);
    assert_eq!(reply(2), [0, 0, 0, 1]);
}

#[test]
fn cli_round_trip_and_reject_bad_inputs() {
    use std::process::Command;
    let run = |args: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_handoff"))
            .args(args)
            .output()
            .unwrap()
    };
    for name in ["rotor", "delayed"] {
        let spec = format!("synthesis/{name}.mealy");
        for (action, ext) in [("report", "txt"), ("emit", "rs")] {
            let generated = run(&[action, &spec]);
            assert!(generated.status.success());
            assert_eq!(
                generated.stdout,
                std::fs::read(format!("synthesis/generated/{name}.{ext}")).unwrap()
            );
        }
        let verified = run(&["verify", &spec, &format!("synthesis/generated/{name}.txt")]);
        assert!(verified.status.success());
    }
    for args in [
        vec!["emit", "Cargo.toml"],
        vec!["emit"],
        vec![
            "verify",
            "synthesis/rotor.mealy",
            "synthesis/generated/delayed.txt",
        ],
        vec!["unrecognized", "synthesis/rotor.mealy"],
    ] {
        let failure = run(&args);
        assert_eq!(failure.status.code(), Some(2));
        assert!(failure.stdout.is_empty());
        assert!(!failure.stderr.is_empty());
    }
}
