#!/bin/bash
tree="$1"; port="$2"; bin="${3:-$tree/target/release/rusterpret}"
work="$(mktemp -d "$TMPDIR/readme-ablage-XXXXXX")"
cp -R "$tree/examples/ablage" "$work/ablage"
cd "$work/ablage" || exit 1
export RUSTERPRET_CACHE="$tree/target/tmp/cache"
base="http://127.0.0.1:$port"
start() {
  env --default-signal=INT "$bin" serve --port "$port" "$@" > "$work/serve.log" 2>&1 &
  pid=$!
  for i in $(seq 1 3000); do grep -q '^http://' "$work/serve.log" && break; sleep 0.02; done
  head -1 "$work/serve.log"
}
stop() { kill -INT "$pid"; wait "$pid" 2>/dev/null; echo "stopped with SIGINT, exit $?"; }
list() { curl -s "$base/vorgaenge" | grep -o '<strong>A-10[0-9]</strong>[^<]*'; }
start
echo "=== curl -i -d id=A-101"; curl -si -d id=A-101 "$base/vorgaenge" | tr -d '\r' | grep -E '^HTTP|^Location'
echo "=== cat .daten/erledigt.txt"; cat .daten/erledigt.txt
echo "=== list"; list
stop
start
echo "=== list after the restart"; list
chmod 555 .daten
echo "=== curl -i -d id=A-102 with .daten read-only"; curl -si -d id=A-102 "$base/vorgaenge" | tr -d '\r' | sed -n '1p;/^X-Rusterpret-Error/p;/<h1>/,/<\/p>/p'
echo "=== list"; list
chmod 755 .daten
echo "=== .daten/erledigt.txt"; cat .daten/erledigt.txt
stop
RUSTERPRET_TOKEN=my-secret start --api
echo "=== with --api: curl -i -d id=A-102"; curl -si -d id=A-102 "$base/vorgaenge" | tr -d '\r' | sed -n '1p;/^X-Rusterpret-Error/p;$p'; echo
stop
grep -E 'POST|GET' "$work/serve.log" | sed "s#$work#<folder>#" | tail -4
