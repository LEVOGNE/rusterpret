# Rusterpret 0.1.33 auf macOS – F2

Alle sechs HTTP-Vergleiche bestanden. Bei gemeinsamem Quellpfad gewinnt zuerst die Bibliothek, sonst das erste Binärziel im Manifest.

| Manifestreihenfolge | Natives erstes Binary (Exit 0) | Nativ über Bibliothek (Exit 0) | HTTP ohne API (200) | HTTP mit API (200) |
| --- | --- | --- | --- | --- |
| second, first | second::Kept second | – | second::Kept second | second::Kept second |
| first, second | first::Kept first | – | first::Kept first | first::Kept first |
| second, first und lib | second::Kept second | twice::Kept twice | twice::Kept twice | twice::Kept twice |

Jede Zelle zeigt den Rückgabewert von `type_name::<Kept>()` und dann von `module_path!()`. Die native Binärreferenz war je Fall `cargo run --bin <erstes>`. Beim dritten Fall rief ein weiteres natives Binary die Funktion `twice::run()` der Bibliothek auf. Die Abweichung vom Binärnamen ist beabsichtigt.

## Stand und Vergleich

Privater sauberer Checkout von dev-0.1.33 auf 76b38d8fcd38876a4540ee03d2fea84e87ec0c79. Gegen 14ccb5603c081f32407370b3dc28078cc025bbed ändern sich unter src und tests zwei Dateien (+104/-17). Die Zuordnung gemeinsamer Quellpfade berücksichtigt nun den Zieltyp und die Manifestreihenfolge. Der Zielarten-Test ergänzt drei Fälle. Der vollständige Diff liegt bei. Nightly-2026-11-14, rustc 1.102.0-nightly (5f4effd57), natürlicher Host aarch64-apple-darwin auf macOS 27.3.

F1 aus dem separaten Bericht auf 14ccb560 übernommen. HTTP mit und ohne API sowie natives Cargo meldeten my_pack::Kept und my_pack. Panic-Ort und Meldung stimmten überein. Teamarchiv 01a29f2d-aa1d-773a-8211-ffcfa2179a0d.

## Suite

`cargo test --locked -- --show-output` endete mit Exit 1. 433 eindeutige Originaltests. 303 bestanden, 1 fehlgeschlagen, 90 ganz ausgelassen, 29 ignoriert, 10 teilweise ausgelassen. Fehlgeschlagene Fälle: documents_and_installer_stay_in_step. Der Dokumentationstest meldet Platzhalter in CHANGELOG.md. @DATE@ (Zeile 13), @MEASURED@ (49), @FULL@ (53), @REVIEW@ (55) und @MAC@ (57) standen bereits im Basiscommit 14ccb560. Der Zielarten-Test lief einmal separat mit --nocapture und ist mit seinem Ergebnis einmal im Inventar enthalten. Der private Festporttest zählt zusätzlich. Die Aufteilung pro Testprozess beruht auf libtest --list.

Original-Skipmeldungen je Art: case-folding 1, compiler-redirect 10, device-files 1, fifo 18, fs-links 7, fs-race 10, guest-network 1, isolation-probe 41, limit-memory 2, limit-time 3, native-hooks 1, platform-proc 3, process-control 5. Originaldateien unter skips/, Prüfsummen in skipdateien.sha256. Darwin-ignore, vollständige und teilweise Auslassungen sind im Inventar getrennt. RUSTERPRET_TEST_SKIP wie in methode/suite.py. Die Auslese- und Ratezweige sind auf Darwin ignoriert oder über die Gates deaktiviert. Seit der Vorprüfung c8d50295 änderte sich nur der Zielarten-Test unter tests.

## Vorlauf und Grenzen

Der Festporttest protokollierte Testprozess 44066 auf 20898 und Serverkind 44083 auf 20899 im Rust- und Systemprotokoll. Verschachteltes natives Cargo gab bei Argument darwin genau „reference darwin“ und Exit 17 zurück. Die Matrix nutzte das unveränderte Binary. Ein Bindekonflikt beim ersten API-Start führte zu einem ungültigen HTTP 404. Der einzelne Ersatzabruf nach bestätigter Serverbereitschaft ergab HTTP 200 auf 20897. matrix-gewertet.jsonl enthält die zehn gültigen Ergebnisse, matrix.jsonl den Vorlauf.

Die Suite nutzte eine private Prüfkopie mit drei begrenzten Bindestellen, einer APFS-Kopie der geliehenen Bibliothek und einem Portfilter im Teststarter. Private Arbeits- und Cachespeicher. Alle erfolgreichen protokollierten Bindungen im Bereich 20880–20899, alle 20 Ports zum Abschluss gleichzeitig frei. Die Ergebnisse gelten für die ausgeführten Darwin-Zweige. Kein Commit.
