# Independent updates and the memory needed to distinguish two histories

**Free Computation · 1 January 2027** · [Results](../results/independence.md) · [Rust checker](../research/independence.rs) · [Earlier work on retention](retention.md)

Two histories give the same reply to a test now. Some ordinary commands
can make a later test separate them. How many different futures must the
controller support if several of those commands can run in either order?

**Theorem.** Choose a shortest distinguishing sequence of ordinary
updates before a fixed test, breaking ties by the counts of the commands
as specified below. Every downward-closed set of events in that sequence
gives an edge between two distinguishable states. Those edges form a
forest. With $J(P)$ the family of downward-closed sets of the dependence
order $P$, the number of different future behaviors satisfies

$$
N \ge |J(P)|+1.
$$

The bound is attained for every finite dependence order. Ten updates in a
chain require at least 12 behaviors. Ten mutually independent updates with
distinct labels require at least 1,025. The test follows the updates in
both cases. The difference comes from the orders in which the updates
can be performed.

## Setting and choice of experiment

After preparation, start in either of two reachable states $s,t$. Each
ordinary command is a total deterministic map on the states. It gives a
fixed acknowledgement independent of the state. The observer can end
the experiment with a fixed test $T$ returning a value. A fixed sequence
of follow-up queries with its entire transcript as the value works too.
Write $s u$ for the state after the ordinary word $u$.

Two states have the same behavior here if $T$ agrees after every ordinary
continuation, including the empty word. This is a right congruence.
Count the resulting classes among states reachable from either start by
ordinary commands. A controller preserving more observations must also
preserve these distinctions. The count concerns information available
to the machine, including any readable external state.

Declare an irreflexive symmetric independence relation on labels.
Whenever $a,b$ are independent we require $x a b=x b a$ at all relevant
states. Equality of behavior classes suffices. We impose no requirement
that repeating a command have the same effect as using it once.

Fix the order of the finite alphabet. Among all $u$ with
$T(su)\ne T(tu)$, minimize first the length and then, lexicographically,
the vector of label counts in that fixed order. Choose any minimizer $w$.
If there is no separating word the theorem has no premise. The vector
tie-break differs from ordering the words themselves.

## How each prefix contributes an edge

Let $r=|w|$. The elements of $P$ are the **occurrences** in $w$.
For $i<j$ order occurrence $i$ before $j$ whenever their labels are
dependent, including equal labels. Take the transitive closure.

An order ideal $A$ contains every predecessor of every occurrence it
contains. Both the empty set and the full set count. Let $u_A$ be the
subword on $A$ in original order and $v_A$ the subword on its complement.
Any earlier omitted event passed by an included event must be independent
of it. Swapping such adjacent independent events therefore puts $u_A$
first without changing the action of $w$. In particular,

$$
T(s u_A v_A) \ne T(t u_A v_A).
$$

Draw an undirected edge labelled $A$ between the behavior classes of
$s u_A$ and $t u_A$. This edge cannot be a loop. Retain all edges even
if their endpoints initially appear to coincide with another pair.

**Proof of the forest property.** Order the ideals by size and then
lexicographically by their count vectors $c(A)$. An ideal takes an initial
segment of the occurrences of each label, since equal labels form a chain.
Thus distinct ideals have distinct vectors and the order is total.

For any earlier ideal $B$ the word $u_B v_A$ has length
$r+|B|-|A|$ and count vector $c(w)+c(B)-c(A)$. If $B$ is smaller, this
word is shorter. If the sizes agree, its count vector is lexicographically
smaller. In both cases minimality gives

$$
T(s u_B v_A)=T(t u_B v_A).
$$

Consequently the single continuation $v_A$ followed by $T$ gives equal
outputs along every earlier edge and unequal outputs across edge $A$.
If a path of earlier edges joined its endpoints, equality along the path
would contradict this difference. Adding each edge therefore joins two
different components. This rules out cycles and parallel edges.

A forest with $m$ edges has at least $m+1$ vertices. Here $m=|J(P)|$.
The argument only counts the endpoints reached by this experiment.
Equality in the bound forces the graph on all $N$ classes to be a tree.

## Sharpness for every order

Take any finite poset. Give each event its own label, declaring exactly
the incomparable events independent. Choose a linear extension as $w$.
The dependence order of $w$ is the given poset.

Use one state for every ideal and one additional dead state. From an
ideal, a label adds its event if absent and all predecessors have been
added. Any other update enters the dead state, which then absorbs all
updates. The test returns one exactly at the full ideal. Preparation
selects the empty ideal or the dead state. This construction also works
with no events.

Two incomparable events commute. Adding either cannot supply a missing
predecessor of the other. If either is unavailable, both orders fail.
Otherwise both orders add the same two events. From the empty ideal a
test can differ from the dead state's reply exactly after a linear
extension of the full poset. Every such word uses each label once.
The tie-break therefore retains the desired order.

Every ideal is reachable by a linear extension of its members. From a
given ideal, append a linear extension of exactly the missing events.
Only that ideal can reach the full ideal this way. A different state
has an extra event that the continuation tries to repeat, or is missing
an event it will never receive, or is already dead. All $|J(P)|+1$
states thus have different futures. The edges in this example form a
star centered on the dead state.

## Width and memory

The width $b$ of $P$ is the maximum number of mutually incomparable
events. Each ideal is determined by its maximal elements, an antichain.
Conversely each antichain generates its own ideal by taking all
predecessors. All $2^b$ subsets of a largest antichain are antichains.
The $r-b$ singleton sets outside it supply further ones. Thus

$$
N \ge 2^b+r-b+1.
$$

This is tight for every feasible $r,b$. Put a chain of length $r-b$
below an antichain of size $b$. Any antichain meeting the chain is a
singleton, so the count above is exact. Use the preceding construction.
For fixed-width storage, $N$ different behaviors require at least
$\lceil\log_2 N\rceil$ bits. The sharp ten-event examples therefore
require four bits in the chain case and eleven in the independent case.

If all distinct labels commute, the dependence order consists of one
chain per label with multiplicity $m_a$. The exact ideal count is
$\prod_a(m_a+1)$. When these operators also satisfy $a^2=a$, a shortest
word uses each label at most once, since repeats can be brought together
and collapsed. Hence $N\ge 2^r+1$ and
$r\le\lfloor\log_2(N-1)\rfloor$. This counts the ordinary commands
before the fixed test.

A model of spent authority attains the last bound. Start with $r$
outstanding records, or the same records and one permanent marker.
Each command clears one specified record. The only test asks whether
the set is empty. Neither history can grant new work. The first returns
empty only after all $r$ clears. For any two distinct subsets, choose
one omitting an element of the other. Clear just its members and test.
All marked histories always reply nonempty and form one more class.
A chain or a set of concurrent events in a system log alone does not
establish this bound. It takes the stated independence, observer and
minimality conditions.

## Why the tie-break matters

Use states $(i,p)$ with $0\le i\le5$ and $p$ a bit. Both commands
decrease $i$ by one down to zero. Command $a$ preserves $p$ and
command $b$ flips it, even at zero. They commute. The test reports
zero while $i>0$ and $1+p$ when $i=0$.

Compare $(5,0)$ with $(5,1)$. Every word of length five separates them
when followed by the test. Shorter words fail. All twelve states are
reachable from the pair, and all differ in behavior. Applying $a$ as
many times as the smaller countdown exposes unequal countdowns or,
for equal countdowns, unequal bits.

The word `aabbb` has two chains of lengths two and three, hence twelve
ideals. It would demand thirteen classes if the theorem allowed an
arbitrary shortest word. With the count of $a$ first, the prescribed
minimizer is `bbbbb`. It has six ideals. The [checker](../research/independence.rs)
detects a cycle for the first choice and verifies a forest for the second.

## Relation to earlier work

- [Kruger, Garhewal and Vaandrager (2023), p. 166](https://proceedings.mlr.press/v217/kruger23a/kruger23a.pdf#page=10)
  study the maximum of pairwise shortest separating lengths for finite
  machines. Here we examine the dependence order of a particular test.
- [Shahbazyan and Shoukourian (2009), Statement 1](https://csit.am/2009/proceedings/1AAL/18.pdf)
  give the trace prefix graph and the correspondence between maximal
  paths and representative words. [Work on counting trace prefixes](https://pmc.ncbi.nlm.nih.gov/articles/PMC7309491/)
  describes earlier applications. The construction attaining the bound
  uses this established prefix graph with a dead state.
- [Droste and Gastin (1997)](https://lsv.ens-paris-saclay.fr/Publis/PAPERS/PDF/Icalp97dg.pdf)
  study recognizable series over partially commuting variables.
  [Arvind and coauthors (2021), pp. 6–8](https://cabhranil.bitbucket.io/publications/papers/equiv_k_tape_automata.pdf#page=6)
  study weighted paths grouped by trace. The assumption here is that the
  specified transition maps themselves commute on independent letters.
- The proof also admits a [Hankel matrix formulation](https://www.cs.ox.ac.uk/people/james.worrell/MA-learning.pdf).
  For each edge take the vector difference of the two endpoint basis
  vectors. For column $A$ use the indicator that the continuation $v_A$
  and test give the output at the first endpoint of $A$. Pairing rows
  with columns gives a triangular matrix with unit diagonal in the order
  proved above. The rows are independent in the zero-sum subspace of
  dimension $N-1$.

The specific candidate contribution is the forest forced by a pair of
histories in an arbitrary controller satisfying the hypotheses, together
with the sharp ideal and width bounds. We found no exact statement in
the sources reviewed. This is a research note. Priority and independent
peer review remain open.
