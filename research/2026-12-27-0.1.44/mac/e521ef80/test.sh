set -eu
d=$D
export RUSTUP_TOOLCHAIN=nightly-2026-11-14 RUSTERPRET_TEST_SKIPS="$d/raw/ground-skips.log"
test "$AZ5_PORT_FIRST" = 23920
test "$AZ5_PORT_LAST" = 23939
export TMPDIR=$(mktemp -d <TMPDIR-UNDER-VAR>)
trap 'rmdir "$TMPDIR" 2>/dev/null || true' EXIT
printf '%s\n' "$TMPDIR" >"$d/var-root"
: >"$RUSTERPRET_TEST_SKIPS"
cd "$d/src"
[ -z "$(git status --porcelain)" ]
export CARGO_TARGET_DIR="$d/test-target"
export RUSTERPRET_BINARY="$d/port-launch"
export PROOF_LOG="$d/raw/port-launch.log" REAL_BINARY="$d/build/release/rusterpret"
{
  printf 'Private TMPDIR below /var/tmp: %s\n' "$TMPDIR"
  (cd "$TMPDIR" && rustc -vV && cargo -Vv)
} >"$d/raw/test-env.log"
python3 "$d/prove.py"
run() {
  local key=$1 case_name=$2
  /usr/bin/time -p cargo test --locked --test acceptance "$case_name" -- --exact --test-threads=1 --nocapture >"$d/raw/test-$key.log" 2>&1
  local code=$?
  printf 'exit=%s\n' "$code" >>"$d/raw/test-$key.log"
}
run above a_manifest_above_a_project_is_answered_by_what_the_native_program_makes_of_it
run k4 a_cache_folder_below_a_workspace_is_still_named_as_the_cause_of_its_own_case
git -C "$d/src" worktree add --quiet --detach "$d/gated" HEAD
cd "$d/gated"
python3 "$d/gate.py"
git diff --stat > "$d/raw/gated-diff-stat.log"
[ "$(git diff --name-only)" = tests/acceptance.rs ]
run feature an_unstable_feature_is_answered_by_what_the_native_program_makes_of_it
run quote a_message_of_a_project_that_quotes_a_refusal_stays_a_diagnostic
