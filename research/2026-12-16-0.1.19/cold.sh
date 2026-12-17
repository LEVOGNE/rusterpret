#!/bin/sh
set -u
program="$1"
project="$2"
work="$3"
port="$4"
place="$5"
setting="$6"
base="$work/cold"
rm -rf "$base"
mkdir -p "$base/top/site" "$base/home" "$base/elsewhere" "$base/cargo-home" "$base/caches/inner"
cp -r "$project/." "$base/top/site/"
mark="$base/mark"
wrap="$base/wrap.sh"
printf '#!/bin/sh\necho ran >> %s\nexec "$@"\n' "$mark" >"$wrap"
chmod +x "$wrap"
host=$(rustc -vV | sed -n 's/^host: //p')
case "$setting" in
wrapper) text="[build]\nrustc-wrapper = \"$wrap\"\n" ;;
flags) text="[build]\nrustflags = [\"--cfg\", \"probe\"]\n" ;;
linker) text="[target.$host]\nlinker = \"$wrap\"\nrunner = \"$wrap\"\n" ;;
env) text="[env]\nPROBE_VALUE = \"7\"\n" ;;
paths) text="paths = [\"$base/nowhere\"]\n" ;;
include) text="include = [\"extra.toml\"]\n" ;;
profile) text="[profile.release]\noverflow-checks = true\ndebug-assertions = true\n" ;;
folder) text="" ;;
none) text="" ;;
target-dir) text="[build]\ntarget-dir = \"$base/other-target\"\n" ;;
pipe) text="" ;;
*) text="$setting\n" ;;
esac
cache="$base/caches/inner"
case "$place" in
site) folder="$base/top/site" ;;
parent) folder="$base/top" ;;
cwd) folder="$base/elsewhere" ;;
cargo-home) folder="" ;;
home) folder="$base/home" ; cache="" ;;
above-cache) folder="$base/caches" ;;
*) exit 2 ;;
esac
if [ -n "$folder" ]; then
    if [ "$setting" = folder ]; then
        mkdir -p "$folder/.cargo/config.toml"
    elif [ "$setting" = pipe ]; then
        mkdir -p "$folder/.cargo"
        mkfifo "$folder/.cargo/config.toml"
    elif [ "$setting" = none ]; then
        :
    else
        mkdir -p "$folder/.cargo"
        printf "$text" >"$folder/.cargo/config.toml"
    fi
else
    printf "$text" >"$base/cargo-home/config.toml"
fi
cd "$base/elsewhere" || exit 1
if [ -n "$cache" ]; then
    CARGO_HOME="$base/cargo-home" HOME="$base/home" RUSTERPRET_CACHE="$cache" \
        "$program" serve "$base/top/site" --port "$port" --analysis-limit 60 >"$base/server.log" 2>&1 &
else
    CARGO_HOME="$base/cargo-home" HOME="$base/home" \
        "$program" serve "$base/top/site" --port "$port" --analysis-limit 60 >"$base/server.log" 2>&1 &
    cache="$base/home/.cache/rusterpret"
fi
server=$!
tries=0
until ss -ltn | grep -q ":$port " || ! kill -0 "$server" 2>/dev/null || [ "$tries" -ge 480 ]; do
    sleep 0.25
    tries=$((tries + 1))
done
if kill -0 "$server" 2>/dev/null; then
    alive=yes
    reply=$(curl -s -o "$base/body.txt" -w '%{http_code}' -m 120 "http://127.0.0.1:$port/")
    body=$(head -c 160 "$base/body.txt" | tr '\n' ' ')
else
    alive=no
    reply=none
    body=$(tail -c 300 "$base/server.log" | tr '\n' ' ')
fi
ran=no
[ -f "$mark" ] && ran="yes, $(wc -l <"$mark") times"
ready=$(find "$cache" -name ready 2>/dev/null | wc -l)
flags=$(find "$cache" -name ready -exec cat {} \; 2>/dev/null | head -c 120)
size=$(du -sk "$cache" 2>/dev/null | cut -f1)
hash=$(find "$cache" -path '*/library/*' -type f 2>/dev/null | sort | xargs -r sha256sum | awk '{print $1}' | sha256sum | cut -c1-16)
if [ "$alive" = yes ] && [ "${7:-}" = mend ]; then
    rm -rf "$folder/.cargo"
    mended=$(curl -s -o "$base/mended.txt" -w '%{http_code}' -m 180 "http://127.0.0.1:$port/")
    hash="$hash, after the configuration was removed: $mended $(head -c 20 "$base/mended.txt"), library $(find "$cache" -path '*/library/*' -type f 2>/dev/null | sort | xargs -r sha256sum | awk '{print $1}' | sha256sum | cut -c1-16)"
fi
echo "$place $setting: server alive $alive, reply $reply, program of the configuration ran: $ran, library ready $ready, cache $size kB, library $hash :: $body"
kill "$server" 2>/dev/null
wait "$server" 2>/dev/null
cd /
rm -rf "$base"
