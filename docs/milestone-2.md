# Milestone 2 · Multiple clients and heterogeneous resources

Free Computation · Arbiter Synthesis

## Experiment and acceptance criteria

Four clients A–D request combinations of three resources in synchronous
rounds. An exclusive device X accepts one user, a pool P has two
interchangeable slots and object Y allows concurrent readers or one
exclusive writer. A client takes its entire bundle or takes nothing.
Each grant finishes before the next round. There is no lock held across
rounds and no partial acquisition.

A bundle has twelve possible codes. Add 1 for X, 2 for a slot, and
either 0, 4 (read) or 8 (write) for Y. Zero disables the client. The
profile ID is A + 12 B + 144 C + 1728 D using the four codes. A request
mask has one bit per client starting at bit zero. Every subset of the
active clients can request, including all at once.

1. Decide direct access from the actual bundle constraints and reject invalid
   requests without changing state. Check all 20,736 admission profiles.
2. Generate an atomic, inclusion-maximal grant table only where necessary.
   Every winner must be a requester. No additional requester can fit.
3. Prove the minimum deterministic controller state count and check bounded
   service under arbitrary arrivals, including gaps and changing contention.
4. Deploy, replace and retire at round boundaries while preserving client
   work. Reject premature retirement. Reasserting an identical contract must
   preserve the current phase.
5. Independently reproduce feasibility, direct-policy counts and minimum
   state counts. Test unsafe and unfair controllers, check the original
   milestone, and publish deterministic measurements and replay instructions.

This extends the finite synchronous model. Outstanding I/O, processor
failures and physical resource control belong to separate experiments.

## How a resource change creates the need for arbitration

For a fixed profile let $U$ denote the set of active clients, $R$ the
current request and $G$ the grant. We require $G \subseteq R \subseteq U$.
We call a grant **feasible** if it respects every constraint in every
winning client's bundle. If a grant is feasible so is each subset.
We call a feasible grant **maximal** if adding any one remaining requester
would violate a constraint.

| Codes for A, B, C, D | ID | Full demand | Minimum groups |
| --- | ---: | --- | ---: |
| 4, 4, 4, 4 | 7540 | All four can read Y together | 1 |
| 2, 2, 2, 0 | 314 | Any two fit in P. All three exceed capacity. | 2 |
| 1, 9, 4, 2 | 4141 | B needs both X and a write to Y. D can join either side. | 2 |
| 8, 8, 8, 0 | 1256 | Three writers must take turns on Y. | 3 |
| 1, 1, 1, 1 | 1885 | Four users must take turns on X. | 4 |

The pool example defeats a test based only on pairwise conflicts.
The mixed example shows why the experiment requires maximal service.
Under full demand, A, C and D can proceed together. The largest possible
grant always excludes B. Serving B alongside D is also maximal and gives
B a turn. Withholding some of B's bundle would violate atomicity.

## Direct execution

A private client observes its own request bit and knows the fixed
contract. It receives no communication, device feedback or shared clock.
A lone requester must take its bundle, since granting nothing would leave
a feasible addition. The same local observation forces each client to take
under full demand. This holds even with private history because all these
inputs could occur after exactly the same history.

Consequently **direct execution works exactly when $U$ is feasible**.
In that case each client takes exactly when it requests. Downward closure guarantees
that this works for every input. There are two truth-table bits per client.
Each disabled client's requesting case is unreachable, so a direct profile
has $2^{4-|U|}$ valid encodings. Incompatible profiles have zero.

## Minimum controller state

Let $k$ be the smallest number of feasible grants whose union is $U$.
The empty profile has $k=0$. Both the empty and the compatible nonempty
profiles execute directly with one implicit state and no controller.

For an incompatible profile, allow a deterministic controller to see the
entire request. It must give every continuously requesting client service,
and all scheduling history must reside in its state. Fix the input to $U$
forever. A finite controller eventually enters a cycle. Every active client
must occur in the grants on that cycle or it would wait forever. The cycle
therefore covers $U$ and has length at least $k$. Its length cannot exceed
the number of states. This proves the lower bound even if a controller
could spend extra rounds before entering the cycle.

[The synthesizer](../src/bundles/plan.rs) attains that bound.

1. Extend feasible sets to maximal sets. Enlarging any member of a cover
   preserves coverage. Search maximal sets in descending numeric mask
   order, trying increasing cover sizes. Each singleton fits, so four
   groups always suffice.
2. Give each selected group one phase. In phase $s$, admit the requesting
   members of group $s$ first. Try to add other requesters in order A–D.
   A rejected addition stays infeasible as the grant grows. This produces
   a maximal feasible grant.
3. If the grant includes every requester, keep the phase. Otherwise move
   to the next phase modulo $k$. Enter a fresh contract at phase zero.

Every denial advances the phase. From any phase, a client requesting for
$k$ consecutive rounds reaches a group containing it or receives earlier
service. Thus **$k$ states suffice and $k-1$ consecutive denials are the
most possible**. For the generated tables this bound is tight under full
demand. A minimum cover has a client unique to each group, and maximality
keeps each full-demand grant equal to its group.

The state count refers to distinguishable scheduling states. Two states
need one logical bit and three or four need two bits. Rust uses a byte for
the phase and fixed storage for up to 64 table entries. The search runs
when a contract changes. The recorded counters cannot influence who wins.

## What the checks establish

[The verifier](../src/bundles/verify.rs) computes unions reachable with
fewer than $k$ arbitrary feasible grants and rejects a smaller cover. It
checks every legal request at every phase for eligibility, feasibility,
maximality, valid successors and phase preservation on full service.
For each client it keeps only edges on which that client requests and
loses. Starting from all phases, any nonempty reachable set after $k$
such edges would give a counterexample to bounded service. Each edge can
use a different request mask. This argument covers arbitrary arrival
sequences within a fixed profile.

[The standalone reference](../src/bin/bundle_reference.rs) imports no
project code. It computes resource loads numerically and enumerates all
256 private policies per profile. It finds the minimum number of groups
by searching disjoint partitions. Deleting duplicate memberships turns
any feasible cover into a partition without increasing its size. The
[replication instructions](../results/milestone-2.md) compare every row.

## Lifetime and limits

[The runtime](../src/bundles/runtime.rs) starts empty. It checks the new
plan before switching, preserving the old plan on error. A change between
two incompatible profiles retires the old table and deploys the new one
at the same boundary. Returning to a compatible profile drops the table,
even with all four clients still active. Direct rounds never call it.
Counters and client work survive. The generic evaluator remains available.
Logical retirement makes no claim about erasing memory.

Idle or fully served rounds preserve the next phase. Repeating the same
contract does too. Genuine reconfiguration begins a new fairness epoch.
Frequent changes can bias service, and intermittent requests can miss their
turn. Bounded waiting for continuous requests does not guarantee equal
shares. For instance, with three pool users a two-group cover must include
one user twice. A persistent user can receive two grants per cycle while
each of the other two receives one.

The runtime serializes calls through exclusive mutable access. It tests
a supplied admission contract and cannot establish what devices actually
do. The experiment leaves asynchronous completion, persistent ownership,
faults and physical enforcement open.
