# Counting an arbitrary ring of clients

[Milestone 8](milestone-8.md) characterizes equivalent histories. Here we
count the histories' reachable records and their equivalence classes
without enumerating the transition graph. The rules work for all positive
integer budgets, including unequal budgets and a single client.

Number the clients from $0$ through $n-1$. The pointer starts at zero,
resets to zero on an admission change and advances to the successor of
the winner on a contested issue. A solo issue leaves it unchanged.
Only the winner takes the exclusive device. A loser stays queued.
We use the base protocol without failure reports, the standard rule
accepting a healthy admitted client or holder, and the holder-only rule.

## Local records and the default pointer

Write $x_i$ for the budget and $c_i$ for the number of issues of client
$i$. A **record** specifies each client's count, access (admitted,
excluded or failed) and work (idle, queued or holding), omitting the
pointer. Write $I$ for the admitted set, $Q$ for the queue and $h$ for
the holder, with $h=\bot$ when free.

For a client with budget $x$, let $N_x$ count nonholder records and $H_x$
count holder records.

| Failure rule | $N_x$ | $H_x$ |
| --- | ---: | ---: |
| None | $3x+2$ | $2x$ |
| Standard | $4x+3$ | $3x$ |
| Holder-only | $4x+2$ | $3x$ |

There are two healthy idle statuses at each count from zero to $x$.
Only an admitted client below its limit can queue. Any holder has a
positive count. A failed idle client may have count zero only under the
standard rule.

**Every locally legal record with at most one holder is reachable with
pointer zero.** Build each nonholder's counter by solo grants. For a
failed nonholder, fail it during its final grant, then complete the grant.
At zero under the standard rule, admit and fail it directly. Prepare any
final holder last, retaining its last operation and failing it if needed.
Configure the desired admission set and queue the required waiters.
No contest is needed. Thus the default pointer contributes

$$
D=\prod_i N_{x_i}+\sum_h H_{x_h}\prod_{i\ne h}N_{x_i}.
$$

The first term has a free device. Each term of the sum selects one holder.

## Which other pointers are reachable?

Fix a record. For $0\le w<n-1$, let $A_w$ mean that raw pointer $w+1$
is reachable. A last contested issue won by $w$ would produce that
pointer. Each such winner requires a loser. The key is to account for
what must happen to that loser before the final holding can exist.

Define $B_v$ to mean $v\in I$ and $c_v>[h=v]$, using brackets for a
zero-or-one indicator. This makes an earlier issue of $v$ available
separately from a possible final holding of $v$.

For the candidate winner $w$, define $L_j(k)$ by requiring $j\in I$
and the condition in the applicable row. Here $k$ is zero or one,
the number of issues of $j$ already reserved for an earlier contest.

| Final holding | Condition for $L_j(k)$ | Reason |
| --- | --- | --- |
| None, or $h=w$ with $c_w>1$ | $j\in Q$ or $c_j>k$ | The loser can wait or issue later. |
| $h=w$ with $c_w=1$ | $j\in Q$ | The winning grant must still occupy the device. |
| $h\ne\bot$ and $h\ne w$ | $c_j>k$ | The loser must issue before or as the last holder. |

**Reachability theorem.** $A_w$ holds exactly when the holder is absent
or admitted, $w\in I$, $c_w>0$, and either of the following holds.

1. Some $j>w$ satisfies $L_j(0)$.
2. Some $j\le v<w$ satisfy $B_v$ and $L_j([j=v])$.

**Necessity.** Take the last contested issue. It was won by $w$ and
admission has stayed unchanged since. Any present holder must therefore
be admitted. Choose any loser $j$. It cannot have been removed from the
queue except by issue. If a different client ends holding, no loser can
have waited continuously through that client's grant. That grant would
have been contested, contrary to the choice of the last contest.
This also applies to losers that are requeued at the end.

If $j>w$, the first alternative follows. If $j<w$, the pointer immediately
before the contest must have been strictly after $j$ and at or before
$w$ in numerical order. Otherwise $j$ would have beaten $w$. A previous
contested winner $v$ in $[j,w)$ must have set that pointer since the last
admission change. It needed an issue distinct from any final holding.
If $v=j$, that earlier issue cannot also drain the later losing request.
These are the second alternative's two tests.

**Sufficiency.** Reserve the issues described below. Build all remaining
counts and failed records by solo operations, finish with a free device,
configure $I$ and start with an empty queue and pointer zero.

- In the first alternative queue just $w,j$. The winner is $w$.
- In the second, queue $v,w$. Issue and complete $v$, leaving $w$
  queued. Enqueue $j$, even if it is $v$ again. From pointer $v+1$ the
  winner is $w$ because $j\le v<w$.

In each construction only $j$ is waiting after the last contest.
When $j$ should stay queued and the final holder is absent or $w$,
retain that queue entry and complete or retain the winning grant as
required. Otherwise complete $w$ and issue $j$ alone. Retain that issue
if $h=j$. In all other cases complete it and make a final solo grant to
$h$ if needed. The second grant to $w$ when $h=w$ is available by the
first row of the table. The tests on $v,j$ ensure that a grant reserved
for an earlier contest is never reused. Finally add any missing waiters.
This realizes the record using **at most two contested grants**.

## Counting distinct responses

For each record let $V$ be the ordered list of admitted clients with
$c_i<x_i$, including any such holder. A pointer chooses the first member
of $V$ encountered cyclically, or none when $V$ is empty. The initial
pointer gives the least member. For consecutive members $a,b$ of $V$
in increasing order, $b$ is an additional possible first member exactly
when some $A_w$ holds for $a\le w<b$. All valid pointers after the last
member wrap to the default.

Sum $R=\sum A_w$ over all records and indices. Let $T$ count intervals
between consecutive members containing at least one valid $w$, summed
over records. Count an interval once even if several pointers witness it.
The [equivalence theorem](milestone-8.md) gives the following totals.

| Quantity | Count |
| --- | ---: |
| Reachable configurations | $D+R$ |
| Detailed response classes, any failure rule | $D+T$ |
| Compact response classes, standard rule | $D+T$ |
| Compact response classes, base or holder-only | $C+T$ |

For $C$, count the default records with **no admitted spent client**
and those with **at least one admitted spent client and an observable
future turn**. Test the latter property by dropping the maximal initial
segment of $V$ consisting of queued clients with just one issue left.
The remaining list must have at least three members, or exactly two with
at least two issues left for the first. Otherwise erasing admission of
every healthy spent client gives the unique representative already counted
in the first group. A nondefault first member is immediately observable,
so the extra term $T$ is the same for compact and detailed responses.

## A constant-width recurrence

The sums can be evaluated in one scan with a bounded number of flags.
Use one pass for a free device and one for a device with exactly one
holder. In the latter pass remember whether a holder has occurred and
whether it is admitted. Discard paths with an incorrect holder count.
For an excluded or failed holder retain only the default contributions.

1. **Earlier losers.** For each of the three rows of the loser table
   keep flags $s,t$ initialized false. Just before client $i$, $s$ says
   some earlier $j$ satisfies $L_j(0)$ under that row. The flag $t$
   says the second alternative already has a pair $j\le v<i$. After
   testing $A_i$ update both from the old flags by
   $t'=t\lor(B_i\land(s\lor L_i(1)))$ and $s'=s\lor L_i(0)$.
2. **Later losers.** Store two suffix bits for the existence of a queued
   client and an admitted positive count. At a boundary they refer to
   the unprocessed suffix. Try all four initial bit pairs. At each step
   require the incoming pair to equal the bitwise union of the current
   client's bits and the outgoing pair. Require zero at the end.
   Backward induction gives exactly one consistent sequence for each
   record. The outgoing pair tests the first alternative by taking its
   union, first bit or second bit according to the table row.
3. **Scores.** At $i\in V$ credit one interval if a previous member
   exists and a valid winner has occurred since that member. Then clear
   the interval flag. Next credit $A_i$ to the raw count and include
   it in the interval flag. This order includes the left endpoint only.
   At $i=n-1$ always use false for $A_i$.
4. **Compact defaults.** Track any admitted spent client. For the
   future-turn test ignore the forced prefix, count the remaining
   members up to three and remember whether the first has at least two
   issues left.

Each flag tuple stores the number of paths and the sums of both scores.
For a local choice with multiplicity $m$ and score increment $e$, a
weight $z$ and score sum $u$ contribute $mz$ and $m(u+ez)$ to the next
tuple. Add contributions from all predecessors.

Counts can be grouped into the distinct singletons among $0,1,x-1,x$
and the remaining range $2,\ldots,x-2$ of multiplicity $\max(0,x-3)$.
All predicates agree within each group. Thus the scan takes $O(n)$
arithmetic operations and a constant number of integer registers. The
integers grow with the answer. This bound does not assume constant bit
cost. On each fixed choice of budget ranges $1$, $2$ or $\ge3$ per
client, every total is a polynomial of degree at most one in each
individual budget. Each path multiplies only one local weight per client.

## Three clients, one issue each

Under standard reports $D=7^3+3\cdot3\cdot7^2=784$. There are 51
records supporting pointer 1 and 29 supporting pointer 2, giving 864
reachable configurations. Only four records admit a nondefault first
member. Client 1 has issued, clients 0 and 2 still have budget, all
are admitted and 2 is queued. Client 0 may also be queued and client 1
may still be holding. Those two choices give $T=4$, hence **788 classes**.
This is already enough to invalidate erasing the turn whenever any
client is spent.
