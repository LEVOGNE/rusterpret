# Rusterpret v0.1.42 auf macOS

Geprüft am 26. Dezember 2026 auf macOS 27.3 (26C62), Darwin 27.3.0, Apple M5 Max (arm64), APFS. Der offizielle Tag wurde mit `refs/tags/v0.1.42^{commit}` aufgelöst. Checkout und `.cargo_vcs_info.json` aus dem crates.io-Paket nennen übereinstimmend `ae2426d6680fddc95c758a6c193dbdae9144838e`. Das mit `cargo install rusterpret@0.1.42 --locked` installierte Binary und der native Vergleich liefen mit der Repo-Toolchain `nightly-2026-11-14`. Installationsprotokoll, Toolchain und Hashes liegen bei.

## B15 – Native realpath-Grenze

Die Fixture enthält je Länge eine eigene lineare Kette. Jedes Glied ist ein relativer Link auf den nächsten Namen im selben Verzeichnis. Das letzte Glied zeigt auf die reguläre Datei `target.txt`. Der native Wrapper und die HTTP-Seite verwenden wortgleich `b15-page.rs`. Der Wrapper gibt `ErrorKind` und `raw_os_error` aus, fängt den Fehler ab und beendet sich regulär mit Exit 0. Die Aufrufe verwenden gewöhnliches `serve` über Loopback. Die Ersetzung `<work>` steht in den aufgezeichneten Antworten für den privaten Prüfpfad.

| Links | Natives Rust | Rusterpret HTTP und Body |
| --: | -- | -- |
| 33 | Ok, Zielpfad | 200, Ok, Zielpfad |
| 34 | FilesystemLoop, errno 62 | 200, Ok, Zielpfad |
| 35 | FilesystemLoop, errno 62 | 200, Ok, Zielpfad |
| 36 | FilesystemLoop, errno 62 | 200, Ok, Zielpfad |
| 37 | FilesystemLoop, errno 62 | 200, Ok, Zielpfad |
| 38 | FilesystemLoop, errno 62 | 200, Ok, Zielpfad |
| 39 | FilesystemLoop, errno 62 | 200, Ok, Zielpfad |
| 40 | FilesystemLoop, errno 62 | 200, Ok, Zielpfad |

Die native Grenze von `fs::canonicalize` liegt in dieser Fixture zwischen 33 und 34. Rusterpret löst die Kette noch mit 40 Gliedern auf. 33 sichert die untere Grenze ab, 40 prüft den oberen Wert aus dem historischen Changelog. Der darüberliegende Bereich und andere Pfadformen oder Dateisysteme lagen außerhalb des Blocks. `b15-links.json` enthält jedes Glied. `b15-results.jsonl` enthält nativen stdout/stderr sowie HTTP-Status, Body und Headerwerte je Länge.

## B15 – Links als Zwischenkomponente

Jeder Schreibversuch hatte eine frisch angelegte Datei mit denselben Ausgangsbytes. Die nativen Aufrufe, der normale HTTP-Server und HTTP mit `--api` erhielten getrennte Fixtures. Alle Links sind relativ und intern. Die Doppelvariante löst zuerst `kette` mit 16 Gliedern und dann `innen` mit 17 Gliedern auf.

| Links | Rust nativ bei Folgen der Kette | Rusterpret bei Folgen der Kette | Am ersten Link |
| -- | -- | -- | -- |
| 32 | Alle fünf Operationen erfolgreich | Gleich | Gleich |
| 33 | Fünfmal FilesystemLoop, errno 62 | Fünfmal HTTP 200 mit Erfolg | Gleich |
| 40 | Fünfmal FilesystemLoop, errno 62 | Fünfmal HTTP 200 mit Erfolg | Gleich |
| 16+17 | Fünfmal FilesystemLoop, errno 62 | Fünfmal HTTP 200 mit Erfolg, mit und ohne `--api` | Gleich, beide HTTP-Modi |

Die fünf folgenden Operationen sind `read` und `metadata` auf der Datei, `read_dir` auf dem Verzeichnis, Schreiben über `OpenOptions` sowie `fs::write`. Bei nativen Fehlern blieben die Ausgangsbytes erhalten. Die erfolgreichen Schreibtests änderten die jeweilige Datei auf die erwarteten Bytes. `symlink_metadata` und `read_link` meldeten in jeder Variante am ersten Link `true` und `kette-01`. Von 35 gepaarten HTTP-Beobachtungen waren 15 gleich und 20 abweichend. Die 32/33-Grenze dieser Aufrufe ist von der 33/34-Grenze des getesteten nativen `canonicalize` zu unterscheiden. Vollständige Linktabellen, Bodies und geprüfte Vorher-/Nachher-Bytes stehen in `extra-results.jsonl`. `extra-summary.tsv` weist jeden Vergleich aus.

## B11 – `fs::copy` und Dateimetadaten

Pro Merkmal, Modus und Kopie gab es eine getrennte Fixture mit eigener Quelldatei und anfangs fehlendem Ziel. Alle drei Varianten waren ohne Sonderrechte ausführbar. Das Hidden-Flag wurde mit `chflags hidden` gesetzt. Die ACL bestand aus einem einzelnen Eintrag für `everyone allow read`. Der Ressourcenzweig wurde als `com.apple.ResourceFork` mit 12 eigenen Testbytes angelegt. Flags, ACL und Attribute erfasste der Treiber unabhängig vom Rust-Aufruf. Die Quellen behielten ihre Attribute und Daten.

| An der Quelle gesetzt | Natives Ziel | Rusterpret-Ziel | Vergleich |
| -- | -- | -- | -- |
| Hidden-Flag | vorhanden | fehlt | abweichend |
| ACL mit einem Eintrag | fehlt | fehlt | gleich |
| Ressourcenzweig | vorhanden, dieselben 12 Zweigbytes | fehlt | abweichend |

In allen sechs Kopien stimmen die 12 Byte des Datenzweigs und der Rückgabewert `Ok(12)` überein. Alle drei HTTP-Antworten haben Status 200. `extra-results.jsonl` enthält den Zustand von Quelle und Ziel vor und nach jeder Kopie einschließlich Flags, ACL, xattr-Ausgaben und Datenbytes. Der Versuch beantwortet die Frage für diese Merkmale auf diesem APFS-Volume bei neu angelegten Zielen.

## B10 – Prozesszählung und CPU-Zuordnung ohne /proc

Das unveränderte `measure.py` lief mit `pages --pages 5 --runs 1`. Für beide Binärargumente wurde dasselbe installierte Release-Binary verwendet. So erzeugt die Phase zwei Durchläufe zu je 15 frischen Antworten. Alle 30 Zeilen zeigen beim Zählen nach der Antwort genau einen Analyseprozess und `nan` für anonymen Speicher. In dieser Phase ruft das Skript für die Kindprozessliste `Server.analysers()` auf, das `pgrep -P <Server-PID>` ausführt. Zwei Aufrufe je Tabellenzeile finden erst nach der Antwort statt. Die Phase erzeugt keine CPU-Zuordnung zu fremden Prozessen.

Der Treiber `b10.py` nutzt die unveränderten Klassen Server, Probe, Others, Memory und Pressure aus dem Tag. Fünf aufeinanderfolgende GETs auf neue, getrennte Rust-Seiten liefern HTTP 200, `fresh` und den erwarteten Body. Die Seiten enthalten je 8.500 einfache Rust-Funktionen. Diese Größe gibt Zeit für vollständige überlappende Stichproben ohne Wartepunkte im Server oder Fixtures. Der Pilot mit 3.200 Funktionen bleibt als separates Protokoll erhalten. Beim Primärlauf sind pro Anfrage mindestens zwei vollständige Stichproben innerhalb des Client-Intervalls und drei danach erfasst. Eine Stichprobe umfasst je ein unabhängiges `ps` vor und nach `Others.step()` und die Kind-PIDs aus `Server.analysers()`. Der Treiber ruft `Others.step()` gezielt häufiger als im üblichen Zwei-Sekunden-Takt auf. Absolute monotone Nanosekunden und der Zeitbezug zu UTC stehen in `b10.jsonl`. Tabelle und Prüflogik liegen in `b10-summary.tsv` und `b10-summary.py`.

Der unabhängig identifizierte Worker PID 58258 mit PPID 58256 und PGID 58256 blieb über alle fünf Anfragen bestehen. Seine CPU-Zeit stieg pro Anfrage um 0,37 bis 0,39 s. Vor, während und nach den Anfragen lieferte `pgrep -P` die PID und damit den Wert 1. In den zeitlich zugeordneten `Others.step()`-Scans war dieselbe PID aus der CPU-Zählung ausgeschlossen. Der Server startet über `Launched` eine eigene Sitzung. Auf macOS liest `Others.listed()` aus `ps -A -o pid=,pgid=,time=`, verwirft die eigenen PGIDs aus `Others.OWN` und summiert nichtnegative CPU-Zeitdifferenzen der übrigen gelisteten PIDs. Der Worker erbt hier die PGID des Servers. Der Satz in 0.1.40, der macOS-Analyseprozess werde zur CPU-Zeit fremder Prozesse gerechnet, trifft auf diese Messung nicht zu.

- **Anwesend und erfasst:** Der Worker steht in der unabhängig beobachteten Prozessliste und in der Kindprozesszählung. Der macOS-RSS aus `ps -o rss=` ist für erreichbare PIDs verfügbar. Er steht in MiB im Protokoll.
- **Anwesend und bewusst ausgeschlossen:** Der Worker hat in `Others.seen` keinen Eintrag. Der Rohwert für seine CPU-Differenz bleibt `null`, da kein Term für diese PID in die Summe eingeht.
- **Beobachtete Null:** Zwischen erster und letzter Nachher-Stichprobe blieb die unabhängig gelesene kumulative CPU-Zeit des weiterhin sichtbaren Workers pro Anfrage bei 0,00 s zusätzlicher Zeit, bei der angezeigten Auflösung von 0,01 s.
- **Abwesend:** Nach Serverende lieferte `ps -p` für dessen PID Exit 1 und keine Zeile. Der RSS-Rückgabewert 0,0 von `Memory` in diesem Zustand ist der Ersatzwert für die leere Ausgabe.
- **Fehlende Unterstützung:** `/proc`, anonymer Speicher aus `smaps_rollup` und Linux-I/O-Druck aus `/proc/pressure/io` fehlen. `Memory.anonymous` ist `NaN` und in JSON als `null` erfasst. `Pressure.stalled()` meldet die fehlende Datei.

Die Stichproben belegen die Prozesszuordnung der gemessenen Anfragen. Sie lassen Lücken zwischen den Scans und während eines Teils der Anfragen. Ein Worker kann zwischen zwei Scans starten und enden. Der Client misst die gesamte HTTP-Anfrage einschließlich Antwort, ohne die Compilerphase separat zu takten. Aus den Laufzeiten folgt kein Performancevergleich. Andere Phasen wie Playground mit eigenen Prozessen liefen in diesem Block nicht.

## Reproduktion und Ablage

Vorausgesetzt sind der private Checkout als `<work>/repo`, das installierte Binary als `<work>/install/bin/rusterpret`, ein privates Cargo-Verzeichnis, das Evidenzverzeichnis `<work>/evidence` und ein eigener Portbereich. `b15.py` erwartet zusätzlich die private Fixture-Wurzel `<work>/b15-site`, eine Kopie von `b15-page.rs` als `lookup.rs` dort, und den mit der Repo-Toolchain kompilierten Wrapper als `<work>/b15-native`.

```sh
cd "<work>/repo"
cargo +nightly-2026-11-14 install rusterpret@0.1.42 --locked --root "<work>/install"
rustc +nightly-2026-11-14 --edition 2024 "<work>/evidence/b15-native.rs" -o "<work>/b15-native"
python3 measure.py "<work>/evidence/cli" "<work>/install/bin/rusterpret" 29541 pages --newer "<work>/install/bin/rusterpret" --pages 5 --runs 1
python3 "<work>/evidence/b15.py"
python3 "<work>/evidence/b10.py"
python3 "<work>/evidence/b10-summary.py"
rustc +nightly-2026-11-14 --edition 2024 "<work>/evidence/extra-native.rs" -o "<work>/extra-native"
python3 "<work>/evidence/extra.py"
python3 "<work>/evidence/extra-summary.py"
```

Der direkte Skriptaufruf nutzte Port 29541 und seinen Cache im privaten Checkout. Die beiden Treiber nutzten 29540 und 29542 mit einem getrennten privaten Cache. Die Zusatzfälle nutzten 29543 und 29544 mit einem weiteren privaten Cache. Abschlussprüfung über 29540–29559 mit `lsof` und Loopback-Bindung für jeden einzelnen Port. Der Checkout blieb sauber und es gab keinen Commit. Hostname, Benutzername und maschinenspezifische Pfade sind aus der Ablage entfernt. PIDs, Zeitstempel, Portnummern und Versionsdaten bleiben für die Zuordnung erhalten.
