use std::process::Command;

const PRODUCTION: &str = env!("CARGO_BIN_EXE_arbiter_audit");
const REFERENCE: &str = env!("CARGO_BIN_EXE_audit_reference");

fn run(binary: &str, args: &[&str]) -> Vec<u8> {
    let output = Command::new(binary).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{binary} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

#[test]
fn two_minimizers_reproduce_the_recorded_classes_and_depths() {
    let expected = include_str!("../results/arbiter-audit.csv");
    assert_eq!(expected.lines().count(), 17);
    for binary in [PRODUCTION, REFERENCE] {
        assert_eq!(String::from_utf8(run(binary, &[])).unwrap(), expected);
    }
}

#[test]
fn every_reachable_transition_agrees_in_breadth_first_order() {
    let runtime = run(PRODUCTION, &["--transitions"]);
    let oracle = run(REFERENCE, &["--transitions"]);
    // Report only the first bad line even for multi-megabyte dumps.
    for (i, (a, b)) in runtime
        .split_inclusive(|&b| b == b'\n')
        .zip(oracle.split_inclusive(|&b| b == b'\n'))
        .enumerate()
    {
        assert_eq!(
            std::str::from_utf8(a).unwrap(),
            std::str::from_utf8(b).unwrap(),
            "CSV line {}",
            i + 1
        );
    }
    assert_eq!(runtime.len(), oracle.len());
    assert_eq!(runtime.iter().filter(|&&b| b == b'\n').count(), 661_341);
}

#[test]
fn unknown_audit_flags_cannot_silently_select_a_different_output() {
    for binary in [PRODUCTION, REFERENCE] {
        let output = Command::new(binary).arg("--typo").output().unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
    }
}
