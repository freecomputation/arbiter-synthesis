#!/bin/sh
# Run at the arbiter-synthesis root with Python 3, rustc and rustfmt.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
mkdir "$tmp/generated"
python3 synthesis/extend.py 42 > "$tmp/generated/extended.rs"
python3 synthesis/side.py > "$tmp/generated/side.rs"
python3 synthesis/split.py > "$tmp/generated/split.rs"
for module in extended side split; do
    cmp "synthesis/generated/$module.rs" "$tmp/generated/$module.rs"
done
rustfmt --edition 2021 --config skip_children=true --check synthesis/generated/split.rs
cat > "$tmp/corecheck.rs" <<'RS'
#![no_std]
#[path = "generated/split.rs"]
pub mod split;
RS
rustc --edition=2021 -D warnings --crate-type=lib -O "$tmp/corecheck.rs" -o "$tmp/libcorecheck.rlib"
rustc --edition=2021 -D warnings -O -C overflow-checks=yes --test synthesis/split_test.rs -o "$tmp/check"
"$tmp/check"
echo 'PASS split 256 payloads with both estimates. Each 48-bit trial corrects 48 singles and classifies 1128 pairs. Each 49-bit trial corrects 49 singles and rejects 1176 pairs.'
