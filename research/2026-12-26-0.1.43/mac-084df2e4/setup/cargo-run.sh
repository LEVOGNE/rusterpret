#!/bin/bash
set -eu
d=$(cd "$(dirname "$0")" && pwd -P)
cd "$d/repo"
export CARGO_HOME="$d/cargo" CARGO_TARGET_DIR="$d/target" RUSTUP_TOOLCHAIN=nightly-2026-11-14
export RUSTERPRET_CACHE="$d/cache" RUST_TEST_THREADS=1
export RUSTERPRET_TEST_SKIP=copy-staging,fifo,isolation-probe,fs-race
export RUSTERPRET_TEST_SKIPS="$d/raw/cargo-gates.tsv"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="$d/runner"
export MAC43_BIND_LIB="$d/bind.dylib" MAC43_BIND_LOG="$d/raw/cargo-binds.log"
unset RUSTERPRET_TARGET RUSTERPRET_SYSROOT RUSTFLAGS RUSTC_WRAPPER RUSTERPRET_BINARY
python3 "$d/ports.py" cargo-vorher >>"$d/raw/cargo-ports.log"
printf 'RUSTERPRET_TEST_SKIP=%s\ncargo test --release --locked --test acceptance -- a_copy_of_a_file_is a_path_over_many_links files_answer_like_native_rust a_page_reaches_files_only_inside_its_folder a_name_outside_ascii\n' "$RUSTERPRET_TEST_SKIP" >"$d/raw/cargo-acceptance.log"
rc=0
cargo test --release --locked --test acceptance -- a_copy_of_a_file_is a_path_over_many_links files_answer_like_native_rust a_page_reaches_files_only_inside_its_folder a_name_outside_ascii >>"$d/raw/cargo-acceptance.log" 2>&1 || rc=$?
printf 'cargo exit %s\n' "$rc" >>"$d/raw/cargo-acceptance.log"
python3 "$d/ports.py" cargo-nachher >>"$d/raw/cargo-ports.log"
exit "$rc"
