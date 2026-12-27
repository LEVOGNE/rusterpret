#!/bin/sh
set -eu
: "${MAC44_BIND_LIB:?}"
: "${MAC44_BIND_LOG:?}"
export DYLD_INSERT_LIBRARIES="$MAC44_BIND_LIB"
exec "$@"
