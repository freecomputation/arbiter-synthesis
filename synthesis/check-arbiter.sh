#!/bin/sh
# Recompile the archived two-client arbitration experiment at cap two.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
rustc --edition=2021 -D warnings synthesis/arbiter.rs -o "$tmp/export"
xz -dc results/arbiter-transitions.csv.xz > "$tmp/raw.csv"
"$tmp/export" "$tmp" < "$tmp/raw.csv"
sh synthesis/check.sh "$tmp/compact.mealy" "$tmp/detailed.mealy" \
    "$tmp/failure.mealy" > "$tmp/results"
cat "$tmp/results"
grep -Fxq 'compiled Rust: 2584 reachable transitions, 101 codes, 7 bits' "$tmp/results"
grep -Fxq 'compiled Rust: 2584 reachable transitions, 138 codes, 8 bits' "$tmp/results"
grep -Fxq 'compiled Rust: 7479 reachable transitions, 263 codes, 9 bits' "$tmp/results"
