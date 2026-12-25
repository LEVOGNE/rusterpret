set -eu
cd "$TMPDIR/src"
. ../env.sh
n=an_instance_two_libraries_share_that_hands_out_a_function_pointer_with_a_check_answers_as_cargo_run_or_is_refused
for i in 2 3; do
 set +e
 cargo test --locked --test acceptance "$n" -- --exact --show-output > "../out/pointer-$i" 2>&1
 echo $? > "../out/pointer-$i.exit"
 set -e
done
git status --porcelain > ../out/status-end
