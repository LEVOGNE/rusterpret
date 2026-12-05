#!/bin/bash
step="$1"; version="$2"; older="$3"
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
    root="$TMPDIR/inst-line-$version"; work="$TMPDIR/user-$version"; mkdir -p "$work"
    start=$(date +%s.%N)
    curl -fsSL "$line" | sh -s -- --root "$root" 2>&1 | tee "$TMPDIR/inst-line-$version.log" | grep -E 'Finished|Installed|Rusterpret|PATH|export' 
    echo "installer: $(echo "$(date +%s.%N) - $start" | bc) s"
    ls -l "$root/bin/rusterpret" | awk '{print $5 " bytes"}'
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$work/hello.rs"
    serve "$root/bin/rusterpret" "$TMPDIR/cache-$version" "$work/hello.rs" 24812 "$TMPDIR/user-$version.log" || exit 1
    echo "answer: $(curl -sS -m 30 http://127.0.0.1:24812/)"
    sed 's/6 \* 7/6 * 8/' "$work/hello.rs" > "$work/hello.new" && mv "$work/hello.new" "$work/hello.rs"
    echo "after the edit: $(curl -sS -m 30 http://127.0.0.1:24812/)"; kill "$pid"; wait "$pid" 2>/dev/null
    du -sh "$TMPDIR/cache-$version"/* | sed "s#$TMPDIR/##"; ls "$TMPDIR/cache-$version"/*/ | tr '\n' ' '; echo
    ;;
  clone)
    clone="$TMPDIR/clone-$version"
    git clone -q https://github.com/LEVOGNE/rusterpret "$clone" && cd "$clone" && git log --oneline -1 && git describe --tags
    cp -R "$clone/examples/vorgaenge" "$TMPDIR/user-$version/"
    serve "$TMPDIR/inst-line-$version/bin/rusterpret" "$TMPDIR/cache-$version" "$TMPDIR/user-$version/vorgaenge" 24812 "$TMPDIR/user-$version-vorgaenge.log" || exit 1
    curl -sS -m 30 'http://127.0.0.1:24812/vorgaenge?status=offen' | grep -o 'A-10[0-9]' | tr '\n' ' '; echo; kill "$pid"; wait "$pid" 2>/dev/null
    RUSTERPRET_CACHE="$TMPDIR/cache-$version" cargo test 2>&1 | grep -E '^test result|FAILED|panicked' | tail -3
    ;;
  update)
    root="$TMPDIR/inst-update-$version"; work="$TMPDIR/user-update-$version"; mkdir -p "$work"
    cp -R "<T>/older-$older" "$root"
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$work/hello.rs"
    serve "$root/bin/rusterpret" "$TMPDIR/cache-update-$version" "$work/hello.rs" 24813 "$TMPDIR/update-before-$version.log" || exit 1
    echo "before: $(head -3 "$TMPDIR/update-before-$version.log" | grep serving) -> $(curl -sS -m 30 http://127.0.0.1:24813/)"; kill "$pid"; wait "$pid" 2>/dev/null
    start=$(date +%s.%N)
    curl -fsSL "$line" | sh -s -- --root "$root" 2>&1 | tee "$TMPDIR/inst-update-$version.log" | grep -E 'Finished|Installed|Replac|Rusterpret .* is installed|PATH'
    echo "installer: $(echo "$(date +%s.%N) - $start" | bc) s"
    serve "$root/bin/rusterpret" "$TMPDIR/cache-update-$version" "$work/hello.rs" 24813 "$TMPDIR/update-after-$version.log" || exit 1
    echo "after: $(grep serving "$TMPDIR/update-after-$version.log") -> $(curl -sS -m 30 http://127.0.0.1:24813/)"; kill "$pid"; wait "$pid" 2>/dev/null
    du -sh "$TMPDIR/cache-update-$version"/* | sed "s#$TMPDIR/##"
    ;;
  bare)
    home="$TMPDIR/home-$version"; mkdir -p "$home/work"
    printf 'pub fn run() -> i32 {\n    6 * 7\n}\n' > "$home/work/hello.rs"
    curl -fsSL "$line" -o "$home/install.sh"
    start=$(date +%s.%N)
    env -i HOME="$home" PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/bash sh "$home/install.sh" > "$TMPDIR/bare-$version.log" 2>&1
    echo "installer exit $?: $(echo "$(date +%s.%N) - $start" | bc) s"
    grep -E 'rustup|Finished|Installed|is installed|PATH|default|warn' "$TMPDIR/bare-$version.log" | cut -c1-200 | head -20
    du -sh "$home/.rustup" 2>/dev/null | cut -f1
    env -i HOME="$home" PATH=/usr/bin:/bin:/usr/sbin:/sbin SHELL=/bin/bash bash -lc "<T>/publish/tools/fresh-run.sh"
    ;;
esac
