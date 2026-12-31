#!/bin/bash
set -u
W="${1:?checkout}"
R="${2:?work folder}"
PORT=29731
TOOL=nightly-2026-11-14
rm -rf "${R:?}"
mkdir -p "$R"
cd "$W" || exit 1

serve() {
  local log="$1"; shift
  "$@" > "$log" 2>&1 &
  SERVER=$!
  for _ in $(seq 1 600); do
    grep -q "http://" "$log" && return 0
    sleep 0.1
  done
  echo "no address in $log"; cat "$log"; return 1
}

stop() {
  kill "$SERVER" 2>/dev/null
  wait "$SERVER" 2>/dev/null
  sleep 0.3
}

ask() {
  curl -s -m 60 "$@"
  echo
}

echo "=== rustup toolchain install"
rustup toolchain install 2>&1 | tail -3

echo "=== cargo build --release --target-dir target/verify"
cargo build --release --target-dir target/verify 2>&1 | tail -1
stat -c "%s target/verify/release/rusterpret" target/verify/release/rusterpret

echo "=== cargo run --release --target-dir target/verify -- serve ./examples/calculator.rs"
serve "$R/run.log" cargo run -q --release --target-dir target/verify -- serve ./examples/calculator.rs --port $PORT
ask http://127.0.0.1:$PORT/
grep -v "^GET" "$R/run.log"
stop

echo "=== target/verify/release/rusterpret serve ./examples/calculator.rs"
serve "$R/direct.log" target/verify/release/rusterpret serve ./examples/calculator.rs --port $PORT
ask http://127.0.0.1:$PORT/
stop

echo "=== cargo install --path . --root <directory> --target-dir target/verify"
cargo install --locked --path . --root "$R/from-path" --target-dir target/verify 2>&1 | grep -E "Installed|error"
serve "$R/path.log" "$R/from-path/bin/rusterpret" serve ./examples/calculator.rs --port $PORT
ask http://127.0.0.1:$PORT/
stop

echo "=== cargo package --target-dir target/verify, then install the packaged crate outside the checkout"
cargo package --locked --target-dir target/verify 2>&1 | grep -E "Packaged|error"
mkdir -p "$R/crate"
tar -xzf target/verify/package/rusterpret-0.1.47.crate -C "$R/crate"
(cd "$R" && cargo "+$TOOL" install --locked --path "$R/crate/rusterpret-0.1.47" --root "$R/from-crate" --target-dir "$R/crate-target" 2>&1 | grep -E "Installed|error")
stat -c "%s from-crate" "$R/from-crate/bin/rusterpret"
"$R/from-crate/bin/rusterpret" --version
BIN="$R/from-crate/bin/rusterpret"

echo "=== the first start of the installed command with an empty cache folder"
mkdir -p "$R/site"
cp examples/calculator.rs "$R/site/calculator.rs"
began=$(date +%s.%N)
RUSTERPRET_CACHE="$R/cache" serve "$R/first.log" "$BIN" serve "$R/site/calculator.rs" --port $PORT
ended=$(date +%s.%N)
echo "until the address is printed: $(echo "$ended - $began" | bc) s"
ask http://127.0.0.1:$PORT/
stop
du -sh "$R/cache" | cut -f1
ls "$R/cache"/*/ | tr '\n' ' '; echo

echo "=== the same install with the stable toolchain"
(cd "$R" && cargo +stable install --locked --path "$R/crate/rusterpret-0.1.47" --root "$R/stable" --target-dir "$R/stable-target" 2>&1 | grep -E "^error" | head -2)
echo "exit of stable: ${PIPESTATUS[0]}"

export RUSTERPRET_CACHE="$R/cache"

echo "=== rusterpret serve hello.rs, 6 * 7 then 6 * 8"
mkdir -p "$R/hello"
printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$R/hello/hello.rs"
serve "$R/hello.log" "$BIN" serve "$R/hello/hello.rs" --port $PORT
ask http://127.0.0.1:$PORT/
sed -i 's/6 \* 7/6 * 8/' "$R/hello/hello.rs"
ask http://127.0.0.1:$PORT/
head -1 "$R/hello.log"
stop

echo "=== examples/calculator.rs, let x = 8 then 9"
serve "$R/calc.log" "$BIN" serve "$R/site/calculator.rs" --port $PORT
ask http://127.0.0.1:$PORT/
sed -i 's/let x = 8;/let x = 9;/' "$R/site/calculator.rs"
ask http://127.0.0.1:$PORT/
stop

echo "=== run(x: i32): ?x=7, ?x=-1, without x, ?x=2000000000"
mkdir -p "$R/double"
printf 'pub fn run(x: i32) -> i32 {\n    x * 2\n}\n' > "$R/double/double.rs"
serve "$R/double.log" "$BIN" serve "$R/double/double.rs" --port $PORT
for q in "?x=7" "?x=-1" "" "?x=2000000000"; do
  curl -s -m 60 -o "$R/double.body" -w "%{http_code} " "http://127.0.0.1:$PORT/$q"; head -c 200 "$R/double.body"; echo
done
stop

echo "=== examples/site"
cp -r examples/site "$R/site-copy"
serve "$R/sitecopy.log" "$BIN" serve "$R/site-copy" --port $PORT
for p in / /about "/double?x=21" /index.rs; do
  curl -s -m 60 -o "$R/site.body" -w "%{http_code} " "http://127.0.0.1:$PORT$p"; grep -o "21 doubled is 42\.\|<h1>[^<]*</h1>" "$R/site.body" | head -1; [ "$p" = "/double?x=21" ] && cat "$R/site.body"; echo
done
sed -i 's/let x = 21;/let x = 50;/' "$R/site-copy/index.rs"
ask http://127.0.0.1:$PORT/ | grep -o "50 doubled is 100\."
stop

echo "=== examples/vorgaenge"
cp -r examples/vorgaenge "$R/vorgaenge"
serve "$R/vorgaenge.log" "$BIN" serve "$R/vorgaenge" --port $PORT
ask "http://127.0.0.1:$PORT/vorgaenge?status=offen" | grep -o "A-10[0-9]" | tr '\n' ' '; echo
sed -i '/"A-103"/,/status:/s/Status::Open/Status::Done/' "$R/vorgaenge/records.rs"
grep -n -A2 '"A-103"' "$R/vorgaenge/records.rs"
ask "http://127.0.0.1:$PORT/vorgaenge?status=offen" | grep -o "A-10[0-9]" | tr '\n' ' '; echo
stop

echo "=== examples/ablage"
cp -r examples/ablage "$R/ablage"
serve "$R/ablage.log" "$BIN" serve "$R/ablage" --port $PORT
curl -s -m 60 -i -d id=A-101 "http://127.0.0.1:$PORT/vorgaenge" | grep -iE "^HTTP|^location"
cat "$R/ablage/.daten/erledigt.txt"; echo
stop
serve "$R/ablage2.log" "$BIN" serve "$R/ablage" --port $PORT
ask "http://127.0.0.1:$PORT/vorgaenge" | grep -c "A-101"
stop

echo "=== a page that starts a thread and joins it"
mkdir -p "$R/thread"
printf 'pub fn run() -> i32 {\n    std::thread::spawn(|| 6 * 7).join().unwrap()\n}\n' > "$R/thread/thread.rs"
serve "$R/thread.log" "$BIN" serve "$R/thread/thread.rs" --port $PORT
curl -s -m 60 -o "$R/thread.body" -w "%{http_code} " "http://127.0.0.1:$PORT/"; head -c 200 "$R/thread.body"; echo
stop

echo "=== sizes"
sha256sum "$R/from-crate/bin/rusterpret" | cut -c1-64
stat -c "%s %n" "$R/from-crate/bin/rusterpret" "$R/from-path/bin/rusterpret" target/verify/release/rusterpret
