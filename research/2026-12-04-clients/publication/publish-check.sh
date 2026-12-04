#!/bin/bash
step="$1"; version="$2"; older="$3"
here=<tmp>
line='https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh'
serve() {
  bin="$1"; cache="$2"; target="$3"; port="$4"; log="$5"
  start=$(date +%s.%N)
  RUSTERPRET_CACHE="$cache" "$bin" serve "$target" --port "$port" > "$log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$log" && break; kill -0 "$pid" 2>/dev/null || { cat "$log"; return 1; }; sleep 0.02; done
  echo "until the address is printed: $(echo "$(date +%s.%N) - $start" | bc) s"
}
case "$step" in
  line)
    root="$here/inst-line-$version"; work="$here/user-$version"; mkdir -p "$work"
    start=$(date +%s.%N)
    curl -fsSL "$line" | sh -s -- --root "$root" 2>&1 | tee "$here/inst-line-$version.log" | grep -E 'Finished|Installed|Rusterpret|PATH|export'
    echo "installer: $(echo "$(date +%s.%N) - $start" | bc) s"
    ls -l "$root/bin/rusterpret" | awk '{print $5 " bytes"}'
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$work/hello.rs"
    serve "$root/bin/rusterpret" "$here/cache-$version" "$work/hello.rs" 23032 "$here/user-$version.log" || exit 1
    echo "answer: $(curl -sS -m 30 http://127.0.0.1:23032/)"
    sed 's/6 \* 7/6 * 8/' "$work/hello.rs" > "$work/hello.new" && mv "$work/hello.new" "$work/hello.rs"
    echo "after the edit: $(curl -sS -m 30 http://127.0.0.1:23032/)"; kill "$pid"; wait "$pid" 2>/dev/null
    du -sh "$here/cache-$version"/* | sed "s#$here/##"
    ;;
  section)
    python3 -I "$here/check/installed.py" "$here/inst-line-$version/bin/rusterpret" "$here/cache-$version"
    ;;
  clone)
    clone="$here/clone-$version"
    git clone -q https://github.com/LEVOGNE/rusterpret "$clone" && cd "$clone" && git log --oneline -1 && git describe --tags
    cp -R "$clone/examples/vorgaenge" "$here/user-$version/"
    serve "$here/inst-line-$version/bin/rusterpret" "$here/cache-$version" "$here/user-$version/vorgaenge" 23035 "$here/user-$version-vorgaenge.log" || exit 1
    curl -sS -m 30 'http://127.0.0.1:23035/vorgaenge?status=offen' | grep -o 'A-10[0-9]' | tr '\n' ' '; echo; kill "$pid"; wait "$pid" 2>/dev/null
    start=$(date +%s.%N)
    RUSTERPRET_CACHE="$here/cache-$version" cargo test > "$here/clone-test-$version.log" 2>&1
    echo "cargo test exit $?: $(echo "$(date +%s.%N) - $start" | bc) s"
    grep -E '^test result|FAILED|panicked' "$here/clone-test-$version.log" | tail -4
    ;;
  update)
    root="$here/inst-update-$version"; work="$here/user-update-$version"; mkdir -p "$work"
    cp -R "$here/older-$older" "$root"
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$work/hello.rs"
    serve "$root/bin/rusterpret" "$here/cache-update-$version" "$work/hello.rs" 23033 "$here/update-before-$version.log" || exit 1
    echo "before: $(grep serving "$here/update-before-$version.log") -> $(curl -sS -m 30 http://127.0.0.1:23033/)"; kill "$pid"; wait "$pid" 2>/dev/null
    start=$(date +%s.%N)
    curl -fsSL "$line" | sh -s -- --root "$root" 2>&1 | tee "$here/inst-update-$version.log" | grep -E 'Finished|Installed|Replac|Rusterpret .* is installed|PATH'
    echo "installer: $(echo "$(date +%s.%N) - $start" | bc) s"
    serve "$root/bin/rusterpret" "$here/cache-update-$version" "$work/hello.rs" 23033 "$here/update-after-$version.log" || exit 1
    echo "after: $(grep serving "$here/update-after-$version.log") -> $(curl -sS -m 30 http://127.0.0.1:23033/)"; kill "$pid"; wait "$pid" 2>/dev/null
    du -sh "$here/cache-update-$version"/* | sed "s#$here/##"
    ;;
  bare)
    home="$here/home-$version"; mkdir -p "$home/work"
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$home/work/hello.rs"
    cp "$here/check/fresh-run.sh" "$home/fresh-run.sh"
    curl -fsSL "$line" -o "$home/install.sh"
    start=$(date +%s.%N)
    env -i HOME="$home" PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/bash sh "$home/install.sh" > "$here/bare-$version.log" 2>&1
    echo "installer exit $?: $(echo "$(date +%s.%N) - $start" | bc) s"
    grep -E 'rustup|Finished|Installed|is installed|PATH|default|warn' "$here/bare-$version.log" | cut -c1-200 | head -20
    du -sh "$home/.rustup" 2>/dev/null | cut -f1
    env -i HOME="$home" PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/bash bash -lc "bash $home/fresh-run.sh"
    ;;
esac
