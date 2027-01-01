# Recover the census and FPGA experiments

**Do not program a board with these bitstreams.** The router assigned pins
automatically for an iCE40 HX8K in the CT256 package. No board pinout or
external timing constraints were supplied. No physical FPGA was tested.

| Archive | Contents | Reproduction guide |
| --- | --- | --- |
| `bundle-census.csv.xz` | All 20,736 profiles in ID order, five columns without a header | [Milestone 2](../milestone-2.md) |
| `synchronous.tar.xz` | Eight designs for profiles 0, 7540, 13, 314, 4141, 1256, 1885 and 20735 | [Milestone 6](../milestone-6.md) |
| `service.tar.xz` | Failure-aware controller with two issues per client, including the 7,101-word ROM | [Milestone 7](../milestone-7.md) |

For each synchronous profile `N`, the files are `aN.v` (RTL), `tbN.v`
(testbench), `mappedN.v` (mapped primitives), `aN.asc` (routed configuration)
and `aN.bin` (packed bitstream). The corresponding service files are
`service.v`, `service_tb.v`, `mapped.v`, `service.asc` and `service.bin`.
Keep `service.hex` in the working directory for RTL simulation.
The archives omit installed tools, build caches, simulation executables,
intermediate JSON with local installation paths, logs and redundant copies.

## Restore and verify

Run from the repository root with GNU tar, XZ Utils and sha256sum. The
first check covers the three compressed files and the digest list. The
second checks all 47 restored files, totaling 11,007,731 bytes.

```sh
set -eu
archive="$PWD/results/archive"
out=$(mktemp -d)
cd "$archive"
sha256sum -c SHA256SUMS
tar -xJf synchronous.tar.xz -C "$out"
tar -xJf service.tar.xz -C "$out"
xz -dc bundle-census.csv.xz > "$out/bundle-census.csv"
cd "$out"
sha256sum -c "$archive/contents.sha256"
printf 'Restored to %s\n' "$out"
```

## Reproduce the archive bytes

Continue in the same shell with the clean extraction. These commands
compare a fresh packing with the stored files. GNU tar 1.35 and XZ Utils
5.8.1 were used. A different compressor version may change the packed
bytes even when every entry passes `contents.sha256`.

```sh
export LC_ALL=C
pack_results() {
    tar --format=ustar --mtime=@0 --owner=0 --group=0 --numeric-owner \
        --mode=0644 --no-recursion -cf - "$@" | xz -T1 -6 -c
}
pack_results a* tb* mapped[0-9]* | cmp - "$archive/synchronous.tar.xz"
pack_results mapped.v service* | cmp - "$archive/service.tar.xz"
xz -T1 -6 -c bundle-census.csv | cmp - "$archive/bundle-census.csv.xz"
sha256sum -- * | cmp - "$archive/contents.sha256"
```

## Regeneration check

A separate build using Rust 1.85.1 regenerated the census, RTL, benches
and ROM. Both Rust census implementations agreed on every line. The
hardware tool versions in the [replay guide](../milestone-6.md#replay)
reproduced all nine mapped designs, routed configurations and bitstreams
using a 12 MHz target and router seed 1. Every regenerated file matched
its digest. Each bitstream also survived unpacking and repacking unchanged.

RTL and mapped simulations each passed the 1,216 synchronous vectors,
7,479 service transitions and 1,385 reserved service inputs. These are
functional simulations. Timing on a physical board remains unmeasured.
