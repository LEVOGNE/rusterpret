#!/bin/bash
set -eu
d=$1
. "$d/tools/env.sh"
cd "$d/src"
run() {
    local label=$1
    shift
    local status=0
    printf '%s\n' "$*" > "$d/log/$label.command"
    "$@" > "$d/log/$label.log" 2>&1 || status=$?
    printf '%s\n' "$status" > "$d/log/$label.exit"
    printf '%s exit=%s\n' "$label" "$status"
    tail -14 "$d/log/$label.log"
}
run acceptance-1 cargo test --locked --test acceptance -- a_page_opens_as_many_files_as_the_native_program_and_the_server_keeps_a_reserve --exact --nocapture
run acceptance-2 cargo test --locked --test acceptance -- a_run_an_ended_server_of_the_same_process_number_left_is_not_read --exact --nocapture
run acceptance-3 cargo test --locked --test acceptance -- the_program_holds_one_unsafe_block_the_two_calls_for_the_limit_of_open_files --exact --nocapture
run unit cargo test --locked --bin rusterpret
