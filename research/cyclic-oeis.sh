#!/bin/sh
# Run from the repository root with a local copy of https://oeis.org/stripped.gz.
# Each line of output after the summary identifies a matched OEIS entry.
set -eu
export LC_ALL=C
if [ "$#" -ne 1 ]; then
    echo "usage: sh research/cyclic-oeis.sh /path/to/stripped.gz" >&2
    exit 2
fi
input=$1
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
trap 'exit 1' HUP INT TERM
cargo build --offline --locked --release --bin ring_counts
counter="${CARGO_TARGET_DIR:-target}/release/ring_counts"
# Three fixed budgets and three fixed sizes, eight terms of each series.
for family in x1 x2 x3 n3 n4 n5; do
    for step in 1 2 3 4 5 6 7 8; do
        case "$family" in
            x*) n=$step; x=${family#x} ;;
            n*) n=${family#n}; x=$step ;;
        esac
        set --
        while [ "$#" -lt "$n" ]; do set -- "$@" "$x"; done
        "$counter" "$@" > "$work/one"
        awk -F, -v f="$family" -v i="$step" -v n="$n" '
            NR == 1 {next}
            NF != 5 || $1 != n || $2 !~ /^(none|holder|standard)$/ || seen[$2]++ {exit 1}
            {for (j=3; j<=5; j++) {
                if ($j !~ /^[0-9]+$/) exit 1
                print f, $2, j, i, $j
            }}
            END {if (NR != 4) exit 1}
        ' "$work/one" >> "$work/terms"
    done
done
awk '{
    k = $1 " " $2 " " $3
    if (++num[k] != $4) exit 1
    term[k,$4] = $5
    if ($4 >= 5) {
        line = ","
        for (i=$4-4; i<=$4; i++) line = line term[k,i] ","
        print line
    }
}
END {if (NR != 432) exit 1}' "$work/terms" > "$work/windows"
sort -u "$work/windows" > "$work/patterns"
gzip -dc < "$input" > "$work/db"
# Keep the delimiters. Do not allow a match inside a longer integer.
grep -E '^A000045 .*,1,1,2,3,5,8,13,' "$work/db" > /dev/null || {
    echo 'A000045 positive control failed' >&2
    exit 1
}
grep -E '^A[0-9]+ ' "$work/db" > "$work/sequences"
grep -F -f "$work/patterns" "$work/sequences" > "$work/hits" || [ "$?" -eq 1 ]
head -n 2 "$work/db"
printf 'series=54 windows=%d distinct=%d sequences=%d matches=%d\n' \
    "$(wc -l < "$work/windows")" "$(wc -l < "$work/patterns")" \
    "$(wc -l < "$work/sequences")" "$(wc -l < "$work/hits")"
cut -d ' ' -f1 "$work/hits"
