set -eu
cd "$TMPDIR"
export RUSTUP_TOOLCHAIN=nightly-2026-11-14
for route in one two upd; do
 mkdir -m 700 "$route"
 export CARGO_HOME="$TMPDIR/$route"
 (rustup --version; rustup toolchain list; rustup component list --installed; xcode-select -p) > "raw/$route-before" 2>&1
 t=$(date +%s)
 case "$route" in
 one) sh tag/install.sh ;;
 two) cargo install rusterpret@0.1.39 --locked ;;
 upd) cargo install rusterpret@0.1.38 --locked ;;
 esac >"raw/$route-install" 2>&1
 echo "exit 0 seconds $(($(date +%s)-t))" >>"raw/$route-install"
 "$CARGO_HOME/bin/rusterpret" --version >>"raw/$route-install"
 (rustup --version; rustup toolchain list; rustup component list --installed; xcode-select -p) > "raw/$route-after" 2>&1
done
