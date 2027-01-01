# Minimum handoff experiments

**Free Computation · 1 January 2027** · [Contract and proof](../docs/synthesis.md) · [Raw output and SHA-256](synthesis.txt) · [Verification workflow](../.github/workflows/handoff.yml)

The same two-client graph needs **seven bits** when the observer sees
compact replies and **eight bits** when the observer sees detailed replies.
A sector controller can discard its previous command at every handoff.
A pending flag in a different controller must survive even when every
test of length three or less fails to reveal it.

## Results

For each row the compiler removed unreachable states, produced a minimum
code, emitted Rust and supplied a shortest witness for each distinct
class pair. The checker verified the partition and all witnesses. The
replay harness compared the compiled raw and quotient transitions with
every reachable state and command in the input.

| Contract | Reachable / declared | Commands | Codes | Bits | Reachable transitions | Pairs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Eight-sector rotor | 16 / 16 | 2 | 8 | 3 | 32 | 28 |
| Delayed read | 16 / 17 | 4 | 5 | 3 | 64 | 10 |
| Compact arbitration | 152 / 152 | 17 | 101 | 7 | 2,584 | 5,050 |
| Detailed arbitration | 152 / 152 | 17 | 138 | 8 | 2,584 | 9,453 |
| Detailed arbitration with failures | 277 / 277 | 27 | 263 | 9 | 7,479 | 34,453 |

Bits measure the minimum information in a fixed-width handoff when
the receiver has no other evidence about past commands. A compiler
can emit the same transition behavior using different machine-word
layouts. These counts say nothing about the total memory of a driver,
the size of a disk record or the instruction count of a compiled module.

## Eight-sector rotor

[Table](../synthesis/rotor.mealy) · [Certificate](../synthesis/generated/rotor.txt) · [Rust module](../synthesis/generated/rotor.rs)

Let $p$ be a position in $0,\ldots,7$ and $b$ the previous command.
The start is raw state 0. A command $a$ in $\{0,1\}$ returns $p$ and
sets the next position to $(p+1+a)\bmod 8$ and the previous command
to $a$. Every position is reachable by repeated zero commands. A one
command from the position two steps earlier reaches the same position
with the other flag value.

- Raw state $2p+b$ encodes to $p$. Code $p$ decodes to raw state $2p$.
- Either command separates different positions immediately. The
  certificate uses command 0 for all 28 pairs.
- Truncating the payload to two bits maps position 4 to 0. After
  decoding, the next command returns the wrong sector.

This example supplies the three-bit transition module for the
[Theseus](https://github.com/freecomputation/theseus) disk experiment.
The host test observes the sector index. It does not exercise physical
I/O, validate payload durability or test an in-flight command.

### Execution in Theseus

[Guest and observer](https://github.com/freecomputation/theseus/tree/9bd3fa35c1a7423e97122f855fc6cd0622c76f44/exchange) ·
[Recorded boots](https://github.com/freecomputation/theseus/blob/9bd3fa35c1a7423e97122f855fc6cd0622c76f44/exchange/results.txt) ·
[Reproduction](https://github.com/freecomputation/theseus/actions/runs/53109983381)

The QEMU experiment compares its copy of the generated module with
[the compiler output at the tested revision](https://github.com/freecomputation/arbiter-synthesis/blob/922fcc9e6aba404992cbdfddb3b26524c4f93ea7/synthesis/generated/rotor.rs).
Both kernel builds reconstruct a representative with the previous
command bit cleared. The same 101 requests ran under two fixed owners
and four alternating configurations. Every committed report and disk
image matched, although the two drivers issued different numbers of
commands. Replacing the first retained cursor with a different valid
cursor and recomputing the check word changed all 100 subsequent
reports. Both computations still ended with the same arithmetic sum.

The generated three bits concern the cursor alone. Including the stream
word and generation gives 42 meaningful bits in a 16-byte compact frame.
The [capacity proof](https://github.com/freecomputation/theseus/blob/9bd3fa35c1a7423e97122f855fc6cd0622c76f44/equivalence/Private.lean)
assumes a report before the receiver consults any other history. The
guest carries this state across completed I/O boundaries.

## Delayed read

[Table](../synthesis/delayed.mealy) · [Certificate](../synthesis/generated/delayed.txt) · [Rust module](../synthesis/generated/delayed.rs)

The low bit records a trace flag. The next bit records a pending event.
The two high bits hold a phase from 0 to 3. Tick advances the phase
with saturation. Read toggles the trace bit and reports 1 exactly when
a pending event is in phase 3. Arm and clear set the raw state to 2
and 0 respectively. Only read can return 1.

All eight reachable states without a pending event share a class.
With an event pending, each phase requires its own class. The trace
bit never matters. The representatives are 0, 2, 6, 10 and 14.
A separate row 16 can return 2 but cannot be reached. The generated
module rejects that row and the unused three-bit codes 5, 6 and 7.

Starting at 0 or 2, the sequence tick, tick, tick, read returns
`0 0 0 0` or `0 0 0 1`. No shorter test distinguishes these starts.
The [compiled test](../tests/handoff.rs) performs an encode and decode
after each command. Clearing the pending bit loses the fourth reply.

## Two-client arbitration

The [adapter](../synthesis/arbiter.rs) extracts the two-issue cases from
the [archived transition table](arbiter-transitions.csv.xz) produced
by the [runtime audit](../src/bin/arbiter_audit.rs). Compact observations
distinguish rejection, acceptance, a grant to A and a grant to B.
Detailed observations preserve each reply by adding six to the signed
label. The first two cases share exactly the same state graph and
command alphabet. Only the reply labels change. The third adds failure
and fence events and uses detailed replies.

All three minima agree with the [previous audit](arbiter-audit.csv)
and [two-client proof](../docs/minimum-state.md). This experiment
regenerates implementations and checks them against the archive.
The three large modules and reports are built in temporary directories.
Their hashes are recorded as `custom.rs` and `custom.txt` under each
table name in the [replay output](synthesis.txt).

## Exhaustive cross-check and controls

The [compiler tests](../src/bin/handoff/tests.rs) enumerate all labeled
three-state machines with two commands and two replies. Each of the
six table cells has six possibilities. The sweep tested all
$6^6 = 46{,}656$ tables with each of three starts, for **139,968**
cases. It used Boolean transitive closure to check reachability and a
breadth-first search of ordered raw-state pairs to check equivalence
and the first shortest distinguishing word. Each case also passed the
[certificate checker](../src/bin/handoff/verify.rs).

| Reachable behavior classes | Cases |
| ---: | ---: |
| 1 | 31,104 |
| 2 | 40,752 |
| 3 | 68,112 |

Among 290,304 reachable unordered raw pairs across these cases, 35,568
merged and 254,736 separated. The longest shortest witness had length
two. This sweep checks minimization, witnesses and certificates. The
five named contracts and two additional edge cases exercise actual
Rust emission and compilation.

Other tests reject malformed tables, invalid raw states and commands,
wrong counts, altered transitions, invalid representatives, missing
witnesses, nonminimal or incorrectly ordered words and a false split
of two equivalent states. The workflow compiles an additional one-class
case requiring zero bits and a two-class case with start code 1.

## Reproduction

An [initial verification run](https://github.com/freecomputation/arbiter-synthesis/actions/runs/53109449216)
used Rust 1.100.1 on an Ubuntu 24.04 hosted runner. The complete suite
passed 77 tests, including eight compiler and integration tests.
From the repository root with Rust, Cargo, a POSIX shell, GNU core
utilities, `cmp`, `diff` and `xz` installed, run

```sh
set -eu
sh synthesis/check.sh > replay.txt
sh synthesis/check-arbiter.sh >> replay.txt
diff -u results/synthesis.txt replay.txt
cargo test --offline --locked --release -- --nocapture
```

A successful comparison prints no differences. The compiler, replay
and tests require no third-party Rust dependencies.
