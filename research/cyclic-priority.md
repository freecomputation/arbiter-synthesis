# What is original in the cyclic arbitration results?

**Free Computation · Literature review · 1 January 2027**

[Preprint](../paper/cyclic-arbitration.pdf) · [Depth proof](../docs/milestone-8.md) · [Counting proof](../docs/ring-counting.md) · [Search log](cyclic-searches.md) · [Additional corollary](contest-distance.md)

## Finding

We found prior work on the exact measure of separation, a different
$2n+1$ bound for distinguishing states, and the exact algebraic update
used by our counter. We found **no earlier derivation of the sharp
client-count theorem or of the protocol-specific recurrence** in the
sources reviewed. Priority remains open.

The strongest contribution is the characterization of when a client
that has exhausted its lifetime budget can still change a future winner.
It explains the long separating words and determines which configurations
the counter may merge. A second structural contribution identifies every
reachable priority pointer using at most two contested grants.

**Suggested statement for citation**

> For the admission-controlled cyclic arbiter defined here, we derived
> the exact worst-case length of a shortest distinguishing continuation,
> characterized the budget positions that attain it, and gave a recurrence
> for the number of reachable configurations and minimum deterministic
> states for arbitrary positive budgets. We found no prior derivation of
> these protocol-specific results in the literature reviewed.

The evidence does not justify claiming the first separating-sequence
theorem, the first $2n+1$ bound, a new counting algebra, a new arbitration
primitive, or a universal law of operating systems.

## 1. What would count as the same theorem?

Fix $n$ clients numbered $0$ through $n-1$, with finite positive lifetime
issue limits $\mathbf{x}$. Let $s,t$ range over reachable configurations
and let $\rho_s(w)$ be the sequence of replies to continuation $w$.
Write $s\sim t$ if all their future reply sequences agree. For one fixed
interface and failure rule, put

$$
d(\mathbf{x}) =
\max_{s\not\sim t}
\min\{\,|w| : \rho_s(w)\ne\rho_t(w)\,\}.
$$

The word can depend on the pair. Each command costs one, even a
submission of many clients. The comparison includes rejected commands.
The [full model](../docs/milestone-8.md#model) fixes which replies are
visible. In particular, compact replies reveal acceptance and the
winner, while hiding rejection reasons and grant serials.

On one exclusive device, a change of admission resets priority to zero.
Reasserting an identical mask preserves priority. Only a contested grant
advances it, to the successor of the winner. Losers remain queued. A live
ticket survives revocation. Budgets never refill. In the base model there
are no failure reports. The holder-only variant accepts reports concerning
a healthy holder. Standard reports also accept a healthy admitted client.

For compact replies in either the base or holder-only version, the result
for every $n\ge 3$ is

$$
\max_{\mathbf{x}\in\mathbb{Z}_{>0}^n}d(\mathbf{x})=2n+1.
$$

At fixed budgets the following alternatives are exhaustive.

| Condition, indices starting at zero | Exact $d(\mathbf{x})$ |
| --- | ---: |
| $x_{n-3}\ge 2$ or $x_{n-2}\ge 2$ | $2n+1$ |
| Neither, with $n\ge 4$ | $2n-1$ |
| $n=3$ and only client 2 has a limit above one | 5 |
| $n=3$ and all limits are one | 3 |

With standard reports the depth is exactly three for every $n\ge3$.
For example, moving the sole second issue from client 0 to client 2
changes base compact depth from seven to five. The multiset of budgets
has stayed the same. [Three-client data](../results/ring.csv)

### Where the number comes from

Two histories may disagree only about admission of a spent holder.
The difference matters when an experiment can both establish a
nondefault turn and reassert one history's mask. One path then preserves
the turn and the other resets. A later dispatch can expose the difference.

At the default turn, look at admitted clients with remaining budget in
increasing order. A leading run of queued clients on their last issue is
forced. After this run, a nondefault turn can be created exactly when at
least three clients remain or two remain and the first can issue twice.
In the latter case that first client can win, stay live and contest again.
With at least three and a first client on its last issue, it is idle
after any common holding has been cleared. The next two can contest
without it.

The longest witness needs an initial release, issue and completion of
each of $n-3$ forced waiters, then six commands to prepare a contest,
issue, configure, complete, resubmit and dispatch. This gives
$1+2(n-3)+6$. The upper bound relies on the classification of **all**
other differences. The lower bound relies on proving that the expensive
pair has no shorter experiment. A trace alone proves only that its
length suffices for that pair. [Both directions](../docs/milestone-8.md#theorem-2--exact-longest-shortest-separation)

## 2. Earlier results on distinguishing words and arbitration

| Source and location | What overlaps | Why it does not settle the client theorem |
| --- | --- | --- |
| [Moore (1956), *Gedanken-Experiments on Sequential Machines*, Theorems 6–7](https://www.cs.cmu.edu/~cdm/resources/Moore1956-gedanken-experiments.pdf#page=18) | Distinguishing states by experiments and bounds in machine size. | Different output convention and parameter. The comparison of two machines also differs from a pair in one reachable graph. |
| [Smetsers, Moerman and Jansen (2016), pp. 185–186](https://joshuamoerman.nl/docs/16lata-minimal-separating-sequences.pdf#page=6) | Shortest separating sequences for all inequivalent Mealy state pairs. The usual upper bound is $N-1$ for $N$ states. | The compact base quotient for $(2,1,1)$ has 275 states. This gives at most 274 commands. Its exact depth is seven. |
| [Kruger, Garhewal and Vaandrager (2023), p. 166](https://proceedings.mlr.press/v217/kruger23a/kruger23a.pdf#page=10) | **Exact match for the metric.** They call the maximum of the pairwise shortest separating lengths MS3 and evaluate it for benchmarks. | This names the quantity for a fixed machine. An exact formula for this family still needs a proof. |
| [Hierons and Merayo (2009), Definition 8 and Proposition 8, manuscript pp. 12–13](https://bura.brunel.ac.uk/bitstream/2438/4088/1/Fulltext.pdf#page=12) · [Journal record](https://bura.brunel.ac.uk/handle/2438/4088) | **Exact match for the expression.** A minimal probabilistic FSM with $N$ states has a characterization set of at most $N-1$ words, each of length at most $2N+1$. | Distinction uses response probabilities. $N$ counts machine states. The proposition supplies an upper bound and makes no matching sharpness claim in clients. |
| [Vaccari and Backhouse (1997), section 2](https://pure.tue.nl/ws/files/1412095/9714859.pdf#page=4) and [Ruf et al. (2003), section 5](https://citeseerx.ist.psu.edu/document?doi=928fadc45d802f60f9fee5da59e806a2adc1fe12&repid=rep1&type=pdf#page=8) | Linear bounds near $2n$ in round-robin arbitration, including a $2n-1$ interval in the latter. | They study acknowledgement of a persistent request along an execution. Here an experiment separates two possible histories. |
| [Tentrup, Weinert and Zimmermann (2016), pp. 307–309](https://arxiv.org/pdf/1511.09450#page=8) | Synthesis experiments relate controller size to bounds on responding to requests. | A choice of winning strategies for a temporal specification differs from preserving every reply of a fully prescribed protocol. |
| [Dave and Kumawat (2015), p. 112](https://www.ijerm.com/download_data/IJERM0203065.pdf#page=4) and [US8521933B2, description](https://patents.google.com/patent/US8521933B2/en) | Contention-only priority changes in a router and a mask/reset-mask design, respectively. | The former gives a two-contender rule. The latter widens a mask when it allows no requesters. Neither supplies the spent-admission criterion. |

A generic deterministic example shows why a formula alone is poor evidence
of priority. Take $2n+2$ states numbered $0,\ldots,2n+1$. Start at the
largest. A single input reports whether the state is zero, then decreases
a positive state by one. From $i<j$ the first difference is at step
$i+1$. Thus this example also has exact MS3 equal to $2n+1$. Here $n$
is just a reparameterization of the state count. This illustration is
included solely to compare the parameters.

## 3. Which part of the recurrence has a precedent?

The [counter](../src/bin/ring_counts.rs) has three distinct ingredients.

### Arithmetic — an exact earlier match

[Eisner (2001), section 3, pp. 3–4](https://www.cs.jhu.edu/~jason/papers/eisner.fsmnlp01.pdf#page=3)
defines the expectation semiring with componentwise addition and product

$$
(p,v)\otimes(q,w)=(pq,pw+vq).
$$

A local weight $m$ and additive increment $e$ give the pair $(m,me)$.
Let $z$ count partial records and $u$ sum their scores. Substitution gives

$$
(z,u)\otimes(m,me)=(zm,zme+um)=(mz,m(u+ez)).
$$

This is exactly the update in [the counting proof](../docs/ring-counting.md)
and `Weight::extend`. Use nonnegative integer weights and two score
coordinates to update raw pointers and distinct turns simultaneously.
No normalization to probabilities is needed. Eisner expressly permits
other underlying semirings. This establishes a precedent **by 2001**,
without assigning first invention to that paper.

### Finite-state counting — established methods

[Droste and Gastin (2005), Theorem 3.5](https://lsv.ens-paris-saclay.fr/Publis/PAPERS/PDF/icalp05dg-final.pdf)
give a general weighted-logic characterization of recognizable series.
[Zanarini (2010), section 3.3.1](https://publications.polymtl.ca/299/1/2010_AlessandroZanarini.pdf#page=79)
counts solutions by paths through successive layers of a finite automaton.
[Filiot and Reynier (2016), section 4.2, Theorem 4.4 and discussion](https://pageperso.lis-lab.fr/~pierre-alain.reynier/publis/siglog16.pdf#page=10)
describe finite right lookahead and unambiguous projection. In our scan
each suffix summary is uniquely determined from the empty suffix by
taking the union with the next client's bits. Guessing then validating
the summaries allows one forward scan.

The boundary with established theory can be seen directly. Once the
protocol predicates below have been reduced to finite flags, encode
each client's local status and counter bucket by a letter $\sigma$.
Include an end flag for the last position. Absorb the two score
coordinates into a fixed-size vector of counts and totals. Every
resulting output is a linear combination of products of the form

$$
a^\mathsf{T}
\left[\prod_{i=0}^{n-1}
\left(\sum_{\sigma}m_i(\sigma)M_{\sigma}\right)\right]b .
$$

Here $m_i$ counts concrete local choices in a bucket. The fixed matrices
route the flags, add the increments and reject inconsistent suffix
guesses. The boundary vectors select initial and accepting flags. Use
separate passes for a free device and for a single holder. The size of
the matrices is independent of the budgets and the number of clients.

Consequently the $O(n)$ **arithmetic** bound and piecewise degree at most
one per budget follow once the flags and buckets have been justified.
Each budget enters only one factor. On each of the ranges $1$, $2$ and
$\ge3$, the bucket multiplicities are affine, allowing zero multiplicity
for an empty interior. The bit cost of an operation grows with the counts.
We claim no invention of this technique or a linear bit-time algorithm.

### Reachability and the quotient — the candidate contribution

The substantive step is proving **which records and turns to count**.
Three precedents for arbitration help locate that step.

- [Ouaiss and Vemuri (2000), sections 4–4.1](https://past.date-conference.com/proceedings-archive/2000/DATE00/PDFFILES/08A_2.PDF#page=4)
  give $2N$ implementation states, one holding and one free-priority
  state per task, and a separate $N-1$ bound on intervening tasks.
- [Drechsler and Große (2002), section 4, Table 1](https://hets.dfki.de/doc/work/dsd2002_reach_systemc.pdf#page=4)
  compute exact reachable-state counts for a scalable bus arbiter of
  two through eleven cells, from 8 to 22,528 states. Their BDD analysis
  concerns a different circuit and omits a quotient by our reply rules.
- [Tsiskaridze et al. (2018), sections 2–4](https://sites.cs.ucsb.edu/~sherwood/pubs/ATVA-18-arbiter.pdf)
  study what arbiter observations disclose using symbolic execution
  and bounded model counts. These counts concern trace possibilities.
  Here two histories merge precisely when **every** future command
  sequence gives identical replies.

The protocol-specific argument consists of four parts.

1. **Default records.** Every locally legal combination with at most one
   holder is reachable at pointer zero by solo work. Let $D$ count these
   records. The product and sum over possible holders are elementary.
2. **Other pointers.** A last contested winner $w$ needs a loser. Its
   position, the fate of the losing request and any issue reserved for
   the final holder decide if one contest suffices or an earlier contest
   can set the needed priority. The proof gives necessary and sufficient
   conditions and realizes every reachable state with at most two
   contests. Let $R$ sum the number of reachable nonzero pointers.
3. **Distinct turns.** A live client is admitted with remaining budget.
   Each gap between consecutive live clients in increasing order adds
   one nondefault turn if at least one valid winner lies in the gap,
   including its left endpoint and excluding its right. Sum these
   indicators to obtain $T$. Counting every possible winner or every
   possible loser as a separate turn overcounts the states.
4. **Compact observations.** Use the forced-prefix criterion to decide
   when spent admissions can be erased at the default turn. Let $C$ count
   the resulting distinct default records. Nondefault turns retain
   the whole admission mask.

| Count for one budget vector | Exact total |
| --- | ---: |
| Reachable raw configurations | $D+R$ |
| Detailed classes for any rule, or compact classes for standard reports | $D+T$ |
| Compact classes with absent or holder-only reports | $C+T$ |

For three unit budgets with standard reports the proof gives
$D=784$, $R=80$ and $T=4$. The [independent graph](../results/ring.csv)
has 864 configurations and 788 classes. The difference is already
visible with three clients. We found no source providing this combination
of predicates, a directly equivalent computation, or a more general
theorem that supplies them by substitution.

## 4. Evidence and limits

**Search scope.** The [query log](cyclic-searches.md) records searches
for the formulas, mathematical equivalents, controller models and
numerical signatures. We checked automata testing and learning, symbolic
reachability, synthesis, scheduling, hardware arbitration, weighted
automata, academic manuscripts and selected published patents. Most
searches were in English. The few additional language searches give
limited coverage. This review is neither exhaustive nor a legal opinion.
Unindexed reports, inaccessible full texts, differently formulated
results and unpublished work remain possible.

**Numerical check.** We searched the [OEIS compact export](https://oeis.org/stripped.gz)
from The OEIS Foundation Inc., header dated 1 January 2027 at 05:17 UTC.
Its compressed SHA-256 was
`7fe37444e812ae5d9c15b498d8f0d6a57f401b158bfe905b1da1edd5d9a24f69`.
For common budgets 1, 2 and 3 we varied the number of clients from 1 to 8.
For fixed sizes 3, 4 and 5 we varied the common budget from 1 to 8.
We included three failure rules and three outputs in each case.
The 54 series produced 216 consecutive five-term windows, 192 distinct.
**Zero of 403,400 entries** contained one of those exact windows.
The [script](cyclic-oeis.sh) checks delimiters and a positive control.
The export changes over time.

~~~sh
sh research/cyclic-oeis.sh /path/to/stripped.gz
~~~

This is weak corroboration. It misses transforms, other offsets outside
the tested windows, short entries and unlisted sequences. It says
nothing about the priority of the odd-number formula.

**Project evidence.** The repository records the
[counter and tests](https://github.com/freecomputation/arbiter-synthesis/commit/bc3ddcbffa16d1085270ad179d95dead361d42a1),
[written proofs](https://github.com/freecomputation/arbiter-synthesis/commit/cdff19ac01ac7d4d2fcbc79e0e1ff8acaa458db1)
and [preprint](https://github.com/freecomputation/arbiter-synthesis/commit/b43b2dda3a5bfc44ebf3e7955253e61a5c03a92a)
on 31 December 2026 in US Central time, 1 January 2027 UTC. These
dates identify project versions. They cannot establish who was first.

We reran the ten relevant Rust tests, including the [63-graph comparison](../results/milestone-8.md)
covering 441,424 configurations, and checked all three Lean files.
[Lean's scope](../proofs/README.md) covers selected lemmas. The complete
general results depend on the written proofs. The
[separate sharpness check](contest-distance.md) studies a different
quantity, the cost of **reaching** a class measured in contested grants.
The preprint remains subject to independent peer review.
