#!/bin/bash
# usage: feature.sh <installed program> <work folder>   what is new in 0.1.26, with the installed command, on port 29734
BIN="$1"; W="$2"; PORT=29734
lay() {
  mkdir -p "$W/$1/site/src" "$W/$1/home/vendor/reader-0.1.0/src"
  printf '[package]\nname = "feature-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\nreader = "=0.1.0"\n' > "$W/$1/site/Cargo.toml"
  printf 'pub fn run(guess: &str) -> String {\n    println!("P[{guess}/]");\n    format!("{} B[{guess}/]", reader::got())\n}\n' > "$W/$1/site/index.rs"
  printf 'fn main() {}\n' > "$W/$1/site/src/main.rs"
  printf '[package]\nname = "reader"\nversion = "0.1.0"\nedition = "2024"\n' > "$W/$1/home/vendor/reader-0.1.0/Cargo.toml"
  printf 'pub fn got() -> &'"'"'static str {\n    %s\n}\n' "$2" > "$W/$1/home/vendor/reader-0.1.0/src/lib.rs"
  printf 'carried by the crate' > "$W/$1/home/vendor/reader-0.1.0/data.txt"
  printf '{"files":{},"package":null}' > "$W/$1/home/vendor/reader-0.1.0/.cargo-checksum.json"
  printf 'a-line-of-the-cargo-home' > "$W/$1/home/credentials.toml"
  printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s/%s/home/vendor"\n' "$W" "$1" > "$W/$1/home/config.toml"
  (cd "$W/$1/site" && CARGO_HOME="$W/$1/home" cargo generate-lockfile --offline > /dev/null 2>&1)
}
served() {
  (cd "$W/$1/site" || exit 1; CARGO_HOME="$W/$1/home" RUSTERPRET_CACHE="$W/cache" RUSTERPRET_TOKEN=tok SECRET_PROBE=a-secret-of-the-server exec "$BIN" serve . --port "$PORT" $2) > "$W/feature.log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$W/feature.log" && break; kill -0 "$pid" 2>/dev/null || { cat "$W/feature.log"; exit 1; }; sleep 0.02; done
}
asked() { curl -sS -m 120 -w ' [%{http_code}]' "http://127.0.0.1:$PORT/?guess=$1" | sed "s#$W#<work>#g" | head -c 400; echo; }
echo "== $("$BIN" --version)"
lay own 'include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))'
lay cred 'include_str!("../../../credentials.toml")'
lay environ 'include_str!("/proc/self/environ")'
for mode in --api ""; do
  for project in own cred environ; do
    echo "== a crate with $(sed -n 2p "$W/$project/home/vendor/reader-0.1.0/src/lib.rs" | tr -s ' '), ${mode:-without --api}"
    served "$project" "$mode"
    answer=$(curl -sS -m 120 -w ' [%{http_code}]' "http://127.0.0.1:$PORT/?guess=x" | tr '\0' ' ')
    echo "status ${answer##* }, $(printf '%s' "$answer" | wc -c) bytes; holds the secret of the server: $(printf '%s' "$answer" | grep -c -a 'a-secret-of-the-server'), the line of the cargo home: $(printf '%s' "$answer" | grep -c -a 'a-line-of-the-cargo-home'), the file of the crate: $(printf '%s' "$answer" | grep -c -a 'carried by the crate')"
    kill "$pid"; wait "$pid" 2>/dev/null
    echo "the secret of the server or the line of the cargo home in the output of the server: $(grep -c -a -e 'a-secret-of-the-server' -e 'a-line-of-the-cargo-home' "$W/feature.log")"
  done
done
echo "== a guessed path in what a page prints and answers, --api"
served own --api
echo "the right cargo home: $(asked "$W/own/home")"
echo "a wrong one: $(asked "/a/wrong/guess")"
echo "the page printed, in the output of the server: $(grep -a '^P\[' "$W/feature.log" | sed "s#$W#<work>#g" | tr '\n' ' ')"
kill "$pid"; wait "$pid" 2>/dev/null
ss -ltn | grep -c ":$PORT "
