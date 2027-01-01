# Reproducing Milestone 2

[Experiment and proof](../docs/milestone-2.md) · [Census](bundle-census.txt) · [Lifecycle](bundle-lifecycle.txt) · [Milestone 1](README.md)

## Results

Of 20,736 profiles, **1,100 allow direct execution** including the empty
profile. The other **19,636 require arbitration**. The minimum number of
controller states on the mediated path is the size of a smallest cover
of the active clients by feasible grants.

| Minimum groups | Profiles | Execution | Maximum consecutive denials |
| ---: | ---: | --- | ---: |
| 0 | 1 | No clients | — |
| 1 | 1,099 | Direct | 0 |
| 2 | 7,932 | Two states | 1 |
| 3 | 8,856 | Three states | 2 |
| 4 | 2,848 | Four states | 3 |

The bound assumes continuous requests under an unchanged profile. Every
result concerns the finite, synchronous contract in the linked model.

## Replay

Start from the repository root with Rust 1.85 or later. The commands use
an empty Cargo cache and a temporary build directory. The single build
job limits peak memory use.

```sh
set -eu
out=$(mktemp -d)
export CARGO_HOME="$out/cargo"
export CARGO_TARGET_DIR="$out/target"
export CARGO_BUILD_JOBS=1
cargo test --offline --locked
cargo test --offline --locked --release
cargo run --offline --quiet --locked --release --bin bundles > "$out/bundle-lifecycle.txt"
cargo run --offline --quiet --locked --release --bin bundle_census > "$out/bundle-census.txt"
cargo run --offline --quiet --locked --release --bin bundle_census -- --csv > "$out/actual.csv"
rustc --edition=2021 -O -D warnings src/bin/bundle_reference.rs -o "$out/reference"
"$out/reference" > "$out/reference.csv"
diff -u results/bundle-lifecycle.txt "$out/bundle-lifecycle.txt"
diff -u results/bundle-census.txt "$out/bundle-census.txt"
cmp "$out/actual.csv" "$out/reference.csv"
wc -l "$out/actual.csv"
```

The comparisons should be silent. Both CSV files have 20,736 rows in
ascending profile order, no header and five decimal columns.

| Column | Meaning |
| --- | --- |
| 1 | Profile ID with A as the least significant base-12 digit |
| 2 | Active clients as a mask, with A in bit 0 |
| 3 | Feasibility bitmap with bit `m` set exactly when mask `m` is a legal simultaneous grant |
| 4 | Minimum group count, zero for the empty profile |
| 5 | Number of valid encodings of the four private policies |

The SHA-256 digest of either CSV with LF endings is
`342ea020491f79d7d9ae50732462511fb706ddcdbbc8c3dbe60fa4088caaeff4`.

## Acceptance evidence

| Criterion | Observation |
| --- | --- |
| Model the resources and decide when direct access works | [Model tests](../tests/bundle_model.rs) check bundle codes, invalid values, downward closure, three-way pool contention and reader/writer conflicts. The [reference](../src/bin/bundle_reference.rs) tries 5,308,416 profile and private-policy combinations, accepting 2,813 encodings. |
| Generate whole, maximal grants | The [checker](../src/bundles/verify.rs) checks all 768,289 phase and request pairs, including direct execution. [Table tests](../tests/bundle_plan.rs) also check each reservation and successor. |
| Minimize state and bound waiting | The synthesizer searches maximal covers. The checker rules out smaller covers by reachable unions and checks denial paths from every phase. The independent partition search agrees on every profile. Mutations producing illegal grants, spare capacity, bad successors, lost phases, starvation and invalid or oversized covers all fail. |
| Enforce contract changes | [Runtime tests](../tests/bundle_runtime.rs) exercise 64 ordered transitions among eight profiles. A separate pass tries all 256 input bytes under every profile. It admits 279,841 rounds and rejects 5,028,575 requests without altering progress or phase. [Counter tests](../src/bundles/runtime.rs) also exercise exhaustion during replacement and service. |
| Preserve client work | [Four sums of squares](../tests/bundle_stress.rs) survive 1,024 cycles, 11,264 rounds, 2,048 deployments and 2,048 retirements. The totals include 1,024 replacements. The clients complete 3,072, 4,096, 5,120 and 6,144 operations respectively. Each sum matches its closed-form value after every cycle. |
| Retire only when safe | The [demo](bundle-lifecycle.txt) refuses early retirement in an idle interval. Switching four exclusive users to four readers retires the controller without changing the population. The call count remains nine through two more rounds. A revoked client is rejected. |
| Preserve the two-client result | All eight transitions for profile 13 match Milestone 1 table 549366. The test suite retains the original census and lifecycle comparisons. |

## Additional validation

With rustfmt, Clippy and the i686 Linux target available, run the following
in the same shell.

```sh
cargo fmt --all -- --check
cargo clippy --offline --locked --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked --no-deps --lib
cargo build --offline --locked --release --lib --target i686-unknown-linux-gnu
```

Host validation used x86-64 Linux, rustc 1.85.1 and Cargo 1.85.1.
All 31 tests passed in debug and release. A fresh clone of
[3b6dd18](https://github.com/freecomputation/arbiter-synthesis/commit/3b6dd1806ce546de08cd98a21fed62d08154aaa2)
with an empty Cargo cache passed the release suite and reproduced both
milestones' recorded outputs and the full CSV comparison. The i686 check
compiled the library only. The reference is a separate implementation
within the same project. Third-party replication and hardware trials
remain open.
