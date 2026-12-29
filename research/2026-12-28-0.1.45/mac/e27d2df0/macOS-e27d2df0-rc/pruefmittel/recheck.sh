#!/bin/bash
set -euo pipefail
d=$1
export HOME="$d/home" TMPDIR="$d/suite-temp"
. "$d/env.sh"
export P33_BIND_LOG="$d/raw/suite.binds"
export RUST_TEST_THREADS=1
export RUSTERPRET_TEST_SKIP=allocator-symbols,compiler-redirect,copy-staging,device-files,duration,fifo,foreign-target,fs-hard-links,fs-links,fs-race,guest-network,isolation-probe,limit-memory,limit-time,native-hooks,platform-elf,platform-proc,process-control
printf '%s\n' "$RUSTERPRET_TEST_SKIP" > "$d/raw/recheck-gates.txt"
export RUSTERPRET_TEST_SKIPS="$d/raw/unix-recheck.tsv" P33_BIND_LOG="$d/raw/unix-recheck.binds"
cd "$d/src"
rc=0
cargo test --locked --test acceptance -- a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once --exact > "$d/raw/unix-recheck.log" 2>&1 || rc=$?
printf '%s\n' "$rc" > "$d/raw/unix-recheck.exit"
cat "$d/raw/unix-recheck.log"
exit "$rc"
