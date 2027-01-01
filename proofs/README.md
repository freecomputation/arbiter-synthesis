# Machine-checked parts of the arbitration proofs

Run from the repository root with **Lean 4.8.0**, no Lake project,
Mathlib or external packages. The files use only modules in the Lean
distribution. The command treats warnings as errors.

```sh
set -eu
lean --version
for file in proofs/*.lean
do
    lean -DwarningAsError=true "$file"
done
```

| File | What the Lean kernel checks |
| --- | --- |
| [Order.lean](Order.lean) | The cyclic comparator agrees with modular distance. The winner selector returns a first element. Two pointers agreeing on the entire live set agree on every eligible subset and conversely. |
| [Turn.lean](Turn.lean) | A default-order list permits a future nondefault contest exactly when it passes the forced-prefix test. Every such list has a plan using only forced heads and a final contest. The plan length arithmetic gives the uniform upper bound given the seven additional commands. |
| [Serial.lean](Serial.lean) | For arbitrary deterministic machines, current acceptance and stale rejection force an injective state map on the selected live histories. A finite pigeonhole proof gives the finite lower bound and the impossibility of unbounded exact matching with finitely many states. A concrete unbounded machine realizes the matching contract. |

## Formal boundary

[The full command model and paper proofs](../docs/milestone-8.md) explain
why these statements apply to arbitration. The projection in `Turn.lean`
retains the live order and classifies each live client as forced, idle on
its last issue, or able to repeat. A repeatable client's queue status
does not affect the existence of a turn-making contest. If it is first,
it can win and stay live. If an idle single-use client precedes it,
that earlier client can be skipped.

The abstract edit relation permits additional deletions and reductions.
A negative result therefore covers every path represented by those edits.
The positive direction constructs a restricted plan with no arbitrary
deletions. The mapping from concrete commands to edits, the other fields
of the equivalence proof, the exact depth lower bounds, the counting
recurrence and the rank theorem are proved on paper. The Rust tests
check finite instances. There is no verified compiler or end-to-end
proof connecting the Rust implementation to Lean.

## Inspect dependencies

The source files have no proof holes or user-supplied axioms. For example,
inspect the axioms used by the top-level results without editing the sources.

```sh
set -eu
tmp=$(mktemp -d)
check_result() {
    cat "proofs/$1.lean" > "$tmp/$1.lean"
    printf '\n#print axioms %s\n' "$2" >> "$tmp/$1.lean"
    lean -DwarningAsError=true "$tmp/$1.lean"
}
check_result Order Arbiter.Ring.exact_turn
check_result Turn Arbiter.Turn.detector
check_result Turn Arbiter.Turn.uniform_bound
check_result Serial Serial.no_finite_stale_checker
```

The order and arithmetic tactics may depend on standard Lean foundations.
The serial argument imports only `Init`.
