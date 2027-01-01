# Experiment 36 · When is the last bit worth reading?

Free Computation · 1 January 2027

[Checker](../research/lazy.py) · [Results](../results/lazy.txt) · [Running kernels](https://github.com/freecomputation/theseus/blob/main/lazy.md)

[Experiment 35](split.md) needs 49 stored bits to recover from one
message error and refuse two when the local estimate can be arbitrary.
Does every decision require reading all 49? A clean handoff needs only
the first 48. In fact there is an exact test for when the last read
is unavoidable.

## Decision rule

Consider any binary code of length $n$ and minimum distance at least
four. The required output is the original report after zero or one
substitutions, and refusal after two. Larger errors are unconstrained.
An estimate at the receiver may take either value for any report.
The receiver knows the first $n-1$ bits and may inspect the remaining
bit once. There is no other observation distinguishing the histories.
Let $r$ be the minimum Hamming distance from the observed prefix to any
legal codeword with the final coordinate deleted.

| Distance r | Optimal action | Reason |
| --- | --- | --- |
| 0 | Return the unique matching report | Either final bit is within one error |
| 1 | Read the last bit | One value requires correction and the other requires refusal |
| 2 or more | Refuse | Neither value can require correction |

**Proof.** Deleting one coordinate leaves distance at least three,
so at most one projected codeword can be within one of the prefix.
At distance zero, either completion comes from that report with at
most one error. Any other report is at least three prefix changes away.
At distance one, fix the nearest report and the same local estimate.
The matching final bit yields one error. Its complement yields two
errors from that very same report. Both receptions are permitted and
the required outputs differ. Every exact decoder must inspect the
last bit here. At distance two or greater all completions are outside
every correction ball, so rejecting both suffices. This proves pointwise
optimality after this fixed prefix, for every input distribution.

Consequently the expected number of inspected code coordinates in this
order is $n-1+\Pr(r=1)$. A clean prefix tells us enough to recover the
report even if we cannot tell whether the skipped bit was wrong.
If we require the exact error location as an output, a clean prefix
also requires reading the final bit. This distinction matters to
diagnostic systems that count physical faults.

## Applying the rule

For Theseus the projection is the six-byte format from Experiment 35.
The [short decoder](../synthesis/generated/split.rs) returns no candidate
for an impossible syndrome or an unused rank. Those outcomes have
$r\ge2$. For a valid candidate the low seven status bits give zero
if the prefix was clean and a physical correction position otherwise.
The high bit indicates a local disagreement and never triggers a read.
On the correction path the kernel reads byte seven and uses the
existing long decoder. Only the low bit of that byte is active.

For example, the two histories in [the collision](split.md#exactly-where-the-shorter-frame-fails)
produce the same prefix one bit from the even report. One completion
is a single error from that report. The other is two errors from the
odd report. The receiver must read. The proof above also forces a read
when the opposite phase would give an invalid rank. One prefix error
plus a flipped final bit is already a two-error witness.

## Finite checks

Run from the repository root with Python 3.10 or later.

```sh
python3 research/lazy.py | cmp results/lazy.txt -
```

The checker uses the independent [projected parity model](../research/split.py)
and one stream at each of 779 generation and cursor prefixes. It tries
each estimate and every error mask of weight zero through two. On
each required read it also toggles the final bit to check that the
opposite decision is forced. Counts below apply separately to each
estimate condition.

| Active flips | Cases | Read last bit | Skip last bit |
| ---: | ---: | ---: | ---: |
| 0 | 779 | 0 | 779 |
| 1 | 38,171 | 37,392 | 779 |
| 2 | 916,104 | 608,496 | 307,608 |

The last row splits into 37,392 pairs involving bit 49 and 571,104
pairs that the short decoder would miscorrect. The other 307,608 pairs
already fail the short check. These are enumeration counts. They carry
no assumptions about real-world fault frequencies.

The rule optimizes only the last inspection in the specified order.
The frame still occupies seven bytes. A skipped byte may share a cache
line with the prefix. No conclusion about latency, bus traffic, energy
or the optimal order of arbitrary probes follows. Padding is outside
the channel and is not checked on skipped reads.
