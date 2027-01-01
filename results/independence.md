# Checking the independent-update bound

**Free Computation · 1 January 2027** · [Theorem and proof](../docs/independence.md) ·
[Rust source](../research/independence.rs) · [Captured totals](independence.txt) ·
[First passing run](https://github.com/freecomputation/arbiter-synthesis/actions/runs/53107321823) ·
[Replay and full Cargo suite](https://github.com/freecomputation/arbiter-synthesis/actions/runs/53107517514)

The standalone checker found a forest for each of the **8,365,257**
distinguishable cases in the two five-state sweeps. It separately
constructed a machine attaining the ideal bound for every one of the
**5,231** naturally labeled partial orders of sizes one through six.
The count-vector control also reproduced the failure of the bound
for an arbitrary shortest word.

## Five-state systems

| Family | Operator tuples | Test and start-pair cases | Distinguishable | More ideals than ordinary prefixes | Bound attained |
| --- | ---: | ---: | ---: | ---: | ---: |
| Two commuting maps | 71,565 | 10,734,750 | 8,298,480 | 9,480 | 1,968,560 |
| Three maps with partial commutation | 484 | 72,600 | 66,777 | 35 | 4,522 |

For two labels the checker tries all ordered pairs of the $5^5$ maps
on five labeled states and retains every commuting pair. For three
labels it draws 25,000 ordered triples deterministically, retaining
those with one or two commuting pairs. The sample uses a wrapping
32-bit recurrence with seed 1727, multiplier 1664525 and increment
1013904223. Reducing each new value modulo 3125 selects a map whose
five images are its base-five digits, least significant first. The
sample counts draws, with no assumption of statistical independence.

Each tuple gets all 15 nonconstant binary tests up to taking the
complement and all ten unordered pairs of distinct states. A test
partitions the five states into two initial blocks. At most three
strict refinements can occur. The checker tabulates replies to every
word of length zero to three and checks that equal signatures have
equal successor signatures under every label. This last check verifies
that the partition has stabilized.

The first differing reply in length and count-vector order selects a
witness. A stable sort retains enumeration order for any remaining ties.
The checker builds its full dependence order, enumerates all ideals and
uses disjoint sets to detect loops, parallel edges and longer cycles
after merging equivalent states. It also checks the width inequality.
The last column uses the behavioral quotient of **all five states**.
The forest itself involves only the pair's descendants, so it also
certifies the smaller reachable-set bound. Counts include repeated
isomorphism types. Cases with no finite separation are excluded from
the last three columns.

## Attainment by partial orders

A natural labeling has each predecessor numbered below its successor.
The checker enumerates all subsets of forward edges and keeps exactly
the transitive relations. Different natural labelings can represent
isomorphic orders. Every finite order admits at least one such labeling.

| Events | Orders | Total ideals | Orders attaining the width bound |
| ---: | ---: | ---: | ---: |
| 1 | 1 | 2 | 1 |
| 2 | 2 | 7 | 2 |
| 3 | 7 | 40 | 4 |
| 4 | 40 | 357 | 7 |
| 5 | 357 | 4,824 | 11 |
| 6 | 4,824 | 96,428 | 16 |

Each order yields a prefix machine and an absorbing state. The checker
verifies the independent transitions commute everywhere, reconstructs
the original order, measures shortest distances by breadth-first search
and checks all states are distinct by partition refinement. The full
ideal is first reached after exactly one update per event, while the
absorbing state can never pass the test. All edge sets pass the forest
check. Every feasible width in this range attains the width bound for
at least one order.

## Control and reproduction

The countdown control checks all words through length five and the
twelve distinct behavioral classes. A ternary test distinguishes waiting
from either final parity. In an earlier draft a binary observation merged
two states. The partition check exposed that error before publication.
With the ternary test the shortest word `aabbb` produces a cycle.
The count-minimal shortest word `bbbbb` passes.

From the repository root with a POSIX shell, Rust 1.85 or later and a
host linker, run the following command.

```sh
sh research/check-independence.sh
```

The [script](../research/check-independence.sh) compiles the checker
with warnings denied and overflow checks enabled, runs it and compares
its standard output byte for byte to [the record](independence.txt).
The recorded run used Rust 1.100.1 on Ubuntu 24.04. No third-party
dependencies, network access or project build are needed for the
local replay. The finite checks test the argument on these instances.
The general result rests on the [written proof](../docs/independence.md).
