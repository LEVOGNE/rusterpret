#!/bin/bash
W=$1; LABEL=$2; HOMEVAL=$3; DIR=$4; BIN=$5; MODE=$6; PORT=$7; CONF=$8; SYS=$9
printf '[source.crates-io]\nreplace-with = "vendored"\n\n[source.vendored]\ndirectory = "%s"\n' "$DIR" > "$CONF/config.toml"
(cd $W/site && CARGO_HOME="$CONF" cargo generate-lockfile --offline 2>/dev/null)
cd $(dirname $0)/../wt/research/2026-12-20-0.1.24-review
echo "== $LABEL CARGO_HOME=$HOMEVAL directory=$DIR"
uv run --no-project probe.py --site $W/site --home "$HOMEVAL" --cache $W/cache-$(basename $BIN) --port $PORT --binary $BIN --mode $MODE --out $W/out/$LABEL.tsv --cases 42 --needle "home=$W/home" --needle "link=$W/link" --needle "odd=$W/hö me" --needle "work=$W" --needle toolchain=$SYS --needle secret=geheim-4711 --needle rustup=/.rustup --needle ext=$W/ext --needle "cachedir=cache-"
