# arbiter-synthesis

When does a shared resource require coordination? Milestone 1 studies two
clients with private request bits, synchronous rounds and a single
exclusive grant. Each nonempty round must serve one requester. Winners of
successive simultaneous requests must alternate, even across gaps.

The library is safe, allocation-free Rust with `#![no_std]`. The standalone
reference program uses Rust's standard library to enumerate candidate
controllers separately from the library.

```sh
cargo test --offline
cargo run --offline --release --bin reference
```

The model assumes no hidden hardware arbitration, shared lock or
communication before a direct grant. A counterexample for this model
does not imply that hardware needs a conventional OS.

Run `cargo run --offline --release --bin census` for the exhaustive
state-graph check. Both algorithms produce [these results](results/census.txt).
The synthesizer constructs a transition table in order of increasing
state count and returns the first verified solution. The checker reports
a shortest counterexample for an invalid controller.
