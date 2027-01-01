use arbiter_synthesis::{
    model::{Grant, Request},
    synthesis::{synthesize, Table, Width},
    verify::{check, Violation},
};
use std::process::Command;

#[test]
fn independent_full_censuses_agree() {
    let run = |bin: &str| {
        let output = Command::new(bin).output().unwrap();
        assert!(output.status.success(), "{:?}", output);
        String::from_utf8(output.stdout).unwrap()
    };
    let result = run(env!("CARGO_BIN_EXE_census"));
    assert_eq!(result, run(env!("CARGO_BIN_EXE_reference")));
    assert_eq!(result, include_str!("../results/census.txt"));
}

#[test]
fn canonical_encoding_and_size_boundaries() {
    for width in Width::ALL {
        for id in [0, 1, width.count() / 2, width.count() - 1] {
            let table = Table::from_id(width, id).unwrap();
            assert_eq!(id, table.id());
            assert!(table.edge(width as u8, Request::Idle).is_none());
        }
        assert!(Table::from_id(width, width.count()).is_none());
        assert!(Table::from_id(width, u32::MAX).is_none());
    }
}

#[test]
fn all_stateless_controllers_have_replayable_failures() {
    for id in 0..Width::One.count() {
        let table = Table::from_id(Width::One, id).unwrap();
        let failure = check(&table).unwrap_err();
        match failure.violation {
            Violation::InvalidGrant => {
                let [r] = *failure.inputs() else {
                    panic!("expected immediate witness")
                };
                assert!(!r.permits(table.edge(0, r).unwrap().grant));
            }
            Violation::RepeatedWinner => assert_eq!(failure.inputs(), [Request::Both; 2]),
        }
    }
}

#[test]
fn synthesis_is_minimal_and_deterministic() {
    let table = synthesize().unwrap();
    assert_eq!((table.width(), table.id()), (Width::Two, 549366));
    assert_eq!(table, synthesize().unwrap());
    for id in [549366, 829086] {
        let candidate = Table::from_id(Width::Two, id).unwrap();
        check(&candidate).unwrap();
        for state in 0..2 {
            for r in Request::ALL {
                let edge = candidate.edge(state, r).unwrap();
                assert_eq!(edge.next, state ^ u8::from(r == Request::Both));
                assert!(r.permits(edge.grant));
            }
        }
        assert_ne!(
            candidate.edge(0, Request::Both).unwrap().grant,
            candidate.edge(1, Request::Both).unwrap().grant
        );
        assert_ne!(candidate.edge(0, Request::Both).unwrap().grant, Grant::None);
    }
}

#[test]
fn every_single_row_change_is_detected() {
    for id in [549366, 829086] {
        for row in 0..8 {
            let factor = 6u32.pow(row);
            let original = id / factor % 6;
            for digit in 0..6 {
                if digit == original {
                    continue;
                }
                let mutated =
                    Table::from_id(Width::Two, id - original * factor + digit * factor).unwrap();
                let witness = check(&mutated).unwrap_err();
                assert!((1..=6).contains(&witness.inputs().len()));
            }
        }
    }
}
