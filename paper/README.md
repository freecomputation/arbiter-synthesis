# Minimum State for Arbitration and Outstanding Ownership Under Changing Admission

**Free Computation** · Research preprint · 31 December 2026

[Read the paper](minimum-state.pdf) · [LaTeX source](minimum-state.tex) · [Proof in Markdown](../docs/minimum-state.md) · [Research record](../research/README.md)

Theorems 1–3 characterize exactly which histories a deterministic
two-client controller must distinguish. Theorem 4 treats fair scheduling
when grants end within a round. The final section identifies earlier work
and the limits of the conclusions. This preprint has not been independently
peer reviewed. No priority claim is made.

## Reproduce

The paper links to the [code and data snapshot](https://github.com/freecomputation/arbiter-synthesis/tree/b0982b16a415ab9107a77906084ddff019999e06).
From the repository root, run `sh research/replay.sh` for a complete host
replay. The [verification guide](../results/verification.md) covers tools
and hardware evidence.

Use pdfLaTeX with Palatino, Latin Modern and the packages listed in
[the preamble](minimum-state.tex). No bibliography processor, shell
escape or network access is needed. The PDF was built on Linux with
pdfTeX 1.40.26, LaTeX2e 2024-11-01 patch level 2. Font and package versions
can change the byte representation of a rebuild.

```sh
set -eu
export TZ=UTC SOURCE_DATE_EPOCH=1798718400 FORCE_SOURCE_DATE=1
out=$(mktemp -d)
cp paper/minimum-state.tex "$out/"
for pass in 1 2
do
    (cd "$out" && pdflatex -no-shell-escape -interaction=nonstopmode -halt-on-error minimum-state.tex)
done
cmp paper/minimum-state.pdf "$out/minimum-state.pdf"
sha256sum -c paper/SHA256SUMS
```

## Suggested citation

Free Computation. *Minimum State for Arbitration and Outstanding Ownership
Under Changing Admission*. Research preprint, 31 December 2026.
[Source repository](https://github.com/freecomputation/arbiter-synthesis/tree/main/paper).
