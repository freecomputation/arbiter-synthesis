use arbiter_synthesis::bundles::{synthesize, Profile};
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_hardware"))
        .args(args)
        .output()
        .unwrap()
}

fn text(args: &[&str]) -> String {
    let out = run(args);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn exhaustive_lookup_check_and_native_replay() {
    assert_eq!(text(&[]), include_str!("../results/hardware.txt"));
}

#[test]
fn emitted_bitplanes_decode_to_checked_transitions() {
    for id in [0, 13, 314, 4141, 1256, 1885, 7540, 20735] {
        let plan = synthesize(Profile::from_id(id).unwrap());
        let rtl = text(&["--verilog", &id.to_string()]);
        assert_eq!(rtl.contains("always @(posedge clk)"), plan.mediated());
        let mut planes = [None; 6];
        for line in rtl
            .lines()
            .filter_map(|s| s.trim().strip_prefix("localparam [63:0] LUT"))
        {
            let (bit, value) = line.split_once(" = 64'h").unwrap();
            planes[bit.parse::<usize>().unwrap()] =
                Some(u64::from_str_radix(value.trim_end_matches(';'), 16).unwrap());
        }
        let words = planes.map(Option::unwrap);
        for addr in 0..64 {
            let (s, r) = (addr / 16, addr % 16);
            let mut packed = 0u8;
            for plane in words.iter().rev() {
                packed = packed * 2 + ((plane >> addr) & 1) as u8;
            }
            let expected = match plan.edge(s, r) {
                Some(e) => 16 * e.next + e.grant,
                None if s < plan.states() => 16 * s,
                None => 0,
            };
            assert_eq!(packed, expected, "profile {id} address {addr}");
        }
        let tb = text(&["--testbench", &id.to_string()]);
        assert_eq!(
            tb.matches("    probe(").count(),
            usize::from(plan.states()) * 64
        );
    }
}

#[test]
fn reject_bad_export_arguments_without_partial_output() {
    for args in [
        &["--verilog"][..],
        &["--verilog", "20736"],
        &["--testbench", "-1"],
        &["--testbench", "0", "1"],
        &["--invalid", "13"],
    ] {
        let out = run(args);
        assert_eq!(out.status.code(), Some(2));
        assert!(out.stdout.is_empty());
    }
}
