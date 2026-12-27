#!/bin/bash
set -u
base=$(cd "$(dirname "$0")" && pwd -P)
out="$base/raw/A"
cd "$base/candidate" || exit 1
export CARGO_HOME="$base/cache-A" CARGO_TARGET_DIR="$base/target-A" RUSTUP_TOOLCHAIN=nightly-2026-11-14
unset RUSTFLAGS CARGO_ENCODED_RUSTFLAGS CARGO_BUILD_RUSTFLAGS CARGO_PROFILE_RELEASE_RUSTFLAGS RUSTC_WRAPPER RUSTC_WORKSPACE_WRAPPER
step() {
  local name=$1
  shift
  { /usr/bin/time -p "$@" > "$out/$name.log" 2>&1; } 2>"$out/$name.time"
  local result=$?
  printf '%s exit=%s\n' "$name" "$result" | tee -a "$out/status.txt"
  return "$result"
}
{ git rev-parse HEAD; git status --porcelain; rustc -vV; cargo -Vv; uname -sm; } > "$out/stand.txt"
if [ "$#" -eq 0 ]; then
step build cargo build --release -vv
step package cargo package -vv || exit 1
crate="$CARGO_TARGET_DIR/package/rusterpret-0.1.43.crate"
shasum -a 256 "$crate" > "$out/crate-sha256.txt"
mkdir -p "$base/unpacked"
tar -xf "$crate" -C "$base/unpacked"
fi
src="$base/unpacked/rusterpret-0.1.43"
cat "$src/.cargo_vcs_info.json" > "$out/crate-vcs.json"
cd "$src" || exit 1
modes="${*:-locked unlocked}"
for mode in $modes; do
  set --
  if [ "$mode" = locked ]; then set -- --locked; fi
  export CARGO_TARGET_DIR="$base/install-target-$mode"
  step "$mode" cargo install --path "$src" --root "$base/install-$mode" "$@" -vv
done
