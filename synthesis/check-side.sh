#!/bin/sh
# Run at the arbiter-synthesis root with Python 3, rustc and rustfmt.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
mkdir "$tmp/generated"
python3 synthesis/extend.py 42 > "$tmp/generated/extended.rs"
python3 synthesis/side.py > "$tmp/generated/side.rs"
cmp synthesis/generated/extended.rs "$tmp/generated/extended.rs"
cmp synthesis/generated/side.rs "$tmp/generated/side.rs"
rustfmt --edition 2021 --config skip_children=true --check synthesis/generated/side.rs
cat > "$tmp/corecheck.rs" <<'RS'
#![no_std]
#[path = "generated/side.rs"]
pub mod side;
RS
rustc --edition=2021 -D warnings --crate-type=lib -O "$tmp/corecheck.rs" -o "$tmp/libcorecheck.rlib"
rustc --edition=2021 -D warnings -O -C overflow-checks=yes --test synthesis/side_test.rs -o "$tmp/check"
"$tmp/check"
echo 'PASS side 256 payloads, each correcting 49 singles and rejecting 1128 frame pairs + 48 mixed pairs'
