# Mac-Abnahme für Kandidat 2

Geprüft wurde 6992aa63769775c2dfcc1b290bc0b37b41424769 (Produktstand 5ec3c32). Der direkte Vergleich gilt für das frisch mit `cargo install rusterpret@0.1.26 --locked` installierte Paket. Paket-VCS und Tag stimmen bei 7470c3c0be4200a74ff631f8cb1f76ac63316b9c überein. platform.txt enthält die Versionsausgaben, SHA-256 beider Release-Binaries, Toolchain und Hardware. Die Tower-Messung hatte 6480c9c als Vergleichsstand. Alle hier berichteten Resultate stammen aus diesem Lauf.

**Die Portauflage der Testsuite wurde verletzt.** Zwei im Cargo-Testcache dokumentierte Loopback-Adressen verwendeten die Ports 49370 und 49374. Die technische Ursache und der Vergleich der Starter stehen in Portabweichung.txt. Die Suite kann für eine portkonforme Abnahme nicht gewertet werden. Der neuere Endstand 3da49fa war außerhalb dieses bereits begonnenen Laufs.

Der Kandidat hatte bei allen sechs Pausen-/Seitengrößenkombinationen den niedrigeren Median. Ohne Pause stieg der p95 der großen Seite von 5,232 auf 5,589 ms. In den übrigen fünf Fällen sank der p95. Nach 1.000 Änderungen lag der RSS des Kandidaten in allen drei Runden unter 35 MiB, bei v0.1.26 über 86 MiB.

## Suite

400 verschiedene Tests. 279 bestanden vollständig, einer mit Teilauslassung. Zwei Testkörper wurden ganz ausgelassen, 28 waren ignoriert, 90 ausgeschlossen. Kein ausgeführter Test meldete einen Fehlschlag. Von den neun gezielten Einzeltests bestanden 9 vollständig. Einzeltests enthält ihre Namen, Status.tsv enthält jeden inventarisierten Namen genau einmal. Die Einzelprotokolle stehen in logs/. Ausschluesse.tsv und Ignoriergruende.tsv nennen die Gründe. Die Dateien in skips/ sind die Originalmeldungen, mit dem jeweiligen Testnamen im Dateinamen. reference.tsv enthält nur die frühere Auswahlgrundlage. Ausführung einzeln und seriell mit cargo test --locked, --exact und --show-output bzw. --nocapture für die neun Fälle.

Die Suite erfüllt die Portauflage nicht. Der Aufruf von run.sh über /bin/bash entfernte DYLD_INSERT_LIBRARIES. Die vorbereitete Portbibliothek griff in der Suite nicht ein. binds.log fehlt, und Hilfslistener mit 127.0.0.1:0 überließen dem Kernel die Portwahl. Der Befund wurde durch eine separate Prüfung der Umgebungsweitergabe ohne Listener bestätigt. Die Suite bleibt als Funktionsbefund dokumentiert. Die Mess- und Matrixserver erhielten feste Ports 26538 und 26539. Der private mkfifo-Starter gab absichtlich Exitcode 1 zurück. Die davon abhängigen FIFO-Prüfungen zählen als ausgelassen. Natürliches Hostziel mit nightly-2026-11-14, normalisierte private Cargo-, Cache-, Build- und Tempverzeichnisse.

## Native Vergleiche

40 geprüfte HTTP-Antworten auf zwei Ständen, mit und ohne --api, über Seite, mod, lokale Bibliothek, synthetische Crate und zunächst fehlende Moduldatei. Native Ergebnisse und Fehlerausgaben stehen pro Aufruf in matrix.jsonl. Der erste Abruf nach Anlegen des fehlenden Moduls lieferte 43 im selben Server-PID wie der vorherige Fehler. Beim Crate-Test änderte sich der Aufrufer, bei der lokalen Bibliothek deren Quelltext.

## Antwortzeiten

Zeit in ms vom Aufruf nach abgeschlossener Schreibantwort bis zur vollständig gelesenen run-Antwort. Die Pause lag vor dem Schreiben. Alle gewerteten Antworten erfüllten Status 200, den erwarteten numerischen Inhalt und fresh. 8 und 190 physische Zeilen. Median mit Mittelung bei geradem n, p95 aufsteigend auf Rang floor(0,95 × n), ab eins gezählt.

| Fall | n je Binary | Median v0.1.26 | p95 v0.1.26 | Median Kandidat | p95 Kandidat |
|---|---:|---:|---:|---:|---:|
| 0 s, 8 Zeilen | 1800 | 2.435 | 3.043 | 2.322 | 2.496 |
| 0 s, 190 Zeilen | 1800 | 4.930 | 5.232 | 4.799 | 5.589 |
| 0.2 s, 8 Zeilen | 600 | 13.446 | 15.330 | 12.835 | 14.610 |
| 0.2 s, 190 Zeilen | 600 | 19.334 | 21.223 | 18.527 | 20.260 |
| 1 s, 8 Zeilen | 240 | 14.582 | 15.803 | 13.912 | 15.232 |
| 1 s, 190 Zeilen | 240 | 20.329 | 21.880 | 19.420 | 20.812 |
| Erstabruf gemischt | 240 | 8.055 | 9.437 | 6.676 | 7.903 |
| Erstabruf 8 Zeilen | 120 | 6.219 | 6.910 | 4.786 | 5.446 |
| Erstabruf 190 Zeilen | 120 | 8.846 | 9.809 | 7.376 | 8.012 |
| 24 umlaufende Seiten | 3000 | 8.540 | 9.057 | 7.069 | 7.698 |

Die Pausenserien umfassen 6 × 300, 4 × 150 und 2 × 120 Änderungen je Seitengröße und Binary. Erstabrufe umfassen 6 × 40 zuvor unbenannte Seiten je Binary, abwechselnd klein und groß. Serverneustart pro Runde, Binärreihenfolge AB/BA, privater vorgewärmter Standardbibliothekscache je Binary und Serie sowie ungezählte Seitenabrufe vor der Zeitnahme. Die Serien liefen ohne weitere eigene Builds und Tests. raw-Dateien, Rundenausgaben, Serverlogs und diffs der privaten Python-Kopien liegen bei.

## Serverspeicher

Drei Paare in der Reihenfolge AB, BA, AB. Jede Runde begann mit einem eigenen Cache und neuem Prozess pro Binary. Vor der ersten Änderung wurden 24 Seiten vorbereitet. Nach jeder 250. geprüften Antwort erfasste /bin/ps -o rss= -p PID den aktuellen residenten Speicher des Serverprozesses in KiB. Division durch 1024 ergibt MiB. Kindprozesse sind separat und gehen nicht ein. Linux RssAnon und Speicherhochwasser wurden auf Darwin nicht erhoben.

| Änderungen | v0.1.26 RSS MiB je Runde | Kandidat RSS MiB je Runde |
|---:|---|---|
| 250 | 87.00, 85.80, 85.91 | 34.39, 34.45, 34.41 |
| 500 | 87.08, 85.88, 85.98 | 34.77, 34.70, 34.61 |
| 750 | 87.14, 85.94, 86.05 | 34.83, 34.77, 34.67 |
| 1000 | 87.22, 86.02, 86.12 | 34.91, 34.88, 34.75 |

## Messumgebung und Abschluss

Load Avg: 4.20, 2.93, 2.63 
CPU usage: 2.71% user, 6.2% sys, 91.25% idle 
Load Avg: 3.86, 2.88, 2.62 
CPU usage: 2.59% user, 1.83% sys, 95.57% idle 
Now drawing from 'AC Power'
 -InternalBattery-0 (id=24051811)	100%; charged; 0:00 remaining present: true

load.txt enthält Lastmittel und Prozessstichproben alle 20 Sekunden. Beobachtete fremde CPU-Spitzen in Prozent einzelner Kerne: [(56.4, 'Google Chrome He'), (45.0, 'sysmond'), (26.2, 'Stats'), (12.7, 'loginwindow'), (12.5, 'az5-runner')]. Die Ursache einzelner Laufzeitmaxima ist damit nicht belegt. Maxima.tsv ordnet die Spitzen innerhalb jeder Wechselrunde zu. mem-*.tsv gibt Server-PID, RSS und Laufzeit je Block an. Numerische Rohwerte in mem-*.raw folgen der Ausführungsreihenfolge. Der Checkout blieb sauber. Der Prüflauf hat keinen Commit angelegt.
