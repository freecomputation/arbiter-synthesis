#!/bin/sh
# Run at the arbiter-synthesis root with Python 3 and Rust 2021.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
mkdir "$tmp/generated"
python3 synthesis/extend.py 41 > "$tmp/generated/phase.rs"
python3 synthesis/extend.py 42 > "$tmp/generated/extended.rs"
cmp synthesis/generated/phase.rs "$tmp/generated/phase.rs"
cmp synthesis/generated/extended.rs "$tmp/generated/extended.rs"
for invalid in 40 43 nope; do
    if python3 synthesis/extend.py "$invalid" > "$tmp/invalid" 2>/dev/null; then
        echo "unexpected acceptance of $invalid" >&2
        exit 1
    fi
    test ! -s "$tmp/invalid"
done
cat > "$tmp/corecheck.rs" <<'RS'
#![no_std]
#[path = "generated/phase.rs"]
pub mod phase;
#[path = "generated/extended.rs"]
pub mod extended;
RS
rustc --edition=2021 -D warnings --crate-type=lib -O "$tmp/corecheck.rs" -o "$tmp/libcorecheck.rlib"
rustc --edition=2021 -D warnings -O -C overflow-checks=yes --test synthesis/extended_test.rs -o "$tmp/check"
"$tmp/check"
echo 'PASS per payload (256 per code): [48,41] correct 48, reject 1128 pairs; [49,42] correct 49, reject 1176 pairs; padding rejected'
