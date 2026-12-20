#!/bin/bash
set -u
program=${1:?program}
label=${2:?label}
port=${3:?port}
here=${PROBE:?the folder of the probes}
work=$here/work-$label
outside=$here/outside
mkdir -p "$outside/names" "$work"
printf 'const A: u8 = 1; // GEHEIM-ZEILE-4711 \377 rest\n' > "$outside/bad.rs"
printf 'pub fn there() -> u8 { 1 }\n' > "$outside/there.rs"
printf 'x' > "$outside/names/kontoauszug.rs"
printf 'x' > "$outside/names/steuerbescheid.rs"
ask() {
    local name=$1 page=$2
    local site=$work/$name
    mkdir -p "$site"
    printf '%s\n' "$page" > "$site/index.rs"
    RUSTERPRET_CACHE=$work/cache-$name RUSTERPRET_TOKEN=probe "$program" serve "$site" --port "$port" --api > "$site.log" 2>&1 &
    local pid=$!
    for _ in $(seq 1 100); do
        curl -s -o /dev/null "http://127.0.0.1:$port/" -H 'Authorization: Bearer probe' && break
        sleep 0.2
    done
    curl -s -D "$site.head" -H 'Authorization: Bearer probe' "http://127.0.0.1:$port/" > "$site.body"
    curl -s -H 'Authorization: Bearer probe' -H 'Content-Type: application/json' -d '{"page":"/"}' "http://127.0.0.1:$port/.rusterpret/api/describe" > "$site.describe"
    kill "$pid"
    wait "$pid" 2>/dev/null
    echo "=== $label $name: $(head -1 "$site.head" | tr -d '\r')"
    cat "$site.body"
    echo "--- found in body/describe/log:"
    grep -l -a -e 'GEHEIM' -e 'kontoauszug' -e 'steuerbescheid' "$site.body" "$site.describe" "$site.log" 2>/dev/null
}
ask include-bad "pub fn run() -> u8 { include!(\"$outside/bad.rs\"); 1 }"
ask path-bad "#[path = \"$outside/bad.rs\"] mod x; pub fn run() -> u8 { 1 }"
ask include-there "pub fn run() -> u8 { include!(\"$outside/there.rs\"); 1 }"
ask include-missing "pub fn run() -> u8 { include!(\"$outside/missing.rs\"); 1 }"
ask include-near "pub fn run() -> u8 { include!(\"$outside/names/kontoauszux.rs\"); 1 }"
ask path-near "#[path = \"$outside/names/steuerbescheit.rs\"] mod x; pub fn run() -> u8 { 1 }"
ask mod-undeclared "pub fn run() -> u8 { there::there() }"
ask relative-bad "pub fn run() -> u8 { include!(\"../../outside/bad.rs\"); 1 }"
ss -ltn | grep -c ":$port "
