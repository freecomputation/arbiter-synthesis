# Milestone 5 · Independent arbiters

Free Computation · Arbiter Synthesis

**A fixed bundle profile admits independent decisions exactly when every
minimal infeasible set of clients lies inside one decision group.**
The connected components of those sets give the finest such partition.
A single arbiter for the entire machine can therefore be unnecessary
even when every active client faces contention.

This experiment uses [Milestone 2](milestone-2.md) synchronous rounds.
Each client requests a whole bundle and each grant completes in that
round. A group observes only its members' current requests and local
history. All subsets of the active clients can request. Grants must
be feasible and inclusion-maximal. This model does not establish
independence across pending operations, faults or contract changes.

## Which clients must decide together?

Consider all subsets of active clients. Call a set a minimal conflict if
the whole set cannot proceed but every proper subset can. Feasibility
is downward closed, so checking every one-client deletion suffices.
Represent each minimal conflict by a hyperedge connecting all its
clients. [The implementation](../src/composition.rs) starts with one
group per client and merges every group touched by each hyperedge.

**Necessity.** Suppose a minimal conflict crosses a proposed partition.
For each block it touches, let just that block's share of the conflict
request. All those clients fit. Maximality forces service to every one.
Now have the entire conflict request. Every block sees exactly the
same local input as in its own trial. These trials can all start from
the same history. Giving every block its forced grant violates feasibility.

**Sufficiency.** Suppose no minimal conflict crosses a block boundary.
If a union of locally feasible grants were infeasible, it would contain
a minimal conflict, which would be contained in one block. That would
contradict feasibility in that block. Conversely, all projections of
a feasible global grant are feasible by downward closure. Global
feasibility therefore factors exactly. If another requester could be
added to the union of locally maximal grants, that requester's block
could also add it, contradicting local maximality.

Every valid partition must keep intersecting conflicts together by
transitivity. The components do so, and merging any components is
also valid. This proves both fineness and uniqueness.

## Why use whole clients?

- With codes 2, 2, 2, 0, three users need a two-slot pool. Every pair
  fits, but splitting the three anywhere permits a simultaneous overrun.
- With 3, 3, 2, 0, A and B also need the same exclusive device. They
  cannot both use a slot, so C can use a slot independently. The shared
  pool alone does not force all three clients into one group.
- With 1, 9, 4, 2, B needs both X and a write to Y. If X chooses B while
  Y chooses C, B receives only part of its bundle. Discarding that award
  leaves X idle even though A wants it. Keeping A, B and C together
  avoids this failure. D remains independent.

## Progress and state

The synthesizer runs once per component, keeping isolated clients on
the direct path. For component i let kᵢ be its minimum cover size. Each
continuously requesting member receives service within kᵢ rounds.
Requests in other components cannot change that component's phase or
grant. The local bounded-service proof thus applies to every external
input sequence under the fixed profile.

A global cover projects to a cover in each component. Conversely, pad
the shorter local covers with empty groups to the longest length and
take unions at matching positions. Factorization makes each union
feasible. The global minimum for a nonempty profile is therefore the
**maximum** local cover size. An empty profile has one implicit state.

The independently running tables use the **product** of local state
counts. Every phase tuple is reachable. Repeated full demand in one
mediated component advances just that component, since idle components
keep their phases. Under full demand, different tuples give distinct
grants because each mediated phase reserves a distinct maximal group.
Consequently the product cannot be compressed while preserving these
exact decisions on every input history.

For example, codes 1, 1, 8, 8 give independent ties on X and Y.
The two tables have four possible pairs of next winners. A centralized
two-state controller also satisfies the global continuous-service bound,
but a tie on X alone can change the next winner on Y. The four-state
result applies to the local-turn behavior demonstrated here.

## Exhaustive checks

[The census](../src/bin/composition.rs) enumerates every partition of
each active set independently of the hypergraph. It tests feasibility
of each candidate split by comparing whole grants with their projections,
then checks that the legal partitions are precisely the coarsenings of
the computed components. This uses the Milestone 2 feasibility predicate.

For every product state and admissible input, it checks eligibility,
feasibility, maximality, successor range and the local grant and successor
in each component. It identifies phases from full-demand outputs without
using the simulator's state encoding. It also checks reachability, distinct
full-demand grants, each component's bounded service with the Milestone 2
verifier and agreement with the centralized minimum.

| Measurement | Count |
| --- | ---: |
| Profiles | 20,736 |
| Profile and partition combinations | 247,732 |
| Independent combinations | 36,068 |
| Profiles with direct access only | 1,100 |
| Profiles with one local arbiter | 19,348 |
| Profiles with two local arbiters | 288 |
| Profiles where product state count exceeds centralized minimum | 288 |
| Product state and request pairs checked | 777,505 |

The count of 288 also follows directly. Two mediated components need
two disjoint conflicting pairs. A pool conflict needs three clients,
so one pair must compete on X and the other on Y. Sharing either
conflict resource across these pairs would connect them. Choose the
X pair in six ways and assign the Y pair read/write, write/read or
write/write. All 16 assignments of pool membership are possible.
Every triple already contains a conflicting pair, so no pool constraint
can join the components. This gives 6 × 3 × 16 = 288 profiles, each
with four product states and a centralized minimum of two.

## Replay

```sh
cargo run --offline --locked --release --bin composition
cargo test --offline --locked --release --test composition
```

[Recorded output](../results/composition.txt) · [Tests](../tests/composition.rs)
