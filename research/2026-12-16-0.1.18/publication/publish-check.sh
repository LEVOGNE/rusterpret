#!/bin/bash
step="$1"; version="$2"; older="$3"; W="$4"
line='https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh'
serve() {
  bin="$1"; cache="$2"; target="$3"; port="$4"; log="$5"
  start=$(date +%s.%N)
  (cd "$(dirname "$target")" || exit 1; RUSTERPRET_CACHE="$cache" exec "$bin" serve "$target" --port "$port") > "$log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$log" && break; kill -0 "$pid" 2>/dev/null || { cat "$log"; return 1; }; sleep 0.02; done
  echo "until the address is printed: $(echo "$(date +%s.%N) - $start" | bc) s"
}
case "$step" in
  line)
    root="$W/inst-line"; work="$W/user"; mkdir -p "$work"
    start=$(date +%s.%N)
    curl -fsSL "$line" | sh -s -- --root "$root" > "$W/inst-line.log" 2>&1
    echo "installer exit $?: $(echo "$(date +%s.%N) - $start" | bc) s"
    grep -E 'Finished|Installed|is installed' "$W/inst-line.log" | sed "s#$W#<work>#g"
    ls -l "$root/bin/rusterpret" | awk '{print $5 " bytes"}'
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$work/hello.rs"
    serve "$root/bin/rusterpret" "$W/cache" "$work/hello.rs" 22074 "$W/user.log" || exit 1
    grep serving "$W/user.log" | sed "s#$W#<work>#g"
    echo "answer: $(curl -sS -m 30 http://127.0.0.1:22074/)"
    sed 's/6 \* 7/6 * 8/' "$work/hello.rs" > "$work/hello.new" && mv "$work/hello.new" "$work/hello.rs"
    echo "after the edit: $(curl -sS -m 30 http://127.0.0.1:22074/)"; kill "$pid"; wait "$pid" 2>/dev/null
    du -sh "$W/cache"/* | sed "s#$W/##"
    ;;
  clone)
    clone="$W/clone"
    git clone -q https://github.com/LEVOGNE/rusterpret "$clone" && git -C "$clone" log --oneline -1 && git -C "$clone" describe --tags
    cp -R "$clone/examples/vorgaenge" "$W/user/"
    serve "$W/inst-line/bin/rusterpret" "$W/cache" "$W/user/vorgaenge" 22074 "$W/user-vorgaenge.log" || exit 1
    curl -sS -m 30 'http://127.0.0.1:22074/vorgaenge?status=offen' | grep -o 'A-10[0-9]' | sort -u | tr '\n' ' '; echo; kill "$pid"; wait "$pid" 2>/dev/null
    start=$(date +%s.%N)
    (cd "$clone" && RUSTERPRET_CACHE="$W/cache" cargo test 2>&1 | grep -E '^test result|FAILED|panicked' | tail -3)
    echo "cargo test: $(echo "$(date +%s.%N) - $start" | bc) s"
    ;;
  update)
    root="$W/inst-update"; work="$W/user-update"; mkdir -p "$work"
    cargo install "rusterpret@$older" --root "$root" > "$W/older.log" 2>&1; tail -1 "$W/older.log" | sed "s#$W#<work>#g"
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$work/hello.rs"
    serve "$root/bin/rusterpret" "$W/cache-update" "$work/hello.rs" 22075 "$W/update-before.log" || exit 1
    echo "before: $(grep serving "$W/update-before.log" | sed "s#$W#<work>#g") -> $(curl -sS -m 30 http://127.0.0.1:22075/)"; kill "$pid"; wait "$pid" 2>/dev/null
    start=$(date +%s.%N)
    curl -fsSL "$line" | sh -s -- --root "$root" > "$W/inst-update.log" 2>&1
    echo "installer exit $?: $(echo "$(date +%s.%N) - $start" | bc) s"
    grep -E 'Finished|Replac|is installed' "$W/inst-update.log" | sed "s#$W#<work>#g"
    ls -l "$root/bin/rusterpret" | awk '{print $5 " bytes"}'
    serve "$root/bin/rusterpret" "$W/cache-update" "$work/hello.rs" 22075 "$W/update-after.log" || exit 1
    echo "after: $(grep serving "$W/update-after.log" | sed "s#$W#<work>#g") -> $(curl -sS -m 30 http://127.0.0.1:22075/)"; kill "$pid"; wait "$pid" 2>/dev/null
    du -sh "$W/cache-update"/* | sed "s#$W/##"
    ;;
  bare)
    home="$W/home"; mkdir -p "$home/work"
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$home/work/hello.rs"
    curl -fsSL "$line" -o "$home/install.sh"
    start=$(date +%s.%N)
    env -i HOME="$home" PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/bash sh "$home/install.sh" > "$W/bare.log" 2>&1
    echo "installer exit $?: $(echo "$(date +%s.%N) - $start" | bc) s"
    grep -E 'rustup [0-9]|Finished|Installed|is installed|default toolchain|warn' "$W/bare.log" | sed "s#$W#<work>#g" | cut -c1-200 | head -20
    du -sh "$home/.rustup" 2>/dev/null | cut -f1
    env -i HOME="$home" PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/bash bash -lc "$(dirname "$0")/fresh-run.sh" | sed "s#$W#<work>#g"
    ;;
esac
