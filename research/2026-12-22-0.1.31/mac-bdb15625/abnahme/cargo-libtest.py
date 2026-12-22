#!/usr/bin/env python3
from pathlib import Path
import os,subprocess,re,sys
r=Path(__file__).parent
exe=sys.argv[1]
def names(extra):
 return [l[:-6] for l in subprocess.check_output([exe,'--list',*extra],text=True).splitlines() if l.endswith(': test') and l!='private_port_proof: test']
allnames=names([]); ignored=set(names(['--ignored']))
four=set('behind_the_interface_a_standard_library_that_cannot_be_prepared_is_refused_without_a_place a_project_inside_the_workspace_of_a_folder_above_is_refused behind_the_interface_every_argument_of_the_compiler_that_is_shown_names_its_paths_by_a_placeholder the_tests_that_write_a_path_outside_themselves_are_named_and_every_other_answer_is_read'.split())
gap=set('while_the_interface_is_on_a_path_in_a_message_is_named_with_a_placeholder a_payload_thrown_where_the_caller_is_tracked_names_the_place_cargo_run_names an_error_in_a_local_library_and_in_a_crate_of_a_registry_names_the_place_cargo_run_names'.split())
env=dict(os.environ, HOME=str(r/'private-home'),TMPDIR=str(r/'worktmp'),CARGO_HOME=str(r/'cargo'),RUSTUP_TOOLCHAIN='nightly-2026-11-14')
env['PATH']=env['RUN_SYSROOT']+'/bin:'+env['PATH']
for n in sorted(allnames,key=lambda n:n not in four):
 state='ignored' if n in ignored else 'gate-missing' if n in gap else ''
 if not state:
  env['RUSTERPRET_TEST_SKIPS']=str(r/'proof/skips'/(n+'.tsv'))
  with (r/'raw'/(n+'.txt')).open('wb') as out:
   rc=subprocess.call([exe,n,'--exact','--nocapture' if n in four else '--show-output'],env=env,stdout=out,stderr=subprocess.STDOUT)
  state='failed' if rc else 'ok'
 with (r/'proof/inventory.tsv').open('a') as f: print(n,state,sep='\t',file=f)
