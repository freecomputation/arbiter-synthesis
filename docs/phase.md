# Experiment 33 · The value of trusted generation parity

Free Computation · 1 January 2027

With a known starting owner and strict alternation, **six bytes are
necessary and sufficient** to correct any one flipped bit and reject every
two-bit error in a Theseus ready handoff. Without a reliable hint about
the past, the same guarantee requires 49 bits. The missing bit of
information comes from the schedule.

[Generated six-byte code](../synthesis/generated/phase.rs) · [Seven-byte comparison](../synthesis/generated/extended.rs) ·
[Independent checker](../research/phase.py) · [Recorded output](../results/phase.txt) ·
[Experiment 32 and the fault model](protected.md) ·
[Ready-state model](https://github.com/freecomputation/theseus/tree/main/equivalence)

[Live kernel experiment](https://github.com/freecomputation/theseus/blob/main/phase.md) · [QEMU log](https://github.com/freecomputation/theseus/blob/main/phase-results.txt)

## 1. Where the side information comes from

Let A and B have labels zero and one. The starting owner $a$ processes
request 1. After each completed request through generation 100, the
outgoing owner hands control to the other kernel exactly once. Thus the
successor $b$ about to report generation $g$ satisfies

$$
b=a\oplus(g\bmod 2).
$$

The initial case changes owner once and each further handoff toggles
both sides. The sender knows its successor and the receiver knows its
own identity. Both know the same starting owner. Each can compute the
phase $p=a\oplus b$ without receiving any generation bits. The phase
does not reveal which of the fifty generations in that group is current.

The trusted phase is outside the frame and outside the error budget.
We assume the sender always hands off at these boundaries, has no
choice of recipient, and publishes the fixed binary frame completely.
The receiver must report $(g,c,s)$ with cursor $c$ and stream $s$ before
its next input. It has no other evidence of history, including a clock,
request log, disk observation or surviving checkpoint. Requests range
over all 32-bit words, with either command available independently.
Only substitutions at distinct frame positions are in scope.
Generation 101 halts. Neither the initial boot nor the halt is a handoff.

## 2. Two separate rank spaces

As in [Experiment 32](protected.md), the cursor starts at zero and moves
one or two sectors modulo eight per request. At generation $g$ the
cursor is $(g+j)\bmod 8$, where $j$ counts the two-sector commands.
Every $j$ from zero to $g$ occurs, giving $w_g=\min(g+1,8)$ positions.
With the commands fixed, the last request ranges bijectively over all
resulting stream words. Addition modulo $2^{32}$ and XOR with the
rotated previous stream are both bijections.

Each triple has a distinct required ready report. The deterministic
arithmetic state follows from $g$, and equal cursor and stream values
give identical logical transitions on each next request. Hence counting
triples suffices within this observer contract.

| Phase | Position counts | Prefixes | Possible triples |
| --- | --- | ---: | ---: |
| Odd, $p=1$ | $2+4+6+47\cdot8$ | 388 | 1,666,447,310,848 |
| Even, $p=0$ | $3+5+7+47\cdot8$ | 391 | 1,679,332,212,736 |

Define $r=(c-g)\bmod8$ using a nonnegative remainder. Require
$1\le g\le100$, $0\le c<8$, $0\le s<2^{32}$, $g\bmod2=p$ and
$r<w_g$. Within a phase use the rank

$$
B_p(g)=\sum_{\substack{1\le i<g\\ i\bmod2=p}}w_i,
\qquad
R_p(g,c,s)=2^{32}\big(B_p(g)+r\big)+s.
$$

The generation blocks are consecutive in increasing order within each
phase. Decode by taking the upper bits of the rank as the block index,
subtracting successive widths $w_g$ for generations in this phase
until the remainder lies in the current block. That remainder is $r$.
Restore $c=(g+r)\bmod8$ and take the low 32 bits as $s$. Reject a
rank past the last block. This establishes a bijection from each
phase to a contiguous interval starting at zero. The two encodings
can reuse ranks because the decoder knows which interval to interpret.

## 3. Optimal widths for the two contracts

For fixed frame length the larger phase sets the required capacity.
Any decoder must work within each phase separately. Conversely a
single channel code large enough for the larger phase can carry the
rank of either one. In the absence of phase information a single
decoder must distinguish the union of both sets.

| Information available | Clean | Detect one | Correct one | Correct one and reject two |
| --- | ---: | ---: | ---: | ---: |
| No history or order hint | 42 | 43 | 48 | 49 |
| Trusted starting owner and strict alternation | 41 | 42 | 47 | 48 |

The first row follows from [the unpartitioned proof](protected.md).
For the second row write $M_p$ for the corresponding triple count.

* **Clean and detect one.** Both counts exceed $2^{40}$ and fit in
  $2^{41}$. The rank attains 41 bits. Detecting a single error requires
  distance two. Removing one fixed coordinate preserves distinctness,
  so at least 42 bits are needed. Appending even parity attains 42.
* **Correct one.** Radius-one Hamming balls around the possible frames
  of a given phase must be disjoint. In 46 positions even the smaller
  phase demands $47\cdot388\cdot2^{32}=78{,}323{,}023{,}609{,}856$
  words, more than $2^{46}=70{,}368{,}744{,}177{,}664$. A shorter code
  could be padded to length 46, so all shorter lengths fail as well.
  A shortened Hamming code of length 47 and dimension 41 attains the
  requirement by the construction below.
* **Correct one and reject two (SECDED).** In addition to the distance
  three needed for correction, a pair at distance three is forbidden.
  The same received word could be two errors from one and a single
  error from the other. Distance four prevents this conflict. Deleting
  one coordinate from such a code leaves distance at least three and
  the same number of frames, so at least 47 remaining positions are
  required. Adding overall parity to the 47-bit code attains 48.

### A systematic six-byte construction

Number positions 1 through 48, beginning with the low bit of the first
byte. In positions 1 through 47, write the 41-bit rank low bit first
at the non-power-of-two positions. Set the six check positions
1, 2, 4, 8, 16 and 32 to make the XOR of occupied position numbers
zero. Those six columns are the binary unit vectors, so the checks
exist uniquely. The nonzero distinct columns exclude weight-one and
weight-two differences. Positions 1, 2 and 3 give a weight-three
difference between legal ranks zero and one. Position 48 then sets
even parity over all six bytes, increasing every odd distance by one.

Compute the syndrome from the first 47 positions only. For at most
two errors the following cases exhaust the possibilities.

| Total parity | Body syndrome | Decision |
| --- | --- | --- |
| Even | Zero | Accept unchanged |
| Even | Nonzero | Reject a double error |
| Odd | 1 through 47 | Correct that body position |
| Odd | Zero | Correct position 48 |
| Odd | 48 through 63 | Reject as outside the promise |

After any acceptance or correction validate the recovered rank in the
trusted phase. Two distinct body errors have nonzero XOR. A body error
together with a flip of position 48 has the nonzero body position as
syndrome. Both cases have even parity. No claim is made for three or
more flipped positions, a faulty decoder or deliberate substitution.

## 4. How large a quotient fits in 48 bits?

Let $A_2(n,d)$ be the largest size of a binary length-$n$ code with
minimum distance at least $d$, allowing nonlinear encodings. Puncturing
a distance-four code and extending a distance-three code by overall
parity give opposite inequalities, so the exact threshold is
$A_2(48,4)=A_2(47,3)$. The construction and sphere-packing argument give

$$
2^{41}\;\le\; A_2(48,4)\;\le\;
\left\lfloor\frac{2^{47}}{48}\right\rfloor
=2{,}932{,}031{,}007{,}402.
$$

Thus 512 whole blocks of $2^{32}$ streams are guaranteed to fit, and
683 or more are impossible. These arguments leave the range 513 through
682 unresolved. For **linear** binary codes the exact maximum is
$2^{41}$ because the size is a power of two and the upper bound is
strictly below $2^{42}$. This does not establish equality for arbitrary
nonlinear codes.

The two actual phases lie below the constructive lower bound. Their
union of 779 blocks exceeds the upper bound. Therefore there must be at
least two distinguishable external contexts if a six-byte frame is to
serve all 779 blocks with the stated guarantee. This particular trusted
two-way partition suffices. An arbitrary two-way split could leave one
side too large.

## 5. The wrong starting owner breaks the guarantee

Rank zero is both $(1,1,0)$ in the odd phase and $(2,2,0)$ in the
even phase. Each encodes as six zero bytes. A receiver using the wrong
starting owner can accept a fault-free frame and report the wrong
generation. No frame check can disambiguate these identical words.

More generally all 388 odd prefixes and the first 388 even prefixes
decode to a valid but wrong triple under reversed phase. Only the final
three even prefixes fail the rank check. The count holds for every
stream. If the starting owner must be conveyed through the same faulty
channel, the unpartitioned 49-bit lower bound applies again. Repeated
owners, skipped handoffs or an untrusted schedule require a fresh
analysis of what the receiver can infer.

[Experiment 34](side-bit.md) replaces the unverified table choice with
a check that includes the receiver's estimate. With the same six
transmitted bytes a mistaken estimate consumes the one correctable error.

## 6. Evidence and scope

From the repository root with Python 3.10 or later and Rust 2021 run

```sh
set -eu
python3 research/phase.py | cmp results/phase.txt -
sh synthesis/check-extended.sh
```

The checker builds cursor sets by forward transitions and verifies both
rank endpoints for every reachable prefix. It checks the basis vectors,
all unused prefixes at stream zero, and both starting orders. For one
deterministic stream per reachable prefix it exercises 779 clean frames,
37,392 single flips and 878,712 double flips, including faults in the
overall parity position. It reverses phase on the clean samples.
The proofs above cover every legal stream. The Python run is independent
of Rust generation and guest execution.

The [generator](../synthesis/extend.py) wraps a 41- or 42-bit payload.
The [Rust tests](../synthesis/extended_test.rs) check both encodings
against independently computed parity masks, exercise each single and
double error on 256 payload samples per format, reject nonzero padding
and show a three-bit alias. The [CI record](https://github.com/freecomputation/arbiter-synthesis/actions/runs/53201564499)
includes regeneration and freestanding compilation.

The distance, sphere-packing and extended parity arguments use classical
coding theory. See R. W. Hamming, [Error Detecting and Error Correcting
Codes](https://doi.org/10.1002/j.1538-7305.1950.tb00463.x), *Bell System
Technical Journal* 29(2), 147–160 (1950). The application here counts
the surviving distinctions under a changed information contract.
No claim of historical priority is made.
