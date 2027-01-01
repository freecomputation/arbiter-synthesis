# Run with "sh research/replay.sh" at the repository root.
# Requires Rust, Cargo, cmp, diff and mktemp. No network access needed.
set -eu
out=$(mktemp -d)
trap 'rm -rf "$out"' EXIT
export CARGO_HOME="$out/cargo"
export CARGO_TARGET_DIR="$out/target"
export CARGO_BUILD_JOBS=1
cargo test --locked --offline
cargo test --locked --offline --release
cargo build --locked --offline --release --bins --lib
bin="$CARGO_TARGET_DIR/release"
"$bin/demo" > "$out/lifecycle.txt"
"$bin/census" > "$out/census.txt"
"$bin/reference" > "$out/reference.txt"
"$bin/bundles" > "$out/bundle-lifecycle.txt"
"$bin/bundle_census" > "$out/bundle-census.txt"
"$bin/bundle_census" --csv > "$out/census.csv"
"$bin/bundle_reference" > "$out/reference.csv"
cmp "$out/census.txt" "$out/reference.txt"
cmp "$out/census.csv" "$out/reference.csv"
for name in ownership composition hardware persistence
do
    "$bin/$name" > "$out/$name.txt"
done
for name in lifecycle census bundle-lifecycle bundle-census ownership composition hardware persistence
do
    diff -u "results/$name.txt" "$out/$name.txt"
done

# Exercise the archived file as it was written and build the independent
# reference outside Cargo. Compare the original and the new sweep.
rustc --edition=2021 -D warnings -O research/archive/arbiter_audit.rs \
    --extern arbiter_synthesis="$bin/libarbiter_synthesis.rlib" -o "$out/archived"
rustc --edition=2021 -D warnings -O src/bin/audit_reference.rs -o "$out/standalone"
for program in "$out/archived" "$bin/arbiter_audit" "$out/standalone"
do
    "$program" > "$out/summary.csv"
    cmp results/arbiter-audit.csv "$out/summary.csv"
done
"$out/standalone" --variants > "$out/variants.csv"
cmp results/variants.csv "$out/variants.csv"
"$out/standalone" --transitions > "$out/reference-edges.csv"
"$bin/arbiter_audit" --transitions > "$out/runtime-edges.csv"
cmp "$out/reference-edges.csv" "$out/runtime-edges.csv"
printf '%s\n' 'All host experiments reproduced.'
