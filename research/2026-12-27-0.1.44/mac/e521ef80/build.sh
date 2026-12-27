export RUSTUP_TOOLCHAIN=nightly-2026-11-14 TMPDIR="$D/tmp" CARGO_TARGET_DIR="$D/build"
cd "$D/src" || exit 1
step() { name=$1; shift; /usr/bin/time -p "$@" >"$D/raw/$name.log" 2>&1; rc=$?; printf 'exit=%s\n' "$rc" >>"$D/raw/$name.log"; return "$rc"; }
{ git rev-parse HEAD; git status --porcelain; rustc -vV; cargo -Vv; sw_vers -productVersion; uname -sm; } >"$D/raw/stand.log"
step build cargo build --release --locked -vv
step package cargo package --locked || exit
mkdir -p "$D/unpack"
tar -xf "$D/build/package/rusterpret-0.1.43.crate" -C "$D/unpack" || exit
crate="$D/unpack/rusterpret-0.1.43"
cp "$crate/.cargo_vcs_info.json" "$D/raw/package-vcs.json"
for mode in locked unlocked; do
  args=()
  [[ $mode == locked ]] && args+=(--locked)
  CARGO_TARGET_DIR="$D/target-$mode" step "install-$mode" cargo install --path "$crate" --root "$D/$mode" "${args[@]}"
  { "$D/$mode/bin/rusterpret" --version; wc -c <"$D/$mode/bin/rusterpret"; shasum -a 256 "$D/$mode/bin/rusterpret" | cut -d' ' -f1; } >"$D/raw/binary-$mode.log" 2>&1
done
