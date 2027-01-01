# arbiter-synthesis

**Milestone 1 · The necessity of arbitration** · Free Computation

[Mathematical analysis](docs/milestone-1.md) · [Replication and test results](results/README.md)

Two clients request an exclusive resource. Can they decide independently
who may use it? When coordination is necessary, how much history must
an arbiter remember? When can the system remove it?

The Rust model admits both clients without an arbiter if simultaneous
requests are ruled out. When both can request together, no independent
policy works. A synthesized two-state machine gives every nonempty round
to one requester and alternates winners on successive ties. **One bit of
history is necessary and sufficient** under these rules.

## Run the experiment

Use Rust 1.85 or later with Cargo. There are no external crates.
The library uses `#![no_std]`, forbids unsafe code and needs no allocator.
The host programs use the Rust standard library.

```sh
cargo run --offline --locked --release
cargo test --offline --locked --release
```

Inspect the [recorded run](results/lifecycle.txt). The first deployment
occurs before round 4. A quiet interval does not permit removal. Once B's
access is revoked, A advances in round 8 while the arbiter call count stays
at four. Readmission triggers a fresh search.

## Exhaustive comparison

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

## Implementation

- [Model](src/model.rs) and [direct policies](src/direct.rs)
- [Table synthesis](src/synthesis.rs) and [runtime](src/runtime.rs)
- [Demonstration](src/bin/demo.rs) and [tests](tests/)

This is a finite synchronous model. The environment supplies the admission
contract. The library decides whether to synthesize or retire a table.
Retirement drops the live controller. The evaluator remains available.
Hardware arbitration, asynchronous I/O and native code generation are
outside this experiment.

[AGPL-3.0](LICENSE)
