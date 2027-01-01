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

[Read the proof](docs/milestone-7.md) · [See the retirement trace](results/ownership.txt) · [Reproduce the results](results/verification.md)

## Run the experiment

Rust 1.85 or later and Cargo suffice for all host experiments. The core
uses `#![no_std]`, forbids unsafe code and needs no allocator. The host
programs use the Rust standard library. There are no external crates.

```sh
cargo run --offline --locked --release --bin ownership
cargo run --offline --locked --release --bin persistence
cargo test --offline --locked --release
```

The first command replays retirement with an operation in flight. The
second compares all transitions with a separate model, computes the
minimum state for two response interfaces and replays two histories that
require different decisions after retirement.

## Seven experiments

| Milestone | Finding |
| --- | --- |
| [1. Necessity](docs/milestone-1.md) | Two private request bits cannot resolve a simultaneous claim to X. Alternating tie winners requires one bit of history. |
| [2. Heterogeneous resources](docs/milestone-2.md) | 19,636 of 20,736 profiles need a controller. Its minimum state count equals the smallest feasible cover size. |
| [3. Asynchronous operations](docs/milestone-3.md) | Outstanding grants survive admission changes. Of 389,902 handoffs tested, 265,112 had to wait. |
| [4. Failure and recovery](docs/milestone-4.md) | Client failure alone cannot establish that a device stopped. A matching completion or confirmed fence permits release. |
| [5. Independent arbiters](docs/milestone-5.md) | 288 profiles split into two independently acting arbiters. Preserving their independent turns takes four states. |
| [6. Hardware](docs/milestone-6.md) | Eight synchronous designs passed RTL and mapped logic simulation and FPGA placement and routing. Four CPU threads committed 16,384 transitions in a separate replay test. |
| [7. Persistence](docs/milestone-7.md) | The bounded failure model has 277 reachable states and 263 distinguishable response classes. A ninth circuit implements the minimized protocol. |

The four-client asynchronous runtime supports a fixed catalog, changing
admissions and out-of-order completion. The exhaustive history search and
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

The default `cargo run --offline --locked --release` still runs Milestone 1.
Use `--bin bundles -- 314` to inspect the two-slot pool with three clients.
The [original replay](results/README.md) and [bundle replay](results/milestone-2.md)
remain available.

[AGPL-3.0](LICENSE)
