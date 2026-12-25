from pathlib import Path
import collections,json,os,re
D=Path(os.environ['TMPDIR']);E=D/'evidence';O=D/'out'
def rows(f):return [json.loads(l) for l in (O/f).read_text().splitlines()]
def hist(items):return ', '.join(f'{v} {k}' for k,v in collections.Counter(items).items())
def clean(s):return s.replace(str(D),'<Prüfordner>').replace(str(Path.home()),'<Home>')
inv=dict(l.split('\t') for l in (O/'Inventar.tsv').read_text().splitlines()[1:])
inst=rows('Instanzstarts.jsonl'); rand=rows('Zufallsstaende.jsonl');eigen=rows('eigen.jsonl')
groups=collections.defaultdict(list)
for r in inst:groups[r['profil']].append(r)
randomlog=(O/'random').read_text()
cases={r['fall'] for r in rand}
doc='documents_and_installer_stay_in_step'
selected=[k for k in inv if k.startswith(('an_instance_two_libraries_share_','the_marks_read_for_the_choice','the_wrapper_asked_for_the_marks','a_shared_instance_answers_the_same'))]
assert len(selected)==7
L=['# Mac-Prüfung für dev-0.1.39','','Commit 927262e5aa32141726a38293be4cff3882289f3c. Gegen 7349f08f änderten sich src/main.rs (+41/−24) und tests/acceptance.rs (+119/−5). Der native Host war aarch64-apple-darwin mit nightly-2026-11-14. Cargo.toml nennt 0.1.38. Vor dem Start war kein Prozess dem gestoppten Auftrag eindeutig zuzuordnen. Checkout, Build, Cache und alle Ergebnisdateien wurden für diesen Lauf frisch angelegt.','',
'## Originaltests','',*[f'- {k} — {inv[k]}.' for k in selected],'','Die zwei zusätzlichen Serien stehen in wiederholung, die dritte Ausführung im Suite-Inventar. Der Markierungstest prüft acht Cargo-Projekte je Durchlauf. Beim regulären Geschwisterpfad ist „leads outside the served folder“ vorgeschrieben. Der Neustarttest prüft die erste Antwort, einen reinen Manifestkommentar im laufenden Server und den zweiten Serverprozess. F-C wurde nur im normalen Aufrufpfad erfasst.','',
'| Variante | Server-PIDs | Cargo je Start | HTTP je Start | Übereinstimmung |','|---|---|---|---|---|']
for name,A in sorted(groups.items()):L.append('| '+' | '.join([name,', '.join(str(r['server_pid']) for r in A),', '.join(repr(r['cargo']) for r in A),', '.join(str(r['http']) for r in A),str(sum(r['gleich'] for r in A))+'/'+str(len(A))])+' |')
L+=['','Eigenes Projekt mit den Eingaben 89 und 181, Profilwechsel a/b/a im selben Server.','',*[f"- PID {r['pid']}, Profil {r['profil_ohne_pruefung']}, Cargo {r['cargo']!r}, HTTP {r['http']}, Gleichheit {r['gleich']}." for r in eigen],'','## Separater Zufallsvergleich','',
'RUSTERPRET_CASES=100 RUSTERPRET_SEED=3 cargo test --locked --test acceptance deep_random_overflow_checks -- --ignored --nocapture','',f'{len(cases)} beobachtete Fälle, {len(rand)} Profilstände. '+hist(r['ergebnis'] for r in rand)+'.',
*re.findall(r'^deep38:.*',randomlog,re.M),'',
'Wörtliche Ablehnungsgründe','',*[f'- {v} × {k}' for k,v in collections.Counter(r['probe'].strip() for r in rand if r['ergebnis']=='501').items()],'',
'Bei einer erkannten 501 überspringt der Originaltest den nativen Aufruf für diesen Stand. Zu Abweichungen enthalten random, profile.jsonl und Zufallsantworten.jsonl die Fallnummer, Profile, Cargo-Ausgaben und HTTP-Antworten.','',
'## Defensive Suite','',f'{len(inv)} eindeutige Acceptance-Fälle. '+hist(inv.values())+'.',f'Dokumenten- und Installertest {doc} — {inv[doc]}.','',
*['- Fehlgeschlagen — '+k for k,v in inv.items() if v=='fehlgeschlagen'],'',
'Die Gate-Liste ist bytegleich mit dem Vorlaufarchiv 01a2a8b2-c370-7687-abd5-297b7268f6a6. Die geänderte Prüfung reservierter Einstellungen endet am Gate isolation-probe. Beide Include-Rennen kehren vor dem Versuchsaufbau zurück. Die Originalfälle verwenden die dokumentierten Kategorien und protokollieren ihre Rücksprünge in Skipzeilen.tsv. Der Snapshot-Test lässt unter Apple den Teilfall list ohne Logzeile aus. Das Inventar zählt jeden Zieltest einmal.','',
'Die Festportprobe protokollierte den Testprozess auf 27978 und sein Serverkind auf 27979. Die native Cargo-Probe gab „Cargo-Probe ok“ mit Exitcode 7 für das Argument festport aus. Alle erfolgreichen Bindungen lagen zwischen 27960 und 27979. Nach Abschluss waren alle 20 Ports auf beiden Loopback-Adressen frei.','',
'Der Git-Checkout war vor und nach dem Lauf sauber. Es wurde kein Commit erstellt.']
(O/'Bericht.md').write_text('\n'.join(L)+'\n')
for f in [*(E.glob('501-*')),E/'doc']:
 if f.exists():(O/f.name).write_text(clean(f.read_text()))
