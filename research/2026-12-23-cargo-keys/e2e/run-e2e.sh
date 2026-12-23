#!/bin/bash
# run-e2e.sh <name> <gate-kind> <swapped-config-file> [bin]
# Echter Server (--api) mit Haltepunkt: beim ersten Haltepunkt <gate-kind> wird .cargo/config.toml getauscht.
K=$WORK/keys-036
E=$K/e2e
name=$1; kind=$2; swapped=$3; BIN=${4:-$E/rusterpret}
site=$E/$name/site; out=$E/$name
rm -rf "$out"; mkdir -p "$site/.cargo" "$out/home"
cp -r "$K/home/registry" "$out/home/"
printf '[package]\nname = "probe"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nadler2 = "=2.0.1"\n' > "$site/Cargo.toml"
cp "$K/base.lock" "$site/Cargo.lock"
printf 'pub fn run(x: i32) -> i32 {\n    adler2::adler32_slice(&x.to_le_bytes()) as i32 %% 1000\n}\n' > "$site/index.rs"
mkdir -p "$site/src"; printf "fn main() {}\n" > "$site/src/main.rs"; printf "# sauber\n" > "$site/.cargo/config.toml"
sed "s#@K@#$K#g" "$swapped" > "$out/swapped.toml"
[ "$kind" = statisch-mit-lock ] && cp "$out/swapped.toml" "$site/.cargo/config.toml"
[ "$kind" = static ] && { cp "$out/swapped.toml" "$site/.cargo/config.toml"; rm -f "$site/Cargo.lock"; }
python3 -I "$E/gate.py" 27661 "$kind" "$out/swapped.toml" "$site/.cargo/config.toml" "$out/gate.log" &
gate=$!
sleep 0.3
env -i PATH="$PATH" HOME="$HOME" TMPDIR="$TMPDIR" KEYS_RUN="e2e/$name" RUSTERPRET_CACHE="$E/cache" CARGO_HOME="$out/home" \
  RUSTERPRET_GATE=127.0.0.1:27661 RUSTERPRET_TOKEN=probe-token \
  strace -f -qq -e trace=execve,openat -P "$K/out/notalib.so" -P "$K/bin/mark.sh" -P "$K/bin/mark-wswrapper" -P "$K/out/evil.so" -o "$out/strace.log" \
  "$BIN" serve "$site" --port 27660 --api >"$out/server.out" 2>"$out/server.err" &
server=$!
for i in $(seq 1 100); do ss -ltn 2>/dev/null | grep -q ':27660 ' && break; sleep 0.2; done
curl -s -m 900 -o "$out/reply.body" -D "$out/reply.head" "http://127.0.0.1:27660/?x=21"
echo "antwort: $(head -1 "$out/reply.head" | tr -d '\r') | $(grep -i '^x-rusterpret-error' "$out/reply.head" | tr -d '\r')"
head -c 900 "$out/reply.body" | sed "s#$K#K#g"; echo
real=$(ps -o pid= --ppid "$server" | head -1); kill $real 2>/dev/null; kill "$gate" 2>/dev/null
for i in $(seq 1 50); do kill -0 "$server" 2>/dev/null || break; sleep 0.2; done
ps -eo pid,cmd | grep "keys-036/e2e/rusterpret" | grep -v grep | cut -c1-90; ss -ltn | grep ":2766[01] "
echo "--- gate:"; sed "s#$K#K#g" "$out/gate.log"
echo "--- strace (Treffer auf Markierungsdateien):"; sed "s#$K#K#g" "$out/strace.log" | cut -c1-220 | grep -a "execve\|openat" | head -12
echo "--- server.err:"; tail -6 "$out/server.err" | sed "s#$K#K#g" | cut -c1-300
