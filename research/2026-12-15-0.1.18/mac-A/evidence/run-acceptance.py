import os
import pathlib
import subprocess
import sys
import json

root = pathlib.Path(__file__).resolve().parents[1]
repo = root / "check-017"
env = dict(os.environ, TMPDIR=str(root / "scratch"), RUSTERPRET_BINARY=str(repo / "target/debug/rusterpret"))
with (root / "evidence/test-build.stderr").open("w") as err:
    build = subprocess.run(["cargo", "test", "--locked", "--offline", "--test", "acceptance", "--no-run", "--message-format=json"], cwd=repo, env=env, stdout=subprocess.PIPE, stderr=err, text=True, check=True)
(root / "evidence/test-build.jsonl").write_text(build.stdout)
binary, = {item["executable"] for item in map(json.loads, build.stdout.splitlines()) if item.get("reason") == "compiler-artifact" and item["target"]["name"] == "acceptance" and item["executable"]}
env.update(DYLD_INSERT_LIBRARIES=str(root / "limit-ports.dylib"), AZ5_BIND_LOG=str(root / "evidence/binds.log"))
cases = [
    "a_module_file_that_the_compiler_found_twice_and_that_is_then_removed_is_seen_in_a_page_and_in_a_library",
    "a_build_script_that_appears_later_in_a_local_library_or_the_package_of_the_page_is_refused_and_nothing_runs",
    "a_question_for_the_environment_cargo_gives_a_package_is_refused_in_a_page_and_in_a_local_library",
    "panic_abort_in_the_profile_is_refused_for_a_page_and_for_a_local_library",
    "a_variable_from_env_of_the_configuration_of_cargo_is_refused_without_the_interface_and_absent_with_it",
    "a_global_allocator_in_a_local_library_or_a_crate_from_crates_io_runs_as_natively_and_two_give_the_diagnostic_of_the_compiler",
    "two_pages_in_two_analysis_processes_both_answer_anew_after_a_change_of_their_library",
    "a_module_of_a_local_library_that_is_written_after_the_first_request_is_found_at_the_next",
    "a_native_library_that_the_toolchain_does_not_name_is_refused_and_one_it_names_answers_as_natively",
    "a_native_library_of_another_kind_or_with_a_modifier_is_refused_also_when_the_toolchain_names_it",
    "a_function_the_loader_runs_before_or_after_main_is_refused_in_a_page_a_local_library_and_a_crate_from_crates_io",
    "what_is_refused_in_a_crate_is_found_again_after_a_change_and_the_check_of_a_changed_library_is_new",
    "a_session_behind_a_machine_starts_from_a_plan_without_a_network_device_and_is_reached_over_its_socket",
    "a_call_that_hangs_ends_its_session_at_the_call_limit_also_when_the_idle_time_is_longer",
    "assembly_a_naked_function_and_a_fixed_symbol_name_are_refused_in_a_page_a_local_library_and_a_crate_from_crates_io",
    "a_session_of_the_playground_keeps_what_its_page_stored_and_runs_a_changed_page",
    "a_session_ends_when_it_was_not_used_for_the_idle_time",
    "a_session_ends_at_its_longest_lifetime",
    "a_page_of_a_visitor_reaches_nothing_outside_its_session",
    "an_agent_drives_a_session_of_the_playground_through_the_api_and_both_ways_of_mcp",
]
sys.exit(subprocess.run([binary, "--test-threads=1", "--nocapture", "--exact", *(sys.argv[1:] or cases)], cwd=repo, env=env).returncode)
