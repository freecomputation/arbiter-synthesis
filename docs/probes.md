# Experiments 37 and 38 · How much must a receiver inspect?

Free Computation · 1 January 2027

[Model](../research/probes.py) · [Enumeration](../results/probes.txt) · [Kernel trials](https://github.com/freecomputation/theseus/tree/main/relay) · [Previous result](lazy.md)

## 37. Adaptive observation

A receiver may choose any next coordinate based on all answers so far.
Each distinct binary coordinate costs one probe. The correct report must
be returned for zero or one changes, and refusal is mandatory for two.
There is no obligation beyond two. A local hint may be arbitrary.
These are exact decisions with no probability of error. Timing, block
fetches and side channels are outside the model.

**Theorem.** For any binary code of length $n$ and minimum distance
at least four, every clean word needs at least $n-1$ probes. For a
fixed clean word, at most one of its $n$ single errors can be corrected
in fewer than $n$ probes, and that one still needs $n-1$. Some double
error also requires $n$ probes.

**Proof.** On a clean path leaving two coordinates unobserved, flipping
both gives precisely the same answers and requires refusal. Now flip
a coordinate the clean path probes. Until that probe the path is unchanged.
After it, any unobserved coordinate could also be flipped and the same
transcript would demand refusal. Therefore the receiver must inspect
everything. Flipping the final inspected coordinate too gives a double
error that follows this single-error path until the last probe. A
single change at the only omitted coordinate follows the clean path.
These indistinguishability arguments also apply conditional on any
fixed random choices of a zero-error strategy.

The [last-coordinate rule](lazy.md) attains the bounds. Leave any one
coordinate for last. An exact legal projection permits acceptance, a
projection one change away forces the last read, and greater distance
permits immediate refusal. Thus the worst case is 49 and the clean
minimum is 48 for Theseus. If the output must name a faulty coordinate,
even an intact word requires every probe.

### Earliest possible refusal is 17

For this part the code is specifically [the 49-bit Theseus frame](split.md).
A partial observation permits refusal exactly when every legal word
disagrees with at least two observed values. Otherwise some completion
requires acceptance. Every adaptive path fixes a set of positions and
their values, so a bound for arbitrary sets covers adaptive paths.

Label physical positions 1–47 by their indices, position 48 by zero
and position 49 by 48. The seven parity equations have binary columns
$(1,i)$ with the label $i$ written in six bits. Labels 39–47 give the
nine prefix bits, low first. Label 48 gives the phase. Prefix values
0–390 are legal in the even phase and 0–387 in the odd phase.
The remaining 39 columns, labelled 0–38, are constrained only by parity.
Their 32 data coordinates carry a completely unrestricted stream.

Suppose at most 16 positions have been seen. At least 23 of the
39 parity-and-stream columns remain unseen. Their span has dimension
at least six, since a dimension-five subspace contains at most 16
vectors with leading bit one. If they span seven, they can satisfy
every residual syndrome. One can always make the prefix legal with
at most one observed change by clearing its top bit.

If the dimension is six there is exactly one independent parity
equation the unseen columns cannot adjust. Its coefficients evaluate
an affine binary function of the six-bit label. If it depends on
any low five label bits, exactly 16 labels in 0–31 are selected.
They all have to be observed. There is then no observed prefix or
phase constraint. Choose any legal prefix and phase, and if needed
flip one selected position to satisfy the equation. The remaining
equations can be completed by the unseen columns.

Otherwise the only viable nonzero equation selects labels 32–48.
Its complement and the constant-one equation would require at least
32 probes. Seven selected columns are labels 32–38, leaving at most
nine observations among the ten prefix and phase bits. Reserve one
unobserved bit there to satisfy parity. Force either of the two most
significant prefix bits other than the reserved bit to zero, changing
at most one observed position. The resulting prefix is at most 383
regardless of the reserved value. Again a legal completion exists
within one observed change. No transcript of length 16 can force refusal.

**Attainment.** Read positions 32–47 and 49. Their parity must be
even. If parity is even and the rank is illegal for the observed phase,
refuse. A single error among those positions would have changed parity,
and an error outside them could not have changed rank or phase. For
generation 66, cursor 1 and stream zero the even prefix is 254. Flips
47 and 49 produce odd prefix 510 while preserving parity. The kernel
refused at probe 17. This is a best-case refusal bound. Some double
errors require the full 49 probes.

The checker independently projects each possible remaining parity
equation onto all subsets of the ten prefix and phase coordinates.
It represents the possible observations as a bit set and expands
each legal assignment by zero or one changes. Unqueried parity-and-stream
columns outside the selected equation can be omitted without increasing
the number of probes. For fewer than 23 probes their unseen span still
has dimension at least six. The search finds the same 17-position witness.

## 38. Costs under changing fault probabilities

For a given clean report let $p_0$ denote no error and $p_i$ the
probability of a single error at coordinate $i$. Assume these sum to
one. The decoder still has to reject doubles. Their cost is excluded
from this objective. From the theorem, the optimal expected probe count
when the distribution is known before the first probe is

$$
n-p_0-\max_i p_i.
$$

Every fixed clean path can save one probe on at most the intact word
and one single error. Leave a most probable error coordinate for last
to attain equality. A mixture of strategies cannot improve the minimum.
The order of all preceding probes is immaterial to this objective.
The rule holds conditional on a publicly observed regime when its
probabilities apply independently of the underlying report.

With regimes $r$ of weights $w_r$, knowing the regime improves the best
fixed last coordinate by

$$
\sum_r w_r\max_i p_{ri} - \max_i \sum_r w_r p_{ri}.
$$

This is nonnegative and vanishes precisely when the positive-weight
regimes share a maximizer. A fixed policy here means one global last
coordinate. If a report itself reveals a regime, that restriction
matters.

### Matched trial

Each regime has 60 intact, 30 hot-position and 10 position-2 cases per
100 cuts. The hot position is respectively 3, 17 or 31. These are
balanced deterministic trials. The receiver is explicitly given the
policy's last index. No claim of learning a failure distribution is made.

| Hot position | Last 3 | Last 17 | Last 31 | Regime aware |
| ---: | ---: | ---: | ---: | ---: |
| 3 | 4,810 | 4,840 | 4,840 | 4,810 |
| 17 | 4,840 | 4,810 | 4,840 | 4,810 |
| 31 | 4,840 | 4,840 | 4,810 | 4,810 |
| Total | 14,490 | 14,490 | 14,490 | 14,430 |

Position 2 ties the best fixed result. All other fixed choices cost
14,520. Knowing the regime saves 60 logical probes per 300 transfers.
The live implementation expands bits into byte slots before measuring
individual queries. These costs say nothing about cache transactions,
the cost of staging, learning a regime or elapsed time.

### Reproduce

From the repository root with Python 3.10 or newer, run
`python3 research/probes.py | cmp results/probes.txt -`.
The independent replay uses the full decoder on both completions.
It checks 116,850 clean and single-error decisions on sampled reports
and all 1,226 masks through weight two on the first report. The kernel
test also injects the separately constructed earliest-refusal witness.
