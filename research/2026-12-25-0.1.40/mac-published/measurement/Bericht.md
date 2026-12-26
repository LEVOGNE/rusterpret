# Mac-Vergleich der veröffentlichten Pakete 0.1.39 und 0.1.40

## Installation

| Version | n | Median (ms) | p95 (ms) |
|---|---:|---:|---:|
| 0.1.39 | 4 | 11325.936 | 11849.312 |
| 0.1.40 | 4 | 15476.679 | 15589.836 |

Paarweise Änderung (0.1.40 minus 0.1.39), Median der vier Differenzen +4157.130 ms. Median der vier relativen Änderungen +36.71 %.

Differenzen je Paar in Reihenfolge: +3268.371 ms (+27.58 %), +4318.250 ms (+38.35 %), +4028.035 ms (+35.49 %), +4286.225 ms (+37.92 %).

## HTTP fib(27)

| Version | n | Median (ms) | p95 (ms) |
|---|---:|---:|---:|
| 0.1.39 | 120 | 21.637 | 22.945 |
| 0.1.40 | 120 | 20.668 | 21.909 |

Paarweise Änderung (0.1.40 minus 0.1.39), Median der vier Differenzen -0.899 ms. Median der vier relativen Änderungen -4.14 %.

Differenzen je Paar in Reihenfolge: -1.002 ms (-4.64 %), -1.992 ms (-8.97 %), -0.796 ms (-3.65 %), -0.497 ms (-2.34 %).

## Messbedingungen

MacBook Pro (Mac17,6), Apple M5 Max, 18 CPU-Kerne, 64 GiB, macOS 27.3 (26C62), SDK 27.3. Natives Ziel aarch64-apple-darwin. Beide Pakete pinnen nightly-2026-11-14, rustc 1.102.0-nightly (5f4effd57), Cargo 1.102.0-nightly (ede6cefea).

Vier serielle Paare je Reihe, Reihenfolge AB, BA, AB, BA. Für jede Installation eigenes leeres Target und eigener Installationsordner. Paketdownloads und Indexzugriff vor der Zeitnahme in einem privaten Cargo-Cache. Beide Lockdateien enthalten nur das eigene Paket. Gemessen wurde die gesamte Laufzeit von cargo install rusterpret@VERSION --locked --offline bis zum Prozessende. Alle acht Aufrufe endeten mit Exitcode 0 und passender Versionsausgabe. 0.1.39 verwendet das Cargo-Releaseprofil ohne Überschreibung der Codegen-Einheiten, 0.1.40 setzt codegen-units = 1. Der Vergleich umfasst die veröffentlichten Pakete als Ganzes.

Die annotierten Tags stammen vom offiziellen GitHub-Remote des Projekts. Tag-Objekt, ausgecheckter Commit und Paket-VCS wurden geprüft. Vollständige IDs stehen in release.jsonl.

Der HTTP-Aufruf folgt interpreter-speed/ab.py aus dem Tag. Pro Block ein neuer Server, dieselbe Datei tests/programs/fib.rs und drei Aufwärmaufrufe, danach 30 Einzelanfragen über jeweils eine neue Verbindung. Die Zeit umfasst GET /?x=27 bis einschließlich Lesen des Bodys. Pro Version eigener anfangs leerer Rusterpret-Cache, bei späteren Blöcken weiterverwendet. Alle 264 Antworten einschließlich Warmup lieferten HTTP 200 und 196418. Das installierte Binary stammt jeweils aus dem ersten Paar. Die CPU-Arbeit war seriell. Der Server lauschte pro Block ausschließlich auf 127.0.0.1:20080. Alle 20 IPv4-Loopback-Ports 20080–20099 ließen sich vor und nach der Reihe binden.

Einzelwerte und Zeitstempel stehen in install.jsonl und fib.jsonl. HTTP-Indizes −2 bis 0 sind Warmup. p95 ist der aufgerundete Rang 0,95 × n. HTTP-Paardifferenzen vergleichen die Mediane der 30 Antworten je Serverlauf.

Messfenster am 26.12.2026 von 13:09:17 bis 13:11:52 Uhr MEZ. Alle 67 Stromabfragen zeigten Netzbetrieb. Die einminütige Systemlast lag zwischen 1.83 und 4.95. Die später hinzugekommenen CPU-Leerlaufstichproben lagen zwischen 70.4 und 89.6 %. Hintergrundprozesse einschließlich einer VM waren aktiv. Die Zahlen beschreiben dieses Messfenster auf einem geteilten Rechner. Vier unabhängige Paare begrenzen die Aussage über kleine Unterschiede.
