set -eu
w="$1"
for attempt in $(seq 1 420); do
  test -s "$w/raw/update-result.txt" && grep -q version_exit "$w/raw/update-result.txt" && break
  sleep 2
done
python3 "$w/probe.py" "$w" old
export RUSTUP_TOOLCHAIN=nightly-2026-11-14 RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
export CARGO_HOME="$w/cargo-update" CARGO_INSTALL_ROOT="$w/install-update" CARGO_TARGET_DIR="$w/build-update"
set +e
{ time cargo install rusterpret@0.1.42 --locked; } > "$w/raw/update-42-install.log" 2>&1
rc=$?
set -e
echo "installer_exit=$rc" > "$w/raw/update-42-result.txt"
test "$rc" = 0
"$CARGO_INSTALL_ROOT/bin/rusterpret" --version >> "$w/raw/update-42-result.txt"
python3 "$w/probe.py" "$w" new
python3 "$w/probe.py" "$w" cold
