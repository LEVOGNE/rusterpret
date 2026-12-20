#!/bin/bash
set -u
program=${1:?program}
tag=${2:?tag}
port=${3:?port}
here=${PROBE:?the folder of the probes}/links
base=$here/$tag
mkdir -p "$base/site/helper" "$base/out" "$base/outd"
printf 'pub fn run() -> u8 { 1 }\n' > "$base/site/index.rs"
ln -sf ../out/l.rs "$base/site/l.rs"
ln -sfn ../outd "$base/site/d"
ln -sf ../../out/l.rs "$base/site/helper/l.rs"
printf 'pub fn y() -> u8 { l::x() }\n' > "$base/site/helper/part.rs"
cd "$base/site" || exit 1
RUSTERPRET_CACHE=$here/cache-$tag RUSTERPRET_TOKEN=probe "$program" serve . --port "$port" --api > "$base/log" 2>&1 &
pid=$!
for _ in $(seq 1 200); do
    curl -s -o /dev/null "http://127.0.0.1:$port/" && break
    sleep 0.2
done
for state in missing there; do
    if [ "$state" = there ]; then
        printf x > "$base/out/l.rs"
        printf x > "$base/outd/mod.rs"
    fi
    for module in l d; do
        printf 'pub fn run() -> u8 { %s::x() } // %s\n' "$module" "$state" > index.rs
        echo "$tag relative $module $state: $(curl -s "http://127.0.0.1:$port/" | grep -c 'make use of source file')"
    done
    printf '#[path = "%s/site/helper/part.rs"] mod part; pub fn run() -> u8 { part::y() } // %s\n' "$base" "$state" > index.rs
    echo "$tag absolute module $state: $(curl -s "http://127.0.0.1:$port/" | grep -c 'make use of source file')"
done
kill "$pid"
wait "$pid" 2>/dev/null
echo "port in use: $(ss -ltn | grep -c ":$port ")"
