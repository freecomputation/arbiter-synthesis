# Experiment 32 · How many bits must survive one faulty handoff?

Free Computation · 1 January 2027

**Six bytes suffice to correct any one flipped bit** in the handoff
defined below. Even a nonlinear fixed-width binary code cannot do it in
47 bits. To correct one and reliably flag every double flip takes one
more bit. For example, two damaged check bits in the six-byte code can
cause the receiver to change an undamaged stream bit.

[Independent check](../research/protected.py) · [Finite results](../results/protected.txt) ·
[Generator](../synthesis/protect.py) · [Generated Rust](../synthesis/generated/protected.rs) ·
[Theseus model](https://github.com/freecomputation/theseus/blob/main/equivalence/model.rs)

[Live kernel experiment](https://github.com/freecomputation/theseus/blob/main/shield.md) · [QEMU log](https://github.com/freecomputation/theseus/blob/main/shield-results.txt)

## 1. Count the decisions before protecting the bits

The [handoff compiler](synthesis.md) merges finite protocol states only
when every future command word gives identical visible replies. Let $M$
be the number of possible remaining behaviors under a fixed contract.
In a fault-free transfer the sender can choose one code per behavior.
A noisy transfer adds a second requirement, separation of the possible
received words. A certified quotient supplies the objects to encode.
The error model determines how far apart their encodings have to be.

For Theseus, we count the required **ready** triples directly. The
receiver must report generation $d$, logical cursor $c$ and 32-bit
stream $s$ before the next request. Either starting order is possible.
The same decoder handles every boundary from $d=1$ through $100$.
It knows the model, but receives no generation, order or parity hint,
previous checkpoint, disk observation, request log, or other information
about the history besides the fixed-width binary frame. In particular,
the test sequence is unavailable to the decoder. The experiment permits
any 32-bit request and either command independently at each step.

* Distinct triples require different immediate replies. Conversely, the
  generation determines the arithmetic registers at the cut. The cursor
  determines the next device transition for either command, and the
  previous command bit has no further effect. The stream determines its
  own update given the generation and next request. Thus identical
  triples give identical logical continuations by induction under the
  [two-task contract](https://github.com/freecomputation/theseus/tree/main/equivalence).
  The surviving disk and the executable are outside the message.
* Starting at zero, the cursor advances by one or two sectors modulo
  eight. With $j$ two-sector commands it is $(d+j)\bmod 8$. Every
  $0\le j\le d$ occurs, producing $\min(d+1,8)$ distinct positions.
* With the command history fixed, the last request can force any stream.
  Adding $d-1$ to the request modulo $2^{32}$ and XORing the result
  with a fixed rotated prior stream is a bijection.

Consequently $2+3+4+5+6+7+94\cdot 8=779$ generation-cursor pairs
are reachable. There are exactly $M=779\cdot2^{32}=3{,}345{,}779{,}523{,}584$
behaviors here. The halt at generation 101 has no handoff.

**Dense numbering.** Put $b_d=\sum_{i=1}^{d-1}\min(i+1,8)$ and
$r=(c-d)\bmod 8$ in $0,\ldots,7$. Check the field ranges and require
$r<\min(d+1,8)$. Form

$$
R=((b_d+r)\cdot 2^{32})+s.
$$

This is a left shift by 32 followed by a bitwise OR with the stream.
The consecutive blocks $[b_d,b_{d+1})$ partition the 779 prefixes.
For a recovered $R<M$, choose the unique block containing
$\lfloor R/2^{32}\rfloor$, subtract $b_d$ to recover $r$ and set
$c=(d+r)\bmod8$. The low 32 bits give $s$. All larger ranks must be
rejected even if the parity checks pass. The 42-bit Rust codec accepts
the full binary payload domain. The application is responsible for
validating this smaller set.

## 2. Exact distances and widths

The receiver knows the frame boundary and bit positions. Errors are
substitutions at distinct unknown positions. We require success for
every allowed payload and every allowed error pattern, including no
errors. There is no retry, side channel, corrupted decoder, insertion,
deletion, or simultaneous storage failure in this model. The widths
count the frame in bits. A whole-byte transport may need final padding.

| Fixed handoff contract | Minimum distance | Minimum bits |
| --- | ---: | ---: |
| Clean | 1 | 42 |
| Accept clean and reject every single flip | 2 | 43 |
| Correct every single flip | 3 | 48 |
| Correct every single and reject every double flip | 4 | 49 |

**Clean and single-error detection.** Since $2^{41}<M\le 2^{42}$,
the rank meets the counting lower bound. For single-error detection,
two valid words cannot differ in one position. Deleting one fixed
coordinate, called puncturing, therefore still leaves $M$ distinct
words. This requires at least 42 remaining bits. Appending even parity
to the rank attains 43.

**Single-error correction.** A word at distance at most one from
two different codewords would require two different outputs. Thus
the radius-one balls must be disjoint, equivalently the minimum
distance must be at least three. At length $n$ each ball contains
$n+1$ words. Hamming's sphere-packing bound requires
$M(n+1)\le 2^n$. For 47 bits the demand is
$160{,}597{,}417{,}132{,}032$, exceeding $2^{47}=140{,}737{,}488{,}355{,}328$.
Any shorter solution could be padded to 47, which excludes those too.
This uses the actual reachable count, without rounding it up to a power
of two.

For attainment index the 48 positions from one, with position one the
least significant bit of byte zero. Write the rank from least to most
significant bit into the non-power-of-two positions. Set check bits at
1, 2, 4, 8, 16 and 32 so that XOR of all occupied position numbers
is zero. These six columns are a basis for the six-bit syndrome space.
Thus every one of the $2^{42}$ payloads has a unique systematic
encoding. The 48 nonzero distinct columns preclude weight-one and
weight-two codewords. Positions 1, 2, 3 form a weight-three codeword.
Both payloads 0 and 1 occur in the reachable set, so its distance
is still exactly three. This is a restriction to legal payloads of a
shortened binary Hamming $[48,42,3]$ code.

**Correction with double-error detection.** Distance three would
allow the same received word to be two flips from one valid frame and
one from another, requiring rejection and correction simultaneously.
Distance at least four prevents this conflict. Puncturing such a code
leaves distance at least three and preserves its size, hence requires
at least 48 remaining bits. Append overall even parity in position 49.
Every old odd distance increases by one, so the minimum becomes four.
Under the promised error bound, nonzero syndrome with even total
parity signals two errors. Odd total parity identifies a single error,
with zero syndrome singling out position 49. Reject an out-of-range
syndrome or payload. This extended construction is analyzed and checked
in Python. The generated six-byte Rust codec implements the 48-bit case.

## 3. What happens outside the single-error promise?

In the base code, syndrome zero leaves the payload unchanged. A
single flip at position $i$ produces syndrome $i$ and is corrected.
For every double flip at distinct $i,j$ the syndrome $u=i\oplus j$
is nonzero. A **detection-only** decoder can reject every such word.
A receiver that must correct singles instead faces two cases.

* If $49\le u\le63$, there is no such position. The decoder rejects.
* If $1\le u\le48$, it flips position $u$, distinct from $i$ and $j$.
  The resulting three-bit difference has zero syndrome and changes the
  data, since no nonempty subset of the six basis columns sums to zero.
  The code alone accepts a wrong payload. A subsequent rank check may
  still reject an unreachable value.

**Example.** Start at $(d,c,s)=(1,1,0)$, rank zero. Flipping positions
1 and 2 yields syndrome 3. The decoder changes position 3, which carries
stream bit zero, returning rank one. Both triples are legal. This same
mask toggles the low stream bit for every valid rank. Overall parity at
position 49 would expose the pair of errors.

Of the $\binom{48}{2}=1{,}128$ double masks, 255 give an out-of-range
syndrome and 873 cause a miscorrection before rank validation. For each
of the fifteen excluded syndromes $u=49,\ldots,63$, XOR with $u$
pairs one position in $1,\ldots,31$ with one in $32,\ldots,48$.
All seventeen upper positions have a nonzero lower partner, giving
$15\cdot17=255$.

| Outcome after both checks | Prefix and double-mask cases |
| --- | ---: |
| Rejected by syndrome | 198,645 |
| Rejected by application rank | 24,711 |
| Accepted with wrong triple | 655,356 |
| Total | 878,712 |

The table counts each of the 779 upper payload prefixes with every
double mask. It covers every stream by translation. The error syndrome
is independent of the original codeword, and projecting the three-bit
difference onto data positions gives a fixed XOR difference in rank.
Only its upper ten bits affect whether the new prefix is below 779.
Thus every row counts groups of $2^{32}$ streams, without assuming any
probability distribution. Depending on prefix, 675 to 873 double masks
per original triple are accepted incorrectly. No guarantee is made for
larger errors or intentional replacement by another valid codeword.

## 4. Applying the bounds to smaller quotients

These examples use the exact class counts of the earlier
[compiler measurements](../results/synthesis.md). They are calculated
widths for the corresponding contracts. They are not additional
hardware measurements.

| Model | Classes | Clean | Detect one | Correct one | Correct one, flag two |
| --- | ---: | ---: | ---: | ---: | ---: |
| Eight-sector rotor | 8 | 3 | 4 | 6 | 7 |
| Compact two-client arbiter | 101 | 7 | 8 | 11 | 12 |

For the rotor, five bits give $8\cdot6>32$ required words. For the
arbiter, ten bits give $101\cdot11>1{,}024$. The shortened constructions
at lengths six and eleven contain three and four unit columns
respectively, yielding 8 and 128 codewords. Restrict the latter to 101.
The same puncturing and extension arguments settle the other columns.
This reasoning must be checked for each quotient size. Protecting the
rounded binary width alone need not certify optimality for a smaller
reachable set.

## 5. Reproduction and attribution

From the repository root with Python 3.10 or later and Rust 2021 run

```sh
set -eu
python3 research/protected.py | cmp results/protected.txt -
sh synthesis/check-protected.sh
```

The first check independently enumerates cursor sets, validates rank
endpoints, evaluates the sphere inequalities, checks basis encodings,
classifies all base error masks through weight two, and checks the
extended construction at payloads 0 and 1. The reachability, distance
and translation arguments above cover arbitrary valid payloads. The
second command exercises generated code. The mathematical check does
not run QEMU or verify the compiler or a physical device.

[Experiment 33](phase.md) gives a second optimal six-byte construction
when the receiver knows the starting owner and alternation is mandatory.
It compares that construction with the 49-bit extension above. Both are
available as generated Rust modules.

The code construction, distance criteria and sphere bound are classical.
See R. W. Hamming, [Error Detecting and Error Correcting Codes](https://doi.org/10.1002/j.1538-7305.1950.tb00463.x),
*Bell System Technical Journal* 29(2), 147–160 (1950). The application
here combines the Theseus reachable-state count with those bounds,
a concrete rank assignment and mask-by-mask checks. It makes no claim
of historical priority.
