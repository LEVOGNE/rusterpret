#!/bin/bash
set -euo pipefail
d=$1
export HOME="$d/home" TMPDIR="$d/suite-temp"
. "$d/env.sh"
export P33_BIND_LOG="$d/raw/suite.binds"
export RUST_TEST_THREADS=1
export RUSTERPRET_TEST_SKIP=allocator-symbols,compiler-redirect,copy-staging,device-files,duration,fifo,foreign-target,fs-hard-links,fs-links,fs-race,guest-network,isolation-probe,limit-memory,limit-time,native-hooks,platform-elf,platform-proc,process-control
printf '%s\n' "$RUSTERPRET_TEST_SKIP" > "$d/raw/active-gates.txt"
r=0
(cd "$d/probe" && CARGO_TARGET_DIR="$d/probe-target" cargo run --offline --quiet -- runner-argument) > "$d/raw/cargo-run-probe.log" 2>&1 || r=$?
test "$r" -eq 7
rg -qx runner-output "$d/raw/cargo-run-probe.log"
printf 'exit=%s\n' "$r" >> "$d/raw/cargo-run-probe.log"
cd "$d/src"
cargo test --locked --test acceptance -- --list > "$d/raw/inventory.log" 2>&1
cargo test --locked --test acceptance -- --ignored --list > "$d/raw/ignored.log" 2>&1
python3 "$d/groups.py" "$d"
