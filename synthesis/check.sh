#!/bin/sh
# From the repository root. With no arguments, compare the two pinned examples.
# With arguments, generate and verify each supplied .mealy file in isolation.
set -eu
tmp=$(mktemp -d)
tmp=$(cd "$tmp" && pwd)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
rustc --edition=2021 -D warnings -C overflow-checks=yes -O \
    src/bin/handoff.rs -o "$tmp/handoff"

check_table() {
    spec=$1
    name=$2
    printf '%s\n' "${spec##*/}"
    "$tmp/handoff" emit "$spec" > "$tmp/$name.rs"
    "$tmp/handoff" report "$spec" > "$tmp/$name.txt"
    "$tmp/handoff" verify "$spec" "$tmp/$name.txt"
    if [ "$name" != custom ]; then
        cmp "synthesis/generated/$name.rs" "$tmp/$name.rs"
        cmp "synthesis/generated/$name.txt" "$tmp/$name.txt"
    fi
    { echo '#![no_std]'; cat "$tmp/$name.rs"; } > "$tmp/wrap.rs"
    rustc --edition=2021 -D warnings --crate-type lib "$tmp/wrap.rs" \
        -o "$tmp/$name.rlib"
    HANDOFF_MODULE="$tmp/$name.rs" rustc --edition=2021 -D warnings \
        synthesis/replay.rs -o "$tmp/replay"
    "$tmp/replay" "$spec" "$tmp/$name.txt"
    (cd "$tmp" && sha256sum "$name.rs" "$name.txt")
}

if [ "$#" -eq 0 ]; then
    check_table synthesis/rotor.mealy rotor
    check_table synthesis/delayed.mealy delayed
else
    for spec in "$@"; do check_table "$spec" custom; done
fi
