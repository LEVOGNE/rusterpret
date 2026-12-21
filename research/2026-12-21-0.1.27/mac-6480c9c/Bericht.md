# Mac-Prüfung für dev-0.1.27
Geprüft wurde 6480c9c0e44b15faa07e16ed919a047aa0b5e036 auf Basis von 8301d9825fd92b28fbb8a950ca5e3d3c04a4e73b. Die frisch mit cargo install rusterpret@0.1.26 --locked installierte Referenz weist im Paket denselben VCS-Commit wie der aufgelöste Tag auf (7470c3c0be4200a74ff631f8cb1f76ac63316b9c). Beide Release-Binaries melden 0.1.26. platform.txt unterscheidet sie über ihre SHA-256-Werte. Build und Tests liefen ohne Targetvorgabe mit nightly-2026-11-14, rustc 5f4effd57 und Cargo ede6cefea.

Der Kandidat bestand beide Regressionstests und alle 56 Funktionsabrufe. Bei 10.560 gemessenen Antworten lagen Median und p95 in allen sechs Paarvergleichen unter der Referenz. Die beobachteten p95-Differenzen reichen von 0,017 ms bis 1,076 ms. Für die kleinste Differenz ist aus diesem Lauf keine belastbare Größenordnung abzuleiten.

## Testabdeckung

Von 392 inventarisierten Namen wurden 274 einzeln ausgeführt. Status.tsv ordnet jedem Namen genau ein Ergebnis zu. Vollständig bestanden haben 271 Tests. 1 bestanden mit Teilauslassungen, bei 2 übersprang der Test die gesamte Prüfung. 0 schlugen fehl. 28 sind auf diesem Mac als ignoriert markiert und 90 wurden vom Prüflauf ausgeschlossen. Die zwei angeforderten Einzeltests liefen mit --nocapture, alle anderen ausgeführten mit --show-output. Die Reihenfolge der Warnungen und die Folgeanfrage nach simuliertem Abort bzw. Panic des eigenen Analyseprozesses bestanden. Fehlgeschlagene Fälle: keine.

Aus dem vorigen Release-Lauf stammen ausschließlich die Auswahlgrundlage reference.tsv und der angepasste Portstarter. Alle aktuellen Ergebnisse wurden auf dem Kandidaten erhoben. Ignoriert.tsv führt die Quellgründe auf, Ausgeschlossen.tsv die Ausschlussgründe. skips/ enthält die vom Testprozess erzeugten Originaltexte, Skip-Zuordnung.tsv ordnet sie ihren Körpern zu. Der private PATH enthielt wie im Referenzlauf einen mkfifo-Starter mit Exit 1. FIFO-Teilproben waren in dieser Umgebung bewusst deaktiviert. Der bereitgestellte Starter erlaubt Loopback-Bindungen auf 26860–26879 und schreibt die tatsächlichen Ports in binds.log.

## Cargo und Reload

Alle 56 Abrufe in matrix.jsonl erfüllten die Prüfung. Für beide Release-Binaries und jeweils mit und ohne --api lieferten Seite, mod, relativer #[path], lokale Bibliothek und die synthetische Crate aus der privaten Verzeichnisquelle erst 42 und nach dem Speichern 43, wie natives Cargo. Bei der Verzeichnisquelle wurde der Aufrufer geändert, bei der lokalen Bibliothek deren src/lib.rs. Jede Änderung erschien beim ersten Folgeabruf im selben Serverprozess. Das fehlende Modul ergab zunächst HTTP 500, diagnostic und E0583, nativ Cargo-Fehler 101. Nach Anlegen der Datei lieferten beide 43 (HTTP 200). Die vollständigen Warnungslogs enthalten vor jeder Vorbereitung beide Warnungen und „warning: 2 warnings emitted“. Nach Normalisierung der Vorbereitungsdauer stimmen die gesamten Logs in Text und Reihenfolge überein. Matrixvergleich.txt dokumentiert den Paarvergleich.

## Antwortzeit nach dem Speichern

Die Zeit beginnt nach der Antwort auf write und endet nach dem Einlesen der run-Antwort. Die Pause liegt vor write. Jeder Messwert erforderte Status 200, fresh und den für genau diese Änderung erwarteten Inhalt. Pro Runde wurde zuerst die kleine und dann die große Seite gemessen. Die Binärreihenfolge wechselte AB, BA. Je Pausenserie und Programm wurde ein eigener Standardbibliothekscache vorgewärmt, vor jeder Seitenmessung gab es einen ungezählten Abruf. Je Runde startete der Server neu. Während der Messserien liefen keine eigenen parallelen Builds oder Tests.

| Pause s | Quellzeilen | n je Binary | Median 0.1.26 ms | p95 0.1.26 ms | Median Kandidat ms | p95 Kandidat ms |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 8 | 1800 | 2.431 | 2.726 | 2.323 | 2.709 |
| 0 | 190 | 1800 | 4.835 | 5.031 | 4.706 | 4.880 |
| 0.2 | 8 | 600 | 13.378 | 15.252 | 12.786 | 14.572 |
| 0.2 | 190 | 600 | 19.456 | 21.747 | 18.745 | 20.671 |
| 1 | 8 | 240 | 14.743 | 16.095 | 14.085 | 15.302 |
| 1 | 190 | 240 | 20.277 | 21.791 | 19.689 | 21.192 |

Insgesamt gingen 10.560 geprüfte Antworten in die Messung ein. pooled27.py fasst die Runden pro Programm und Seite zusammen. Der Median mittelt bei geradem n die beiden mittleren Werte. p95 ist der aufsteigend sortierte Wert auf Rang floor(0,95 × n), ab 1 gezählt. Gemessen wurde mit 6 × 300, 4 × 150 bzw. 2 × 120 Änderungen. Die Messkopie nutzt Darwins getloadavg, reicht die privaten Cargo-Pfade weiter, erhält alle Serverlogs und prüft den Body nach der Zeitnahme. Die Originalvorlagen haben 7 und 280 physische Zeilen. Nur die Zeilenumbrüche wurden für 8 und 190 Zeilen geändert. Vorlagen und Diff liegen bei.

Apple M5 Max, 18 CPU-Kerne, 64 GiB, macOS 27.3 arm64 und SDK 27.3, Netzbetrieb mit 100 % Akku zu Beginn. Unmittelbar vor der ersten Serie meldete top 91,24 und 94,50 % CPU-Leerlauf (idle.txt). load.txt enthält Momentaufnahmen im Abstand von 20 Sekunden. Zu den beobachteten Prozessen mit CPU-Last gehörten Google Chrome He (88.9 % Spitze), ScreenTimeAgent (67.9 % Spitze), mediaanalysisd (54.2 % Spitze), mds (48.0 % Spitze), contactsd (44.2 % Spitze). Maxima.tsv ordnet die längsten Einzelwerte einer Runde und Änderung zu. Aus den Momentaufnahmen lässt sich ihre konkrete Ursache nicht bestimmen. Rohwerte sind auf 0,001 ms gerundet. Die Ergebnisse gelten für diesen Mac und diese Lastbedingungen.
