# Memory after authority expires

**Free Computation · 1 January 2027** · [Paper and proofs](../paper/retention.pdf) · [LaTeX](../paper/retention.tex) · [Checks](../research/check-retention.sh)

A client has used its last permission. It will never receive another
grant under that permission. Can we discard its old admission status?

Sometimes one more command reveals the difference. Sometimes it can
never matter again. In between, a sequence of seemingly identical
replies can end with different behavior. We study how much information
must survive and the length of a shortest test that reveals why.

## General criterion

Fix the commands and exactly what the observer sees. Two reachable
histories can share a state in a deterministic implementation exactly
when **every common continuation produces the same visible replies**.
One distinguishing continuation precludes a merge. Conversely identical
future behavior gives equal immediate replies and equivalent successors,
so the equivalence classes themselves implement the protocol.

At a fixed control context, suppose the possible records of exhausted
permissions give $N$ distinct future behaviors. The controller needs
at least $N$ distinguishable states there. It can identify the behavior
with $\lceil\log_2 N\rceil$ bits when the context is known. It need
not store literal permission flags. Four old bits whose only effect is
their joint parity require just one bit of information.

This criterion is classical. The [paper, Theorem 1](../paper/retention.pdf)
also constructs a deterministic system realizing **any finite sequence
of increasingly fine partitions** of the old records, starting with a
single block. Even one expired right can have an arbitrarily delayed
observable effect when there are no constraints on the controller.

## A sharp bound with no scheduling rule

A state before the first probe consists of one of $q$ control contexts
and a set of $k$ possible record bits. All of the underlying rights
are spent. Ordinary commands produce replies and choose the next
context independently of the record. They may examine it to decide
which bits to delete, but cannot set a cleared bit.

At a given context, a **probe** can act on the old record. Let $D$
bound the shortest distinguishing length starting with a probe for
every pair for which such a test exists. This includes the probe
and any necessary follow-up. Testing for an empty record and replying
immediately has $D=1$. A comparison that acknowledges immediately and
shows its result on the next read has $D=2$.

**Theorem 2.** For $q,k,D\ge1$, the largest possible finite length of
a shortest distinguishing continuation for a pair in one context is

$$
D+q(2k-1)-1.
$$

**Upper bound.** Consider a shortest test. Before its first probe,
the two records must stay different. Their combined number of set bits
lies between 1 and $2k-1$, since a sum of zero or $2k$ would make them
identical. Any actual deletion reduces this sum. At any one sum, both
records are fixed. A repeated context would repeat the entire pair of
states and let us remove a loop. This gives at most $q(2k-1)$ positions
including both endpoints, hence one fewer ordinary commands. Add $D$.

**Attainment.** Give the empty set level 0. An interval of length $i$
in $\{1,\ldots,k\}$ has level $2i-1$ for an odd first index or $2i$
for an even first index. Command $a_j$ replaces intervals at level at
least $j+2$ by their leftmost subinterval of level $j$. Other records
stay fixed. Shorter intervals can start at either parity. Only $a_{i-1}$
makes progress on consecutive levels $i,i+1$ for $i\ge1$. It yields
levels $i,i-1$. Every alternative either waits or makes the levels
identical forever. The top two levels therefore require $2k-2$ effective
updates before an emptiness probe. With $q$ contexts, allow updates
and probes only in the final context of a cycle, advancing one context
per ordinary command. Starting at context zero adds $q-1$ steps to the
first visit and costs $q$ steps per update. The delay is exactly the
upper bound. The cycle controls the experiment. There are no clients,
grants or scheduling choices in this construction.

This bounds a shortest experiment, with no deadline for erasing a
permission. A controller can wait indefinitely before a probe arrives.

## Why the assumptions matter

For four bits, three contexts and a two-command local test the maximum
finite length changes with the permitted operations.

| Update and observation rules | Sharp length | Example |
| --- | ---: | ---: |
| Copy or clear each coordinate in place, fully testable projections | $D+q-1$ | 4 |
| Affine updates and fully testable affine signals | $D+qk-1$ | 13 |
| Conditional deletion and arbitrary probes | $D+q(2k-1)-1$ | 22 |
| Arbitrary record updates and probes | $D+q(2^k-1)-1$ | 46 |

The rows change both the update and observation assumptions.
Section 5 states the signal conditions precisely. In particular,
a test against only one fixed mask generally does not reveal every
difference in the mask. For complete affine signals, stack all linear
parts observable within a horizon into a matrix. On the full cube
the rank is exactly the number of bits of conditional information
required at that horizon.

## Returning to the arbiter

[Theorem 3](../paper/retention.pdf) gives the shortest length for each
pair in the compact base and holder-only protocols that agrees except
for different healthy spent admissions and possibly raw pointers with
the same turn. At a default turn with enough live clients after the
forced prefix, the exact length is $H+2p+5+S$. Here $H$ indicates
an existing holder, $p$ counts forced waiters and $S$ indicates fewer
than two queued clients in the remaining list. The hardest example
has $H=S=1$ and $p=n-3$, recovering $2n+1$.

## Attribution

The strongest candidate for a contribution beyond arbitration is the
**exact deletion bound with its matching interval construction**.
The ring's pair formula is a separate, narrower result. The underlying
ideas have direct precedents.

- [Rushby (1992), equation (3.3)](https://www.csl.sri.com/~rushby/papers/csl-92-2-long.pdf#page=26)
  compares future observer outputs under every suffix.
  [Del Tedesco and Sands, Definition 2.5](https://arxiv.org/pdf/0910.4056#page=5)
  formalize information erasure through future traces.
- [Benedikt, Ley and Puppis](https://www.cs.ox.ac.uk/files/3922/amw-main.pdf)
  study minimal memory for data languages.
  [Praveen (2020), Definition 4](https://doi.org/10.4230/LIPIcs.FSTTCS.2020.55)
  asks whether changing an earlier value affects a later transformation.
- [Smetsers, Moerman and Jansen (2016)](https://joshuamoerman.nl/docs/16lata-minimal-separating-sequences.pdf)
  address shortest separating words.
  [Kiefer et al. (2013), Proposition 3.1](https://lmcs.episciences.org/908/pdf#page=5)
  give the dimension bound used in the affine and unrestricted rows.
- [Masopust and Krötzsch (2021), proof of Theorem 3.3](https://lmcs.episciences.org/7475/pdf)
  shorten common words for partially ordered automata by keeping
  positions at which some component moves. The same idea underlies the
  upper bound here. Our distinct-pair restriction excludes both extreme
  sums, and the shared context can cycle at a fixed sum. The construction
  proves that the resulting bound cannot be reduced.

We searched for equivalent results in work on distinguishing words,
partial orders, weakly acyclic automata, data and register automata,
erasure, observability and weighted automata. We did not locate the
same sharp deletion result. This is a preprint. Priority and independent
peer review remain open.

## Reproduce

~~~sh
sh research/check-retention.sh
for file in proofs/*.lean
do
    lean -DwarningAsError=true "$file"
done
~~~

The [finite tests](../research/retention.rs) compare complete Mealy
refinement against an independent distance calculation. They include
[240 extremal instances](../research/retention.csv), all 8,192 specified
two-bit cases, 4,096 affine systems with unequal delays, all 154
three-step partition chains on four records and a restricted-probe
counterexample. The [ring test](../research/ring-exposure.rs) also uses
reverse graph search. In [42 graphs](../research/ring-exposure.csv) it
checked 573,741 eligible unordered pairs. Of these, 543,987 were
inseparable, 21,568 separated from default and 8,186 from nondefault.

[Lean](../proofs/) verifies the general first-departure argument and
the combinatorial bound on positions. The complete constructions,
specializations and connection to the command models are written proofs.
