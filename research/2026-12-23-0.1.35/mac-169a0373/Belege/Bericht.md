# Gezielter macOS-Nachlauf für Rusterpret 0.1.35

Alle drei freigegebenen Prüfungen sind bestanden. Geprüft wurde `dev-0.1.35` auf `169a0373a7725da7b83870b463bb9b1bb59e7de8` in einem privaten, sauberen Checkout unter macOS 27.3 (Build 26C62) mit `nightly-2026-11-14` und dem nativen Ziel `aarch64-apple-darwin`. Die Toolchain wurde auch im Teststarter geprüft. Der Checkout blieb sauber. Es wurde kein Commit erstellt.

## Änderungen und Ergebnisse

`git diff cb5487e8 169a0373 -- src tests` ändert die Ausgabe in `src/main.rs` und deren Vergleich in `tests/acceptance.rs` (+5/−3 Zeilen). Der Server prüft und meldet Bibliotheken anderer Versionen nach `announce()`. Der Reihenfolgetest blendet diese eine Meldung bei seinem Vergleich aus. Der vollständige Diff steht in `delta.patch`.

1. **Start im privaten Cache.** Ein eigens erzeugter Ordner `0.1.20-2-nightly-old` hatte eine reguläre `ready`-Datei und eine 2.000.000 Byte große Testdatei unter `library`. Der gemeinsame Ausgabestrom enthielt zuerst `http://127.0.0.1:25201/`, dann `rusterpret: the cache folder holds 1 prepared library of other versions, 2 MB for the libraries alone` und danach `GET / -> 200 OK`. Die Antwort enthielt `7`. Der Server endete nach dem Schließen seines Eingabekanals mit Exit 0. Der Server loggt seine üblichen Laufzeitangaben. Es gab keine zusätzliche Zeitmessung.
2. **Reihenfolge der übrigen Ausgabe.** `the_output_of_the_server_keeps_the_text_and_order_of_0_1_26_when_the_analysis_answers_before_its_end` lief einzeln mit `--exact --nocapture`. Ein Test bestanden, Exit 0. Geprüft wurden Compilerwarnungen, Vorbereitungszeilen und HTTP-Zeilen bei erster Analyse, erneuter Analyse und Wiederverwendung einer vorbereiteten Seite.
3. **Bibliotheks- und Analysespeicher.** `a_running_server_holds_its_library_and_its_analysis_processes_their_folders` lief einzeln mit `--exact`. Ein Test bestanden, Exit 0. Die Sperrprüfungen umfassten Server und Analyseprozesse, erhaltenswerte Fixtures, die Bereinigung verwaister eigener Fixtures und die Freigabe der Bibliothek nach dem Serverende.

## Prüfgrenzen und Ports

Die beiden Fälle und ihre Starthelfer wurden vor dem Start gelesen. Der Reihenfolgetest nutzt eigene lokale Seiten mit Rechenausdrücken. Der Sperrentest nutzt eine eigene, private Cachefixture und ein lokales Projekt. Seine symbolischen Links zeigen auf Fixture-Ordner desselben Tests. Er prüft deren Nichtverfolgung bei der Größenrechnung sowie lokale Sperren. Kein aktiver Zweig benötigt Auslese- oder Exploitreproduktion. Die getesteten Zweige laufen ohne `Ground::runs`-Auslassung. `isolation-probe,guest-network` war explizit abgewählt und von den ausgewählten Fällen nicht benötigt. Pro Originalaufruf wurden 449 andere Fälle ausgefiltert. Es entstanden keine Original-Skipdateien. Es gab keinen Doppellauf.

Ein temporärer Darwin-Teststarter begrenzte Bindungen auf Loopback und die zugewiesenen Ports 25200–25219. Vor den Originaltests band der Prüfstarter 25200 und sein tatsächliches Serverkind über Port 0 den festen Port 25201. Der native Cargo-Vortest lief durch denselben Starter, gab wie erwartet `darwin-169a macOS probe` aus und reichte Exit 17 durch. Anschließend banden beide Originaltests jeweils über Port 0 den Port 25200. Vier erfolgreiche Bindungen sind protokolliert. Der Abschluss hielt alle 20 Ports gleichzeitig auf IPv4- und IPv6-Loopback gebunden und lauschend, danach wurden alle Prüflistener geschlossen. Alle gestarteten Prüfläufe waren beendet.

## Übernommene Belege

- Die übrige Suite gilt gemäß Freigabe aus der Prüfung auf `914b3d643d451b59c5a40747fa35249848dd88e5` weiter. Teamarchiv `01a2a114-164d-712d-bea8-b1906f25885f`. Das damalige Protokoll enthält 308 vollständig bestandene, 11 teilweise bestandene, 100 ganz ausgelassene und 30 ignorierte Fälle sowie den anschließend korrigierten Dokumentenfehler. Diese Zahlen sind der damalige Stand.
- `documents_and_installer_stay_in_step` wurde auf `cb5487e85320c21c3b0c5372a5eb18a21086ff62` erfolgreich nachgeprüft. Teamarchiv `01a2a11b-96fb-7470-b385-c75e60511905`. Testlogik und übrige Eingabedateien sind bytegleich. Die Textänderungen in `CHANGELOG.md` lassen die ausgewerteten Codeblöcke, Überschriftenzahlen, Tabellenzeilen und Platzhalterbefunde unverändert. `doku-eingaben.txt` belegt den Vergleich.

Offen bleiben die Auslassungen der übernommenen Suite und die Abnahme eines veröffentlichten Tags. Der Arbeitsblock umfasste den gezielten Kandidatennachlauf. Die Rohbelege enthalten gekürzte lokale Pfade.
