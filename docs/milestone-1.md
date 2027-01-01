# The necessity of arbitration

Free Computation · Arbiter Synthesis · Milestone 1

**Result.** For two independent clients, the right to request a resource
simultaneously changes what information a correct grant decision requires.
Exclusivity and immediate service require coordination. Alternation across
contested rounds introduces one bit of history. We can discard that bit
when the contract excludes future ties and ends the current fairness epoch.

[Source](../src/) · [Counts](../results/census.txt) · [Example](../results/lifecycle.txt) · [Replication](../results/README.md)

## 1. Model

One resource can perform one operation per round. An admitted input is
a subset of the clients A and B. A request lasts one round. Grant and
completion occur in that round. There is no queue, interrupt, clock input,
randomness or unfinished device operation.

Each client observes its own request bit. Decisions are simultaneous.
Before acting, a direct client cannot observe the other bit, obtain feedback
from the device, exchange messages, acquire a lock or consult an arbiter.
The harness can observe both outputs but cannot pick a winner for them.
The synthesized controller may observe both requests.

| Request mask | Requesters | Legal grant |
| ---: | --- | --- |
| 0 | Neither | None |
| 1 | A | A |
| 2 | B | B |
| 3 | A and B | A or B |

Let $r_i$ and $g_i$ be the request and grant bits of client $i$. The
per-round requirements are

$$
g_i \le r_i, \qquad g_A + g_B = \max(r_A,r_B).
$$

For the sequence of rounds in which both request, successive winners
must differ. Idle and single-request rounds do not reset this condition.
Either client may win the first tie. The rule applies within an uninterrupted
shared admission epoch.

| Contract | Allowed masks | Direct policies accepted | Runtime decision |
| --- | --- | --- | --- |
| SoloA | 0, 1 | 2, 10 | Direct |
| SoloB | 0, 2 | 8, 10 | Direct |
| Disjoint | 0, 1, 2 | 10 | Direct |
| Shared | 0, 1, 2, 3 | None | Synthesize |

The environment supplies and enforces the set of possible inputs.
Disjoint is a promise about future requests. A long interval without a
collision cannot establish that promise. The model rejects inputs outside
the contract before either client acts.

## 2. Why direct execution fails

Suppose A alone requests the resource. Immediate service forces A to
take it. The same argument forces B to take it when B alone requests.
Now both request. Each sees the identical local input that forced it to
take the resource alone. Both take it and exclusivity fails.

The three cases can be the first round after the same history. Private
memory cannot distinguish them. This argument establishes the need for
some additional coordination given the specified observations. An atomic
device grant or guaranteed non-overlap would change the premise.

Each local Boolean function has two output bits, one per input. There
are four functions per client and 16 pairs. In the numerical encoding,
bits 0 and 1 encode A's decisions when idle and requesting. Bits 2 and
3 do the same for B. Only policy 10 lets each client take the resource
exactly when requesting. That policy works for Disjoint and fails on
mask 3. [The direct checker](../src/direct.rs) returns a failing mask for
each rejected policy.

## 3. Minimum controller state

A one-state deterministic controller always makes the same decision on
the same input. Two ties suffice to disprove alternation. Without the
alternation rule a stateless fixed-priority arbiter would meet both
per-round requirements.

For the upper bound, store who may win the next tie. Flip the bit on a
tie and preserve it otherwise. The generated table with ID 549366 has
the following transitions. Each entry gives the grant and next state.

| State | Idle | A | B | Both |
| ---: | --- | --- | --- | --- |
| 0 | None, 0 | A, 0 | B, 0 | B, 1 |
| 1 | None, 1 | A, 1 | B, 1 | A, 0 |

One bit is the minimum **logical history**. The Rust object also contains
the transition table and stores the state index in a byte. Measurements,
verification and admission control use additional storage.

### Counting all tables

A deterministic controller with $N$ labeled states has $4N$ rows.
Each row chooses one of three output symbols and one of $N$ successors.
There are $(3N)^{4N}$ tables, including invalid grants and unreachable rows.
The initial state is zero. ID digits use base $3N$, least significant first.
Row $4s+r$ encodes $3s' + g$, where the grant codes are 0 for none, 1 for A
and 2 for B.

The exhaustive search finds zero solutions among 81 one-state tables.
Exactly two of 1,679,616 two-state tables pass, IDs 549366 and 829086.
The first grants B on the initial tie and the second grants A.

### Two ways to check the entire input language

1. [Graph search](../src/verify.rs) starts from state zero with no previous
   tie. It explores every input at each reachable pair of controller state
   and last tie winner. There are at most six pairs. A failed edge yields
   a shortest rejecting request sequence. Exhaustion without a failed edge
   proves the properties by induction over finite prefixes. The monitor
   is absent from the deployed grant path.
2. [Independent reference](../src/bin/reference.rs) uses seven traces.
   Let T denote a tie and X any of idle, A alone and B alone. TTT forces
   both states to be reachable, their tie winners to differ and every
   tie to toggle state. For each X, TXT and TTXT force the grant and
   self-loop on X in each state. This covers all rows. These seven traces
   suffice only for this contract and at most two states.

Both methods enumerate all IDs without pruning. Separately, the online
[synthesizer](../src/synthesis.rs) assigns table entries in increasing
state count and ID order. It skips outputs forbidden by the per-round
requirements. A solution with invalid unreachable rows can always be
completed with legal outputs there without changing reachability. The
online search returns the first verified table. The census checks its
choice against the exhaustive minimum.

## 4. Admission, progress and retirement

The [runtime](../src/runtime.rs) starts with A alone. At a contract change
it tries the private policies first. Only failure of that search requires
a controller. If bounded synthesis fails, the runtime rejects the change
without modifying the current path. The four supported contracts all
have solutions.

Within a round, the runtime chooses the direct path or invokes the active
table once. Exclusive mutable access serializes changes at round boundaries.
Every admitted nonempty round advances one client. This is a logical
progress property. Synthesis takes host time between rounds.

A removal request while Shared still holds fails, even if B has been
quiet. Reasserting Shared preserves the next winner. Once revocation or
a trusted non-overlap guarantee excludes ties, the direct policy is checked
again. All previous grants have completed by construction. Installing that
policy drops the sole controller table and state, ending the fairness epoch.
No future direct round can call the retired table. Reopening Shared starts
a new search and a new epoch. Repeated revocation can therefore bias the
first winner across epochs.

The runtime retains counters and a generic evaluator. Logical retirement
does not erase physical bytes, free a heap allocation or unload executable
code. The experiment establishes no requirement for a permanent kernel.
An asynchronous extension must account for pending requests and device
operations before it can make a comparable retirement claim.
