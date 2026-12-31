#!/bin/bash
set -eu
d=$1
phase=$2
case "$phase" in
    before) binary="$d/before/bin/rusterpret" ;;
    after) binary="$d/target-release/release/rusterpret" ;;
    *) exit 2 ;;
esac
export RUSTUP_TOOLCHAIN=nightly-2026-11-14
export P33_PORT_GUARD="$d/ports.dylib"
export P33_BIND_LOG="$d/log/steps-$phase.binds"
cd "$d/src"
{
    "$binary" --version
    shasum -a 256 "$binary"
} > "$d/log/binary-$phase.txt"
port=28277
script=research/2026-12-29-0.1.46/threads/cells/steps.py
printf 'python3 %s %s %s %s\n' "$script" "$binary" "$port" "$d/steps-$phase" > "$d/log/steps-$phase.command"
status=0
# A native Homebrew Python preserves injection when spawning the actual binary.
export DYLD_INSERT_LIBRARIES="$P33_PORT_GUARD"
python3 "$script" "$binary" "$port" "$d/steps-$phase" > "$d/log/steps-$phase.txt" 2> "$d/log/steps-$phase.stderr" || status=$?
printf '%s\n' "$status" > "$d/log/steps-$phase.exit"
unset DYLD_INSERT_LIBRARIES
cat "$d/log/steps-$phase.txt" "$d/log/steps-$phase.stderr"
exit "$status"
