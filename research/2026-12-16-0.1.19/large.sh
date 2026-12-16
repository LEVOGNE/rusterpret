#!/bin/sh
set -u
program="$1"
project="$2"
work="$3"
port="$4"
rm -rf "$work/large"
mkdir -p "$work/large/site" "$work/large/home" "$work/large/cache"
cp -r "$project/." "$work/large/site/"
cd "$work/large/site" || exit 1
serve() {
    CARGO_HOME="$work/large/home" HOME="$work/large" RUSTERPRET_CACHE="$work/large/cache" \
        "$program" serve "$work/large/site" --port "$port" --analysis-limit 60 >"$work/large/server.log" 2>&1 &
    server=$!
    tries=0
    until ss -ltn | grep -q ":$port " || [ "$tries" -ge 400 ]; do
        sleep 0.25
        tries=$((tries + 1))
    done
}
serve
warm=$(curl -s -o /dev/null -w '%{http_code}' -m 120 "http://127.0.0.1:$port/")
kill "$server"
wait "$server" 2>/dev/null
mkdir -p "$work/large/site/.cargo"
truncate -s 400M "$work/large/site/.cargo/config.toml"
run=1
while [ "$run" -le 3 ]; do
    serve
    first=$(curl -s -o /dev/null -w '%{http_code} %{time_total}' -m 300 "http://127.0.0.1:$port/")
    second=$(curl -s -o /dev/null -w '%{http_code} %{time_total}' -m 300 "http://127.0.0.1:$port/")
    third=$(curl -s -o /dev/null -w '%{http_code} %{time_total}' -m 300 "http://127.0.0.1:$port/")
    peak=$(awk '/VmHWM/{print $2}' "/proc/$server/status")
    held=$(awk '/VmRSS/{print $2}' "/proc/$server/status")
    echo "run $run: warm-up $warm; first $first s; second $second s; third $third s; peak $peak kB; held $held kB"
    kill "$server"
    wait "$server" 2>/dev/null
    run=$((run + 1))
done
cd /
rm -rf "$work/large"
