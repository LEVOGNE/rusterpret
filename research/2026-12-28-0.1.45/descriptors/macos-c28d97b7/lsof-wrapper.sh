#!/bin/sh
if [ "$#" -eq 7 ] && [ "$1" = -a ] && [ "$2" = -p ] && [ "$4" = -d ] && [ "$5" = 0-65535 ] && [ "$6" = -F ] && [ "$7" = f ]; then
    sample="$P33_SAMPLE_DIR/$3"
    /usr/sbin/lsof "$@" > "$sample.out" 2> "$sample.err"
    status=$?
    printf '%s\n' "$status" > "$sample.status"
    /bin/cat "$sample.out"
    /bin/cat "$sample.err" >&2
    exit "$status"
fi
exec /usr/sbin/lsof "$@"
