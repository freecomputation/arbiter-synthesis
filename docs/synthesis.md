# Compiling a minimum handoff from a finite protocol

**Free Computation · 1 January 2027** · [Compiler](../src/bin/handoff.rs) · [Certificate checker](../src/bin/handoff/verify.rs) · [Measurements](../results/synthesis.md) · [Theseus](https://github.com/freecomputation/theseus)

A replacement controller must return the same replies as the controller
it replaces. Which facts must cross the boundary? In the eight-sector
example the new controller needs the next position. It can discard the
command that led there. In a second example a pending bit matters even
though the first three commands cannot expose it.

Theseus milestones 25 and 26 turn the [retention criterion](retention.md)
into an executable procedure. The user supplies a complete finite model
and chooses the observations. The tool computes what that observer can
distinguish and emits the implementation. Finite-state minimization and
distinguishability are [established results](../research/prior-art.md).
The engineering work here connects a checked certificate, a generated
Rust module and the same inputs used for the handoff experiments.

## Try it

From the repository root with Rust 1.85 or newer and Cargo, run

```sh
cargo build --offline --locked --release --bin handoff
target/release/handoff report synthesis/delayed.mealy > delayed.txt
target/release/handoff verify synthesis/delayed.mealy delayed.txt
target/release/handoff emit synthesis/delayed.mealy > delayed.rs
```

Use `sh synthesis/check.sh` to rebuild both examples, compare all four
artifacts byte for byte, compile as `no_std` libraries and exercise the
compiled functions. Pass one or more table paths to check new protocols
in a temporary directory, for example `sh synthesis/check.sh my.mealy`.
The script requires a POSIX shell, `mktemp`, `cmp`, `sha256sum` and
`rustc`. The compiler itself uses only the Rust standard library.

## Contract

A table has one start state and a nonempty command alphabet. Each
command produces exactly one observable reply and one deterministic
successor. Model rejection as an explicit reply and transition. Every
command word is admissible after every reachable state. Handoff can
occur between any two commands, including before the first. Both sides
share a fixed table and numbering. The receiver learns no information
about the prior history except through the handoff code.

The table syntax is `mealy STATES COMMANDS START`, followed by one row
per state. A row begins with the state ID and has one `NEXT/REPLY` cell
per command, in order from command zero. For example, this machine
records its last input but always replies zero.

```text
mealy 2 2 0
0 0/0 1/0
1 0/0 1/0
```

IDs range from zero through the count minus one. Fields are unsigned
decimal 32-bit integers separated by whitespace. Replies are labels
whose equality defines what can be observed. Blank lines and text after
`#` are ignored. Rows can appear in any order. The parser rejects
duplicate or missing states, invalid targets and incorrect row widths,
including in unreachable rows. The two rows above represent one behavior
and require zero bits. See [rotor](../synthesis/rotor.mealy) and
[delayed](../synthesis/delayed.mealy) for larger examples.

## Milestone 25 — determine the necessary state

Let $R$ be the states reached from the start by finite command words.
Write $o(s,a)$ for the visible reply to command $a$ and $t(s,a)$ for
its successor. The compiler explores $R$ and starts with every state
in $R$ in one block. In round $h+1$, group rows by the vector

$$
\big( (o(s,a), [t(s,a)]_h) \big)_{a \in A}.
$$

Here $[u]_h$ denotes the block of $u$ after round $h$. Codes are assigned
in increasing order of the smallest reachable raw state in each block.

**Lemma.** Two states share a block after round $h$ exactly when their
reply sequences agree on every word of length at most $h$.

**Proof.** The empty word reveals nothing. For a nonempty word, compare
the replies on its first command, then the replies from the successors
on the remaining word. The induction hypothesis makes these comparisons
exactly the signature test above. ∎

Each change strictly refines the partition. At most $|R|-1$ changes are
possible. An unchanged round is a fixed point, so the final partition
captures agreement on words of every finite length. For a pair first
split at round $h$, choose the least command explaining that split.
Either it immediately distinguishes the pair and $h=1$, or its successors
first split at round $h-1$. An earlier successor split would contradict
minimality of $h$. Repeating this rule gives the lexicographically first
shortest distinguishing word.

`report` lists the reachable code and representative for each source row,
marks unreachable rows, gives the quotient transition table and supplies
one distinguishing word for every unordered pair of different codes.
In a `witness X Y ...` line the remaining integers are commands. For
example, [the delayed report](../synthesis/generated/delayed.txt) has
`witness 0 1 0 0 0 1`. Starting in class 0 or 1, three ticks followed
by a read give different replies only at the read.

## Checking a certificate

`verify` uses a separate traversal to check reachability, then checks
code numbering, representatives, initial code, width, every reachable
transition and every pair of codes. It uses the same table parser as
the compiler. It never invokes refinement or the witness generator.

For each pair, consider every possible first command. Unequal replies
give a candidate length of one. Equal replies and equal successor codes
give no candidate. Otherwise the candidate is one plus the recorded
word length for the unordered successor pair. The checker insists on
the least candidate length, the least command attaining it and exactly
the successor pair's recorded suffix, empty for unequal replies.

These local equations are sufficient. Following a chosen command
decreases the certified length by one until the replies differ, so a
recorded word really distinguishes. Conversely, induction on the length
of any distinguishing word shows the certified length cannot be larger.
Its first command is a candidate and its remaining commands distinguish
the corresponding successors whenever the first replies agree. The
tie rule then gives the first shortest word. Cyclic claims with no
actual distinguishing reply cannot pass this check.

## Milestone 26 — generate a handoff implementation

**Theorem.** If the verified partition has $C$ classes, the minimum
number of handoff values is $C$. The minimum fixed width is
$\lceil \log_2 C \rceil$ bits.

**Necessity.** Choose one reachable representative per code. If the
sender uses fewer than $C$ values, two representatives share one. The
receiver then starts identically for both. Running the certified word
for those codes requires two different reply sequences, a contradiction.

**Sufficiency.** Send the class number. Every member gives the same
reply and the same successor class for each command, as checked against
the class representative. Decoding to that representative therefore
preserves all future replies by induction, including across repeated
handoffs. The same reasoning permits running directly on class numbers.
The integers from zero through $C-1$ fit in the claimed width, with the
sole value zero implicit when $C=1$. ∎

`emit` writes a self-contained Rust 2021 module. The [rotor module](../synthesis/generated/rotor.rs)
and [delayed module](../synthesis/generated/delayed.rs) require neither
an allocator nor a standard library. The interfaces use `usize` on a
target wide enough for the table's numbers.

| Item | Meaning |
| --- | --- |
| `CLASSES`, `BITS`, `START_CODE` | Number of behaviors, minimum fixed width and code of the specified start |
| `encode(raw)` | Class number of a reachable raw state |
| `decode(code)` | Least reachable raw representative |
| `step(raw, command)` | Exact source transition as `(next_raw, reply)` |
| `step_code(code, command)` | Minimum-state transition as `(next_code, reply)` |

All four functions return `Option`. Invalid arguments, unreachable raw
states and unused codes return `None`. In particular
`encode(decode(c)?) == Some(c)` for valid codes. The opposite round trip
can change raw state. For example a rotor at raw state 9 encodes to 4
and decodes to 8. Both output sector 4 next.

## Scope and cost

The width counts information conveyed by one fixed-width handoff.
The generated API uses machine words. The caller chooses packing,
transport, synchronization and integrity checks. If the receiver can
read a surviving device or log, or if transfers occur only at selected
states, the necessary information can change. The observer must include
every effect that matters, such as write addresses, payloads, failures
or timing when relevant. The compiler has no way to infer omissions.

The model is explicit. With $r$ reachable states, $n$ declared states
and $k$ commands, a refinement round costs at most
$O(n + rk\log(r+1))$ time using ordered maps. Emission needs no history
of earlier partitions. Reporting retains up to $r$ partitions and can
print $O(C^3)$ command symbols across all pair witnesses. Large protocols
may need a different representation. The [replay harness](../synthesis/replay.rs)
checks the compiled functions for each supplied table. The proof concerns
the abstract transition system. There is no formal verification of the
Rust toolchain, real device or operating system here.

## Extension to several possible receivers

The [Theseus experiments 44–45](https://github.com/freecomputation/theseus/tree/main/continuity)
alter the contract above. The receiver can be chosen after a label is
sent, and each receiver sees a private context and a projection of the
replies. An acceptable label for a single use can be inadequate for
another transfer. See the [closed-cover argument](https://github.com/freecomputation/theseus/blob/main/continuity/theory.md)
and [explicit shift-register bound](https://github.com/freecomputation/theseus/blob/main/continuity/relay-bound.md).
These use a separate Python compiler with a JSON input format and preserve
the original Rust tool and its table format.
