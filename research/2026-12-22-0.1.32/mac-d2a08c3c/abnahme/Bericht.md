# Mac-Nachlauf für Rusterpret 0.1.32

Geprüft wurde der private, frische Checkout von d2a08c3c4c227851fda3000582477607053d4cd8, beim Abruf zugleich Spitze von origin/dev-0.1.32. Gegen 8afb310b4e508dd662a680f0858eafdf1604fe02 änderten sich in src und tests ausschließlich src/main.rs (+53/−13) und tests/acceptance.rs (+55). Das neue Objekt Attempted setzt bei vorzeitigem Ende die Vorbereitung auf Idle, speichert den Fehler des Versuchs und weckt die Wartenden. Der Originaldiff liegt bei.

## Gezielte Einzeltests

| Vorhandene Regression | Ergebnis des Einzellaufs |
| --- | --- |
| Erholung nach Panic der Bibliotheksvorbereitung | Bestanden in 2,24 s mit --nocapture. Drei sequenzielle Anfragen an denselben Server erreichten jeweils den Beginn eines neuen Versuchs. Die erste und dritte prüften HTTP 503 mit „its preparation ended without a result“. Die zweite prüfte HTTP 503 mit dem Grund, dass ein anderer Prozess die Sperre länger als eine Sekunde hielt. Jede Anfrage musste in weniger als vier Sekunden antworten. Die Sperre blieb während aller Anfragen gehalten. |
| Von einem anderen Prozess gehaltene Bibliothekssperre | Bestanden in 12,46 s. Regulär und mit --api prüft der Test jeweils drei bis unter acht Sekunden Wartezeit für Start und Anfrage, HTTP 503, Fehlerklasse compiler und den konkreten Sperrgrund im Betreiberlog. |
| Ignorierter Zwei-Server-Kaltstart | Mit --ignored separat bestanden in 22,19 s. Beide Server antworteten mit HTTP 200 und 42. Zusammen meldeten sie eine Vorbereitung und einen Wartevorgang. Auch die zeitgesteuerte Freigabe einer vier Sekunden gehaltenen Sperre führte zu HTTP 200 und 42. |

Die drei H3-Anfragewellen bleiben über das originale fifo-Gate ausgelassen. Der Recovery-Test prüft den Zustand nach einer Panic, den Fehlergrund und den nächsten Versuch. Gleichzeitige Wartende über drei Wellen wurden damit nicht geprüft.

## Übernommene H2-Messung

Quelle ist das Teamarchiv rusterpret-0.1.32-8afb310b-darwin.tar.gz, ID 01a29e59-dddb-7093-b408-ca5dbf4d7e79, Dateien Bericht.md und staged.log. Im damaligen manuellen Versuch kam HTTP 503 nach Startmeldung regulär nach 3,010 s und mit --api nach 3,056 s. Nach separater Vorbereitung desselben Caches antworteten die ursprünglichen Server jeweils nach 0,082 s mit HTTP 200 und 42. Diese Zeitwerte stammen ausschließlich von 8afb310b.

## Prüfumgebung und Belege

Nativer Host aarch64-apple-darwin, Projekttoolchain nightly-2026-11-14 mit rustc 1.102.0-nightly (5f4effd57). Der private Portschutz ersetzt drei Bindestellen in einer zweiten Arbeitskopie. Der Teststarter setzt zusätzlich einen Bindefilter. Der Festport-Vortest bestätigte den Elternprozess auf 25178 und das tatsächliche Serverkind auf 25179 in beiden Protokollen. Der native Cargo-Vortest druckte exakt „reference darwin“ und gab Exit 17 zurück. Die geliehenen Testbibliotheken lagen als private APFS-Kopien vor.

Die Suite lief mit cargo test --locked -- --show-output. Der Starter führt die mit libtest gelisteten aktiven Fälle seriell und pro Fall in einem eigenen Prozess aus. Dauerprüfungen waren aktiv. Die Artenschalter waren fifo, isolation-probe, guest-network, compiler-redirect, limit-memory, device-files, fs-links, case-folding, limit-time, process-control und native-hooks sowie fs-race. Original-Skipdateien liegen unter skips/, die Auswertung nach Art in skiparten.tsv. Der Abgleich erfolgt gegen die Libtest-Inventare der unveränderten Revision. inventar.tsv enthält den Status jedes Falls, einzeln/ die gezielten Läufe und raw/ die Suite-Ausgaben.

Beim ersten Suite-Aufruf brach der Starter am Unit-Test-Binary mit null Fällen ab. Der korrigierte Starter reicht dieses Binary direkt an libtest durch. Dieser erste Aufruf lieferte kein gezähltes Testergebnis. Die Protokolle enthalten Platzhalter für private Pfade und Zugangsdaten.

## Offener Dokumentationsabgleich

documents_and_installer_stay_in_step brach beim Vergleich der Tabellenzeilen ab. Im deutschen README wurden 168, im englischen README 170 Zeilen gezählt. Beide Dateien stimmen bytegenau mit dem sauberen Originalcheckout überein. Nach diesem ersten Fehler prüfte der Test seine weiteren Vergleiche nicht mehr.

Die beiden Pfadrateproben meldeten jeweils eine vollständige Auslassung über isolation-probe. Die gemischten Regressionen zu Panic-Orten und zu Fehlerorten in lokalen und Registry-Bibliotheken meldeten die vorgesehenen inneren Auslassungen. In diesen geprüften Fällen fehlte kein Gate.

## Frisches Suite-Ergebnis

432 Originaltests. 302 bestanden, 29 ignoriert, 90 ganz ausgelassen, 10 teilweise ausgelassen, 1 fehlgeschlagen. Die beiden regulären Einzeltests sind im Inventar je einmal gezählt. Der separat bestandene Kaltstart gehört zu den 29 regulär ignorierten Tests. Der private Festport-Vortest zählt separat.

Fehlgeschlagene Fälle

- documents_and_installer_stay_in_step

812 erfolgreiche Bindungen an den drei instrumentierten Rust-Stellen. Die Kerneladressen lagen auf 127.0.0.1 im Bereich 25160–25179. Zum Abschluss waren alle 20 Ports gleichzeitig bindbar. Die Prozessprüfung fand keine laufenden Programme des Prüflaufs.
