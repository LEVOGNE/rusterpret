#!/bin/bash
tree="$1"; out="$2"; port="$3"
mkdir -p "$out"
ask() { for i in $(seq 1 3000); do grep -q '^http://' "$1" && break; sleep 0.02; done; curl -sS -m 30 "http://127.0.0.1:$port/"; echo; }
cd "$tree" || exit 1
echo "=== rustup toolchain install"; rustup toolchain install 2>&1 | tail -3
echo "=== cargo run --release -- serve"
RUSTERPRET_CACHE="$tree/target/tmp/cache" cargo run --release -- serve ./examples/calculator.rs --port "$port" > "$out/run.log" 2>&1 &
pid=$!; ask "$out/run.log"; below="$(pgrep -P "$pid" -x rusterpret)"; kill "$pid" 2>/dev/null; for one in $below; do kill "$one" 2>/dev/null; done; wait "$pid" 2>/dev/null; grep -m2 'serving\|http://' "$out/run.log"
echo "=== target/release/rusterpret serve"
RUSTERPRET_CACHE="$tree/target/tmp/cache" ./target/release/rusterpret serve ./examples/calculator.rs --port "$port" > "$out/direct.log" 2>&1 &
pid=$!; ask "$out/direct.log"; kill "$pid"; wait "$pid" 2>/dev/null
echo "=== cargo install --path . --root"
cargo install --path . --root "$out/from-path" 2>&1 | tail -2
RUSTERPRET_CACHE="$tree/target/tmp/cache" "$out/from-path/bin/rusterpret" serve ./examples/calculator.rs --port "$port" > "$out/from-path.log" 2>&1 &
pid=$!; ask "$out/from-path.log"; kill "$pid"; wait "$pid" 2>/dev/null
echo "=== cargo package, then install the packaged crate outside the checkout"
cargo package --target-dir target/verify 2>&1 | tail -2
version="$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)"
crate="$tree/target/verify/package/rusterpret-$version"
cp "$tree/examples/calculator.rs" "$out/calculator.rs"
cd "$out" || exit 1
cargo +nightly-2026-11-14 install --path "$crate" --root "$out/from-crate" 2>&1 | tail -2
echo "=== the first start of the installed command with an empty cache folder"
start=$(date +%s.%N)
RUSTERPRET_CACHE="$out/empty-cache" "$out/from-crate/bin/rusterpret" serve "$out/calculator.rs" --port "$port" > "$out/from-crate.log" 2>&1 &
pid=$!; for i in $(seq 1 3000); do grep -q '^http://' "$out/from-crate.log" && break; sleep 0.02; done
echo "until the address is printed: $(echo "$(date +%s.%N) - $start" | bc) s"; curl -sS -m 30 "http://127.0.0.1:$port/"; echo; kill "$pid"; wait "$pid" 2>/dev/null
du -sh "$out/empty-cache" | cut -f1; ls "$out/empty-cache"/*/ | tr '\n' ' '; echo
echo "=== the same install with the stable toolchain"
cargo +stable install --path "$crate" --root "$out/from-stable" 2>&1 | grep -m2 'E0463\|error' 
ls -la "$out/from-crate/bin/rusterpret" "$tree/target/release/rusterpret" | awk '{print $5, $9}'
