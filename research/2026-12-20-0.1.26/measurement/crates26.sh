#!/bin/bash
# usage: crates26.sh <work folder> <port> <runs> <folder tests/crates> <folder of base64-0.22.1> <tag=program>...
# The preparation of the dependencies behind the interface, as the server logs it: at a first start
# with nothing of the project compiled, and after each of three changes of Cargo.toml, for a project
# that uses strsim 0.11.1 and one that uses base64 0.22.1, both from a directory source.
set -u
W=${1:?work folder}; PORT=${2:?port}; RUNS=${3:?runs}; CRATES=${4:?tests/crates}; LARGE=${5:?base64 folder}
shift 5
mkdir -p "$W/home/vendor" "$W/empty"
cp -r "$CRATES/strsim-0.11.1" "$W/home/vendor/"
mkdir -p "$W/home/vendor/base64-0.22.1"
cp -r "$LARGE/src" "$LARGE/Cargo.toml" "$W/home/vendor/base64-0.22.1/"
printf '{"files":{},"package":null}' > "$W/home/vendor/base64-0.22.1/.cargo-checksum.json"
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s/home/vendor"\n' "$W" > "$W/home/config.toml"
printf 'pub fn run() -> u8 {\n    1\n}\n' > "$W/empty/index.rs"
lay() {
    mkdir -p "$W/$1/src"
    printf '[package]\nname = "measured-page"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lib]\npath = "index.rs"\n\n[dependencies]\n%s\n' "$2" > "$W/$1/Cargo.toml"
    printf '%s\n' "$3" > "$W/$1/index.rs"
    printf 'fn main() {}\n' > "$W/$1/src/main.rs"
    (cd "$W/$1" && CARGO_HOME="$W/home" cargo generate-lockfile --offline > /dev/null 2>&1)
}
lay strsim 'strsim = "=0.11.1"' 'pub fn run() -> usize {
    strsim::hamming("abc", "abd").unwrap_or(9)
}'
lay base64 'base64 = { version = "=0.22.1", default-features = false, features = ["alloc"] }' 'pub fn run() -> usize {
    base64::encoded_len(3, true).unwrap_or(0)
}'
served() {
    local program=$1 cache=$2 folder=$3
    (cd "$folder" && CARGO_HOME="$W/home" RUSTERPRET_CACHE="$cache" RUSTERPRET_TOKEN=tok exec "$program" serve . --port "$PORT" --api) > "$W/server.txt" 2>&1 &
    pid=$!
    for _ in $(seq 1 3000); do
        grep -q '^http://' "$W/server.txt" && break
        kill -0 "$pid" 2>/dev/null || break
        sleep 0.02
    done
}
ended() {
    kill "$pid"
    while kill -0 "$pid" 2>/dev/null; do sleep 0.05; done
}
for pair in "$@"; do
    tag=${pair%%=*}; program=${pair#*=}
    served "$program" "$W/base-$tag" "$W/empty"
    curl -s -o /dev/null "http://127.0.0.1:$PORT/"
    ended
done
echo "program	project	run	first start ms	after a change of Cargo.toml ms	answer	load"
for run in $(seq 1 "$RUNS"); do
    for project in strsim base64; do
        for pair in "$@"; do
            tag=${pair%%=*}; program=${pair#*=}
            cache="$W/cache-$tag-$project-$run"
            for version in "$W/base-$tag"/*/; do
                name=$(basename "$version")
                mkdir -p "$cache/$name"
                ln -s "$version/library" "$cache/$name/library"
                cp "$version/ready" "$cache/$name/ready"
            done
            cp "$W/$project/Cargo.toml" "$W/$project/Cargo.toml.kept"
            served "$program" "$cache" "$W/$project"
            answer=$(curl -s -m 120 -w ' %{http_code}' "http://127.0.0.1:$PORT/")
            for change in 1 2 3; do
                printf '# %s\n' "$change" >> "$W/$project/Cargo.toml"
                curl -s -m 120 -o /dev/null "http://127.0.0.1:$PORT/"
            done
            ended
            mv "$W/$project/Cargo.toml.kept" "$W/$project/Cargo.toml"
            times=$(grep -o 'prepared the dependencies of .* in [0-9]* ms' "$W/server.txt" | grep -o '[0-9]* ms$' | tr -d ' ms' | tr '\n' ' ')
            first=${times%% *}; later=${times#* }
            printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$tag" "$project" "$run" "$first" "$later" "$answer" "$(cut -d' ' -f1 /proc/loadavg)"
        done
    done
done
echo "listeners left: $(ss -ltn | grep -c ":$PORT ")"
