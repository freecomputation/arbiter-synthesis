# What is original in this result?

**Free Computation · 31 December 2026**

The [preprint](../paper/minimum-state.pdf) gives a candidate research
contribution in the state complexity of a specific family of arbitration
protocols. The [original review](archive/arbiter-synthesis-prior-art.md)
records a broader search across computing fields, systems, hardware,
standards and public patents. Its snapshot predates the unequal-budget
analysis. The following comparison incorporates that extension.

## Claims and evidence

| Claim | Earlier work | Assessment |
| --- | --- | --- |
| The minimum deterministic state count equals the number of distinguishable histories. | [Kalman, section 3](https://ntrs.nasa.gov/citations/19700032148), [Howar, section 2.1](https://doi.org/10.17877/DE290R-4817) | Established. We apply this criterion to a fully specified command language. |
| A variable can be discarded when it can never affect behavior again. | [Garavel and Serwe, 2006](https://doi.org/10.1016/j.tcs.2005.09.064) | Established. Showing that every surviving difference is observable requires a separate proof. |
| Tight service under full demand is related to a minimum cover. | [Zhou, 2009](https://doi.org/10.1016/j.disopt.2008.10.001), [Gąsieniec, Smith and Wild, Proposition 13](https://doi.org/10.4230/LIPIcs.FUN.2024.15), [Mendoza-Cadena et al., 2026](https://arxiv.org/abs/2602.11826v2) | Close precedents. The online and idle-retention results are short extensions under stated hypotheses. |
| The ability to start new work and the ability to finish old work can diverge. | [Herder, section 3.3.2](https://www.minix3.org/theses/herder_phd_thesis.pdf#page=67), [Goossens et al., section 6](https://doi.org/10.1109/CODES-ISSS.2013.6658989), [RFC 8881, section 13.11](https://www.rfc-editor.org/rfc/rfc8881.html#section-13.11) | Established systems problem. RFC 8881 supersedes RFC 5661 cited in the original review. |
| An arbiter can be synthesized in hardware. | [Bloem et al., 2007](https://doi.org/10.1109/DATE.2007.364456), [Cheng et al., 2019](https://doi.org/10.1145/3289602.3293899) | Established. The archived controller implements one particular bounded instance. |

## The narrower finding

The [proof](../docs/minimum-state.md) gives necessary **and** sufficient
conditions for merging histories with two independent budgets. It counts
all reachable and distinguishable configurations, and derives the maximum
length of a shortest separating input. It predicts the effect of changing
the eligibility rule for failure reports while keeping completion and
fencing unchanged.

For example, after A finishes its last operation, keep every other field
fixed and vary whether A is admitted. A compact observer cannot tell the
histories apart by submitting A, because both attempts fail. Under the
standard rule it can report A failed. Only the admitted client accepts.
A rule permitting reports only for current holders removes that test.
For limits 2 and 2 with rotation this gives 181 compact versus 230 detailed
states in the holder-only model. The standard model has 263 for either
interface. The models have different reachable sets, so the within-model
gaps are the meaningful comparison.

We found no earlier source giving this complete classification for this
contract. The review is bounded by the terms, sources and access available.
The same mathematics may have appeared under other terminology. A
repository timestamp records when these materials were made available.
It cannot establish global priority, peer review or the discovery of a
new field.

## Material for review

- [Theorems, derivations and bibliography](../paper/minimum-state.pdf)
- [Reference model](../src/bin/audit_reference.rs) and [complete protocol grid](../results/variants.csv)
- [Pointwise tests against the proposed equivalence](../src/bin/audit_reference/predictions.rs)
- [Scope, reproduction and original materials](README.md)
