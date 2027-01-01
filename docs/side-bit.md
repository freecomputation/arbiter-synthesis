# Experiment 34 · Correcting a wrong phase in a six-byte handoff

Free Computation · 1 January 2027

A receiver can correct a wrong generation-parity hint at the same
physical frame width as [Experiment 33](phase.md). The sender includes
the true phase when computing the check bits. The receiver supplies
its local estimate as the missing coordinate and checks the entire
word before deciding which phase to use.

[Independent checker](../research/side_bit.py) · [Recorded output](../results/side-bit.txt) ·
[Side-bit generator](../synthesis/side.py) · [Generated module](../synthesis/generated/side.rs) ·
[Live kernel trial](https://github.com/freecomputation/theseus/blob/main/side.md)

[Experiment 35](split.md) considers separate fault limits and recovers
the combined error that this experiment rejects.

## Contract

The [ready report](protected.md) must give generation $g$ from 1 to
100, logical cursor $c$ and 32-bit stream $s$ before the next request.
A and B alternate after every completed request. The true phase is
$p=g\bmod 2$. With the two owners labelled 0 and 1, the receiver
estimates $p$ by XORing its own identity with the configured starting
owner. Either owner can start. The receiver has no other information
about history. In particular, its configuration is not a second trusted
source of the phase.

The sender knows the true generation. It sends a fixed binary frame.
The channel consists of that frame and **one locally supplied bit**.
Correct any one substitution across those coordinates and reject any
two distinct substitutions. A wrong phase estimate already consumes
one error. We assume correct execution, a complete frame and reliable
coordinate order. We do not model a changed recipient, broken ownership,
a wrong generation used by the sender, or corruption of the decoder.

## A distance test for other handoff contracts

Let $X$ be a set of distinct required continuations. Write $F(x)$ for
the fixed-length frame selected by the sender and $H(x)$ for a
fixed-length binary observation that the receiver should have locally.
Each is a deterministic function of the continuation in this model.
A decoder must return $x$ for at most $t$ substitutions and reject
when their number is between $t+1$ and $t+s$, inclusive, across the
frame and local observation together. Here $t,s$ are nonnegative integers.

**Criterion.** Such a decoder exists precisely when every distinct
pair $x,y$ satisfies

$$
d(F(x),F(y)) + d(H(x),H(y)) \ge 2t+s+1,
$$

where $d$ counts differing bit positions. In particular the local
observation can contribute to separation even when it is fallible.

**Proof.** The sum is the distance $D$ between the two concatenated
words. If $D$ is at most $2t$, choose a midpoint on a shortest path
between them. It is within $t$ of both, requiring different answers.
If $2t < D \le 2t+s$, move exactly $t$ steps from the first toward the
second. The receiver must correct to the first answer yet reject
relative to the second, since $t < D-t \le t+s$. Both conflicts are
impossible. Conversely, accept the unique joint word within distance
$t$ if one exists. The distance bound makes it unique. A word damaged
in $t+1$ through $t+s$ places is too far from its source and cannot
be within $t$ of any other word by the triangle inequality. Rejecting
the rest implements the required rule.

The checker tests this decision rule on 378 combinations of joint
lengths 1 through 6, positive pair distances and nonnegative error
budgets with $t+s$ at most the length. For each combination it checks
all received words directly for contradictory required outputs.
Translation and permutation reduce a pair to zero and a string of
weight equal to the distance.

For this experiment $t=s=1$ and $H$ is the single generation-parity
bit. This elementary application of minimum distance explains why one
can reuse some physical code space across phases. It assumes a fixed
set of possible joint observations. Separate fault budgets, missing
coordinates, or several legitimate hints for one continuation require
their own decision rules.

## Construction

After $g$ increments of one or two modulo eight from zero, there are
$w_g=\min(g+1,8)$ possible cursor values. Every stream is reachable
independently by choosing the final request. As in
[the phase proof](phase.md), let $r=(c-g)\bmod8$ and require
$0\le r<w_g$. The low 41 bits encode the within-phase rank

$$
R=2^{32}\left(r+\sum_{\substack{1\le i<g\\ i\bmod2=p}}w_i\right)+s.
$$

There are 391 even and 388 odd prefixes. The 42-bit payload is
$R+2^{41}p$. Number positions from one, least significant bit first.
Place data bits in increasing order at non-power-of-two positions
of the first 48 coordinates. This puts $p$ at position 48. Use
positions 1, 2, 4, 8, 16 and 32 to make the XOR of all set positions
in the body zero. Position 49 makes the entire word even in weight.

Send positions 1 through 47 followed by position 49. The receiver
inserts its hint at virtual position 48. It computes the body syndrome
and the parity of all 49 bits.

* Even parity and zero syndrome mean accept unchanged. Even parity
  with nonzero syndrome means reject.
* For odd parity, flip the position named by a syndrome from 1 to 48.
  A zero syndrome identifies position 49. Reject a syndrome above 48.

Use **the corrected bit at position 48** to select the phase. Validate
the rank against that phase's range, then invert its consecutive
generation blocks to obtain the report. Physical frame position 48
is the overall parity bit, virtual position 49.

## Why 48 physical bits are optimal

The joint code is a restriction of the extended shortened Hamming
$[49,42,4]$ code. Distinct nonzero body columns rule out differences
of weight one or two in the body. Overall parity raises any odd
distance to the next even distance. Thus a single substitution has a
unique correction. Two distinct body errors give a nonzero syndrome,
as does a body error paired with an overall parity error. Both give
even total parity and are rejected. This includes all errors involving
the side bit.

There is also a direct partition argument. Two reports of the same
phase require physical distance at least four. Opposite phases start
one coordinate apart in the side channel, so they require physical
distance at least three. These conditions together are equivalent
to joint distance at least four. Rank zero versus one in a single
phase differs at body positions 1, 2, 3 and overall parity. Across
phases the two rank-zero frames differ at physical positions 16, 32
and 48, since $48=16\mathbin{\mathrm{XOR}}32$. Both bounds are exact.

Fix the receiving owner. Every generation remains possible at that
receiver because either owner can start. Every report must therefore
have its own joint codeword even for that fixed receiver. At joint distance
three a double error could mimic a single error from another word.
Distances one or two already prevent single correction. Hence any
admissible code needs distance four. If the frame had at most 47 bits,
the joint word would have at most 48. Puncture one coordinate and
pad if necessary to length 47. The resulting code still has at least
distance three and $M=779\cdot2^{32}$ words. Disjoint radius-one
balls require $48M\le2^{47}$, but $48M=160{,}597{,}417{,}132{,}032$
exceeds $140{,}737{,}488{,}355{,}328$. This rules out shorter physical
frames even for nonlinear codes. The 49-coordinate lower bound in
[Experiment 32](protected.md) still holds. Here one coordinate comes
from the receiver.

## Failure beyond the promise

The even triple $(2,2,0)$ gives six zero bytes. The odd triple
$(1,1,0)$ gives bytes `00 80 00 80 00 80` in order. With the even
triple sent and the correct even hint, flip physical positions 16, 32
and 48. The receiver sees the odd frame with a wrong hint, corrects
the side bit and accepts the wrong triple. Flipping only 16 and 32
plus the hint instead causes a false correction at virtual position
49 and the same wrong report. Neither three-error pattern has a
rejection guarantee.

## Independent checks

Run from the repository root with Python 3.10 or later, rustc and rustfmt.

```sh
set -eu
python3 research/side_bit.py | cmp results/side-bit.txt -
sh synthesis/check-side.sh
```

The [Rust replay](https://github.com/freecomputation/arbiter-synthesis/actions/runs/53202890137)
checks the output of both generators, freestanding compilation, and
256 payloads with all 49 single and 1,176 double masks. The Rust interface
returns 1 through 48 for transmitted positions, 49 for a hint repair
and zero for a clean reception. The Python model reports virtual positions,
so its 48 denotes the hint and 49 overall parity.

The Python checker constructs the cursor sets by forward transitions and
tests one deterministic stream at each of the 779 reachable prefixes.
It also rejects unused phase prefixes at stream zero and reproduces
both three-error controls.

| Observed case | Trials | Result |
| --- | ---: | --- |
| Clean | 779 | Exact report |
| One frame bit | 37,392 | Corrected |
| Wrong phase alone | 779 | Corrected |
| Two frame bits | 878,712 | Rejected |
| Wrong phase and one frame bit | 37,392 | Rejected |

These cover every joint error mask through weight two at the sampled
payloads. The proof covers arbitrary legal streams. The Python check
uses no generated Rust or guest execution. The construction uses
classical [Hamming coding](https://doi.org/10.1002/j.1538-7305.1950.tb00463.x)
and puncturing. No historical priority claim is made.
