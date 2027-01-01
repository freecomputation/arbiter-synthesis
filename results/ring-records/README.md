# Complete reachable configurations and class labels

[Main graph summary](../ring.csv) · [Five-client summary](../ring-five.csv) · [Oracle](../../src/bin/ring_reference.rs)

`core.csv.xz` contains all 128,050 records from the main suite. Each
other archive contains one five-client graph, named by budget vector
and failure mode. In total the archives hold 441,424 records.

Each row contains the ordered budget digits, mode, four decimal masks
(admitted, waiting, held and failed), raw pointer, issue counts as ordered
digits, then compact and detailed class IDs. Bit zero denotes client 0.
Retain leading zeros in the issued column. Graphs and both partitions
are numbered independently in breadth-first discovery order. Repeated
class IDs in different graphs have no common meaning.

## Verify from the repository root

With XZ Utils and a Rust 1.85 or later toolchain, run the commands below.
XZ Utils 5.8.1, level 3 and a single compressor thread were used for the
archives. Only uncompressed bytes need to agree across compressor versions.

```sh
set -eu
base=results/ring-records
out=$(mktemp -d)
sha256sum -c "$base/SHA256SUMS"
xz -dc "$base/core.csv.xz" > "$out/core.csv"
for cap in 11111 11211
do
    for mode in none standard holder
    do
        xz -dc "$base/$cap-$mode.csv.xz" > "$out/part.csv"
        if [ "$cap-$mode" = 11111-none ]
        then
            cat "$out/part.csv"
        else
            tail -n +2 "$out/part.csv"
        fi
    done
done > "$out/five.csv"
cargo run --offline --locked --release --bin ring_reference -- --states > "$out/a.csv"
cargo run --offline --locked --release --bin ring_reference -- --five --states > "$out/b.csv"
cmp "$out/core.csv" "$out/a.csv"
cmp "$out/five.csv" "$out/b.csv"
```
