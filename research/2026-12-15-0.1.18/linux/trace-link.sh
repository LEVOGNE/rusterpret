#!/bin/sh
set -u
W=${2:?the checkout with target/debug/rusterpret}
P=$(mktemp -d "$TMPDIR/strace-link.XXXXXX")
PORT=${1:-22061}
mkdir -p "$P/home"
cp -r "$W/research/2026-12-05-local-library/project" "$P/site"
mv "$P/site/mylib" "$P/outside"
ln -s "$P/outside" "$P/site/mylib"
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s/tests/crates"\n' "$W" > "$P/home/config.toml"
cd "$P/site" || exit 1
CARGO_HOME="$P/home" RUSTERPRET_CACHE="$P/cache" HOME="$P" strace -ff -yy -e trace=openat,open,statx,newfstatat,readlink,readlinkat -o "$P/trace" "$W/target/debug/rusterpret" serve . --port "$PORT" > "$P/log" 2>&1 &
TRACER=$!
code=000
for i in $(seq 1 120); do
  code=$(curl -s -o "$P/body" -w '%{http_code}' "http://127.0.0.1:$PORT/" 2>/dev/null)
  [ "$code" != "000" ] && break
  sleep 0.5
done
echo "status $code"
cat "$P/body"
SERVER=$(ss -ltnp 2>/dev/null | grep ":$PORT " | sed 's/.*pid=\([0-9]*\).*/\1/')
echo "server pid $SERVER, tracer pid $TRACER"
[ -n "$SERVER" ] && kill "$SERVER"
wait "$TRACER" 2>/dev/null
echo "--- reads below outside, by process:"
for f in "$P"/trace.*; do
  if grep -q "$P/outside" "$f"; then
    echo "$f"
    grep "$P/outside" "$f" | head -6
  fi
done
echo "--- execve is not traced; processes: $(ls "$P"/trace.* | wc -l)"
ss -ltnp 2>/dev/null | grep ":$PORT " || echo "port $PORT free"
echo "folder $P"
