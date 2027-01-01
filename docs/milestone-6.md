# Milestone 6 · Hardware arbitration

[Compiler and native trial](../src/bin/hardware.rs) · [Host results](../results/hardware.txt) · [RTL simulation and FPGA build](../results/milestone-6.md)

A fixed [Milestone 2 contract](milestone-2.md) admits a hardware
implementation. Once the contract is compiled, a clocked circuit can
choose winners without consulting a software scheduler on each request.
The contract and the clock still come from the environment.

## Circuit

The Rust compiler packs the checked plan into six 64-bit truth tables.
The address is 16 times the phase plus the four-bit request. Four tables
produce a grant and two produce the successor phase. This describes the
logic before mapping to a particular device. Direct profiles tie the
phase to zero. A mediated profile stores its phase in a register.

Start with a rising clock edge under reset. Sample the combinational grant
just before the committing rising edge. The following rules apply in order.

| Condition | Grant | Phase after the edge |
| --- | --- | --- |
| Reset asserted | None | Zero |
| Enable low | None | Unchanged |
| Unused phase encoding | None | Zero |
| Request includes an inactive client | None | Unchanged |
| Otherwise | Synthesized grant | Synthesized successor |

The Rust check covers 20,736 profiles, four phase encodings, 16 request
masks and four reset/enable combinations. All 5,308,416 comparisons
against the plan and the control rules passed. The [export tests](../tests/hardware.rs)
also decode the actual Verilog constants for eight representative profiles.
These counts describe software checks. The generated testbench reaches
each legal phase by resetting and then applying full demand. It checks
every request and control pair at that phase. For profile 4141, that
gives 128 probes.

## Native contention

Four host threads propose transitions for the same four clients demanding
one exclusive device continuously, profile 1885. A compare-and-exchange
on one atomic word commits a transition. The word combines the phase with
a commit number that never wraps during this run. A proposal based on a
previous visit to the same phase therefore fails.

The workers take their first snapshots before crossing a barrier. At least
three stale proposals must fail. Each worker logs 4,096 successful proposals.
Sorting the logs by commit number checks a gap-free sequence against the
original plan, including every grant, phase change and the final word.
The 16,384 grants divide evenly among the four clients. The workers are
proposers, and a grant goes to the client selected by the table. This trial
checks serialization on the host CPU. It makes no timing or thread fairness
claim.

## Reproduce

The host trial needs only Rust and Cargo. The last two commands use
Icarus Verilog for a simulation of the generated circuit.

```sh
set -eu
out=$(mktemp -d)
cargo test --offline --locked --release --test hardware
cargo run --quiet --offline --locked --release --bin hardware > "$out/host.txt"
diff -u results/hardware.txt "$out/host.txt"
cargo run --quiet --offline --locked --release --bin hardware -- --verilog 4141 > "$out/arbiter.v"
cargo run --quiet --offline --locked --release --bin hardware -- --testbench 4141 > "$out/tb.v"
iverilog -g2012 -s tb -o "$out/sim" "$out/arbiter.v" "$out/tb.v"
vvp "$out/sim"
```

The circuit accepts one synchronous round at a time. It assumes stable
inputs and completion of each operation within the round. Asynchronous
completion tracking, recovery, board-level I/O and live replacement of
the circuit require separate mechanisms. No physical board was exercised.
