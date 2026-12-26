# Rusterpret dev-0.1.43 auf macOS · 2b5a5d5e

Die Kopiertabelle ergab in beiden HTTP-Modi je 17 von 17 Übereinstimmungen mit nativem Rust. Auch die acht wiederholten Archivproben stimmen überein. Vier gewöhnliche Nicht-ASCII-Pfade lieferten in beiden HTTP-Modi 501, obwohl sie nativ lesbar waren. Der ASCII-Kontrollpfad lieferte 200 und nativ gleichen Inhalt.

## Prüfstand

Privater, sauberer Checkout auf `2b5a5d5e83c0ff6bf4606ee08fd27e5b82a2d418`. Beim Abruf zeigte der gepushte Branch schon auf `52616f85a1ad039bfd49db26748fc94377f22718`. Der freigegebene Prüfstand ist dessen Vorfahre und alle Ergebnisse stammen vom freigegebenen Commit. Das Binary meldete `rusterpret 0.1.42`, entsprechend der Paketversion an diesem Commit. macOS 27.3 (26C62), arm64, APFS, Repo-Toolchain `nightly-2026-11-14` und Release-Build mit gelockten Abhängigkeiten. Die nativen Wrapper wurden mit derselben Toolchain aus den Fallquellen gebaut. Cargo-Home, Zielverzeichnis und Cache waren privat. Der Checkout blieb sauber.

## Cargo und Umfang

Cargo meldete `3 passed; 0 failed; 0 ignored; 0 measured; 530 filtered out` in 11,09 Sekunden. Davon liefen zwei Körper vollständig. Ein vom Testläufer als `ok` gezählter Körper kehrte am ersten Schutzschalter zurück. Der vollständige Befehl, die Vorauswahl per `--list`, die wirksame Auswahl und der Schutzschalterbeleg liegen unter `raw/cargo-*`. Von 530 herausgefilterten Tests entfielen zwei auf ausdrückliche Ausschlüsse und 528 auf das übrige Testinventar.

| Ausführung | Testkörper | Ergebnis und Umfang |
|---|---|---|
| Vollständig mit Cargo | `a_path_over_many_links_or_of_many_bytes_ends_where_the_system_of_the_target_ends_it` | Bestanden. 87 Vergleiche mit nativem Rust |
| Vollständig mit Cargo | `files_answer_like_native_rust` | Bestanden. 70 Vergleiche mit nativem Rust |
| Teilweise über externen Treiber | `a_page_reaches_files_only_inside_its_folder` | Cargo beendete den ganzen Körper vor dem Aufbau über `Ground::runs`. `fifo,isolation-probe,fs-race` waren gesetzt. Der Treiber führte nur die gewöhnlichen Innenfälle aus. 17 HTTP-Anfragen und vier nachgelagerte Zustandsprüfungen erfüllten das Soll |
| Teilweise über externen Treiber | `a_copy_of_a_file_is_what_the_native_program_makes_of_it` | Das Cargo-Original wurde vor dem Aufbau mit `--skip` ausgeschlossen, weil es zusätzlich die gezielte Probe mit festem reserviertem Zielnamen enthält. Der Treiber lief mit den 17 gewöhnlichen Fällen je Modus und den Zustandsprüfungen |
| Ganz ausgelassen | `no_page_reaches_the_folder_a_copy_is_made_through_under_any_name` | Kein wirksamer Schutzschalter vor dem Aufbau. Ausschluss per `--skip`, durch die wirksame Libtest-Liste bestätigt |

Im externen Ordnertest blieben die FIFO-Probe, neun Zugriffsanfragen und 17 Pfad- oder Linkvarianten mit Zielen außerhalb des bedienten Ordners samt Aufbau und Folgeprüfungen ausgelassen. Gezielte Renn-, Isolations- und Umgehungsproben wurden nicht ausgeführt. Die Portbegrenzung galt für den Testläufer und seine Server-Kindprozesse. Der Starter wurde vorab mit zwei belegten Loopback-Bindungen in Eltern- und Kindprozess und mit dem durchgereichten Exitcode eines gewöhnlichen Cargo-Programms geprüft.

## Gleich mit nativem Rust

| Prüfblock | Ergebnis |
|---|---:|
| Kopiertabelle, HTTP | 17/17 |
| Kopiertabelle, HTTP mit `--api` | 17/17 |
| Archivprobe 1, HTTP · Modi 0640 und 0755, mtime, Quell- und Ziel-xattr | 5/5 |
| Archivprobe 2, HTTP · Hidden-Flag, ACL und Ressourcenzweig | 3/3 |
| ASCII-Kontrolle `uebersicht.txt` | 2/2 · HTTP 200, gleicher Inhalt |

Rückgaben, Inhalte und protokollierte Metadaten stimmen überein. Die Kopiertabelle prüfte den Bezug zur historischen mtime und beide identischen Endzustände der Verzeichnisbäume. Die drei Einzelproben aus Archiv 2 verglichen die Eigenschaften außer mtime, weil sie unabhängig angelegte Quelldateien ohne gemeinsam festgesetzte Zeit verwenden. Alle 34 Vorbereitungskommandos endeten mit Exitcode 0. Die 16 protokollierten Suchläufe in den Prüfverzeichnissen fanden keine `.rusterpret-copy-*`-Reste und meldeten keine Suchfehler.

## Abweichend von nativem Rust

| Pfad | Nativ | HTTP und HTTP mit `--api` |
|---|---|---|
| `.résumé` | angelegt und gelesen | 501 · `unsupported` |
| `übersicht.txt` | angelegt und gelesen | 501 · `unsupported` |
| `Ärger/ordinary.txt` | Ordner und Datei angelegt, Datei gelesen | 501 · `unsupported` |
| `日本.txt` | angelegt und gelesen | 501 · `unsupported` |

Bei allen acht Antworten nannte der Kandidat als Grund, der Pfad sei oder könne der macOS-Zwischenordner für Kopien sein. Der ASCII-Kontrollpfad lieferte in beiden Modi den erwarteten Inhalt. Das beobachtete Muster entspricht dem Soll für diesen Commit. HTTP-Status, Body, Fehlerheader und native Ausgabe stehen vollständig in `raw/unicode.jsonl`.

## Nicht ausführbar

Eine Kopie über zwei Volumes blieb offen. Checkout, Prüfverzeichnisse und Home befinden sich auf demselben beschreibbaren Datenvolume. Die sichtbaren übrigen Mounts boten keinen eigenen beschreibbaren Testordner. Es wurde kein Mount angelegt.

## Belege

Die drei Eingangsarchive wurden vor dem Lesen anhand von Größe und SHA-256 verifiziert. `Tabellen.tsv` fasst die Vergleiche zusammen. `raw/` enthält anonymisierte Protokolle mit vollständigem Cargo-Ergebnis, Kopf und Kind beim Startertest, nativen Ausgaben, HTTP-Status und Bodies, Vorbereitung, Zustandsvergleichen und Restesuche. Der erste Aufbau für Archivprobe 1 brach vor einer Anfrage ab, weil nach der Eingrenzung auf Kopierfälle das Elternverzeichnis fehlte. Das Protokoll des Fehlversuchs und der isolierte, erfolgreiche Nachlauf mit frischen Fixtures sind enthalten.

Die Cargo-Server banden protokolliert an `127.0.0.1:29220`. Der externe Treiber bestätigte per Prozessabfrage ausschließlich `127.0.0.1:29220` oder `127.0.0.1:29221`. Vor und nach den Läufen hatten alle zugewiesenen Ports 29220–29239 keinen Listener und ließen sich einzeln an Loopback binden. Die Startskripte sind im Archiv enthalten. Das zweite Archiv wird im Treiber über `input2/evidence`, das erste über `input1/source` gelesen.
