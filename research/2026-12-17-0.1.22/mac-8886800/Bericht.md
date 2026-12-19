# Mac-Nachprüfung für Rusterpret 0.1.22

F-A ist auf dem geprüften APFS behoben. Eine unterschiedliche Unicode-Normalisierung führt in beiden Servermodi weiterhin zur Ablehnung gültiger Cargo-Projekte. Für eine Freigabe mit Cargo-kompatiblen Unicode-Pfaden ist eine Entscheidung von Rusterpret offen.

## Prüfstand

Commit 8886800ed8bfed440b8447d021d33b1d041a7c5f auf origin/crates-0.1.22. macOS 27.3 (26C62), arm64, APFS, rustc 1.102.0-nightly (5f4effd57), Cargo 1.102.0-nightly (ede6cefea), Toolchain nightly-2026-11-14. Eigener Checkout, TMPDIR, Cargo-Ziele und Laufzeitcaches. Release-Build mit cargo build --release --locked. Binärprüfsumme in plattform.txt. Die Messung gilt für das verwendete Volume.

## Namen und Lockfiles

Cargo fand a auch als A und beide Normalisierungsformen von küche unter derselben Inode. Die als Bytes gelesenen Verzeichniseinträge behielten die angelegte Schreibweise bei. NFC ergab 6bc3bc636865 und NFD 6b75cc88636865. In sämtlichen 15 nativen Fixtures endete cargo run --offline mit Exit 0, Ausgabe 1 und Wurzel-Lockfile. Die Paketnamen blieben ASCII.

| Ordner und Manifest | Ohne API | Mit API |
|---|---|---|
| Gespeichert a, deklariert A, Mitglied m/A oder direkte Pfadabhängigkeit | 501 | 501 |
| Exakter ASCII-Name, Leerzeichen, NFC/NFC und NFD/NFD | 200, Wert 1 | 200, Wert 1 |
| NFC/NFD und NFD/NFC, Mitglied oder Pfadabhängigkeit | 501 | 501 |
| Synthetisches gültiges Mitglied über crates/[a-z]* | 200, Wert 1 | 200, Wert 1 |

Alle zwölf Ablehnungen nannten die abweichende Schreibweise. In den betroffenen Server-Fixtures fehlte Cargo.lock vor Start, bei Bereitschaft vor dem ersten GET, direkt nach der Antwort und nach Prozessende. Bei den erfolgreichen Kontrollen lag ab Bereitschaft das bytegleiche native Lockfile vor. Namensvergleich.tsv und names.jsonl enthalten jede Kombination mit tatsächlichen Dateinamenbytes und Lockfile-Ergebnissen.

## Workspace-Matrix und O2

36 sichere Fälle, 69 Fall-Modus-Kombinationen und 327 Abrufe im Grundlauf. 221 erfolgreiche Antworten entsprachen dem nativen Wert. 33 Antworten entsprachen der nativen Fehlerklasse, 73 ergaben HTTP 501. Kein erfolgreicher Abruf wich still von Cargo ab.

Gegenüber 2eb8059 wechselten ausschließlich API-Abrufe zu 501. Fall 3 betraf fünf und Fall 4 vier zuvor erfolgreiche Abrufe. In Fall 23 betraf es sieben frühere Erfolge und einen früheren Fehler 500. In Fall 36 wechselten vier native Fehlerfälle von 500 zu 501. Insgesamt 21 Statuswechsel, davon 16 bei nativ erfolgreicher Ausführung. Alle 501 trotz nativ erfolgreichem Lauf im Grundlauf entfielen auf die Fälle 3, 4, 6, 23, 29, 30, 31 und 39. In Fall 39 mit vorgegebenem nativem Start-Lockfile kamen acht weitere 501 hinzu. Jede Zeile steht mit Altstand, nativem Ergebnis, Antwort und Lockfilevergleich in Einzelauswertung.tsv. Bei gleichem HTTP-Status blieben alle normalisierten Antworttexte gleich. In 274 von 327 Abrufen waren die Lockfiles bytegleich mit Cargo, beim Zusatzlauf zu Fall 39 in allen acht. Alle sechs API-Schreibvorgänge in Fall 22 ergaben 200.

Die regulären Globfälle liefen in beiden Modi. In Graph::matched entscheidet der Code pro Musterkomponente vor deren Verzeichnislisting (src/main.rs, Zeilen 12668–12673 und 12689). Ein separater, gelisteter reiner Test von Graph::open war im fixierten Stand nicht vorhanden. Der kombinierte O2-Zustandstest blieb ausgeschlossen. Der Befund umfasst die Quellensichtung und gewöhnliche projektinterne Workspaces. Verborgene Datei-, Ordner- und Fehlend-Zustände, externe Pfade als O2-Probe, Mutationen und ein Lauf am verwundbaren Stand gehörten nicht zur Prüfung.

## Fall 35

Separater API-Abruf mit 17.640.074 Byte Kommentar-Manifest. Natives Cargo lieferte 1 mit Exit 0. Rusterpret lieferte wie 2eb8059 HTTP 501 mit derselben Größenangabe. Die statischen Kontrollen davor und danach ergaben 200. Alle fünf Lockfile-Snapshots im Server-Fixture waren leer. Die Fälle 32, 33, 34 und 40 blieben ausgelassen.

## Rust-Tests und Endkontrolle

361 gelistet, 298 bestanden, 0 fehlgeschlagen, 13 ignoriert und 50 ausgeschlossen. Testfälle.tsv enthält jeden Namen und Status, für ausgeschlossene Tests auch den Grund. Cargo test --locked lief ohne Target-Vorgabe in seriellen Gruppen mit exakten Filtern und separatem Portstarter. Die Suite nutzte 24373–24379, die Matrix 24360–24371, die Namensproben 24372 und Fall 35 vor der Matrix 24361. Die Endkontrolle fand keinen aktiven TCP-Listener in diesem Bereich. Der Checkout war sauber.

Nächste erbetene Freigabe: Entscheidung zur Unterstützung kanonisch äquivalenter Unicode-Namen auf APFS und gegebenenfalls Nachprüfung eines neuen Kandidaten mit denselben Pfadpaaren.
