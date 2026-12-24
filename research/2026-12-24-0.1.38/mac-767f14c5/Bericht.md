# Mac-Prüfung für dev-0.1.38

Geprüft wurde Commit `767f14c5021ba812d5f8d3d336583c885f2308d4` auf macOS 27.3 und `aarch64-apple-darwin` mit der Repository-Toolchain `nightly-2026-11-14`. Der Kandidat bezeichnet sein Paket und seinen Cache als 0.1.37. Diese Prüfung gehört zur Entwicklung von 0.1.38.

## Originaltests und Cargo-Vergleich

Die Instanzmatrix umfasst zwölf Kombinationen aus den Optimierungsstufen 0, 1 und 3 und den Überlaufprüfungen für Seite und lokale Bibliothek. Der Originaltest vergleicht pro Kombination alle 17 Aufrufe mit dem nativen Programm, einschließlich des generischen Destruktors. Beim Wechsel der lokalen Bibliothek prüft ein weiterer Originaltest die drei aufeinanderfolgenden Zustände. Die beiden Tangle-Fälle prüfen die Paketprofile für Seite und Bibliothek sowie für ein Paket einer Abhängigkeitskette. Der Test für eine von zwei Bibliotheken geteilte generische Instanz fordert HTTP 501 und die Begründung zur gemeinsamen Instanz.

| Lage | Befund im unveränderten Mischprofiltest |
|---|---|
| crate-off | Bei opt-level 0 ergeben Aufruf 0 und 1 jeweils HTTP 200 mit `44`. Alle sieben Antworten wie Cargo. |
| library-never-on | Bei opt-level 3, Seite aus und Bibliothek an, liefern Aufruf 3 und 4 HTTP 500 wegen Überlauf. Cargo liefert `3 panic` und `4 panic`. Alle sieben Antworten wie Cargo. |
| strings-strsim-off (B1) | Aufruf 5 für die Zeichenkette ergibt HTTP 200 mit `3`. Alle sieben Antworten wie Cargo. |
| profile-off-flag-on (F18) | Das explizite Flag schaltet die Überlaufprüfung ein. Alle sieben Antworten wie Cargo. |
| page-off-profile-on-flag-off (F18) | Das explizite Flag schaltet die Überlaufprüfung aus. Alle sieben Antworten wie Cargo. |
| debug-assertions-flag | HTTP 501 mit der Begründung `set debug-assertions`. |
| other-opt-level (F17) | HTTP 501 mit der Begründung `another opt-level than a crate beside it`. |

Beim Registry-Profilwechsel blieb die Server-PID 37515. Alle vier Manifestzustände erreichten jeweils 7/7 gegen eine eigene gleich konfigurierte native Cargo-Fixture. Die Zustände waren Standard, Registry-Paket aus, zurück auf Standard und schließlich Seite aus bei aktiviertem Registry-Paket. Vergleich.jsonl enthält pro Aufruf den nativen Text, HTTP-Status, Antworttext und PID sowie die beiden begründeten Ablehnungen.

## Durchführung

Privater abgetrennter Checkout. Delta für src, tests und testctl.py gegen `f870961867c206b65708975affd85b64c9883f3d` in delta. Eigene Caches für Vorprobe und Tests, eigener Buildordner. RUSTERPRET_TARGET war ungesetzt. Die vier Apple-Fälle und alle weiteren Zielfälle liefen einmal innerhalb von `cargo test --locked -- --show-output` mit unveränderten Originaltests. Der Target-Runner startete jeden aktiven Fall separat. Die Portbibliothek begrenzte IPv4- und IPv6-Bindungen auf Loopback. Bei den Mischprofilen wurden die vom Server gesendeten Antworten und die Standardausgabe der nativen Cargo-Programme mitgeschrieben.

Festportprobe vor der Suite mit Elternprozess 10407 auf Port 28438 und Serverkind 11337 auf Port 28439. Die native Cargo-Probe reichte das Argument `through` weiter und lieferte `probe through` mit Exitcode 17. Alle 14 dokumentierten Schalter des Vorlaufs wurden gesetzt. Die Skipzeilen für T1 und den Include-Linktausch belegen den Rücksprung vor der Fixture.

## Ergebnis der Suite

Alle vier Apple-Originaltests und der Test zur geteilten Instanz bestanden. Die Instanzmatrix ergab 204/204 Cargo-gleiche Antworten, der Wechsel der lokalen Bibliothek 51/51. In den sieben Mischprofilen waren alle 35 Vergleiche und beide begründeten Ablehnungen korrekt.

| Eindeutige Fälle | Vollständig bestanden | Teilweise bestanden | Ausgelassen | Ignoriert | Fehlgeschlagen |
|---:|---:|---:|---:|---:|---:|
| 500 | 337 | 14 | 114 | 34 | 1 |

130 wirksame Skipzeilen. Beim Test zur Cargo-Konfigurationskopie wird der Teilfall `list` auf dem Mac durch einen direkten Hostvergleich ausgelassen. Er zählt deshalb zusätzlich zu den 13 teilweise bestandenen Tests mit Skipzeilen als teilweise bestanden. Die beiden abgewiesenen Festportversuche auf Port 28420 meldeten EADDRINUSE. Alle 959 erfolgreichen Bindungen lagen im Bereich 28420–28439. Am Ende ließen sich alle 20 Ports auf IPv4 und IPv6 binden und abhören. Der Checkout blieb sauber.

Einziger Fehler war `documents_and_installer_stay_in_step`, tests/acceptance.rs:10861. Die tatsächliche Assertion lautete

```text
assertion `left == right` failed: docs/de/CHANGELOG.md: headings differ from CHANGELOG.md
  left: [1, 41, 455]
 right: [1, 42, 462]
```

Offen bleibt die Angleichung der deutschen Changelog-Überschriften mit anschließendem Dokumententest.
