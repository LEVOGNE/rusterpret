#!/bin/bash
W="$1"; NEW="$W/inst-line/bin/rusterpret"; OLD="$2"; OLDCACHE="$3"; PORT=29737
lay() {
  site="$W/feature-$1-$3"; mkdir -p "$site/src" "$site/la/src" "$site/lb/src"
  printf '[package]\nname = "page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nla = { path = "la" }\nlb = { path = "lb" }\n\n[profile.dev]\noverflow-checks = %s\n\n[profile.dev.package.%s]\noverflow-checks = %s\n' "$2" "$1" "$3" > "$site/Cargo.toml"
  printf 'pub fn run() -> String {\n    let values = [std::hint::black_box(200u8), 100];\n    format!("{} {} {}", la::first(&[1]), lb::second(&[1]), values.iter().sum::<u8>())\n}\n' > "$site/index.rs"
  printf 'fn main() {\n    std::panic::set_hook(Box::new(|_| {}));\n    match std::panic::catch_unwind(page::run) {\n        Ok(value) => println!("{value}"),\n        Err(_) => println!("panic"),\n    }\n}\n' > "$site/src/main.rs"
  printf '[toolchain]\nchannel = "nightly-2026-11-14"\n' > "$site/rust-toolchain.toml"
  for l in la:first lb:second; do
    printf '[package]\nname = "%s"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n' "${l%%:*}" > "$site/${l%%:*}/Cargo.toml"
    printf 'pub fn %s(values: &[u8]) -> u8 {\n    values.iter().sum()\n}\n' "${l##*:}" > "$site/${l%%:*}/src/lib.rs"
  done
}
asked() {
  bin="$1"; cache="$2"; site="$3"; log="$W/feature-server.log"
  (cd "$site" || exit 1; RUSTERPRET_CACHE="$cache" exec "$bin" serve . --port "$PORT") > "$log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$log" && break; kill -0 "$pid" 2>/dev/null || { cat "$log"; return 1; }; sleep 0.02; done
  answer=$(curl -sS -m 120 -o "$W/feature-body.txt" -w '%{http_code}' "http://127.0.0.1:$PORT/")
  echo "$answer $(head -c 160 "$W/feature-body.txt" | tr '\n' ' ')"
  kill "$pid"; wait "$pid" 2>/dev/null
}
echo "== $("$NEW" --version), beside $("$OLD" --version)"
for kind in la:true:false lb:true:false la:false:true lb:false:true; do
  off="${kind%%:*}"; rest="${kind#*:}"; lay "$off" "${rest%%:*}" "${rest##*:}"; site="$W/feature-$off-${rest##*:}"
  echo "== overflow-checks = ${rest%%:*} for the page and the other library, ${rest##*:} for $off"
  echo "cargo run: $(cd "$site" && CARGO_TARGET_DIR="$W/feature-target" cargo run -q 2>&1 | tail -1)"
  for start in 1 2 3; do echo "0.1.39, start $start: $(asked "$NEW" "$W/cache" "$site")"; done
  echo "0.1.38: $(asked "$OLD" "$OLDCACHE" "$site")"
done
