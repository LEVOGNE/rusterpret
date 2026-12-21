# macOS-Abnahme für Rusterpret 0.1.29

Geprüft wurde origin/dev-0.1.29 auf `5640826f9d9159d9d716d4eafe58ae897fdfa0be`. Der Diff gegen `7ed01989c876bcc5f4ec9ba8962280a6ffee6e21` umfasst src/main.rs und tests/acceptance.rs mit 28 hinzugefügten und 6 entfernten Zeilen. testctl.py ist in beiden Ständen identisch. changes.diff enthält den vollständigen angeforderten Diff. checkout.status ist die leere Ausgabe von git status --porcelain im Originalcheckout.

## Ergebnis

| Klasse | Originaltests |
| --- | ---: |
| bestanden | 303 |
| teilweise ausgelassen | 9 |
| ganz ausgelassen | 78 |
| ignoriert | 28 |
| fehlgeschlagen | 0 |
| ungeprüft | 0 |

Das Inventar enthält 418 Originalnamen aus beiden Original-Testprogrammen. suite.tsv enthält genau eine Zeile pro Name. Alle aktiven Namen wurden seriell aus --list übernommen. Der Artefakttest lief einmal mit --exact und --nocapture, alle anderen aktiven Tests mit --exact und --show-output. Die Status berücksichtigen die Originalauslassungen innerhalb erfolgreicher libtest-Aufrufe. In skips/ stehen die vom Test geschriebenen Zeilen und in libtest/ die Ausgaben je Test.

## Schalter und Gates

RUSTERPRET_TEST_SKIP enthielt exakt `fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links,case-folding`. Die Gründe in dieser Reihenfolge sind blockierende FIFO-Fälle, externe Isolationsproben, Netzwerk im Gastprogramm, Compilerumleitung, absichtliche Speichererschöpfung, Dauerläufe, Gerätezugriffe, externe Linkzweige und die APFS-Existenzprobe. platform-proc wird vom Test selbst auf macOS gemeldet. Die Zählung verwendet die Originaldateien aus RUSTERPRET_TEST_SKIPS. Die Wiederholung derselben Meldung auf stderr zählt kein zweites Mal. Ground::runs meldet nur die erste ausgeschaltete Art eines Aufrufs. Ground::stands prüft die Schalter vor den Plattformvoraussetzungen.

| Art | Originalzeilen | Verschiedene Testnamen |
| --- | ---: | ---: |
| case-folding | 1 | 1 |
| compiler-redirect | 10 | 10 |
| device-files | 1 | 1 |
| duration | 2 | 2 |
| fifo | 16 | 16 |
| fs-links | 7 | 7 |
| guest-network | 1 | 1 |
| isolation-probe | 46 | 46 |
| limit-memory | 2 | 2 |
| platform-proc | 4 | 2 |

Insgesamt 90 Originalzeilen. arten.tsv listet alle zugehörigen Testnamen je Art.

## Die drei abgegrenzten Testkörper

- `while_the_interface_is_on_the_start_decides_by_where_the_cache_folder_resolves` prüfte sieben lokale Startverweigerungen mit Exitcode 2, Diagnose und den jeweiligen Dateisystemzusicherungen. Dazu gehörten lokale Links mit fehlendem und später angelegtem Ziel. Das angelegte Ziel blieb leer. fs-links beendete den Test vor Anlage der Linkkette nach außen.
- `a_member_named_in_another_form_of_a_letter_is_refused_where_the_file_system_takes_the_two_for_one` kehrte am ersten case-folding-Gate zurück. Der gesamte funktionale Körper einschließlich Workspace-Anlage und Existenzvergleich entfiel.
- `a_folder_of_the_page_named_like_the_placeholder_of_the_toolchain_stays_its_own` verlangte mit und ohne Interface für die eigene Datei und das eigene Modul im Ordner <toolchain> jeweils HTTP 200 und Body 14. isolation-probe kehrte vor beiden Außenpfad-Vergleichen zurück. Dadurch erreichte der Test auch das spätere fs-links-Gate nicht. Für F5 entstand allein die Originalzeile für isolation-probe.

## Vorbereitete Bibliothek

`the_prepared_library_holds_no_path_of_the_toolchain` ermittelte den Sysroot mit rustc --print sysroot und las die gespeicherten Bibliotheksdateien der passenden privaten -placed-Caches. Der Einzeltest bestand. placed.tsv dokumentiert zusätzlich die Zahl regulärer Dateien, Treffer für den Platzhalter und Treffer für den tatsächlichen Toolchainpfad.

## Start und Ports

macOS 27.3 arm64, natürliches Ziel aarch64-apple-darwin, unveränderter Pin nightly-2026-11-14. Zwei private normalisierte Checkouts, getrennte Buildverzeichnisse und private Cargo-, Cache- und Tempverzeichnisse. Original und Harness wurden mit cargo test --locked --no-run gebaut. Der private Harness nach Teamarchiv 01a29a47-49e9-754d-bb78-f307933d5c90 verwendet feste Loopback-Ports für Server und Hilfslistener sowie eigene Kopien der vorbereiteten Bibliothek im Cache-Helfer. harness.diff zeigt alle privaten Quelländerungen einschließlich des zusätzlichen Festport-Vortests. Der Dokumentationsvergleich lief mit dem Originalbinary. Toolchain und Kinderumgebung außerhalb des Checkouts sind in toolchain und child-toolchain belegt.

Im Vortest protokollierten Testprozess und Serverkind 23378 und 23379. Die Portprotokolle enthalten insgesamt 807 erfolgreiche, paarweise nach PID und tatsächlichem Port abgeglichene Loopback-Bindungen, einschließlich der zwei Vortestbindungen. Aufgezeichnete Ports: 23360, 23361, 23362, 23363, 23378, 23379. Die Kerneladressen lagen im zugewiesenen Bereich 23360–23379. Die private Harness-Änderung für TCP betrifft das Startverhalten und ist bei der Übertragung der Ergebnisse auf unveränderte Netzwerkstarts zu berücksichtigen. Keine Tower-Läufe oder Commits.
