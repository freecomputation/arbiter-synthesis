#!/bin/sh
# From the arbiter-synthesis repository root, with Python 3 and Rust 2021.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
trap 'exit 1' HUP INT TERM
mkdir "$tmp/generated"
python3 synthesis/protect.py 42 > "$tmp/generated/protected.rs"
cmp synthesis/generated/protected.rs "$tmp/generated/protected.rs"
for invalid in 0 -1 58 nope; do
    if python3 synthesis/protect.py "$invalid" > "$tmp/invalid" 2>/dev/null; then
        echo "unexpected acceptance of $invalid" >&2
        exit 1
    fi
    test ! -s "$tmp/invalid"
done
cat > "$tmp/corecheck.rs" <<'RS'
#![no_std]
#[path = "generated/protected.rs"]
pub mod protected;
RS
rustc --edition=2021 -D warnings --crate-type=lib -O "$tmp/corecheck.rs" -o "$tmp/libcorecheck.rlib"
cp synthesis/protected_test.rs "$tmp/check.rs"
printf '\n#[test]\nfn generated_widths() {\n' > "$tmp/grid"
k=1
while [ "$k" -le 57 ]; do
    python3 synthesis/protect.py "$k" > "$tmp/p$k.rs"
    printf 'mod p%s;\n' "$k" >> "$tmp/check.rs"
    printf '    check(%s, p%s::encode, p%s::decode);\n' "$k" "$k" "$k" >> "$tmp/grid"
    k=$((k + 1))
done
cat "$tmp/grid" >> "$tmp/check.rs"
echo '}' >> "$tmp/check.rs"
rustc --edition=2021 -D warnings -O -C overflow-checks=yes --test "$tmp/check.rs" -o "$tmp/check"
"$tmp/check"
echo 'PASS payload widths 1..57, 4096 x 48 corrections, 1128 double errors (255 rejected, 873 aliases)'
