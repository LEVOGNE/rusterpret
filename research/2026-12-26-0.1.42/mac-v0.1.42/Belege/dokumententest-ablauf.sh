set -eu
w="$1"
export RUSTUP_TOOLCHAIN=nightly-2026-11-14 RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export CARGO_HOME="$w/cargo-docs" CARGO_TARGET_DIR="$w/build-docs"
mkdir -p "$CARGO_HOME" "$CARGO_TARGET_DIR"
test "$(git rev-parse HEAD)" = ae2426d6680fddc95c758a6c193dbdae9144838e
test -z "$(git status --porcelain)"
rustc -vV > "$w/raw/rustc.txt"
cargo -Vv > "$w/raw/cargo.txt"
sed -n '/^fn documents_and_installer_stay_in_step()/,/^}/p' tests/acceptance.rs > "$w/raw/dokumententest-quelltext.rs"
set +e
cargo test --release --locked --test acceptance documents_and_installer_stay_in_step -- --exact --nocapture > "$w/raw/dokumententest.log" 2>&1
rc=$?
printf 'exit=%s\n' "$rc" > "$w/raw/dokumententest-exit.txt"
git status --porcelain > "$w/raw/git-status-am-ende.txt"
exit "$rc"
