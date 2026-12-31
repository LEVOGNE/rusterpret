#!/bin/bash
W="$(cd "$(dirname "$0")" && pwd)"; PART="$1"; PORT="$2"
URL=https://raw.githubusercontent.com/LEVOGNE/rusterpret/v0.1.47/install.sh
serve() {
  local bin="$1" folder="$2" cache="$3" log="$4" file="$5"; shift 5
  local start=$(date +%s.%N)
  (cd "$folder" && "$@" RUSTERPRET_CACHE="$cache" "$bin" serve "$file" --port "$PORT") > "$log" 2>&1 &
  PID=$!
  for i in $(seq 1 6000); do grep -q '^http://' "$log" && break; kill -0 "$PID" 2>/dev/null || { cat "$log"; return 1; }; sleep 0.02; done
  echo "until the address is printed: $(echo "$(date +%s.%N) - $start" | bc) s"
}
stop() { kill "$PID"; wait "$PID" 2>/dev/null; sleep 0.3; ss -ltn | grep -q ":$PORT " && echo "PORT STILL OPEN"; }
hello() { mkdir -p "$1"; printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$1/hello.rs"; }
case "$PART" in
line)
  hello "$W/user"; start=$(date +%s.%N)
  curl -fsSL "$URL" | sh -s -- --root "$W/inst-line" > "$W/inst-line.log" 2>&1; code=$?
  echo "installer exit $code: $(echo "$(date +%s.%N) - $start" | bc) s"
  grep -o 'Finished.*\|Installed package.*\|Rusterpret 0.1.47 is installed.*' "$W/inst-line.log"
  echo "$(stat -c %s "$W/inst-line/bin/rusterpret") bytes"
  serve "$W/inst-line/bin/rusterpret" "$W/user" "$W/cache" "$W/user.log" hello.rs env || exit 1
  grep -m1 serving "$W/user.log" | sed "s#$W#<work>#"
  echo "answer: $(curl -sS -m 30 http://127.0.0.1:$PORT/)"
  sed -i 's/6 \* 7/6 * 8/' "$W/user/hello.rs"
  echo "after the edit: $(curl -sS -m 30 http://127.0.0.1:$PORT/)"
  stop; du -sh "$W/cache"/* | sed "s#$W/##" ;;
update)
  hello "$W/user-update"; cp -r "$W/../pub046/inst-line" "$W/inst-update"
  echo "copied the installed 0.1.46: $("$W/inst-update/bin/rusterpret" --version)"
  serve "$W/inst-update/bin/rusterpret" "$W/user-update" "$W/cache-update" "$W/update-before.log" hello.rs env || exit 1
  echo "before: $(grep -m1 serving "$W/update-before.log" | sed "s#$W#<work>#") -> $(curl -sS -m 30 http://127.0.0.1:$PORT/)"; stop
  start=$(date +%s.%N)
  curl -fsSL "$URL" | sh -s -- --root "$W/inst-update" > "$W/inst-update.log" 2>&1; code=$?
  echo "installer exit $code: $(echo "$(date +%s.%N) - $start" | bc) s"
  grep -o 'Finished.*\|Replacing.*\|Replaced package.*\|Rusterpret 0.1.47 is installed.*' "$W/inst-update.log" | sed "s#$W#<work>#"
  echo "$(stat -c %s "$W/inst-update/bin/rusterpret") bytes"
  serve "$W/inst-update/bin/rusterpret" "$W/user-update" "$W/cache-update" "$W/update-after.log" hello.rs env || exit 1
  echo "after: $(grep -m1 serving "$W/update-after.log" | sed "s#$W#<work>#") -> $(curl -sS -m 30 http://127.0.0.1:$PORT/)"; stop
  du -sh "$W/cache-update"/* | sed "s#$W/##" ;;
bare)
  mkdir -p "$W/home/work"; hello "$W/home/work"; curl -fsSL "$URL" -o "$W/home/install.sh"
  start=$(date +%s.%N)
  env -i HOME="$W/home" PATH=/usr/bin:/bin sh "$W/home/install.sh" > "$W/bare.log" 2>&1; code=$?
  echo "installer exit $code: $(echo "$(date +%s.%N) - $start" | bc) s"
  grep -o 'Rust is installed now.*\|info: default toolchain.*\|Finished.*\|Installed package.*\|Rusterpret 0.1.47 is installed.*' "$W/bare.log"
  du -sh "$W/home/.rustup" | cut -f1
  echo "a new bash finds: $(env -i HOME="$W/home" PATH=/usr/bin:/bin bash -lc 'command -v rusterpret' | sed "s#$W#<work>#")"
  echo "$(stat -c %s "$W/home/.cargo/bin/rusterpret") bytes"
  serve "$W/home/.cargo/bin/rusterpret" "$W/home/work" "$W/home/cache" "$W/home/work/serve.log" hello.rs env -i HOME="$W/home" PATH="/usr/bin:/bin:$W/home/.cargo/bin" || exit 1
  grep -m1 serving "$W/home/work/serve.log"
  echo "answer: $(curl -sS -m 30 http://127.0.0.1:$PORT/)"
  sed -i 's/6 \* 7/6 * 8/' "$W/home/work/hello.rs"
  echo "after the edit: $(curl -sS -m 30 http://127.0.0.1:$PORT/)"; stop ;;
clone)
  git clone -q --branch v0.1.47 https://github.com/LEVOGNE/rusterpret "$W/clone" 2>/dev/null
  git -C "$W/clone" log --oneline -1; git -C "$W/clone" describe --tags
  serve "$W/inst-line/bin/rusterpret" "$W/clone/examples/vorgaenge" "$W/cache" "$W/clone-vorgaenge.log" . env || exit 1
  curl -sS -m 30 "http://127.0.0.1:$PORT/vorgaenge?status=offen" | grep -o 'A-10[0-9]' | tr '\n' ' '; echo; stop
  start=$(date +%s.%N)
  (cd "$W/clone" && RUSTERPRET_TEST_PORTS="$3" cargo test > "$W/clone-test.log" 2>&1); code=$?
  grep '^test result' "$W/clone-test.log"
  echo "cargo test: $(echo "$(date +%s.%N) - $start" | bc) s"; echo "exit $code" ;;
esac
