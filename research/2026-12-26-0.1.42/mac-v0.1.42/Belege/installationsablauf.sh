set -eu
w="$1"
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export RUSTUP_TOOLCHAIN=nightly-2026-11-14
export RUSTUP_NO_UPDATE_CHECK=1
unset CARGO_INSTALL_ROOT CARGO_TARGET_DIR
snap() {
  rustup --version
  rustup toolchain list
  for chain in $(rustup toolchain list | cut -d ' ' -f1); do
    echo "$chain"
    rustup component list --toolchain "$chain" --installed
  done
  shasum -a 256 "$RUSTUP_HOME/settings.toml" "$(command -v rustup)"
}
for mode in tag cargo readme update; do
  mkdir "$w/cargo-$mode" "$w/install-$mode" "$w/build-$mode"
  export CARGO_HOME="$w/cargo-$mode" CARGO_INSTALL_ROOT="$w/install-$mode" CARGO_TARGET_DIR="$w/build-$mode"
  snap > "$w/raw/$mode-rustup-vorher.txt" 2>&1
  set +e
  case "$mode" in
    tag) { time sh ./install.sh; } > "$w/raw/$mode-install.log" 2>&1 ;;
    cargo) { time cargo install rusterpret@0.1.42 --locked; } > "$w/raw/$mode-install.log" 2>&1 ;;
    readme) { time (set -o pipefail; curl -fsSL https://raw.githubusercontent.com/[Anonymisiert]/rusterpret/main/install.sh | sh); } > "$w/raw/$mode-install.log" 2>&1 ;;
    update) { time cargo install rusterpret@0.1.41 --locked; } > "$w/raw/$mode-install.log" 2>&1 ;;
  esac
  rc=$?
  set -e
  echo "installer_exit=$rc" > "$w/raw/$mode-result.txt"
  if [ "$rc" = 0 ]; then
    set +e
    "$CARGO_INSTALL_ROOT/bin/rusterpret" --version >> "$w/raw/$mode-result.txt" 2>&1
    echo "version_exit=$?" >> "$w/raw/$mode-result.txt"
    file "$CARGO_INSTALL_ROOT/bin/rusterpret" >> "$w/raw/$mode-result.txt"
    set -e
  fi
  snap > "$w/raw/$mode-rustup-nachher.txt" 2>&1
  diff -u "$w/raw/$mode-rustup-vorher.txt" "$w/raw/$mode-rustup-nachher.txt" > "$w/raw/$mode-rustup.diff" || :
  echo "$mode $rc"
done
