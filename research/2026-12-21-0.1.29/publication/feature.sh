#!/bin/bash
# usage: feature.sh <installed program> <work folder>   what is new in 0.1.27, with the installed command, on port 29732
BIN="$1"; W="$2"; PORT=29732
lay() {
  mkdir -p "$W/$1/src" "$W/$1/.cargo"
  printf '[package]\nname = "feature-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n' > "$W/$1/Cargo.toml"
  printf 'pub fn run() -> i32 {\n    7\n}\n' > "$W/$1/index.rs"
  printf 'fn main() {}\n' > "$W/$1/src/main.rs"
  printf '[env]\n%s\n' "$2" > "$W/$1/.cargo/config.toml"
}
served() {
  (cd "$1" || exit 1; RUSTERPRET_CACHE="$W/cache" RUSTERPRET_TOKEN=tok exec "$BIN" serve . --port "$PORT" $2) > "$W/feature.log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$W/feature.log" && break; kill -0 "$pid" 2>/dev/null || { cat "$W/feature.log"; exit 1; }; sleep 0.02; done
}
echo "== $("$BIN" --version)"
lay reserved 'RUSTERPRET_TARGET = "aarch64-apple-darwin"'
lay forced 'RUSTERPRET_GATE_STOCK = { value = "0", force = true }'
lay own 'FEATURE_NAME = "1"'
for mode in "" --api; do
  for project in reserved forced own; do
    served "$W/$project" "$mode"
    answer=$(curl -sS -m 60 -w ' [%{http_code}]' "http://127.0.0.1:$PORT/")
    echo "${mode:-without --api}, $project: status ${answer##* }, $(printf '%s' "$answer" | grep -o 'sets `[A-Z_]*` under `\[env\]`, a name reserved for Rusterpret\|which a project behind the interface does not get' | head -1)"
    kill "$pid"; wait "$pid" 2>/dev/null
  done
done
echo "== 20 new pages in one folder, the library functions sent for each, as the server logs them"
mkdir -p "$W/pages"; for n in $(seq 1 20); do printf 'pub fn run() -> String {\n    let mut kept = vec![%s];\n    kept.push(2);\n    format!("{kept:?}")\n}\n' "$n" > "$W/pages/p$n.rs"; done
served "$W/pages" ""
for n in $(seq 1 20); do curl -sS -m 60 -o /dev/null "http://127.0.0.1:$PORT/p$n"; done
kill "$pid"; wait "$pid" 2>/dev/null
grep -o 'prepared p[0-9]*.rs version 1 in [0-9]* ms ([^)]*)' "$W/feature.log" | sed -E 's/ in [0-9]+ ms//' | head -4
echo "pages that sent more functions than they translated: $(grep -o 'translated, [0-9]* sent' "$W/feature.log" | wc -l) logged, $(grep -o '[0-9]* translated, [0-9]* sent' "$W/feature.log" | awk '$3>$1' | wc -l) of them"
ss -ltn | grep -c ":$PORT "
