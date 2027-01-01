# arbiter-synthesis

**Free Computation** · Rust

When do computations need an arbiter to share resources? How much state
must it remember, and when can the system remove it?

This repository models those questions in synchronous rounds. The core
uses `#![no_std]`, forbids unsafe code and needs no allocator. The host
programs use the standard library. Rust 1.85 or later and Cargo suffice.
There are no external crates.

## Milestone 2 · Multiple clients and heterogeneous resources

[Model and proof](docs/milestone-2.md) · [Tests and replication](results/milestone-2.md) · [Census](results/bundle-census.txt) · [Recorded run](results/bundle-lifecycle.txt)

Four clients can each request a bundle consisting of an exclusive device,
a slot in a two-slot pool, read or write access to a shared object, or a
combination of these. Each grant covers the entire bundle.

**The minimum number of arbiter states equals the fewest feasible groups
needed to serve every client** when arbitration is necessary. Across
20,736 profiles, 1,100 allow direct access, including the empty profile.
The other 19,636 need two, three or four states. A continuously requesting
client gets service within that many rounds under a fixed contract.

A simple example shows why the resource model matters. Three clients want
one pool slot each. Any pair fits. All three together need arbitration.
Give all three read access to the shared object instead, and they can
proceed independently.

```sh
cargo run --offline --locked --release --bin bundles
cargo run --offline --locked --release --bin bundles -- 314
cargo run --offline --locked --release --bin bundle_census
cargo test --offline --locked --release
```

The first command deploys, replaces and retires a controller while the
clients continue working. The second prints the complete transition table
for the three-client pool example. Use any profile ID from 0 to 20735.
The census validates every profile, and the tests compare every census
row with a [standalone Rust implementation](src/bin/bundle_reference.rs).

[Resource model](src/bundles/mod.rs) · [Synthesis](src/bundles/plan.rs) · [Verification](src/bundles/verify.rs) · [Runtime](src/bundles/runtime.rs)

## Milestone 1 · The necessity of arbitration

[Mathematical analysis](docs/milestone-1.md) · [Replication and test results](results/README.md)

Two clients request an exclusive resource. Can they decide independently
who may use it? When coordination is necessary, how much history must
an arbiter remember? When can the system remove it?

The Rust model admits both clients without an arbiter if simultaneous
requests are ruled out. When both can request together, no independent
policy works. A synthesized two-state machine gives every nonempty round
to one requester and alternates winners on successive ties. **One bit of
history is necessary and sufficient** under these rules.

### Run the experiment

```sh
cargo run --offline --locked --release
cargo test --offline --locked --release
```

Inspect the [recorded run](results/lifecycle.txt). The first deployment
occurs before round 4. A quiet interval does not permit removal. Once B's
access is revoked, A advances in round 8 while the arbiter call count stays
at four. Readmission triggers a fresh search.

### Exhaustive comparison

| Model | Candidates | Valid |
| --- | ---: | ---: |
| Private inputs, overlap excluded | 16 | 1 |
| Private inputs, overlap allowed | 16 | 0 |
| One-state controller | 81 | 0 |
| Two-state controller | 1,679,616 | 2 |

```sh
cargo run --offline --locked --release --bin census
cargo run --offline --locked --release --bin reference
```

Both searches must reproduce [the same table IDs](results/census.txt).
The [main checker](src/verify.rs) explores all reachable combinations of
machine state and previous tie winner. The [reference](src/bin/reference.rs)
uses a separate set of distinguishing input traces, with no library import.

### Implementation

- [Model](src/model.rs) and [direct policies](src/direct.rs)
- [Table synthesis](src/synthesis.rs) and [runtime](src/runtime.rs)
- [Demonstration](src/bin/demo.rs) and [tests](tests/)

This is a finite synchronous model. The environment supplies the admission
contract. The library decides whether to synthesize or retire a table.
Retirement drops the live controller. The evaluator remains available.
Hardware arbitration, asynchronous I/O and native code generation are
outside this experiment.

[AGPL-3.0](LICENSE)
