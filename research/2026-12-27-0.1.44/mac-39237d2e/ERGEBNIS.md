# Entscheidung für macOS aarch64

**32 und 64 Byte streichen.** Die Installation funktioniert, beide Schalter vergrößern aber die Streuung. Bei 32 Byte überschreitet zusätzlich die Medianverschlechterung in beiden Laufrichtungen die unbeflaggte Mac-Streuung.

| Alignment | Spanne vorwärts / rückwärts | Median vorwärts / rückwärts | Roh-HTTP-p95 vorwärts / rückwärts | Binarybytes |
|---|---:|---:|---:|---:|
| ohne | 0,983 / 1,108 ms | 18,240 / 17,471 ms | 19,830 / 19,688 ms | 2.370.464–2.370.752 |
| 32 | 3,250 / 3,083 ms | 20,923 / 20,489 ms | 22,408 / 22,265 ms | 2.420.016–2.420.304 |
| 64 | 3,030 / 2,697 ms | 18,719 / 18,125 ms | 21,748 / 21,031 ms | 2.486.064–2.486.368 |

Die Streuung beträgt relativ zur unbeflaggten Kontrollquelle derselben Richtung 5,45 / 6,36 %, mit 32 Byte 18,03 / 17,70 %, mit 64 Byte 16,81 / 15,48 %. 32 Byte verschlechtern den Median um 2,683 / 3,018 ms (+14,71 / +17,28 %) und kosten je nach Quelle 49.552 Bytes (rund 2,09 %). 64 Byte liegen mit +0,479 / +0,655 ms innerhalb der jeweiligen Mac-Streuung, kosten 115.600–115.616 Bytes (rund 4,88 %) und verfehlen die Streuungsregel. Der p95 wächst in beiden Richtungen unter beiden Schaltern.

Die Rückrichtung war für alle 15 Binaries schneller, die einzelnen Mediane sanken um 1,70–4,49 %. Die Vorwärtsrichtung hatte die höhere Last (Median Load Average 1 min 3,52 gegen 2,13). Die aggregierten Hintergrund-CPU-Stichproben außerhalb der Messprozessgruppe lagen bei 27,5–235,3 % vorwärts und 19,1–296,3 % rückwärts (100 % entsprechen einem Kern). Die erste Runde enthielt zusätzlich die anfängliche Vorbereitung privater Caches vor beziehungsweise während der Warmups. Alle Runden gingen ein. Die Rangfolge der Spanne und die Entscheidung sind in beiden Richtungen gleich.

450 Serverläufe, 13.500 gemessene Antworten und 1.350 Aufwärmantworten ergaben HTTP 200 mit `196418`. Die Befunde gelten für diese Seite und diesen macOS-Lauf. Weitere Workloads und andere Plattformen sind durch diese Messung nicht abgedeckt.

Für `39237d2e`: Release 15,87 s, Paket 6,84 s, Installation mit `--locked` 16,10 s und ohne 17,61 s. Je Exit 0. Die drei Binaries sind bytegleich und 2.439.696 Bytes groß. Das Paket ist 4.488.329 Bytes groß. Die 13 vollständigen ausgewählten Acceptance-Tests waren grün.

Ergänzung `b81ac4b18b3f37e531bee3c8b5e9eac100be6789`: Gegenüber dem Hauptstand ändern sich nur `tests/acceptance.rs` und `CONTRIBUTING.md`. Nur der zusätzlich beauftragte Test wurde dort ausgeführt. Er nutzt eine private Kopie des eigenen Servers und simuliert den misslungenen Start des eigenen Analyseprozesses. Nur für diesen freigegebenen Fall war das Prozesskontroll-Gate offen. Der unveränderte Test bestand. Ein separater Diagnosewiederlauf mit genau einer Ausgabezeile im Testkörper bestätigte HTTP 503 mit „the analysis process cannot be started“ und ohne Hinweis auf die Speichergrenze. Beide Protokolle stehen in eigenen Archivordnern.

Zum Abschluss ließen sich alle 20 zugeteilten Loopback-Ports wieder binden. Die Abfrage nach TCP-Listenern blieb leer.
