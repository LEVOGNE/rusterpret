set -eu
cd "$TMPDIR"
export RUSTUP_TOOLCHAIN=nightly-2026-11-14 CARGO_TARGET_DIR="$TMPDIR/build" RUSTERPRET_CACHE="$TMPDIR/cache" CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="$TMPDIR/runner"
export RUSTERPRET_TEST_SKIP="$(cat prior/Gates.txt)"
cd tag
cargo build --locked >../raw/build 2>&1
rustc ../probe.rs -o ../probe
../runner ../probe >../raw/fixed 2>&1
cd ../native
(rustc -vV; cargo -Vv) >../raw/child-tools
set +e
cargo run --quiet --offline -- abc >../raw/native
n=$?
set -e
echo "$n" >>../raw/native
[ "$n" = 17 ]
rg -qx 'native abc' ../raw/native
cd ../tag
cargo test --locked -- --show-output >../raw/suite 2>&1
