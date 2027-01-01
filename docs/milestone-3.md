# Milestone 3 · Asynchronous ownership

[Runtime](../src/ownership.rs) · [Tests](../tests/ownership.rs) · [Example](../results/ownership.txt) · [Exact state counts](milestone-7.md)

**The scheduler can retire before the last operation completes.** A new
request must still respect all earlier grants. The experiment separates
the table that chooses winners from the record of outstanding ownership.

## Contract

The four-client [bundle catalog](milestone-2.md) stays fixed during a
runtime's life. An admission mask selects clients who may submit. All
events take effect in a serial order. Completions may occur arbitrarily
late and in a different order from issue. The model permits several
simultaneous operations and one pending or live operation per client.

| Event | Effect |
| --- | --- |
| Configure | Check the new admission mask and synthesize and verify its plan. Remove revoked clients from the queue. Keep every issued operation. An unchanged mask preserves the turn. |
| Submit | Queue a nonempty mask atomically. Reject a disabled, busy or exhausted client before updating anything. |
| Dispatch | Choose a batch from the queue using the current table, or take the entire queue on the direct path. Issue only if the union with all held bundles fits the original catalog. |
| Complete | Release exactly one live operation with a matching client and serial. A duplicate or stale completion leaves state unchanged. |

Each issued ticket increments its client's serial. A live runtime never
wraps a serial number. The default limit is the maximum `u64`. Tests set
a lower limit to exhaust the state space. A ticket has meaning only within
one runtime. Device reports are trusted. The example assumes no reset with
outstanding work or delayed reports from a previous instance.

## Why the separation works

Initially nothing is held. Submission and admission changes cannot enlarge
the held set. Dispatch tests the union against the **original** catalog,
which still knows what a revoked client owns. Completion can only remove a
member. Feasibility is closed under removal, so induction over events proves
that the live grants always fit. A ticket is issued at most once since
the serial limit is checked on submission and a busy client cannot resubmit.

In the [replay](../results/ownership.txt), both clients want X and B wins.
Revoking B removes the two-state scheduling table immediately. A still
waits because B's issued operation has not ended. A device completion or a
[confirmed stop](milestone-4.md) allows A to proceed without rebuilding the
table. Admission is permission to start work. An existing grant is a
separate obligation.

## Progress and cost

When a proposed batch conflicts with a held grant the entire batch waits.
The phase and the queue are unchanged. Even an unrelated request in that
batch can be delayed. This is a conservative implementation. The maximality
result of Milestone 2 applies to the proposal before checking old grants.

With stable admission, continued dispatch attempts and eventual release of
every holder, a queued client is served within the profile's minimum cover
size in **successful nonempty batches**. Every successful batch that omits
the client advances the phase. Its reserved phase includes it. An infinite
blocked suffix cannot create new holders, so eventually the old holders
would drain and the next attempt would succeed. There is no bound in wall
time or number of dispatch attempts.

## Checks

Across all 20,736 catalogs the tests try every ordered pair of disjoint,
nonempty, individually feasible old and new client sets. They issue the
old set, revoke it, then attempt the new one. Of 389,902 pairs, 124,790
issue immediately and 265,112 wait. All blocked batches proceed after the
old operations complete. This enumeration covers these handoffs. The
[finite history search](milestone-7.md) covers all event sequences for a
smaller catalog, including overlapping admissions.

```sh
cargo run --offline --locked --release --bin ownership
cargo test --offline --locked --release --test ownership
cargo run --offline --locked --release --bin persistence
```
