from pathlib import Path
import re
r=Path('ref/data'); d=Path('data'); s=Path('src/tests/acceptance.rs').read_text()
names=lambda f:set(re.findall(r'^(.+): test$',f.read_text(),re.M))
allnames=names(d/'list')-{'private_fixed_port_preflight'}
assert allnames==names(r/'original.list')|{'a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once'}
excluded=dict(x.split('\t',1) for x in (r/'exclusions.tsv').read_text().splitlines())
for n in allnames:
 b=s.split('fn '+n+'(',1)[1].split('\n}',1)[0]
 if n in names(d/'ignored'): excluded[n]='libtest ignore';continue
 if re.search(r'mkfifo|Orphan::pipe|Ground::PIPE|named_pipe|/dev/(zero|full)|"fifo"|Booth::stand\(',n+b): excluded[n]='Mischtest mit Sonderdatei oder FIFO-Prüfung'
 elif re.search(r'isolation-probe|compiler-redirect|Mistaken::(FAR|VEILED)|hooks_of_the_tests|cannot_hand_the_settings|toolchain_named_in_the_environment|the_previews_apart|with_a_dot_or_through_a_link_out|behind_the_interface_a_module_is_named',b+n):excluded[n]='Mischtest mit Isolations- oder Umleitungsprüfung'
 elif n=='pages_of_the_review_answer_like_native_rust_where_they_did':excluded[n]='Gemischter Review-Katalog mit Netzwerk-Fixture ohne gesicherte Portbindung'
 elif n in ('random_requests_never_take_the_server_down','api_runs_reads_and_writes_what_a_browser_and_an_editor_do'):excluded[n]='Gemischte HTTP-Eingaben und Zugriffsprüfungen'
selected=allnames-excluded.keys()
first='a_crate_compiled_again_is_the_crate_the_page_answers_with'
assert first in selected
(d/'selection').write_text('\n'.join([first]+sorted(selected-{first}))+'\n')
(d/'exclusions.tsv').write_text(''.join(f'{n}\t{excluded[n]}\n' for n in sorted(excluded)))
print(len(selected),len(excluded))
