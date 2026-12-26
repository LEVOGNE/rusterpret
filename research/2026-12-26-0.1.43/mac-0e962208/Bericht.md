# Rusterpret dev-0.1.43 auf macOS

**B15 gleich wie natives Rust. B11 als Vorschau gleich in 42 Vergleichen auf einem APFS-Volume.** Bei 1023 Byte war der Lesezugriff erfolgreich. Ab 1024 Byte meldeten beide `InvalidFilename` mit errno 63.

## Prüfstand

Der gepushte Branch `dev-0.1.43` zeigte bei Beginn und Abschluss auf `0e9622082631747452036697a476205a03f273a1`. Der saubere private Checkout war auf diesen Commit fixiert. Der Kandidat wurde mit `cargo build --release --locked --bin rusterpret` gebaut und meldete aus seiner Paketversion `rusterpret 0.1.42`. SHA-256 des ausgeführten Binaries `3940711e5422b2af6fc867c179804abf20716a8ff4a9a788d9fcf9e0489a5e8e`.

macOS 27.3 (26C62), arm64, APFS. Repo-Toolchain `nightly-2026-11-14`, rustc `1.102.0-nightly (5f4effd57)`. Die aus den Filtern und Archivquellen übernommenen Rust-Programme wurden auf der HTTP-Seite mit dem Kandidaten und nativ mit derselben Toolchain (`rustc --edition 2024 -O`) auf getrennten privaten Fixtures ausgeführt. Die Funktionen wurden gezielt über einen externen Treiber aufgerufen. Der Checkout blieb sauber. Cargo-Zielverzeichnis, Cargo-Home und Interpretercache waren privat.

## B15 und Pfadlängen

In den Tabellen gilt dieselbe Angabe für natives Rust und die HTTP-Antwort. Die nativen Wrapper endeten mit Exit 0. Die HTTP-Anfragen lieferten jeweils Status 200 und das Rust-Ergebnis im Body. `ELOOP` steht für `FilesystemLoop`, errno 62.

| Fall aus dem ersten Archiv | `read` | `metadata` | `canonicalize` |
|---|---|---|---|
| 31 Links | Ok | Ok | Ok |
| 32 Links | Ok | Ok | Ok |
| 33 Links | ELOOP | ELOOP | Ok |
| 40 Links | ELOOP | ELOOP | ELOOP |
| Interne Schleife a → b → a | ELOOP | ELOOP | ELOOP |

Bei erfolgreichen `metadata`-Aufrufen verglich der Treiber Dateityp und Länge. Instanzabhängige Metadaten wie Inode und Zeitstempel stehen in den Rohdaten. Erfolgreiche absolute `canonicalize`-Pfade verglich er relativ zur jeweiligen Fixture.

| Länge aus `b15.py` | `canonicalize` nativ | HTTP-Body |
|---|---|---|
| 33 | Ok, Zielpfad | Ok, Zielpfad der HTTP-Fixture |
| 34, 35, 36, 37, 38, 39, 40 | ELOOP je Länge | ELOOP je Länge |

| Kette aus `extra.py` | `read`, `metadata`, `read_dir`, `OpenOptions` mit write/truncate, `fs::write` | `symlink_metadata` und `read_link` am ersten Link |
|---|---|---|
| 32 | Alle fünf Ok | Beide Ok |
| 33 | Fünfmal ELOOP, Zielbytes unverändert | Beide Ok |
| 40 | Fünfmal ELOOP, Zielbytes unverändert | Beide Ok |
| 16 + 17, mit und ohne `--api` | Fünfmal ELOOP pro Modus, Zielbytes unverändert | Beide Ok pro Modus |

`OpenOptions::new().write(true).create(true)` meldete bei 33 internen Zwischenlinks in beiden HTTP-Modi wie nativ ELOOP und ließ das bestehende Ziel bytegleich. Eine zusätzliche Probe mit 33 Links am Pfadende bestätigte das Ergebnis. Die Kontrolle mit 32 Links am Pfadende meldete zweimal `Ok(())` und schrieb in beiden Fixtures die erwarteten Bytes.

| Länge des relativen Eingabepfades | Nativ | HTTP 200 |
|---:|---|---|
| 1022 | `Ok("1")` | `Ok("1")` |
| 1023 | `Ok("1")` | `Ok("1")` |
| 1024 | `Err((InvalidFilename, Some(63)))` | `Err((InvalidFilename, Some(63)))` |
| 4094, 4095, 4096 | Je `Err((InvalidFilename, Some(63)))` | Je `Err((InvalidFilename, Some(63)))` |

`a_path_over_many_links_or_of_many_bytes_ends_where_the_system_of_the_target_ends_it` ergab 87 von 87 Übereinstimmungen. Mit den Archivwiederholungen und den zusätzlichen `create(true)`-Proben waren es 149 von 149. `Tabellen.tsv` und die B15-JSONL-Dateien weisen die Einzelwerte aus.

## Weitere Dateifunktionen

`files_answer_like_native_rust` ergab 70 von 70 Übereinstimmungen für zwei Runden der Fälle 0 bis 34. Für `a_page_reaches_files_only_inside_its_folder` ergaben 17 gewöhnliche Anfragen und vier nachgelagerte Zustandsprüfungen innerhalb des Ordners die erwarteten Werte. Dazu zählen ein absoluter Pfad im Ordner, Lesen und Schreiben, ein interner Symlink mit anfangs fehlendem Ziel, Verzeichnisliste, kanonischer Pfad, Hardlink, Kopie und Modusänderung.

Der erste Treiberaufruf des Ordnerblocks brach vor der ersten HTTP-Anfrage dieses Blocks mit `TypeError: body() got multiple values for argument 'path'` ab. Der Parameter für die Route wurde umbenannt. Der abgeschlossene Nachlauf verwendete frische Fixtures und lieferte alle 21 Resultate.

## B11-Vorschau für diesen Commit

Der Fallkörper von `a_copy_of_a_file_is_what_the_native_program_makes_of_it` lieferte 17 von 17 Übereinstimmungen je Servermodus, insgesamt 34. Die erwarteten Rückgaben, Inhalte, Modi, der Bezug zur historischen mtime und die erfassten Metadaten stimmten überein. Beide Endzustände des Kopierverzeichnisses waren jeweils gleich zum nativen Gegenstück. Die fünf Fälle des ersten Archivs und die drei Einzelproben aus `extra.py` ergaben weitere acht Übereinstimmungen.

| Merkmal | Vorbereitung | Beobachtetes Kopierergebnis nativ und HTTP |
|---|---|---|
| xattr der Quelle | `com.example.kept=of the source` sowie separat `org.rusterpret.source=source-value` gesetzt und ausgelesen | Beide Quellattribute in der jeweiligen Kopie vorhanden |
| Vorhandenes Ziel mit eigenem xattr | `com.example.own=of the target` und separat `org.rusterpret.target=target-value` gesetzt und ausgelesen | Das vorherige Zielattribut war nach der jeweiligen Kopie entfernt |
| Hidden-Flag | `chflags hidden` erfolgreich, Flag unabhängig bestätigt | Ziel übernahm das Flag |
| ACL | `chmod +a "everyone deny delete"` sowie separat `chmod +a "everyone allow read"` erfolgreich, Einträge von `ls -lde` bestätigt | Beim kombinierten Kopierfall war die ACL am neuen Ziel leer und beim vorhandenen Ziel vorhanden. In der separaten Allow-Probe war die ACL am neuen Ziel leer |
| Ressourcenzweig | 15 Byte über `..namedfork/rsrc` geschrieben und ausgelesen. In der Einzelprobe 12 Byte via `com.apple.ResourceFork` gesetzt und ausgelesen | Die Zweigbytes stimmten in den gepaarten Zielen überein |
| Modus und mtime | 0640 und 0755 sowie historische Quellzeit mit Nanosekunden | Die Archivprobe ergab den Quellmodus und `978307200123456789` ns am Ziel |

Alle 34 protokollierten Vorbereitungskommandos endeten mit Exit 0 und leerem stderr. Der erwartete `No such file or directory` beim Auslesen eines fehlenden Ressourcenzweigs ist als Metadatenbeobachtung protokolliert. Die rekursive Suche ohne Symlink-Folgen fand in 22 Ordnerprüfungen der bedienten und eigenen Vergleichsordner keine `.rusterpret-copy-*`-Reste und meldete keine Suchfehler.

## Ausgelassen oder nicht ausführbar

- Der Ordnerfilter wurde auf seine gewöhnlichen Fälle innerhalb des bedienten Ordners begrenzt. Ausgelassen waren neun Zugriffsanfragen und 17 Varianten mit Pfaden oder Linkzielen außerhalb des Ordners, deren Fixture-Vorbereitung und Folgeprüfungen sowie die FIFO-Probe. Der Repo-Filter hat die Schalter `fifo` und `isolation-probe` als gemeinsamen Einstieg und würde bei gesetztem Schalter den ganzen Filter überspringen. Der separate Treiber führte die freigegebenen positiven Fälle aus und verwendete die defensiven Einschränkungen auch für die Auswahl der Fixtures.
- Der zusätzliche Versuch mit einem reservierten Zielnamen `.rusterpret-copy-named` außerhalb der 17 regulären Kopierfälle sowie gezielte Renn- und Isolationsproben blieben außerhalb des freigegebenen gewöhnlichen Funktionsblocks. Historische C3- und B10-Proben gehörten ebenfalls nicht zum Block. Die vollständige Suite wurde nicht gestartet.
- **Volume-übergreifende Kopie nicht ausführbar.** Der eigene Arbeitsordner, der Thread-Tempordner und das Home liegen auf dem gleichen APFS-Datenvolume. Die übrigen vorhandenen Mounts boten keinen zweiten eigenen, regulär beschreibbaren Zielordner. Es wurde kein Mount angelegt und keine Schreibprobe außerhalb des privaten Prüfbereichs ausgeführt. Verhalten und Reste über zwei Volumes bleiben ungeprüft.

## Belege und Reproduktion

Die Server wurden explizit mit `--port 28220` bzw. `--port 28221 --api` gestartet. `lsof` bestätigte je Prozess ausschließlich die zugewiesene IPv4-Loopback-Adresse. Nach dem jeweiligen Lauf zeigten alle Ports 28220–28239 keinen Listener und ließen sich einzeln auf Loopback binden. `raw/ports.jsonl` und `raw/listeners.jsonl` enthalten die Prüfung.

Die Rohdaten enthalten Rust-Ausgaben, HTTP-Status und Bodies, Vorher-/Nachher-Zustände, Vorbereitungsfehlerkanäle und den korrigierten Treiberfehler. Private lokale Pfade sind durch Platzhalter ersetzt. `run.py` liest aus dem gepinnten Checkout sowie den entpackten Archiven `input1` und `input2` und baut die nativen Wrapper lokal. Er erwartet die private Struktur `repo`, `target`, `cargo`, `raw` und `cache` neben dem Skript. `terminal-create.py` ergänzt den isolierten Nachlauf für den terminalen Pfadbestandteil.

| Eingangsarchiv | Byte | SHA-256 beim Abruf bestätigt |
|---|---:|---|
| `01a2b3b6-a807-7794-b745-cca8f964e226` | 9933 | `c77c79cb0ff9bd9e82d0681e80a75d25f1af8c57b119f2fe3febe492bd5d1a09` |
| `01a2b3be-f07d-7708-95d4-4f3d3bedd9da` | 29076 | `d5c8a7fdaffa4a56728a18fd5bed9d983ded6c3dca68da6632dc0b8207e837b9` |
