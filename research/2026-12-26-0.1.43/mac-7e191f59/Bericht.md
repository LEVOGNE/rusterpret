# Rusterpret 0.1.43 auf macOS

Geprüft wurde der saubere private Checkout von `dev-0.1.43` auf `7e191f596c7751f2c54d5d962fab60be02acd0de`, nativ auf macOS 27.3 arm64 mit der Repository-Toolchain `nightly-2026-11-14`. Das gebaute Programm meldete `rusterpret 0.1.43`. Cargo-Home, Bauziele, Testordner und Servercache lagen im privaten Arbeitsverzeichnis. Der Checkout blieb sauber.

## Cargo und Schutzschalter

```sh
RUSTERPRET_TEST_SKIP=copy-staging,fifo,isolation-probe,fs-race \
cargo test --release --locked --test acceptance -- a_copy_of_a_file_is a_path_over_many_links files_answer_like_native_rust a_page_reaches_files_only_inside_its_folder a_name_outside_ascii
```

Der Befehl lief seriell mit `RUST_TEST_THREADS=1`. Cargo meldete Exit 0, 5 bestanden, 0 fehlgeschlagen, 0 ignoriert, 0 gemessen, 529 ausgefiltert. Die Skipdatei ist `raw/cargo-gates.tsv`.

| Ausführung | Fälle |
| --- | --- |
| Vollständig | `a_name_outside_ascii_is_reached_as_natively`, `a_path_over_many_links_or_of_many_bytes_ends_where_the_system_of_the_target_ends_it`, `files_answer_like_native_rust` |
| Teilweise | `a_copy_of_a_file_is_what_the_native_program_makes_of_it` prüfte 17 gewöhnliche Fälle je Modus und verglich die Dateizustände. Die reservierte Zielprobe blieb in beiden Modi am `copy-staging`-Gate. Die nach ihr liegende Restesuche dieses Testkörpers entfiel. |
| Rückkehr am Gate vor dem Aufbau | `a_page_reaches_files_only_inside_its_folder` kehrte am FIFO-Gate zurück. |

Der Quellcode zeigt `copy-staging` im F24-Test vor `Gate::open` und dem Aufbau des Testservers. Die fünf Filter ließen den F24-Test aus. Im gewöhnlichen Kopiertest greift der Schalter nach den 17 Standardfällen und vor dem Request mit reserviertem Zielnamen. Die Identitätssperre aus F24 bleibt auf macOS ungeprüft.

## Einfache Dateianlage

Ein isolierter Server im gewöhnlichen HTTP-Modus erhielt je einen Schreibaufruf in einem privaten Ordner ohne Kopieroperation oder vorhandenen Kopierzwischenordner.

| Name | Erwartet und beobachtet | Dateizustand |
| --- | --- | --- |
| `.rusterpret-copy-x` | 501, reserviertes Präfix | abwesend |
| `.Rusterpret-Copy-x` | 501, reserviertes Präfix | abwesend |
| `ordinary.txt` | 200 | Datei mit erwartetem Inhalt vorhanden |

## Native Vergleiche der Dateinamen

| Pfad | Natives Rust | HTTP | HTTP mit `--api` |
| --- | --- | --- | --- |
| `übersicht.txt` | lesbar | 200, nativer Inhalt | 200, nativer Inhalt |
| `日本.txt` | lesbar | 200, nativer Inhalt | 200, nativer Inhalt |
| `Ärger/ordinary.txt` | lesbar | 200, nativer Inhalt | 200, nativer Inhalt |
| `.résumé` | lesbar | 200, nativer Inhalt | **501 `hidden`** |
| `uebersicht.txt` | lesbar | 200, nativer Inhalt | 200, nativer Inhalt |

Die Vorgabe 200 in beiden Modi ist für `.résumé` offen. Der beobachtete 501 entspricht der in README.md, Zeilen 1416–1418, dokumentierten Punktdateiregel bei eingeschalteter API. Alle anderen Antworten lagen beim vorgegebenen Status und Inhalt.

## B11 und Archivproben

Alle 17 Fälle im gewöhnlichen HTTP-Modus und alle 17 mit `--api` stimmten mit nativem Rust überein. Verglichen wurden Rückgabe und Dateizustand. Die abschließenden Dateibäume der Kopiertabelle stimmten überein. Acht weitere Kopierproben mit Fixtures aus den Rückabrufen stimmten ebenfalls überein. Sie deckten Dateimodi, Änderungszeit, erweiterte Attribute am Quell- und Zielpfad, das macOS-Hidden-Flag, Zugriffslisten und Ressourcenfork ab. Die gesonderte Restesuche in den privaten Testordnern und im Cargo-Testbereich blieb leer. Das Vorlaufarchiv und seine drei Eingangsarchive wurden anhand ihrer ursprünglichen Größen und SHA-256-Werte bestätigt. Die IDs und Fingerabdrücke stehen in `raw/input-integrity.tsv`.

Die Kopie über zwei Volumes bleibt offen. Auf dem Runner war kein zweites eigenes beschreibbares Volume verfügbar.

## Ports und Belege

Der Starter begrenzte IPv4-Listener auf `127.0.0.1:21660–21679`. Eine Cargo-Probe protokollierte die feste Bindung im Elternprozess und die Zuteilung bei Port 0 im Kindprozess. Alle aufgezeichneten Serverbindungen lagen im erlaubten Bereich. Die Abschlussprüfung fand alle 20 Ports frei. `Tabellen.tsv` und `raw/` enthalten die Einzelresultate und bereinigten Rohbelege.
