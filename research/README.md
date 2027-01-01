# Research record

[Papers and sources](../paper/) · [Arbitration replay](replay.sh) · [Retention checks](check-retention.sh)

## Minimum handoff implementations

[Contract and proof](../docs/synthesis.md) · [Compiler](../src/bin/handoff.rs) · [Certificate checker](../src/bin/handoff/verify.rs) · [Measurements](../results/synthesis.md) · [Checksums](../results/synthesis.txt)

Run `sh synthesis/check.sh` to verify the rotor and delayed protocols.
Run `sh synthesis/check-arbiter.sh` to replay three observer contracts
from the two-client arbitration archive.

## Independent updates

[Forest theorem and sharp bounds](../docs/independence.md) · [Checker](independence.rs) · [Results and scope](../results/independence.md) · [Raw totals](../results/independence.txt)

Run `sh research/check-independence.sh` to test five-state machines,
construct all naturally labeled orders through size six and verify the
counterexample for arbitrary shortest words.

## Memory after authority expires

The [generalization](../docs/retention.md) gives sharp bounds and their
assumptions. The [Rust experiment](retention.rs) reproduces the
[extremal examples](retention.csv). A [second test](ring-exposure.rs)
checks the exact ring formulas on [42 graphs](ring-exposure.csv).
Run `sh research/check-retention.sh` from the repository root.

## Cyclic arbitration

The [literature review](cyclic-priority.md) covers the sharp separation
theorem and the counting recurrence for arbitrary rings. It includes
a [search log](cyclic-searches.md) and [OEIS comparison](cyclic-oeis.sh).
The [two-contest corollary](contest-distance.md) has its own proof,
[Rust check](contest-distance.rs) and [results](contest-distance.csv).

## Two-client arbitration

[General proof](../docs/minimum-state.md) · [Prior-art comparison](prior-art.md)

The two originals in [archive](archive/) are preserved byte for byte from the
review of [265729b](https://github.com/freecomputation/arbiter-synthesis/tree/265729bd59a080f4d85cf1647f7df39e30990885).
They describe the repository before integration. The historical review has
a few misplaced backticks in section references. For example, the Kalman
reference refers to section 3. In that document, “published” denotes a
public repository snapshot. No external priority determination is implied.

| Original | SHA-256 |
| --- | --- |
| [Technical review](archive/arbiter-synthesis-prior-art.md) | `75cbebbe05cbe0575fecd9219310815d81d466949c25d7a757838f6c7445c328` |
| [Standalone audit](archive/arbiter_audit.rs) | `fff5ededb908ee6f22f63ea71dc2c013c0c5921409c267b74913fa84378d4a61` |

The historical build instructions assume the standalone source is next to
the checkout. Run them against the specified commit for an exact replay.

## Integrated replay

The [Cargo checker](../src/bin/arbiter_audit.rs) retains the original
state prediction, adds the cap-one depth assertion, checks invariants
and uses Milestone 7 event order. It replays a path through the actual
ownership API for each reachable configuration and event. It checks both
directions of the correspondence between the predicted key and the
partition computed from responses.

The [second implementation](../src/bin/audit_reference.rs) uses a pair of
client records, advances a copy of the state, and splits blocks one event
column at a time. It has no project imports or expected state counts.
The [integration tests](../tests/audit.rs) check both
[summary tables](../results/arbiter-audit.csv) and the complete transition
streams. Each traversal numbers states at first discovery in breadth-first
order from state zero. Equal streams establish an isomorphism on reachable
states respecting the starting point, input labels and all detailed replies.

```sh
cargo test --offline --locked --release --test audit --bin audit_reference
cargo run --offline --locked --release --bin arbiter_audit
```

Both binaries accept `--transitions`. For cap `m` the event sequence is
configure masks 0–3, submit masks 0–3, dispatch, then completions for A
and B in turn. With failures, append fail A, fail B and fences for A
and B in turn. Each serial range runs from 0 through `m+1` inclusive.
Event indices start at zero. The detailed reply column gives 0 for success
without a grant, `2*serial + client` for a grant (A=0, B=1) and −1 to −6
for OutsideDomain, Busy, SerialLimit, StaleCompletion, NotFailed and
StaleFence in that order.

The 16 graphs contain 17,756 reachable configurations in aggregate and
661,340 transitions. SHA-256 of either full CSV, including the header
and final newline, is
`e80344aee842c787ec34bb0067ea18d32f981d3faa9bfda2ff4cf6fb03095ac0`.
The commands regenerate all 14,267,026 bytes offline. To compare the
[archived transitions](../results/arbiter-transitions.csv.xz) with a
fresh runtime export, use XZ Utils from the repository root.

```sh
set -eu
out=$(mktemp -d)
cargo run --offline --locked --release --bin arbiter_audit -- --transitions > "$out/runtime.csv"
xz -dc results/arbiter-transitions.csv.xz > "$out/archive.csv"
cmp "$out/archive.csv" "$out/runtime.csv"
sha256sum "$out/runtime.csv"
```

## Independent issue limits, tie rules and failure eligibility

The [extended table](../results/variants.csv) varies both caps from 1
through 8 independently, switches between fixed B priority and rotating
priority and uses three choices for failure reports. `None` omits both
failure and fence commands. `Standard` permits reporting a healthy
admitted client or holder. `HolderOnly` requires a healthy holder.
The latter two modes have identical fencing and completion rules.

```sh
cargo run --offline --locked --release --bin audit_reference -- --variants
cargo test --offline --locked --release --bin audit_reference
```

The command-line model computes the table from transitions alone.
The [test-only code](../src/bin/audit_reference/predictions.rs) checks
the closed forms, the exact partitions in both directions and the depths
before comparing the whole table to the saved CSV. Across 384 protocols
it checks 343,456 reachable configurations and 12,889,120 transitions.
These totals include the 16 graphs above. The other 368 graphs are
experiments in the separate model. The production API and hardware
retain their original contracts.
