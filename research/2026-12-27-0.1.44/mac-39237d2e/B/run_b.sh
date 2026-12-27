#!/bin/bash
set -eu
base=$(cd "$(dirname "$0")" && pwd -P)
cd "$base/candidate"
out="$base/raw/B"
export CARGO_HOME="$base/cache-B" CARGO_TARGET_DIR="$base/target-B" RUSTUP_TOOLCHAIN=nightly-2026-11-14
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS CARGO_PROFILE_RELEASE_RUSTFLAGS RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER
export RUSTERPRET_TEST_SKIP=compiler-redirect,copy-staging,device-files,duration,fifo,foreign-target,fs-race,guest-network,isolation-probe,limit-memory,limit-time,native-hooks,platform-elf,platform-proc,process-control
export RUSTERPRET_TEST_SKIPS="$out/skips.tsv"
export AZ5_BIND_FIRST=25564 AZ5_BIND_LAST=25579 AZ5_BIND_LOG="$out/bindings.tsv"
: > "$RUSTERPRET_TEST_SKIPS"
printf '%s\n' "$RUSTERPRET_TEST_SKIP" > "$out/active-gates.txt"
cc -dynamiclib "$out/ports.c" -o "$base/probe/ports.dylib"
rustc "$out/probe.rs" -o "$base/probe/bind"
DYLD_INSERT_LIBRARIES="$base/probe/ports.dylib" "$base/probe/bind" > "$out/port-proof.log" 2>&1
rg -q 'AZ5-bind pid=.* requested=0 port=2556[4-9]' "$out/port-proof.log"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="/usr/bin/env DYLD_INSERT_LIBRARIES=$base/probe/ports.dylib"
(cd "$base/probe" && rustc -vV && cargo -Vv) > "$out/toolchain.log"
cargo test --locked --test acceptance --no-run > "$out/compile.log" 2>&1
cargo test --locked --test acceptance -- --list > "$out/inventory.txt" 2>&1
cargo test --locked --test acceptance the_test_control_ends_the_processes_of_an_area_it_stops_and_no_others -- --exact --nocapture > "$out/gate-canary.log" 2>&1
rg -q 'the test not run: its kind process-control' "$out/skips.tsv"
set +e
while IFS= read -r name; do
  cargo test --locked --test acceptance "$name" -- --exact --nocapture > "$out/$name.log" 2>&1
  rc=$?
  printf '%s\t%s\t%s\n' "$name" "$rc" "$(rg 'test result:' "$out/$name.log" || true)" >> "$out/cargo-summary.tsv"
done < "$out/selected.txt"
