# Reproducing Milestone 1

[Verification guide](verification.md) · [Milestone 2 results and replication](milestone-2.md) · [Milestone 8 results](milestone-8.md)

The checked-in results are deterministic text. Both executables enumerate
the same candidate space. The reference can be compiled as a standalone
file without Cargo or the project library.

## Clean run

Use a POSIX shell, Rust 1.85 or later, Cargo, a host linker and diff.
Run from the repository root. All build and test commands work offline.

```sh
set -eu
out=$(mktemp -d)
export CARGO_TARGET_DIR="$out/target"
cargo test --offline --locked
cargo test --offline --locked --release
cargo run --quiet --offline --locked --release --bin demo > "$out/lifecycle.txt"
cargo run --quiet --offline --locked --release --bin census > "$out/census.txt"
rustc --edition=2021 -O -D warnings src/bin/reference.rs -o "$out/reference"
"$out/reference" > "$out/reference.txt"
diff -u results/lifecycle.txt "$out/lifecycle.txt"
diff -u results/census.txt "$out/census.txt"
diff -u "$out/census.txt" "$out/reference.txt"
```

The three comparisons should produce no differences.
[Counts](census.txt) · [Lifecycle](lifecycle.txt) · [Model and proof](../docs/milestone-1.md)

## Acceptance evidence

| Property | Test or observation |
| --- | --- |
| Independent execution | [Direct policies](../tests/direct.rs) enumerate all 16 pairs. Two disjoint clients use zero arbiter calls. |
| Reject insufficient policies | Every pair has a first-round counterexample when overlap is allowed. |
| Synthesize and minimize | [Census](../src/bin/census.rs) checks the generated ID against the smallest accepted table. All 81 one-state failures have replayable witnesses. |
| Verify independently | [Reference](../src/bin/reference.rs) and graph search agree on the entire list of accepted IDs. |
| Exercise rejection paths | [Synthesis tests](../tests/synthesis.rs) change each of eight rows to its five alternatives for both valid tables. All 80 mutants fail. |
| Automatic deployment | [Runtime tests](../tests/runtime.rs) cover all 16 ordered changes among four contracts and all four inputs after each change. |
| Preserve progress | Two running sums survive 1,024 cycles. A performs 10,240 operations and B performs 2,048. |
| Retire safely | After each revocation, a request from B fails and 16 direct rounds leave the arbiter call counter unchanged. |
| Reject early removal | 100 idle and 100 A-only rounds within Shared preserve the arbiter, its state and B's eligibility. |
| Repeat and recheck | A new search follows each readmission. A separate run visits all 65,536 eight-round request words in sequence, checking 524,288 grants or idle outcomes. |
| Publish and replay | The live demo must match the recorded lifecycle byte for byte. The reference and primary census must match the published counts. |

## Validation environment

A clean checkout of [eae1323](https://github.com/freecomputation/arbiter-synthesis/commit/eae1323161c770dcf565978fc34d11c870091572) passed all 15 release tests with an
empty Cargo cache. The separately compiled reference, census and demo
matched their respective output files byte for byte.

Linux x86-64, rustc 1.85.1 and Cargo 1.85.1. The library was also
cross-compiled for i686 Linux. The host tests run in debug and release
profiles. For the additional checks below, install rustfmt, Clippy and the i686 target.

```sh
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
cargo build --offline --locked --release --lib --target i686-unknown-linux-gnu
```

The two algorithms share the specification and ID convention. They
supply computational cross-checks within this project. Independent
third-party replication and physical hardware trials remain open.
