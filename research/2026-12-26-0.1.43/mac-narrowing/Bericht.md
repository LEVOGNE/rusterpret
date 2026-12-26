# Rusterpret v0.1.42 auf macOS

Der Nachlauf bestätigt Unterschiede bei langen Symlink-Ketten, in beiden xattr-Fällen und beim Aufruf von `openpty`. Kopierte Bytes, Modi und mtime stimmen in den geprüften Fällen überein.

Das annotierte öffentliche Tag-Objekt `ce7c1231b47676b876eca49b6191933d0a5ec1e7` zeigt auf `ae2426d6680fddc95c758a6c193dbdae9144838e`. Der saubere Checkout und `git.sha1` in `.cargo_vcs_info.json` aus dem crates.io-Paket stimmen damit überein. Das mit `cargo +nightly-2026-11-14 install rusterpret@0.1.42 --locked` in einem privaten Root installierte Binary meldet `rusterpret 0.1.42`. Die native Referenz lief auf `aarch64-apple-darwin` unter macOS 27.3 mit der Toolchain des Tags `nightly-2026-11-14` und `cargo run --offline --locked`. Die Seite und ihr natives Cargo-Gegenstück verwenden je Fall identischen Rust-Quelltext und getrennte, gleich angelegte Eingabedateien.

## B15 · Symlinks

Jede Tabellenzeile enthält die Ergebnisse dreier separater Aufrufe. Die linken Werte stammen aus nativem Cargo (Exit 0); die rechten aus der Seite (je HTTP 200). Die Seite druckt Rust-Fehler als Antworttext.

| Fixture | `fs::read` nativ / HTTP | `fs::metadata` nativ / HTTP | `fs::canonicalize` nativ / HTTP |
|---|---|---|---|
| 31 Links | Ok([120]) / Ok([120]) | M / M | T31 / T31 |
| 32 Links | Ok([120]) / Ok([120]) | M / M | T32 / T32 |
| 33 Links | E / Ok([120]) | E / M | T33 / T33 |
| 40 Links | E / Ok([120]) | E / M | E / T40 |
| a → b → a | E / E | E / E | E / E |

- **M** steht für `Ok(is_file=true, len=1)`. Der vollständige Debug-Wert mit Dateityp, Modus und Zeitstempeln steht in `raw/B15.jsonl`. Die Zeitstempel stammen aus den jeweiligen getrennt angelegten Dateien.
- **T31**, **T32**, **T33** und **T40** bezeichnen jeweils `Ok("<WORK>/fixtures/fs-{native,http}/data/<Kettenlänge>/target")`. Die Rohbelege enthalten pro Ausführung den eigenen anonymisierten absoluten Pfad. Beide erfolgreichen Aufrufe zeigen jeweils auf das Ende ihrer eigenen Kette.
- **E** steht wörtlich für `Err(kind=FilesystemLoop, raw_os_error=Some(62), message=Too many levels of symbolic links (os error 62))`.

**Gleich wie nativ** sind alle drei Aufrufe bei 31 und 32 Links, `canonicalize` auch bei 33, sowie Fehlerart, errno und Meldung in der Schleife. **Abweichend** sind `read` und `metadata` bei 33 und 40 Links sowie `canonicalize` bei 40 Links. Bei nativem `canonicalize` liegt der beobachtete Übergang zwischen 33 und 40 Links. Die Zwischenlängen 34–39 waren außerhalb der Stichprobe.

## B11 · `fs::copy`

Alle zehn Aufrufe meldeten `Ok(8)` bei nativem Exit 0 beziehungsweise HTTP 200. Jedes Ziel enthielt anschließend dieselben Bytes `636f70792d76310a`. Die Quelle behielt in jeder Ausführung ihre Rechte, mtime und Attribute. Die Tabelle zeigt das Ziel nach der Kopie.

| Eingabe | Ziel nativ | Ziel HTTP | Vergleich |
|---|---|---|---|
| Quelle 0o640 | 0o640 | 0o640 | Gleich |
| Quelle 0o755 | 0o755 | 0o755 | Gleich |
| Historische Quell-mtime | 0o640, Quell-mtime | 0o640, Quell-mtime | Gleich |
| Quelle mit `org.rusterpret.source: source-value` | 0o640, Quellattribut vorhanden | 0o640, Attributliste leer | Abweichend |
| Ziel vorhanden, 0o600, mit `org.rusterpret.target: target-value` | 0o640, Attributliste leer | 0o640, Zielattribut bleibt | Abweichend |

In allen Fällen hatten die Ziele danach die Quell-mtime **2001-01-01 00:00:00.123456789 UTC** beziehungsweise **978307200123456789 ns seit Unix-Epoche**. Das vorhandene Ziel begann bei **978307201123456789 ns**. Im dedizierten mtime-Fall umfasste das native gemessene Zeitfenster **2026-12-26 18:55:46.300530–18:55:46.374304 UTC**, das HTTP-Fenster **18:55:46.384354–18:55:46.385096 UTC**. Die übernommenen Werte liegen jeweils außerhalb und vor dem Kopierfenster. `raw/B11.jsonl` enthält die Grenzen sämtlicher Aufrufe sowie für jede Quelle und jedes Ziel vorher und nachher Existenz, Modus, mtime, Bytes und das Ergebnis von `xattr -l`. Das native Zeitfenster umfasst den Cargo-Aufruf.

## C3 · `#[link(name = "util")]` und `openpty`

Das native Cargo-Programm rief `openpty` auf, erhielt zwei gültige verschiedene Deskriptoren und schloss beide mit Erfolg. Exit 0, stdout `openpty=0, distinct_valid_fds=true, close_slave=0, close_master=0`, stderr leer. Der native Aufruf hatte ein Zeitlimit von 20 Sekunden.

Die Seite im gleich aufgebauten Cargo-Projekt lieferte HTTP 501. Genaue Ablehnung:

> a native library the loader would load (`util`), named by the page

**Abweichend und auf der Seite nicht ausführbar.** Der HTTP-Body und seine Header stehen vollständig in `raw/C3.jsonl`. Eine eigene PTY war nativ verfügbar. Die übrigen angeforderten Proben waren ausführbar.

## Rohbelege

`source/` enthält die Testseiten, Cargo-Einstiege und den Teststarter. `raw/` enthält die Release-Daten, Testantworten, Fixture-Topologie und Serverprotokolle. Bezug ist das Vorarchiv `01a2b3ab-53e9-76f1-9163-8bb582ff5a68`. Alle Symlinks, Ziele und die Schleife lagen in den jeweiligen privaten Fixtures. Für Paketinstallation, native Cargo-Aufrufe und Interpretation wurden private Build- und Cacheverzeichnisse verwendet. Die einzigen genutzten Listener waren `127.0.0.1:20920` und `127.0.0.1:20921`. Vor dem Start und nach dem Stoppen waren beide frei.
