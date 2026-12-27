#!/bin/bash
set -eu
base=$(cd "$(dirname "$0")/../.." && pwd -P)
cd "$base/followup-observed"
out="$base/raw/b81ac4b1-observed"
test "$(git rev-parse HEAD)" = b81ac4b18b3f37e531bee3c8b5e9eac100be6789
git diff --exit-code -- src Cargo.toml
git diff -- tests/acceptance.rs > "$out/observation.diff"
export CARGO_HOME="$base/cache-followup" CARGO_TARGET_DIR="$base/target-followup-observed" RUSTUP_TOOLCHAIN=nightly-2026-11-14
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS CARGO_PROFILE_RELEASE_RUSTFLAGS RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER
export RUSTERPRET_TEST_SKIP="$(tr , "\n" < "$base/raw/B/active-gates.txt" | grep -vx process-control | paste -sd , -)"
export RUSTERPRET_TEST_SKIPS="$out/skips.tsv"
export AZ5_BIND_FIRST=25564 AZ5_BIND_LAST=25579 AZ5_BIND_LOG="$out/bindings.tsv"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="/usr/bin/env DYLD_INSERT_LIBRARIES=$base/probe/ports.dylib"
: > "$RUSTERPRET_TEST_SKIPS"
DYLD_INSERT_LIBRARIES="$base/probe/ports.dylib" "$base/probe/bind" > "$out/port-proof.log" 2>&1
rg -q 'AZ5-bind pid=.* requested=0 port=2556[4-9]' "$out/port-proof.log"
set +e
cargo test --locked --test acceptance an_analysis_process_that_cannot_start_is_answered_without_the_sentence_about_the_limit -- --exact --nocapture > "$out/cargo.log" 2>&1
rc=$?
printf 'exit=%s\n' "$rc" > "$out/status.txt"
rg 'test result:' "$out/cargo.log" >> "$out/status.txt"
exit "$rc"
