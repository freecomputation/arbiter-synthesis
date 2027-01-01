# Verification across eight milestones and the minimum-state proofs

[Cyclic arbitration](milestone-8.md) · [Source guide](../README.md) · [Test sources](../tests/) · [Lean 4](../proofs/)

All 68 debug and 69 release tests passed on Linux x86-64 with Rust and
Cargo 1.85.1. Release adds a full enumeration and pointwise comparison
of six five-client graphs. The library also cross-compiled for i686 Linux. The latter
was a compile check only. All computation, graph search, reference models
and circuit generation are written in Rust. External tools perform Verilog
simulation, logic synthesis, placement and routing.

## Reproduce the host results

Run the [replay script](../research/replay.sh) from the repository root.
It creates temporary Cargo and build directories, runs both test profiles,
rebuilds the standalone checkers with rustc and checks all the text results
and both new CSV summaries. It also compares every transition of both
implementations. It requires a POSIX shell, Cargo, rustc, a host linker,
mktemp, diff and cmp.

```sh
sh research/replay.sh
```

For a manual replay of the original seven experiments, use these commands.
They use an empty Cargo cache. The final comparisons should print no
differences.

```sh
set -eu
out=$(mktemp -d)
export CARGO_HOME="$out/cargo"
export CARGO_TARGET_DIR="$out/target"
export CARGO_BUILD_JOBS=1
cargo test --locked --offline
cargo test --locked --offline --release
cargo build --locked --offline --release --bins
bin="$CARGO_TARGET_DIR/release"
"$bin/demo" > "$out/lifecycle.txt"
"$bin/census" > "$out/census.txt"
"$bin/reference" > "$out/reference.txt"
"$bin/bundles" > "$out/bundle-lifecycle.txt"
"$bin/bundle_census" > "$out/bundle-census.txt"
"$bin/bundle_census" --csv > "$out/census.csv"
"$bin/bundle_reference" > "$out/reference.csv"
cmp "$out/census.txt" "$out/reference.txt"
cmp "$out/census.csv" "$out/reference.csv"
for name in ownership composition hardware persistence
do
    "$bin/$name" > "$out/$name.txt"
done
for name in lifecycle census bundle-lifecycle bundle-census ownership composition hardware persistence
do
    diff -u "results/$name.txt" "$out/$name.txt"
done
```

Additional checks with Clippy, rustfmt and the i686 target installed follow.

```sh
cargo fmt --all -- --check
cargo clippy --locked --offline --all-targets -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked --no-deps --lib
cargo build --offline --locked --release --lib --target i686-unknown-linux-gnu
```

## Evidence by question

| Question | Check |
| --- | --- |
| Can private clients decide or does arbitration require state? | [Milestone 1](README.md) enumerates private rules and complete tables. [Milestone 2](milestone-2.md) compares 20,736 profiles against a separate partition search. |
| Can ownership outlive a scheduling table? | [Handoff tests](../tests/ownership.rs) check every disjoint feasible batch pair and delayed completion. The [trace](ownership.txt) displays ownership after retirement. |
| Can failure alone release a device? | [Failure model](../docs/milestone-4.md) and [independent state machine](../src/bin/persistence/reference.rs) include failed and revoked owners, rejected fences and late reports. |
| Is a single controller required? | [Partition search](../docs/milestone-5.md) compares all 247,732 profile and partition combinations with the computed conflict components. |
| Can the logic run outside a software scheduling loop? | [Eight synchronous circuits](milestone-6.md) and [one asynchronous protocol circuit](milestone-7.md) passed functional simulation before and after mapping. All nine were routed and packed. |
| What information must survive? | [Two minimization checks](../src/bin/persistence.rs) agree pair by pair. The [ROM test](../src/bin/persistence/circuit.rs) decodes and checks every original transition. |
| Do the proofs predict the exact classes at other limits? | [Tests](../src/bin/audit_reference/predictions.rs) compare both directions of the predicted partitions, counts and depths for 384 protocols. [Full graph comparisons](../tests/audit.rs) cover the 16 cases supported in both implementations. |

The host replay is independent of the FPGA toolchain. The circuit guides
give the extra tools and commands. The results apply to the stated
contracts. The measurements include neither a physical FPGA trial nor
independent third-party replication.

## Earlier clean checkout

The code and data at [b0982b1](https://github.com/freecomputation/arbiter-synthesis/tree/b0982b16a415ab9107a77906084ddff019999e06)
passed all 56 tests in each build mode from empty caches. The original
standalone audit, the runtime audit and the independent implementation
reproduced the same 16 rows. Full transition exports matched byte for
byte. The separate 384-row sweep matched the recorded version.
Formatting, Clippy, library documentation and the i686 library build passed.
The [research record](../research/README.md) describes the encodings,
the [paper directory](../paper/) includes a reproducible source build,
and the [archive](archive/) records regeneration of 47 files and 18
hardware simulations.

### Earlier seven-milestone baseline

A fresh checkout of [9633556](https://github.com/freecomputation/arbiter-synthesis/commit/96335564454b71136948c06903854964f1dc36d0)
passed all 47 release tests offline with empty Cargo and build caches.
The eight Verilog modules and eight testbenches for the synchronous
designs, plus the asynchronous ROM, Verilog module and testbench, all
matched the 19 inputs used in the hardware checks byte for byte.
