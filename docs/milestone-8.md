# Milestone 8 · How long can a change of admission stay hidden?

**Free Computation** · [Counting proof](ring-counting.md) · [Lean](../proofs/) · [Reference graphs](../results/ring.csv)

The two-client result does not extend by simply ignoring every spent
client. Three clients suffice for a counterexample. For every $n\ge3$
the worst case over budgets requires **exactly $2n+1$ commands** to
distinguish two histories in the compact base and holder-only models.
Under standard failure reports three commands suffice for all $n$.
Both results concern a single exclusive device. A separate bound below
covers simultaneous holdings.

## Model

Keep the [two-client command and reply rules](minimum-state.md) and replace
the two clients by a ring of $n\ge1$ clients numbered $0,\ldots,n-1$,
each with a positive lifetime issue limit $x_i$. All subsets are allowed
as command arguments. Each client can be idle, waiting or holding. A
holder may become excluded or failed while its operation continues.

- Configure replaces admission. A real change resets the pointer to 0
  and cancels excluded waiters. Reasserting the same mask preserves it.
- Submission queues a nonempty mask atomically. Reject the whole mask
  on the first applicable test in the order domain, busy, spent.
- Dispatch on a free device takes the first waiter in cyclic order from
  the pointer. With at least two waiters it sets the pointer to the
  successor of the winner, even when that successor is spent or excluded.
  A solo grant leaves the pointer unchanged. A busy or empty dispatch waits.
- Complete accepts exactly the current live ticket, even after revocation.
  Failure reports in **standard** mode require a healthy admitted client or
  a healthy holder. **Holder-only** requires a healthy holder. A successful
  report removes admission, cancels waiting and marks the client failed,
  preserving any holding. A trusted fence for the exact failed counter
  clears failure and holding. It leaves the client excluded.
  **Base** omits failure reports and fences.
- Each counter starts at zero, increments on issue and never wraps.
  Completion and fence tests permit every serial from 0 through $x_i+1$.
  Commands are serialized, with rejections leaving the entire state intact.

A compact observer sees success or rejection and any winning client's
identity. A detailed observer additionally sees rejection reasons and
issued serials. Both can probe with any command, including invalid tickets.
There is no clock, diagnostic state or external source of history.
The initial device is free, everybody is healthy and excluded, and the
pointer is zero. For the earlier two-client convention, put B at 0 and A at 1.

## A three-client counterexample

Take limits $(2,1,1)$. Keep client 2 holding its last ticket. In one
history leave 2 admitted. In the other remove its admission. In both
histories 0 and 1 are admitted and idle at count zero, with pointer zero.
Both histories are reachable by solo work. With the base compact interface
or holder-only reports, the following suffix distinguishes them.

| Step | Command | History with 2 admitted | History with 2 excluded |
| ---: | --- | --- | --- |
| 1 | Complete 2, serial 1 | Accept | Accept |
| 2 | Submit 0 and 1 | Accept | Accept |
| 3 | Dispatch | Grant 0 | Grant 0 |
| 4 | Configure exactly 0 and 1 | Accept, reset to 0 | Accept, retain 1 |
| 5 | Complete 0, serial 1 | Accept | Accept |
| 6 | Submit 0 | Accept | Accept |
| 7 | Dispatch | Grant 0 | Grant 1 |

Step 4 has the same visible response on both sides. It turns the old
permission difference into a priority difference. Client 2 never receives
another grant. The depth proof below shows that no shorter suffix works.

## Theorem 1 · Exact observable records

A **live client for priority** is admitted and below its issue limit,
including a holder with budget left. Let $V$ list those clients in increasing
ID order. The **turn** is the first member encountered cyclically from
the pointer, or empty if $V$ is empty. The default turn is the first
member in increasing order, or empty. A spent holder remains a holder.

Record each client's access (admitted, excluded or failed), work and
counter. Replace the raw pointer by its turn. For compact base and compact
holder-only observations apply one further rule.

1. A nondefault turn always keeps the full admission mask.
2. At a default turn strip the longest initial segment of $V$ consisting
   of queued clients each with exactly one remaining issue. Call the
   remaining list $W$.
3. Keep the full mask if $|W|\ge3$, or if $|W|=2$ and its first client
   has at least two issues left. Otherwise mark every spent healthy
   client excluded, keeping all holdings and failed statuses.

**Two reachable configurations have identical future responses on every
word exactly when these records agree.** Thus the number of distinct
records is the minimum deterministic state count. An implementation can
store a record because identical records have identical replies and
successor records. A distinguishing word forbids any implementation from
identifying different records.

### Why the turn and the prefix test suffice

Two cyclic orders with the same first live client coincide on the entire
live set. They therefore select the same winner on every eligible subset.
Taking a subset as the next live set also preserves equality of normalized
turns. Between admission changes the set can only shrink. A contested
grant sets the same raw pointer on both paths. An admission change common
to both paths resets both. See [Order.lean](../proofs/Order.lean).

At default priority a queued first client with one issue left cannot be
skipped. Its next issue removes it from the live set and leaves the next
turn default, whether the grant was solo or contested. Repeat for the
whole forced prefix. If two clients remain and the first can issue again
after winning, put them in a contest. If three or more remain and the
first has only one issue left, it must be unqueued. Leave it idle and
make the second and third contend. Either construction creates a nondefault
turn. Clear any existing holding first. Other waiters after the chosen
contestants do not change the winning ID.

In the remaining cases the list consists of the forced prefix followed
by at most one client, or by two whose first has one issue left.
Removing any members, adding queue entries or reducing positive budgets
cannot make this pattern capable of a nondefault turn. A first contested
issue in the short suffix either cannot occur or spends its first client.
This proves both directions of the prefix test.
[Turn.lean](../proofs/Turn.lean) formalizes the list argument.

Consequently, when the mask can be erased, a spent healthy client can
never make a submission succeed or alter a compact rejection. A
holder-only report depends on holding and health, both retained.
Failure may remove a spent holder's admission in just one history, but
the resulting turn stays default. A configuration that changes the
unspent admitted set must either reject on both sides or reset both
sides to the same mask. If only the spent part changes, the turns stay
default. Completion and fencing preserve the budget. All inputs therefore
give equal replies and equal reduced successors. Induction proves
sufficiency for every continuation.

### Why all retained distinctions matter

Take the first applicable difference. Each probe starts at the original
pair. A configuration command for one client admits just that client.

1. **Holding or failure.** Complete a ticket valid on one side, or fence
   a failed client at a count valid on one side.
2. **Queue.** Configure just the differing waiter, complete any common
   holder and dispatch. With two clients and a holder, omit configuration.
3. **Healthy nonholder count.** Standard reports allow configuration,
   failure and a fence through one count. Otherwise configure the client,
   submit if idle, complete a common holder if necessary and dispatch.
   Submission already exposes exhaustion. Detailed tickets differ on
   issue. Compact observers complete one of the new tickets to test it.
4. **Admission below budget, or any admission under standard or detailed
   observation.** Clear that client's holding if needed. A standard failure
   report tests admission directly. Otherwise submit the client. The
   detailed interface separates exclusion and exhaustion.
5. **Turn.** Clear the holder and submit the missing members of $V$
   together, if needed. Dispatch reveals the turn. Both sides have the
   same live set, even with unequal spent admission.
6. **Remaining spent admission.** At nondefault priority configure one
   current mask. This preserves the turn on one path and resets the other.
   Use the turn test. At default priority first use the prefix construction
   to obtain nondefault priority without changing admission. The same
   test now works.

These probes allow *pair-specific* suffixes. No single diagnostic word
is required. The [counting proof](ring-counting.md) builds every reachable
record and sums the surviving classes in a constant number of passes.

## Theorem 2 · Exact longest shortest separation

Let $d$ be the maximum, over inequivalent reachable pairs, of the minimum
length of a word separating the pair. Write $b=\max_i x_i$.

| Condition | Standard, either interface | Other modes, detailed | Other modes, compact |
| --- | ---: | ---: | ---: |
| $n\le2$, $b=1$ | 2 | 2 | 2 |
| $n=1$, $b>1$ | 3 | 3 | 4 |
| $n=2$, $b>1$ | 3 | 4 | 5 |
| $n=3$, $b=1$ | 3 | 3 | 3 |
| $n=3$, only client 2 has budget above one | 3 | 4 | 5 |
| $n\ge3$, at least one of $x_{n-3},x_{n-2}$ exceeds one | 3 | 4 | $2n+1$ |
| $n\ge4$, both $x_{n-3},x_{n-2}$ equal one | 3 | 3 if $b=1$, else 4 | $2n-1$ |

**Upper bounds.** The first five probes give the stated bounds except
possibly for spent admission in compact mode. When all budgets are one,
unequal counts below identical work status can be tested by configuration
and submission. With one client no other holder needs release.

For a nondefault turn, the spent-admission probe needs at most four
commands. At a default turn with $k$ forced clients it costs at most
$2k+7$. Allow one initial completion, $k$ dispatches and completions,
one submission to prepare the contest, a dispatch, reconfiguration,
completion, a final submission and dispatch. A differing spent client
is outside $V$, so $k\le n-3$. Equality requires exactly two remaining
live clients and exactly one client outside $V$. The first of those two
has index $n-3$ or $n-2$ and needs at least two issues left. If this
is impossible then $k\le n-4$ whenever the construction applies.
At $n=3,b=1$ there is no such default case. Even a common nondefault
turn with different spent masks is impossible there. It would need two
live clients and a previous admitted spent winner. All three admissions
would then be fixed. With at most two clients a spent difference leaves
at most one live client.

**Lower bounds for the short cases.** An excluded, idle client with
counts zero and one needs admission and submission when its budget is
one. For a larger budget use these two counts on that client, and keep
another client holding if available. A standard report needs admission,
failure and fence to reveal the count. Otherwise the first issue requires
admission, submission and dispatch, plus release of any other holder.
Compact observation needs another command to test the serial. A
holder-only failure cannot probe the healthy client before issue.
For any $n\ge3$, admit 0, 1 and 2. Issue 1 solo then queue 2, or contest
1 and 2 so that 1 wins. Both end holding 1 with 2 waiting. The turns
differ, but release, submission of 0 and dispatch are all necessary.

**Matching long witnesses.** In the $2n+1$ row select one spent client
so that among the others the penultimate ID has budget at least two.
For index $n-2$ omit a smaller ID. For index $n-3$ omit the last ID.
The spent client holds its final grant and differs only in admission.
The first $n-3$ other clients are queued with one issue left. The final
two are idle with at least two and one issues left respectively.
All unspent clients are admitted. Prepare both records by solo grants.

The only way to use the hidden admission difference is to create a
nondefault turn, then configure a mask that preserves it on one side.
Earlier reconfiguration to a common mask destroys the difference.
Reporting the spent holder failed also removes it. The initial holder
must be released. Every forced waiter must issue and finish. The two
idle clients must be submitted and contest, the winner must finish and
be resubmitted, and a further dispatch must reveal the differing turns.
Rejection cannot help. This requires all $2(n-3)+7$ commands even if
some are reordered.

For $2n-1$ use $n-4$ forced waiters and three idle clients with exactly
one issue remaining each. The first idle client must be skipped to
obtain a nondefault turn. The other two must contend. The skipped client
must be submitted separately after that contest. With the same spent
holder and configuration probe this needs $2(n-4)+7$ commands.
These are lower bounds on shortest words, not merely lengths of example
traces.

## Theorem 3 · Overlapping resource requirements

Let $\mathcal F$ be any downward-closed family of feasible simultaneous
holdings containing every singleton. Let $r$ be the largest feasible
cardinality. Keep standard failures. Each dispatch issues **one** grant
to the first waiter $i$ for which adding $i$ to current holdings is
feasible. Advance the pointer only when two or more such waiters compete.
Multiple compatible grants may remain outstanding across dispatches.

Both interfaces have exactly the same equivalence relation. Record every
client field and the normalized turn. Every pair of distinct records has
a separating word of length at most $r+2$.

The cyclic-order proof applies to the feasible subset of waiters.
Completion and fence probe individual holdings and failures. The count
test with standard reports still takes three commands. To test a queue,
configure the selected client alone, clear at most $r$ holders and
dispatch. To test a turn clear all holders, submit missing live clients
in one mask and dispatch. Every singleton fits. Other probes need at
most two events. Since $r\ge1$ this proves the bound.

**Sharpness for every rank.** Use $r$ disjoint devices and $r+2$ clients.
Clients 0 and 1 each require all devices, with budget two. Each remaining
client has budget one and uses a distinct device. Admit all. Issue and
complete 0 and 1 separately, or submit both, issue 0 on the tie and then
1 solo after completion. Complete 1. The pointers are 0 and 1. Issue all
$r$ remaining clients solo and keep them holding. The configurations
differ only in turn. An admission change destroys the distinction. Both
contenders need every device, so all $r$ blockers must be released before
a differing grant can occur. At least one submission and a dispatch are
also necessary, and suffice. See the [overlap tests](../tests/overlap.rs).

## Theorem 4 · Unbounded completion serials

Even one client with one slot can require unbounded state. Let $h_j$
leave ticket $j$ live after completing its predecessors. A machine must
accept completion $j$ after $h_j$ and reject it after $h_k$ whenever
$k>j$. The single earlier completion input distinguishes the two states.
Thus the first $m$ live alternatives need at least $m$ states, or at
least $\lceil\log_2 m\rceil$ bits in a fixed-width encoding. Arbitrarily
many such alternatives exclude every finite-state implementation.

[Serial.lean](../proofs/Serial.lean) proves this for arbitrary deterministic
machines and exhibits an unbounded counter implementation. The lower bound
does not require testing fabricated future tickets or observing issue serials.
It does require the ability to present arbitrarily old completions.
Bounding message lifetime, relying on a trusted external record or changing
the acceptance rule changes the problem. This theorem concerns the
information crossing a decision boundary. It does not imply that a software
kernel is necessary.

[Reproduction and limits](../results/milestone-8.md) · [Analytic counter](../src/bin/ring_counts.rs) · [Reference implementation](../src/bin/ring_reference.rs)
