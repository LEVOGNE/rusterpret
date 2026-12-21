from pathlib import Path
import re
d=Path('data'); s=Path('src/tests/acceptance.rs').read_text()
names=lambda f:set(re.findall(r'^(.+): test$',(d/f).read_text(),re.M))
orig=names('original.list'); ig=names('ignore.list'); targets=set((d/'targeted').read_text().splitlines()); allrun=[]; remaining=[]; excluded={}
safe={'a_playground_at_one_address_serves_the_previews_there_and_sandboxes_them','a_member_that_arrives_below_a_pattern_or_through_the_interface_joins_the_workspace_and_leaves_it_again','while_the_interface_is_on_a_cache_path_through_a_folder_a_program_can_change_is_refused_at_the_start'}
for n in sorted(orig):
 b=s.split('fn '+n+'(',1)[1].split('\n}',1)[0]; why=''
 if n in ig:why='libtest ignore'
 elif n not in safe and ('isolation-probe' in b or re.search('reads_no_place|a_crate_from_the_files_of|compiler_reads_no_file_itself|no_line_of_a_file|a_crate_is_compiled_from_the_files|a_module_is_named_by_a_relative_path|without_the_interface_the_places',n)):why='Isolations- oder Ausleseprobe im Testkörper'
 elif n in ('folder_serves_pages_files_and_programs','api_is_closed_without_its_switch_its_token_and_its_own_origin','mcp_over_stdio_serves_both_eras_of_the_protocol','an_error_of_a_page_reaches_every_way_as_data_with_the_message_and_the_place_native_rust_names','the_steps_of_the_section_for_assistants_run_through_every_way','tools_say_that_running_a_page_can_change_files','api_runs_reads_and_writes_what_a_browser_and_an_editor_do','a_project_cannot_hand_the_hooks_of_the_tests_to_the_analysis_process','a_project_cannot_hand_the_settings_of_rusterpret_to_its_processes','a_wrapper_of_rustc_in_a_configuration_of_cargo_does_not_run','a_workspace_wrapper_of_rustc_runs_from_no_place_and_without_one_cargo_keeps_what_the_compiler_told','a_compiler_or_a_toolchain_named_in_the_environment_of_the_server_is_overruled_alike_with_and_without_the_interface','a_folder_swapped_on_the_written_path_of_the_cache_after_the_start_does_not_move_the_cache'):why='gemischte Prüfung mit Zugriff über eine Schutzgrenze oder Umleitung'
 elif 'Mistaken::FAR' in b or 'Mistaken::VEILED' in b:why='Zugriffsprobe im kombinierten Fehlerkatalog'
 if why:excluded[n]=why;continue
 if 'Ground::PIPE' in b or '"fifo"' in b or 'Orphan::pipe' in b or 'mkfifo' in b:targets.add(n)
 allrun.append(n)
 if not (d/'L1'/(n+'.txt')).exists():remaining.append(n)
assert set(allrun).isdisjoint(excluded)
for f,rows in [('targeted',sorted(targets)),('selection',allrun),('remaining',remaining),('exclusions.tsv',[n+'\t'+why for n,why in excluded.items()])]: (d/f).write_text('\n'.join(rows)+'\n')
