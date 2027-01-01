# Research papers on arbitration

**Free Computation** · Research preprints · 1 January 2027

## 3. Memory After Authority Expires

*Sharp bounds on distinguishing histories in deterministic controllers*

[Read the paper](retention.pdf) · [LaTeX source](retention.tex) · [Results and precedents](../docs/retention.md) · [Reproduction](../research/check-retention.sh)

This paper characterizes the information needed to distinguish expired
permissions and proves a sharp bound for records updated only by deletion.
It also derives an exact pairwise separation formula for the original
cyclic protocol. [Formal scope](../proofs/) · [Extremal examples](../research/retention.csv) · [Ring pairs](../research/ring-exposure.csv)

## 2. When Does a Spent Client Still Matter?

*Exact State Counts and Separation Depths in Cyclic Arbitration*

[Read the paper](cyclic-arbitration.pdf) · [LaTeX source](cyclic-arbitration.tex) · [Theorems](../docs/milestone-8.md) · [Counting argument](../docs/ring-counting.md)

For a ring of any size, this paper identifies precisely when an exhausted
client's admission can still influence the winner. It derives a recurrence
for exact minimum states, sharp distinguishing lengths and a second bound
for overlapping holdings. It also treats the cost of rejecting arbitrarily
old tickets. [Reproduction guide](../results/milestone-8.md) · [Lean proofs and limits](../proofs/)

The [1 January 2027 literature review](../research/cyclic-priority.md)
identifies earlier work on MS3, probabilistic machines and expectation
semirings. A [subsequent corollary](../research/contest-distance.md)
gives the exact conditions under which two contested grants are necessary.
The December preprint is unchanged.

## 1. Minimum State for Arbitration and Outstanding Ownership Under Changing Admission

[Read the paper](minimum-state.pdf) · [LaTeX source](minimum-state.tex) · [Proof in Markdown](../docs/minimum-state.md) · [Research record](../research/README.md)

Theorems 1–3 characterize exactly which histories a deterministic
two-client controller must distinguish. Theorem 4 treats fair scheduling
when grants end within a round. The final section identifies earlier work
and the limits of the conclusions. All three papers are preprints without
independent peer review. No priority claim is made.

## Reproduce

The papers link to the [first snapshot](https://github.com/freecomputation/arbiter-synthesis/tree/b0982b16a415ab9107a77906084ddff019999e06)
and [second snapshot](https://github.com/freecomputation/arbiter-synthesis/tree/20818e772a9c865a2a4d0453fccd9d310a0786b7).
From the repository root, run `sh research/replay.sh` for a complete host
replay of the first two studies. Run `sh research/check-retention.sh` for
the third. The [verification guide](../results/verification.md) covers tools
and hardware evidence.

Use pdfLaTeX with Palatino, Latin Modern and the packages listed in
[the preamble](minimum-state.tex). No bibliography processor, shell
escape or network access is needed. Both PDFs were built on Linux with
pdfTeX 1.40.26, LaTeX2e 2024-11-01 patch level 2. Font and package versions
can change the byte representation of a rebuild.

```sh
set -eu
export TZ=UTC SOURCE_DATE_EPOCH=1798718400 FORCE_SOURCE_DATE=1
out=$(mktemp -d)
for study in minimum-state cyclic-arbitration retention
do
    if [ "$study" = retention ]; then export SOURCE_DATE_EPOCH=1798761600; fi
    cp "paper/$study.tex" "$out/"
    for pass in 1 2
    do
        (cd "$out" && pdflatex -no-shell-escape -interaction=nonstopmode -halt-on-error "$study.tex")
    done
    cmp "paper/$study.pdf" "$out/$study.pdf"
done
sha256sum -c paper/SHA256SUMS
```

## Suggested citations

Free Computation. *Memory After Authority Expires. Sharp Bounds on
Distinguishing Histories in Deterministic Controllers*. Research preprint,
1 January 2027. [Paper 3](https://github.com/freecomputation/arbiter-synthesis/blob/main/paper/retention.pdf).

Free Computation. *When Does a Spent Client Still Matter? Exact State Counts
and Separation Depths in Cyclic Arbitration*. Research preprint, 31 December
2026. [Paper 2](https://github.com/freecomputation/arbiter-synthesis/blob/main/paper/cyclic-arbitration.pdf).

Free Computation. *Minimum State for Arbitration and Outstanding Ownership
Under Changing Admission*. Research preprint, 31 December 2026.
[Source repository](https://github.com/freecomputation/arbiter-synthesis/tree/main/paper).
