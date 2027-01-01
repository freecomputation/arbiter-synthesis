# When are two contested grants necessary?

**Free Computation · 1 January 2027** · [Literature review](cyclic-priority.md) · [Counting proof](../docs/ring-counting.md) · [Experiment](contest-distance.csv)

This is an additional corollary derived while checking the counting
argument. It was not stated in the December preprint. We make no claim
of historical priority for it.

## Statement

Start in the initial state of the [single-device model](../docs/milestone-8.md#model).
Charge one for a grant made with two or more waiters and zero for every
other command. A state's cost is the minimum total charge over histories
reaching it. A response class costs the minimum over its member states.
The separation theorem instead counts all commands in a continuation
that distinguishes a pair.

For all positive lifetime limits $x_0,\ldots,x_{n-1}$, **every cost is
at most two**. The following conditions are exact for each of the three
failure rules and either reply interface.

| Clients | Some raw state costs two | Some response class costs two |
| ---: | --- | --- |
| 1 or 2 | Never | Never |
| 3 | $x_0\ge2$ | $x_0\ge2$ and $x_1\ge2$ |
| 4 | Always | $x_0\ge2$ or $x_2\ge2$ |
| 5 or more | Always | Always |

For instance, with four unit budgets a base arbiter has 14 raw states
that require two contested grants. Every response class can be reached
with at most one. With five unit budgets, ten classes require two under
each rule and each interface.

## Proof

Use the [last-contest characterization](../docs/ring-counting.md#which-other-pointers-are-reachable)
and the [response equivalence theorem](../docs/milestone-8.md).
A record omits the raw pointer but retains access, work and counts. A
live client is admitted with budget left. The turn is the first live
client from the pointer in cyclic order. At a nondefault turn all fields
of the record survive in both interfaces. At a default turn the same
record with pointer zero has the same replies.

Every locally legal record is realizable at pointer zero by solo
work. Every other reachable pointer is realized by one or two contested
grants in the construction of the counting proof. Thus cost never
exceeds two.

**Raw states.** We claim that some state costs two exactly when there
are indices $0\le j\le v<w<n-1$ with $x_v\ge2$ if $j=v$.
For necessity, a cost-two state has nonzero pointer $w+1$.
The one-contest construction with a later loser is impossible.
Consequently the second alternative of the characterization gives a
loser $j$ and earlier winner $v$ in this order. If $j=v$, client $v$
must issue and then be able to queue again. This requires $x_v\ge2$.

For sufficiency, admit everyone. Queue $v,w$, dispatch and complete
$v$, queue $j$, then dispatch $w$ and leave it holding. This works even
for $j=v$ by the extra issue limit. Client $j$ is the only waiter.
The raw pointer is $w+1$. A history with one contest would have to
grant $w$ from pointer zero, against a later loser. No later client has
issued or remains queued. Removing that loser by changing admission
would reset priority. The target therefore costs two.

**Response classes.** We claim that some class costs two exactly when
there are indices

$$
0\le j\le v<k\le w<b<n,\qquad
j=v\ \Longrightarrow\ x_v\ge2,\qquad
k=w\ \Longrightarrow\ x_w\ge2 .
$$

For necessity, take a representative of a cost-two class. Its turn $b$
is nondefault, so it comes from some $w+1\le b$ and the full record is
retained. Use the raw argument to obtain $j,v,w$. In the notation of
the counting proof, $B_v$ holds. Client $v$ is admitted and has issued
at least once apart from any final holding by $v$. Client $w$ is also
admitted with a positive count.

The same record is reachable at pointer $v+1$ with just one contest.
To see this, use $v$ as the last winner and $w$ as the later loser.
If $v$ is the final holder it has count at least two. The exceptional
row requiring a queued loser therefore cannot apply. In both other
rows the positive count of $w$ suffices. If there were no live client
in $(v,w]$, this one-contest realization would give the same turn $b$
and hence the same class. Some live $k$ in that interval is necessary.
When $k=w$, its positive count and remaining budget force $x_w\ge2$.

For sufficiency, use the same construction as for raw states. The
stipulated $k$ is live, since it either never issued or is the repeatable
holder $w$. Client $w+1$ exists, is untouched and is live. The turn is
therefore $w+1$ and is nondefault. Any representative of this class must
have exactly this record and turn. A pointer giving that turn must come
from a winner in $[k,w]$, since a live $k$ blocks every earlier starting
point. Only $w$ in this interval has issued. Thus every representative
has raw pointer $w+1$ and the raw lower bound applies.

**Reading off the table.** Raw states need at least three slots counting
the successor of $w$. At three slots $j=v=0$ is forced. At four or
more use $j=0,v=1,w=2$. For classes there are five roles
$j,v,k,w,b$. At three slots both allowed equalities are forced. At
four, compressing just the first pair uses a repeatable client 0,
and compressing just the second uses a repeatable client 2. If both
pairs coincide internally, then $v=0$ or $w=2$ because $v<w<b<4$.
At five or more all roles can be distinct. This proves the table.

## Independent finite check

The [Rust check](contest-distance.rs) uses the graph and partition
procedure from [the finite oracle](../src/bin/ring_reference.rs).
It computes distances by 0–1 breadth-first search, charging only
successful grants made with multiple waiters. It takes the minimum
distance in each computed class before testing the table. Neither the
pointer predicate nor the analytic counter is used to compute distances.

The [93 rows](contest-distance.csv) cover every vector with entries 1
or 2 through four clients, plus five unit budgets, with three failure
rules each. All tests passed over 977,345 states and 64,725,452 transitions
in aggregate. There is overlap with the preprint's suite. These totals
must not be added to its totals.

Run from the repository root. The temporary copy allows the test to
use the oracle's private structs without changing the archived program.

~~~sh
set -eu
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
cat src/bin/ring_reference.rs research/contest-distance.rs > "$out/checked.rs"
rustc --edition=2021 --test -O -C overflow-checks=yes "$out/checked.rs" -o "$out/checked"
"$out/checked" --exact contested_grants_to_reach_states_and_classes --nocapture > "$out/log"
grep -E '^(budgets,mode,|[12]+,(none|standard|holder),)' "$out/log" > "$out/actual.csv"
cmp research/contest-distance.csv "$out/actual.csv"
~~~
