# Bounded asynchronous controller on iCE40

[Proof and event codes](../docs/milestone-7.md) · [ROM compiler](../src/bin/persistence/circuit.rs) · [Finite census](persistence.txt)

The compiler takes the failure-aware transition graph, minimizes it for
the detailed response interface, and emits a ROM and Verilog wrapper.
The graph has 277 original states. The resulting 263 classes each need
27 entries. All original states in the same class must agree on both the
response and successor class for each command. The compiler checks this
before producing any output.

## Interface

Reset on the first rising edge with no outstanding operations. Each later
rising edge samples one five-bit command. Sample the registered reply and
state after that edge. Commands 0–26 follow the
[event table](../docs/milestone-7.md). Commands 27–31 preserve the state
and report an invalid command. They can be used to hold position. The
state output is a diagnostic class number. It has no stable ABI.

Each of the 7,101 ROM words has 13 bits. Address `27 * state + command`
selects a nine-bit next state in bits 0–8 and a four-bit response in bits
9–12. The reset state is zero.

| Reply | Meaning |
| ---: | --- |
| 0 | Accepted without a new grant, or reset |
| 1 | Outside admission contract |
| 2 | Already queued or active |
| 3 | Serial limit reached |
| 4 | Stale completion |
| 5 | Client has not failed |
| 6 | Stale fence |
| 8, 9 | Issue to A with serial 1 or 2 |
| 10, 11 | Issue to B with serial 1 or 2 |
| 15 | Reserved command |

The finite issue limit is part of the contract. No reset protocol is
provided for a live device. An external source must order commands,
synchronize signals to the clock and report completions and fences
truthfully. The circuit implements the decision function. It cannot
observe or stop a physical device on its own.

## Verification

The generated testbench reaches each of the **277 original states** from
reset by replaying its shortest known input path. It compares replies and
class numbers with the original graph. It exercises 7,479 protocol edges
and 1,385 reserved inputs, in addition to the setup paths. Both the RTL
and mapped primitive simulations passed. This is a functional comparison,
without board or post-route delay simulation.

| Stage | Observed result |
| --- | --- |
| Yosys iCE40 mapping | 152 LUT4 cells, 13 carry cells, 5 flip-flops and 23 memory blocks |
| HX8K CT256 placement | 160 of 7,680 logic cells and 23 of 32 RAM blocks |
| Routing | Passed 12 MHz internal clock target. Final estimated maximum 63.64 MHz. |
| IceStorm | 135,100-byte bitstream matched after an unpack and repack cycle |

The logical state minimum excludes ROM data, address logic, registered
outputs and pipeline storage. The ROM's LF-terminated hexadecimal file
has SHA-256 `02f78abd0e2322e722d783802be3dd6e425fa1ee65d2943957d2902b65c289a2`.

The [tool versions and constraints](milestone-6.md) are the same as for
the synchronous designs. No physical FPGA was connected. Pin placement
is automatic. **Do not flash this build to a board.** Its purpose is to
check whether the decision function can be implemented as a circuit.

## Reproduce

Run from the repository root, with the Yosys simulation library path
adjusted to the local installation if necessary.

```sh
set -eu
out=$(mktemp -d)
cells=/usr/share/yosys/ice40/cells_sim.v
export CARGO_TARGET_DIR="$out/target"
cargo build --offline --locked --release --bin persistence
exe="$CARGO_TARGET_DIR/release/persistence"
"$exe" > "$out/report.txt"
diff -u results/persistence.txt "$out/report.txt"
cd "$out"
"$exe" --rom > service.hex
"$exe" --verilog > service.v
"$exe" --testbench > service_tb.v
iverilog -g2012 -s tb -o sim service.v service_tb.v
vvp sim
yosys -ql service.log -p "read_verilog service.v; synth_ice40 -top service -json service.json; check -assert; stat; write_verilog -noattr -noexpr mapped.v"
iverilog -g2012 -DNO_ICE40_DEFAULT_ASSIGNMENTS -s tb -o gates "$cells" mapped.v service_tb.v
vvp gates
nextpnr-ice40 --hx8k --package ct256 --json service.json --asc service.asc --freq 12 --seed 1 > service-route.log 2>&1
icepack service.asc service.bin
iceunpack service.bin service-unpack.asc
icepack service-unpack.asc repacked.bin
cmp service.bin repacked.bin
```
