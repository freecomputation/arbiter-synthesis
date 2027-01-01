#!/bin/sh
# From the repository root. Check both the host compiler and its outputs.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
rustc --edition=2021 -D warnings -C overflow-checks=yes -O \
    src/bin/handoff.rs -o "$tmp/handoff"
for name in rotor delayed; do
    "$tmp/handoff" emit "synthesis/$name.mealy" > "$tmp/$name.rs"
    "$tmp/handoff" report "synthesis/$name.mealy" > "$tmp/$name.txt"
    "$tmp/handoff" verify "synthesis/$name.mealy" "$tmp/$name.txt"
    cmp "synthesis/generated/$name.rs" "$tmp/$name.rs"
    cmp "synthesis/generated/$name.txt" "$tmp/$name.txt"
    { echo '#![no_std]'; cat "$tmp/$name.rs"; } > "$tmp/wrap.rs"
    rustc --edition=2021 -D warnings --crate-type lib "$tmp/wrap.rs" \
        -o "$tmp/$name.rlib"
    echo "$name"
    cat "$tmp/$name.txt"
    sha256sum "$tmp/$name.rs" "$tmp/$name.txt"
done
