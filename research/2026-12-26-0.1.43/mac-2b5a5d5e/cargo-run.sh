#!/bin/bash
set -eu
w=$(cd "$(dirname "$0")" && pwd -P)
cd "$w/repo"
export CARGO_HOME="$w/cargo" CARGO_TARGET_DIR="$w/target" RUSTUP_TOOLCHAIN=nightly-2026-11-14
export RUSTERPRET_CACHE="$w/cache" RUST_TEST_THREADS=1
export RUSTERPRET_TEST_SKIP=fifo,isolation-probe,fs-race
export RUSTERPRET_TEST_SKIPS="$w/raw/cargo-gates.tsv"
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="$w/runner"
export MAC43_BIND_LIB="$w/bind.dylib" MAC43_BIND_LOG="$w/raw/cargo-binds.log"
unset RUSTERPRET_TARGET RUSTERPRET_SYSROOT RUSTFLAGS RUSTC_WRAPPER
set -- a_copy_of_a_file_is a_path_over_many_links files_answer_like_native_rust a_page_reaches_files_only_inside_its_folder no_page_reaches_the_folder
python3 "$w/ports.py" cargo-vorher > "$w/raw/cargo-ports.log"
cargo test --release --locked --test acceptance -- "$@" --list > "$w/raw/cargo-list-all.log" 2>&1
test "$(grep -c ': test$' "$w/raw/cargo-list-all.log")" -eq 5
set -- "$@" --skip no_page_reaches_the_folder_a_copy_is_made_through_under_any_name --skip a_copy_of_a_file_is_what_the_native_program_makes_of_it
cargo test --release --locked --test acceptance -- "$@" --list > "$w/raw/cargo-list-effective.log" 2>&1
python3 - "$w/raw/cargo-list-effective.log" <<'PY'
import sys
found = {line.removesuffix(": test") for line in open(sys.argv[1]).read().splitlines() if line.endswith(": test")}
assert found == {
    "a_path_over_many_links_or_of_many_bytes_ends_where_the_system_of_the_target_ends_it",
    "files_answer_like_native_rust",
    "a_page_reaches_files_only_inside_its_folder",
}, found
PY
set +e
{
  printf 'RUSTERPRET_TEST_SKIP=%s\n' "$RUSTERPRET_TEST_SKIP"
  printf '%s ' cargo test --release --locked --test acceptance -- "$@" --show-output
  printf '\n'
  cargo test --release --locked --test acceptance -- "$@" --show-output
} > "$w/raw/cargo-acceptance.log" 2>&1
status=$?
printf 'cargo exit %s\n' "$status" >> "$w/raw/cargo-acceptance.log"
python3 "$w/ports.py" cargo-nachher >> "$w/raw/cargo-ports.log" || exit
exit "$status"
