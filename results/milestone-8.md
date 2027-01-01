# Milestone 8 · Verification record

[Paper](../paper/cyclic-arbitration.pdf) · [Proofs](../docs/milestone-8.md) · [Counting recurrence](../docs/ring-counting.md) · [Lean statements and scope](../proofs/README.md)

## Reproduce the experiment

Run from the root of the checkout. The [reference](../src/bin/ring_reference.rs)
enumerates commands and partitions histories without consulting the theorem.
The [counter](../src/bin/ring_counts.rs) reads one positive decimal budget
per client in cyclic order starting with the default first client. It
computes counts without enumerating states. Budget inputs fit in u64.
Output counts use variable-length nonnegative integers. No crates or
network access are required.

```sh
set -eu
out=$(mktemp -d)
cargo run --offline --locked --release --bin ring_counts -- 2 1 1
cargo run --offline --locked --release --bin ring_reference > "$out/core.csv"
cargo run --offline --locked --release --bin ring_reference -- --five > "$out/five.csv"
cmp results/ring.csv "$out/core.csv"
cmp results/ring-five.csv "$out/five.csv"
cargo test --offline --locked --release --bin ring_counts --bin ring_reference \
    --test ring --test overlap -- --nocapture
```

The full [host replay](../research/replay.sh) also runs the earlier studies.
For the separate proof checks use [Lean 4.8.0](../proofs/README.md).
The [state archives](ring-records/) restore the full reachable records
with both partition labels. The oracle's small digit format applies to
the finite sweep only.

## Results

| Single-device run | Graphs | Reachable configurations | Transitions |
| --- | ---: | ---: | ---: |
| [One to four clients](ring.csv) | 57 | 128,050 | 6,453,778 |
| [Five clients](ring-five.csv) | 6 | 313,374 | 30,944,499 |
| Combined | 63 | 441,424 | 37,398,277 |

The five-client grids are 11111 and 11211. Their compact depths with no
failure reports or holder-only reports are nine and eleven respectively.
With standard reports both depths are three. All 63 graphs together have
281,693 compact and 362,731 detailed classes, counted within each graph.

[Integration tests](../tests/ring.rs) check each raw pointer against the
quantified last-contest predicate. They compare every predicted record
and computed class in both directions, including every merge of spent
admission. They also compare the recurrence totals and exact depth
formulas with the graph results. In debug mode they check the saved
five-client totals. The additional release test enumerates all six large
graphs and checks their full partitions. The analytic counter also
reproduces the 192 rotating rows of the earlier two-client grid after
putting client B first.

[Overlapping-resource tests](../tests/overlap.rs) independently explore
all nine downward-closed families containing the three singletons at
uniform budgets 1 and 2. Adding a two-slot pool and unrestricted
four-client holdings at budget 1 gives 20 graphs, 81,216 reachable
configurations and 3,937,341 transitions. Both interfaces give the
same partition in every case, with a sum of 69,370 classes. The observed
maximum depth was four. A separate pair search attains the bound for rank
two. Some instances also occur in the single-device experiment.

## A count beyond graph enumeration

With 32 clients, one issue each, a single device and standard reports,
the counter returns 47,267,830,835,116,915,784,164,285,913 reachable
configurations and 32,781,788,254,400,888,245,645,220,395 minimum states.
These are consequences of the recurrence. Exhaustive verification covers
the finite grids above.

```sh
set --
for i in 1 2 3 4 5 6 7 8
do
    set -- "$@" 1 1 1 1
done
cargo run --offline --locked --release --bin ring_counts -- "$@"
```

## Scope

The graph models are research programs. They leave the four-client runtime
and the two-client circuit unchanged. Multiple-resource dispatch grants at
most one new operation per command and permits several outstanding owners.
The rank bound assumes standard failure eligibility. No physical device,
timing or new hardware results are inferred. The analytic results and
software checks have not received independent external peer review.
