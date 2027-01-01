# FPGA build and simulation

[Milestone 6 model](../docs/milestone-6.md) · [Rust generator](../src/bin/hardware.rs) · [Native trial](hardware.txt)

Eight synchronous controllers were synthesized for a Lattice iCE40 HX8K,
CT256 package. Each design passed the same probes twice, first using the
generated Verilog and then using Yosys's mapped iCE40 primitives. Nextpnr
completed placement and routing for all eight. IceStorm packed each design
into a 135,100-byte bitstream. Unpacking and repacking reproduced each file
byte for byte.

| Profile | Case | Vectors per simulation | LUT4 | Flip-flops | Placed logic cells |
| ---: | --- | ---: | ---: | ---: | ---: |
| 0 | Empty | 64 | 0 | 0 | 2 |
| 7540 | Four readers | 64 | 4 | 0 | 6 |
| 13 | Two users of X | 128 | 7 | 1 | 9 |
| 314 | Three pool users | 128 | 8 | 1 | 10 |
| 4141 | Mixed bundles | 128 | 8 | 1 | 10 |
| 1256 | Three writers | 192 | 12 | 2 | 14 |
| 1885 | Four users of X | 256 | 17 | 2 | 19 |
| 20735 | Four clients each requesting all resources including write | 256 | 17 | 2 | 19 |

There were 1,216 probes per simulation stage. The six registered designs
met the 12 MHz internal clock target in the router's timing model. Direct
designs have no phase register. Logic cell counts include resources used
by the mapper for constants and packing. The tools chose pins automatically.
No board pinout or external timing constraints were supplied. **Do not
flash these unconstrained builds to a board.** They are reproducibility
tests. No physical FPGA or external device was exercised.

## Replay

Tested with Icarus Verilog 12.0, Yosys 0.52, nextpnr-ice40 0.7 and
FPGA IceStorm from Debian's 20250207 snapshot. The validation environment
used local package directories, including a relocated chip database for
nextpnr. With a normal installation, set `cells` to your Yosys iCE40
simulation library if its location differs. Run from the repository root.

```sh
set -eu
out=$(mktemp -d)
cells=/usr/share/yosys/ice40/cells_sim.v
export CARGO_TARGET_DIR="$out/target"
cargo build --quiet --locked --offline --release --bin hardware
hw="$CARGO_TARGET_DIR/release/hardware"
cd "$out"
for id in 0 7540 13 314 4141 1256 1885 20735
do
    "$hw" --verilog "$id" > "a$id.v"
    "$hw" --testbench "$id" > "tb$id.v"
    iverilog -g2012 -s tb -o sim "a$id.v" "tb$id.v"
    vvp sim
    yosys -ql "syn$id.log" -p "read_verilog a$id.v; synth_ice40 -top arbiter -json a$id.json; check -assert; stat; write_verilog -noattr -noexpr mapped$id.v"
    iverilog -g2012 -DNO_ICE40_DEFAULT_ASSIGNMENTS -s tb -o gates "$cells" "mapped$id.v" "tb$id.v"
    vvp gates
    nextpnr-ice40 --hx8k --package ct256 --json "a$id.json" --asc "a$id.asc" --freq 12 --seed 1 > "route$id.log" 2>&1
    icepack "a$id.asc" "a$id.bin"
    iceunpack "a$id.bin" unpack.asc
    icepack unpack.asc repacked.bin
    cmp "a$id.bin" repacked.bin
done
```

An additional circuit implements the [bounded asynchronous protocol](../docs/milestone-7.md)
including ownership, completions, failures and fences.
