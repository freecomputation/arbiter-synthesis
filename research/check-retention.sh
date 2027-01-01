#!/bin/sh
# From the repository root. All comparisons are offline.
set -eu
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
trap 'exit 1' HUP INT TERM
compile_test() {
    rustc --edition=2021 -D warnings --test -O -C overflow-checks=yes "$1" -o "$2"
}
compile_test research/retention.rs "$out/retention"
"$out/retention" --nocapture --test-threads=1 > "$out/retention.log"
{
    echo 'family,contexts,bits,local_delay,max_distance'
    grep -E '^(Copy|Affine|Delete|Arbitrary),' "$out/retention.log"
} > "$out/retention.csv"
cmp research/retention.csv "$out/retention.csv"
grep '^test result:' "$out/retention.log"
cat src/bin/ring_reference.rs research/ring-exposure.rs > "$out/ring.rs"
compile_test "$out/ring.rs" "$out/check"
"$out/check" --exact separation_of_spent_admissions --nocapture > "$out/ring.log"
grep -E '^(budgets,mode,|[1-4]+,(none|holder),)' "$out/ring.log" > "$out/ring.csv"
cmp research/ring-exposure.csv "$out/ring.csv"
grep '^test result:' "$out/ring.log"
echo 'Both tables agree.'
