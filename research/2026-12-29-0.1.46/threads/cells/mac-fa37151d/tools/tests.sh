#!/bin/bash
set -eu
d=$1
export RUSTUP_TOOLCHAIN=nightly-2026-11-14
export CARGO_TARGET_DIR="$d/target-debug"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="$d/tools/runner"
export RUSTERPRET_BINARY="$d/launcher" P33_PORT_GUARD="$d/ports.dylib"
export P33_DEBUG_BINARY="$d/target-debug/debug/rusterpret"
export RUSTERPRET_CACHE="$d/test-cache"
cd "$d/src"
run() {
    local label=$1
    shift
    export P33_BIND_LOG="$d/log/$label.binds"
    touch "$P33_BIND_LOG"
    local status=0
    printf '%s\n' "$*" > "$d/log/$label.command"
    "$@" > "$d/log/$label.log" 2>&1 || status=$?
    printf '%s\n' "$status" > "$d/log/$label.exit"
    printf '%s exit=%s\n' "$label" "$status"
    tail -25 "$d/log/$label.log"
    return "$status"
}
run threads-rows cargo test --locked --bin rusterpret the_rows_of_threads_are_rows_on_linux_only -- --nocapture
run threads-refused cargo test --locked --test acceptance threads_give_what_native_rust -- --nocapture
run threads-locals cargo test --locked --test acceptance thread_locals_answer_like_native_rust -- --nocapture
run threads-printing cargo test --locked --test acceptance a_page_prints_what_the_native_program_prints -- --nocapture
