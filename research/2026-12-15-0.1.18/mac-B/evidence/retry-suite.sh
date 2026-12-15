#!/bin/bash
set -ux
root=$(pwd -P)
evidence="$root/evidence"
[[ -s "$evidence/tag-commit.txt" ]] || exit 1
clang -Wall -Wextra -dynamiclib "$evidence/limit-ports.c" -o "$root/limit-ports.dylib" || exit
cd "$root/checkout" || exit
test -z "$(git status --porcelain --untracked-files=all)" || exit
test "$(git rev-parse HEAD)" = "$(cat "$evidence/tag-commit.txt")" || exit
export CARGO_HOME="$root/cargo-test" CARGO_TARGET_DIR="$root/test-target"
export RUSTERPRET_CACHE="$root/cache-test" RUSTERPRET_TARGET=aarch64-apple-darwin RUST_TEST_THREADS=1
export CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="$evidence/test-runner.py"
export CARGO_TERM_COLOR=never
cargo test --locked
rc=$?
printf '%s\n' "$rc" > "$evidence/suite.exit"
git status --porcelain --untracked-files=all > "$evidence/status-after.txt"
exit "$rc"
