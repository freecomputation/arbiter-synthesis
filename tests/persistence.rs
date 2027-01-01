#[test]
fn bounded_state_counts_and_retirement_witness_replay() {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_persistence"))
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        include_str!("../results/persistence.txt")
    );
}
