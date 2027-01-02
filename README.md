# arbiter-synthesis

**Free Computation** · Rust

When must computations coordinate, and what must survive after the
arbiter disappears?

**A scheduling table can retire while an outstanding grant still matters.**
Suppose B starts an operation on an exclusive device and loses permission
to start another. A is now the only eligible requester. Once B finishes,
A may proceed. Until then, A must wait. Who may start next and who still
owns the device are different facts.

The experiments establish when those facts require retained state. They
also give a counterexample to the claim that a permanent software kernel
is inevitable. A clocked circuit can make every decision in the bounded
failure model, given an ordered input stream and trusted device reports.
The conclusion applies to this contract. It says nothing about the full
set of services a general-purpose operating system provides.

[The Mathematics of Computational Continuity (PDF)](https://freecomputation.org/papers/continuity.pdf) · [Retention paper (PDF)](paper/retention.pdf) · [All papers](paper/) · [Retirement trace](results/ownership.txt) · [Reproduction](results/verification.md)

## Can a successor hand off again?

[Experiments 44 and 45](https://freecomputation.org/delegation.html)
let the next receiver be chosen after the message is written. A single
handoff can require just one bit while the minimum for repeated transfers
grows without bound across a family of finite models. The
[Theseus companion compiler](https://github.com/freecomputation/theseus/tree/main/continuity)
calculates both minima for small explicit protocols, gives counterexamples
to insufficient single-use codes and emits Rust and C tables.
[Proofs](https://github.com/freecomputation/theseus/blob/main/continuity/theory.md)
· [QEMU replay](https://github.com/freecomputation/theseus/actions/runs/53219385523)

[Experiment 46](https://freecomputation.org/horizon.html) measures
the cost of extending an existing protocol. For the signed-index
family, three handoffs require the full peak alphabet even when
each receiver knows the stage. The [proof](https://github.com/freecomputation/theseus/blob/main/continuity/horizon.md)
reduces the two-handoff case to binary covering arrays.
[QEMU results and reproduction](https://github.com/freecomputation/theseus/blob/main/continuity/horizon-tests.md)

## How much space does fault tolerance cost?

A six-byte frame can provide different guarantees.
The difference is what the receiving kernel already knows. The figures
below are **exact minimum frame lengths in bits** for the two-task
Theseus ready report. Both proofs include matching constructions.

| Context | Clean | Detect one flip | Correct one flip | Correct one and reject two |
| --- | ---: | ---: | ---: | ---: |
| [No history or starting order](docs/protected.md) | 42 | 43 | 48 | 49 |
| [Trusted start and strict alternation](docs/phase.md) | 41 | 42 | 47 | 48 |

**[Experiments 37 and 38](docs/probes.md)** allow adaptive probes. Clean reports require 48 inspections. Some double errors can be refused at 17. When the fault distribution changes, the most likely faulty coordinate is the one to leave for last. [Reproduction](research/probes.py)

**[Experiment 36](docs/lazy.md) asks when the receiver must read the last bit.**
For a distance-four frame the last read is necessary exactly when the
observed prefix is one change from a legal prefix. The proof covers
any fixed choice of the last coordinate. [Enumeration](results/lazy.txt)

**[Experiment 35](docs/split.md) allows a bad estimate and a flipped message bit at the same time.**
The same six bytes suffice for correction. If the receiver must also
reject every two-bit message error, the minimum rises to 49 bits. The
proof shows precisely when a local observation can distinguish two
histories under separate fault limits. It also gives a pair of histories
that force opposite decisions from identical observations at 48 bits.
[Generator](synthesis/split.py) · [Checks](results/split.txt) ·
[Rust and Python replay](https://github.com/freecomputation/arbiter-synthesis/actions/runs/53205425676) ·
[Theseus integration](https://github.com/freecomputation/theseus/blob/main/split.md)

**[Experiment 34](docs/side-bit.md) lets the starting-owner hint be wrong.**
The sender computes the checks using the actual generation. The receiver
adds its own estimate as the 49th coordinate and checks it together with
the 48 transmitted bits. Any one error is correctable, including an
incorrect local estimate. A mistaken estimate plus a damaged frame bit
requires rejection. [Generator](synthesis/side.py) · [Tests](results/side-bit.txt)
· [Theseus integration](https://github.com/freecomputation/theseus/blob/main/side.md)

In the table above the first decoder must distinguish all 779 reachable generation-cursor
pairs, each with a full 32-bit stream. The second can infer the parity
of the generation and select one of two smaller tables. If it is given
the wrong start, an intact frame can yield a valid but wrong answer.

[Live handoffs in Theseus](https://github.com/freecomputation/theseus/blob/main/phase.md) ·
[Generated codecs](synthesis/generated/) ·
[Error counts](results/protected.txt) · [Phase checks](results/phase.txt) ·
[Reproduction run](https://github.com/freecomputation/arbiter-synthesis/actions/runs/53201564499)

```sh
python3 research/protected.py | cmp results/protected.txt -
python3 research/phase.py | cmp results/phase.txt -
sh synthesis/check-protected.sh
sh synthesis/check-extended.sh
python3 research/side_bit.py | cmp results/side-bit.txt -
sh synthesis/check-side.sh
python3 research/split.py | cmp results/split.txt -
sh synthesis/check-split.sh
```

## What must survive a handoff?

The [Rust compiler](src/bin/handoff.rs) reads a finite command and reply
table, finds its minimum reachable behavior classes and generates an
allocator-free Rust encoder, decoder and transition function. A separate
[checker](src/bin/handoff/verify.rs) verifies each merge and a shortest
distinguishing word for every pair of classes.

The eight-sector [Theseus](https://github.com/freecomputation/theseus)
example needs three bits. In the archived two-client arbiter, exposing
detailed replies instead of compact ones increases the minimum from
seven bits to eight under the same commands and transitions.

Two [Theseus kernels](https://github.com/freecomputation/theseus/tree/main/exchange)
run the [generated disk codec](synthesis/generated/rotor.rs). Four
QEMU runs of 100 replacements each matched two uninterrupted runs
on all 101 reports and every disk image. The
[research record](https://github.com/freecomputation/theseus/blob/main/exchange/record.md)
distinguishes the three-bit device code from the complete transfer.

[Contract and proof](docs/synthesis.md) · [Experiments](results/synthesis.md) · [Generated modules](synthesis/generated/)

```sh
cargo run --offline --locked --release --bin handoff -- report synthesis/rotor.mealy
sh synthesis/check.sh
```

## Independent updates and retained memory

When two histories first become distinguishable after ten ordinary
updates, how much state must survive? For a shortest experiment chosen
by the specified count rule, ten events in a chain require at least
12 different future behaviors. Ten mutually independent events require
at least 1,025. Both bounds are sharp.

The [theorem and proof](docs/independence.md) give the exact lower bound
for each dependence order. The [Rust checks](research/independence.rs)
cover [5,231 partial orders and two five-state sweeps](results/independence.md).
Run `sh research/check-independence.sh` to reproduce the results.

## Memory after authority expires

When can a system forget an expired permission? The [general result](docs/retention.md)
applies to deterministic controllers beyond cyclic arbitration. For a
record of $k$ bits that ordinary commands can only delete, $q$ shared
control contexts and local probe cost bounded by $D$, the sharp maximum
finite separation length is $D+q(2k-1)-1$. A family of controllers
attains the bound using a single emptiness test.

The [third preprint](paper/retention.pdf) also gives exact distances
for pairs that differ in spent admission in the original ring. Run
`sh research/check-retention.sh` for the independent finite checks.

## When does a spent client still matter?

[Milestone 8](docs/milestone-8.md) generalizes the two-client result to a
cyclic order of any finite size. A client can have no issues left and still
decide which of two other clients wins. Its admission determines whether
reconfiguration resets the turn. With three clients the first visible
difference can come on the seventh command.

For a single device and any **n ≥ 3** clients, the worst case across
positive budgets is **2n + 1 commands** with compact replies and absent
or holder-only failure reports. Allowing failures of admitted clients
or holders reduces the worst case to three. With overlapping resources
and standard reports the sharp bound is **r + 2**, where r is the largest
number of simultaneous holders. These are lengths of the shortest tests
for the hardest distinguishable pairs.

The [counting recurrence](docs/ring-counting.md) computes minimum states
without building the graph. [Lean 4](proofs/) checks selected arguments,
including the impossibility of finite state for unbounded exact stale-ticket
rejection. The [verification record](results/milestone-8.md) covers 63
single-device graphs and 20 experiments with resource constraints.
The [literature review](research/cyclic-priority.md) compares earlier
separating bounds and counting methods. A [further corollary](research/contest-distance.md)
determines when reaching a state or response class requires two contests.

```sh
cargo run --offline --locked --release --bin ring_counts -- 2 1 1
cargo test --offline --locked --release --test ring --test overlap
```

## Minimum state under changing admission

*Minimum State for Arbitration and Outstanding Ownership Under Changing
Admission* is a [research preprint by Free Computation](paper/).
The [prior-art comparison](research/prior-art.md) distinguishes the
established theory from the specific result here.

For two clients on one exclusive device, the proof gives the exact minimum
for every pair of positive lifetime issue limits. Once either client has
spent its last issue, another tie is impossible. Forgetting whose turn it
was accounts for **all 14 merges from 277 configurations to 263 states**
in the original failure model. A second distinction depends on who can
be reported failed. A failure report can reveal whether a spent client is
still admitted, even when no new submission from that client can succeed.

Two Rust implementations agree on every response and successor across
[661,340 transitions](results/arbiter-transitions.csv.xz) in 16 graphs.
The [extended experiment](results/variants.csv) checks 384 protocols,
including those 16, with two tie policies and three failure rules.
The additional cases use the reference model. The production runtime and
the original circuit retain their original behavior.

## Run the experiment

Rust 1.85 or later and Cargo suffice for all host experiments. The core
uses `#![no_std]`, forbids unsafe code and needs no allocator. The host
programs use the Rust standard library. There are no external crates.

```sh
cargo run --offline --locked --release --bin ownership
cargo run --offline --locked --release --bin persistence
cargo run --offline --locked --release --bin arbiter_audit
cargo run --offline --locked --release --bin audit_reference -- --variants
cargo test --offline --locked --release
```

The first command replays retirement with an operation in flight. The
second compares all transitions with a separate model, computes the
minimum state for two response interfaces and replays two histories that
require different decisions after retirement. The next two commands
produce the original sweep and the extended grid. Run
`sh research/replay.sh` to compare the outputs with the archived
data using empty Cargo caches.

## Eight experiments

| Milestone | Finding |
| --- | --- |
| [1. Necessity](docs/milestone-1.md) | Two private request bits cannot resolve a simultaneous claim to X. Alternating tie winners requires one bit of history. |
| [2. Heterogeneous resources](docs/milestone-2.md) | 19,636 of 20,736 profiles need a controller. Its minimum state count equals the smallest feasible cover size. |
| [3. Asynchronous operations](docs/milestone-3.md) | Outstanding grants survive admission changes. Of 389,902 handoffs tested, 265,112 had to wait. |
| [4. Failure and recovery](docs/milestone-4.md) | Client failure alone cannot establish that a device stopped. A matching completion or confirmed fence permits release. |
| [5. Independent arbiters](docs/milestone-5.md) | 288 profiles split into two independently acting arbiters. Preserving their independent turns takes four states. |
| [6. Hardware](docs/milestone-6.md) | Eight synchronous designs passed RTL and mapped logic simulation and FPGA placement and routing. Four CPU threads committed 16,384 transitions in a separate replay test. |
| [7. Persistence](docs/milestone-7.md) | The bounded failure model has 277 reachable states and 263 distinguishable response classes. A ninth circuit implements the minimized protocol. |
| [8. Cyclic arbitration](docs/milestone-8.md) | Exact observable records, reachability, counts and separation lengths for arbitrary positive budgets, plus rank and unbounded-ticket bounds. |

The four-client asynchronous runtime supports a fixed catalog, changing
admissions and out-of-order completion. The Milestone 7 search and
ninth circuit use two clients, one exclusive device and two issues per
client. The [hardware](results/milestone-6.md) and [protocol](results/milestone-7.md)
experiments produced simulated, synthesized and routed designs. No physical
FPGA was attached.

## Source guide

| Experiment | Core or driver | Recorded output |
| --- | --- | --- |
| Two-client search | [Model](src/model.rs), [synthesis](src/synthesis.rs), [checker](src/verify.rs), [reference](src/bin/reference.rs) | [Counts](results/census.txt), [demo](results/lifecycle.txt) |
| Four-client search | [Bundles](src/bundles/mod.rs), [synthesis](src/bundles/plan.rs), [checker](src/bundles/verify.rs), [reference](src/bin/bundle_reference.rs) | [Counts](results/bundle-census.txt), [demo](results/bundle-lifecycle.txt) |
| Asynchronous ownership | [Runtime](src/ownership.rs), [driver](src/bin/ownership.rs) | [Trace](results/ownership.txt) |
| Independent groups | [Composition](src/composition.rs), [partition census](src/bin/composition.rs) | [Counts](results/composition.txt) |
| Hardware | [Logic compiler and CPU test](src/bin/hardware.rs) | [Host trial](results/hardware.txt) |
| Persistence | [Exploration](src/bin/persistence.rs), [reference](src/bin/persistence/reference.rs), [circuit](src/bin/persistence/circuit.rs) | [Counts and witness](results/persistence.txt) |
| Exact state formulas | [Runtime audit](src/bin/arbiter_audit.rs), [independent model](src/bin/audit_reference.rs), [predictions](src/bin/audit_reference/predictions.rs) | [Original sweep](results/arbiter-audit.csv), [extended sweep](results/variants.csv) |
| Arbitrary rings | [Counter](src/bin/ring_counts.rs), [oracle](src/bin/ring_reference.rs), [partitions](tests/ring.rs), [overlap](tests/overlap.rs) | [Results](results/milestone-8.md), [full records](results/ring-records/) |

The [research record](research/README.md) preserves the original Markdown
review and standalone checker. The [hardware archive](results/archive/)
contains the full profile census and the nine generated designs, including
the routed files and bitstreams. The bitstreams use automatic pin assignments
and should never be loaded on a physical board.

The default `cargo run --offline --locked --release` still runs Milestone 1.
Use `--bin bundles -- 314` to inspect the two-slot pool with three clients.
The [original replay](results/README.md) and [bundle replay](results/milestone-2.md)
remain available.

[AGPL-3.0](LICENSE)
