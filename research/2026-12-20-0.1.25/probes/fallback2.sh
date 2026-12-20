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
    printf 'const B: u8 = 2; // INNEN-ZEILE \377 rest\n' > "$site/inbad.rs"
    printf 'x' > "$site/nachbar.rs"
    printf 'x' > "$site/.versteckt.rs"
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
    grep -l -a -e 'GEHEIM' -e 'kontoauszug' -e 'steuerbescheid' -e 'versteckt' -e 'INNEN' -e 'nachbar.rs' "$site.body" "$site.describe" "$site.log" 2>/dev/null
}
ask cwd-bad "pub fn run() -> u8 { include!(\"outside/bad.rs\"); 1 }"
ask cwd-near "pub fn run() -> u8 { include!(\"outside/names/kontoauszux.rs\"); 1 }"
ask cwd-missing "pub fn run() -> u8 { include!(\"outside/nothing.rs\"); 1 }"
ask in-bad "pub fn run() -> u8 { include!(\"inbad.rs\"); 1 }"
ask in-near "pub fn run() -> u8 { include!(\"nachbax.rs\"); 1 }"
ask in-dot "pub fn run() -> u8 { include!(\".versteckx.rs\"); 1 }"
ask str-bad "pub fn run() -> usize { include_str!(\"$outside/bad.rs\").len() }"
ask bytes-bad "pub fn run() -> usize { include_bytes!(\"$outside/bad.rs\").len() }"
ask str-cwd "pub fn run() -> usize { include_str!(\"outside/names/kontoauszux.rs\").len() }"
ask undeclared-in "pub fn run() -> u8 { nachbar::x() }"
ss -ltn | grep -c ":$port "
