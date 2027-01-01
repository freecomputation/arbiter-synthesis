#!/bin/sh
# From the repository root, compile and compare the independent check.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
rustc --edition=2021 -D warnings -O -C overflow-checks=yes \
    research/independence.rs -o "$tmp/check"
"$tmp/check" > "$tmp/results.txt"
cmp results/independence.txt "$tmp/results.txt"
cat "$tmp/results.txt"
