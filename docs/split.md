# Experiment 35 · When the receiver and the message are both wrong

Free Computation · 1 January 2027

A receiver can correct a wrong phase estimate and one flipped message
bit together from the same six bytes used in [Experiment 34](side-bit.md).
There is a cost. Some pairs of message errors now look like a single
error in a different report. **One additional transmitted bit is
necessary and sufficient to reject every such pair.**

[Independent checker](../research/split.py) · [Recorded output](../results/split.txt) ·
[Generator](../synthesis/split.py) · [Kernel module](../synthesis/generated/split.rs) ·
[Live kernel trial](https://github.com/freecomputation/theseus/blob/main/split.md)

## What the receiver may assume

The [ready report](protected.md) gives the generation, cursor and
32-bit stream before accepting another request. The sender knows the
true generation. From strict alternation and the configured starting
owner the receiver estimates whether that generation is odd. Either
owner may start. No prior checkpoint, disk read or other retained
history is available to resolve an ambiguity.

In Experiment 34 one error was allowed across the frame and the
receiver's phase estimate together. A wrong estimate combined with
one damaged bit required rejection. Here **the estimate may be wrong
in every case**, including when a message error occurs. We require
correction of one frame error. We consider two contracts that differ
only in whether rejection of two frame errors is also mandatory.

| Required outcome for either estimate | Minimum frame | Bytes stored |
| --- | ---: | ---: |
| Correct up to one frame error | 48 bits | 6 |
| Also reject every two-bit frame error | 49 bits | 7 |

These are fixed binary frames with substitutions at distinct positions.
The limits assume correct execution, complete delivery, known field order
and an accurate sender. The receiver checks its estimate against the
decoded phase. A mismatch is a report about this cut. It leaves the
configuration unchanged.

## Distance criterion for separate fault budgets

Let each required continuation $x$ determine a frame $F(x)$ and a local
observation $H(x)$ of fixed binary lengths. Let $d$ count differing
positions. For nonnegative integers $t,s,u$, require the decoder to

* recover $x$ for at most $t$ frame errors and at most $u$ local errors,
* reject for $t+1$ through $t+s$ frame errors and at most $u$ local errors.

All combinations within these budgets are allowed. No probabilistic
independence assumption is needed.

**Criterion.** Such a decoder exists exactly when every distinct pair
$x,y$ satisfies

$$
d(H(x),H(y)) > 2u
\quad\text{or}\quad
d(F(x),F(y)) \ge 2t+s+1.
$$

**Proof.** Two radius-$u$ observation balls intersect precisely when
their centres are at distance at most $2u$. Necessity follows from
the triangle inequality and sufficiency by taking a midpoint along a
shortest path. For any intersecting pair fix one observation common
to both balls. Let $D$ be the frame distance. If $D\le 2t$, a frame
midpoint requires two different decoded answers. If $2t<D\le 2t+s$,
move $t$ steps from the first frame toward the second. The new frame
must decode to the first answer yet be rejected for the second, since
$t<D-t\le t+s$. Either case leads to a contradiction.

Conversely, retain just those candidates within $u$ of the received
observation. Every pair among them has frame distance at least
$2t+s+1$. Accept a candidate within $t$ of the received frame if one
exists, rejecting otherwise. The distance gives uniqueness. When a
rejection is required, the true candidate is farther than $t$, and
any other candidate within $t$ would be at distance at most $2t+s$
from the true frame by the triangle inequality. This proves the claim.

In particular a one-bit observation with $u=1$ can never separate
two candidates. The frame must supply all the required distance.
This differs from [a shared budget](side-bit.md), under which a local
difference contributes one unit of distance.

## Tight bounds for the kernels

Fix one receiving kernel. Because either owner can start, all 100
generations remain possible. The [phase ranks](phase.md) give 391
even and 388 odd generation-cursor pairs. Each permits every stream,
so $M=779\cdot2^{32}$ reports must be distinguished.

For correction alone the frame needs distance three. Even a nonlinear
code of length 47 would need disjoint radius-one balls containing
$48M=160{,}597{,}417{,}132{,}032$ words in a space of only
$2^{47}=140{,}737{,}488{,}355{,}328$. Shorter codes could be padded to 47.
For mandatory double rejection the criterion gives distance four.
Deleting any coordinate would leave distance at least three, ruling
out lengths through 48.

To attain both bounds, start with the [49-coordinate construction](side-bit.md#construction).
Its 42 data bits are the 41-bit rank within the true phase and the phase
bit itself. Six body checks and overall parity give distance at least
four. Transmit body positions 1 through 47 and then overall parity,
exactly as before. Deleting the phase coordinate leaves distance at
least three. For the stronger contract append the true phase at
physical position 49. This simply permutes the original code and
restores distance four. The other seven bits of the seventh byte
must be zero and lie outside the code.

The generated six-byte decoder tries both completions of the absent
coordinate. It keeps only a completion whose decoded phase agrees with
the trial value and whose frame differs in at most one place. This
finds every candidate in range, since the true completion adds no
error. Distance three gives at most one. The longer decoder uses the
transmitted phase as a protected coordinate. Both check the estimate
only after decoding. The kernel also rejects ranks outside the
decoded phase's range.

## Exactly where the shorter frame fails

Write $\oplus$ for bitwise XOR. The six body checks require the XOR of
occupied body indices to be zero. Overall parity implies that in a clean
six-byte frame the missing phase equals the parity of all 48 transmitted
bits. Substituting this expression for the missing bit gives the
following six-bit check columns, indexed by physical position.

$$
C_i=i\oplus48\quad(1\le i\le47),\qquad C_{48}=48.
$$

These are precisely the integers 16 through 63. A single error produces
its own column as syndrome. Two distinct errors give the XOR of their
columns. Split the columns into three groups of 16 by their high two
bits, which are 01, 10 or 11.

* Within a group the XOR has high bits 00. All $3\binom{16}{2}=360$
  such pairs are rejected.
* Between groups the XOR falls in the third group. Each of the
  $3\cdot16^2=768$ pairs looks like a correctable error in a third
  position. Flipping it changes three bits from the sent frame,
  reversing parity and therefore phase. The resulting rank may still
  be outside the other phase's legal range.

For example, rank zero in the even phase means $(2,2,0)$ and transmits
six zero bytes. Rank zero in the odd phase means $(1,1,0)$ and transmits
`00 80 00 80 00 80`. The two following histories produce **identical
observations**.

| Sent report | Frame flips | Received bytes | Local estimate |
| --- | --- | --- | --- |
| $(1,1,0)$ | 16 and 32 | `00 00 00 00 00 80` | Odd, correct |
| $(2,2,0)$ | 48 | `00 00 00 00 00 80` | Odd, wrong |

Correction of the second history forces the wrong answer for the
first. The added bit separates the histories, allowing the first to
be rejected and the second corrected.

## Reproduction

[Verified Rust and Python run](https://github.com/freecomputation/arbiter-synthesis/actions/runs/53205425676)


Run from the repository root with Python 3.10 or later, rustc and rustfmt.

```sh
set -eu
python3 research/split.py | cmp results/split.txt -
sh synthesis/check-split.sh
```

The Python checker directly enumerates every received frame and
observation for 4,170 small distance and budget cases. Frame lengths
range from one to four and observation lengths from zero to three.
Translation and permutation within each field reduce a pair of
sent words to its two distances.

The checker also constructs the reachable cursors by forward transitions,
uses one deterministic stream per prefix and tests every error mask of
weight zero through two with each possible estimate. Its decoder uses
the projected columns above independently of the generated Rust code.

| Frame bits | Estimate | Clean frames recovered | Single flips corrected | Double flips rejected | Double flips accepted wrongly |
| ---: | --- | ---: | ---: | ---: | ---: |
| 48 | Correct | 779 | 37,392 | 307,608 | 571,104 |
| 48 | Wrong | 779 | 37,392 | 307,608 | 571,104 |
| 49 | Correct | 779 | 38,171 | 916,104 | 0 |
| 49 | Wrong | 779 | 38,171 | 916,104 | 0 |

For each estimate the 48-bit rejection count consists of
$779\cdot360=280{,}440$ failed syndromes and 27,168 invalid prefixes.
All 571,104 wrong answers reverse phase. The counts per prefix are
independent of the sampled stream. For a fixed error mask the syndrome
and any corrective flip depend only on that mask, and the rank check
uses only the resulting phase and nine prefix bits. Every value of
the low 32 stream bits is legal. These are model checks, separate
from the QEMU transfers. Neither length guarantees recovery or
rejection for three frame errors.
