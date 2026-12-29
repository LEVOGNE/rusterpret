#!/bin/bash
set -euo pipefail
d=$1
export HOME="$d/home" TMPDIR="$d/suite-temp"
. "$d/env.sh"
export P33_BIND_LOG="$d/raw/suite.binds"
export RUST_TEST_THREADS=1
export RUSTERPRET_TEST_SKIP=allocator-symbols,compiler-redirect,copy-staging,device-files,duration,fifo,foreign-target,fs-hard-links,fs-links,fs-race,guest-network,isolation-probe,limit-memory,limit-time,native-hooks,platform-elf,platform-proc,process-control
printf '%s\n' "$RUSTERPRET_TEST_SKIP" > "$d/raw/redo-gates.txt"
export P33_BIND_LOG="$d/raw/redo.binds"
cd "$d/src"
python3 "$d/redo.py" "$d"
