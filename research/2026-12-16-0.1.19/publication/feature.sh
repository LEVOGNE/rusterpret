#!/bin/bash
W="$1"; bin="$W/inst-line/bin/rusterpret"; clone="$W/clone"; port=21114
F="$W/feature"; site="$F/site"; home="$F/cargo-home"; twin="$F/twin"
mkdir -p "$site/src" "$home" "$twin/src"
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s"\n' "$clone/tests/crates" > "$home/config.toml"
for file in Cargo.toml Cargo.lock index.rs src/main.rs; do cp "$clone/research/2026-12-04-first-crate/project/$file" "$site/$file"; cp "$clone/research/2026-12-04-first-crate/project/$file" "$twin/$file"; done
cp "$site/Cargo.lock" "$F/lock.original"
get() { curl -sS -m 60 -o "$F/body" -w '%{http_code}' "http://127.0.0.1:$port/"; echo " $(head -c 230 "$F/body" | tr '\n' ' ' | sed "s#$W#<work>#g")"; }
echo "== $("$bin" --version)"
(cd "$site" && CARGO_HOME="$home" RUSTERPRET_CACHE="$W/cache" exec "$bin" serve --port "$port") > "$F/serve.log" 2>&1 &
pid=$!
for i in $(seq 1 3000); do grep -q '^http://' "$F/serve.log" && break; kill -0 "$pid" 2>/dev/null || { cat "$F/serve.log"; exit 1; }; sleep 0.02; done
echo "plain: $(get)"
rm "$site/Cargo.lock"
echo "the lockfile removed: $(get)"
echo "written again: $(test -f "$site/Cargo.lock" && echo yes || echo no), equal to the original: $(cmp -s "$site/Cargo.lock" "$F/lock.original" && echo yes || echo no)"
sed 's/^version = "0.1.0"/version = "0.2.0"/' "$site/Cargo.toml" > "$F/manifest" && cp "$F/manifest" "$site/Cargo.toml" && cp "$F/manifest" "$twin/Cargo.toml"
echo "Cargo.toml with version 0.2.0, the lockfile still names 0.1.0: $(get)"
(cd "$twin" && CARGO_HOME="$home" cargo run --offline -q --target-dir "$F/native" > "$F/native.out" 2>&1; echo "cargo run --offline in a twin: exit $?, prints $(tail -1 "$F/native.out")")
echo "the lockfile of the served project equals the one cargo run wrote in the twin: $(cmp -s "$site/Cargo.lock" "$twin/Cargo.lock" && echo yes || echo no); it names $(grep -A1 'name = "crate-page"' "$site/Cargo.lock" | tail -1)"
mkdir -p "$site/.cargo"; printf 'include = ["more.toml"]\n' > "$site/.cargo/config.toml"
echo "include in .cargo/config.toml: $(get)"
rm "$site/.cargo/config.toml"; mkdir "$site/.cargo/config.toml"
echo "a folder as .cargo/config.toml: $(get)"
rmdir "$site/.cargo/config.toml"
echo "again: $(get)"
grep -c 'wrote' "$F/serve.log" | sed 's/^/lines of the log that say a lockfile was written: /'
grep 'wrote' "$F/serve.log" | sed "s#$W#<work>#g" | cut -c1-200
kill "$pid"; wait "$pid" 2>/dev/null
sleep 1; echo "cargo left below the folder of this check: $(ps -eo args | grep -c "[c]argo.*$F")"
ss -ltn | grep -q ":$port " && echo "STILL LISTENING"
echo "== done"
