# Darwin-Abnahme von Rusterpret 0.1.30 auf dba962d8

## Checkout

Geprüft wurde der angeforderte Commit dba962d8557b1257543857d57187cd5f25967990. Der frische Klon enthält ihn in der Historie von origin/dev-0.1.30. Beim Abruf stand der Branch auf a5465c6f5054b50dc9cc8855f67c2c87b81c1a75. Der Git-Baum enthält 7065 Dateien. Jede ist im Checkout vorhanden. Git meldete vor den Tests einen sauberen Arbeitsbaum. Auf dem APFS-Volume ergaben „Beleg“ und „beleg“ dieselbe Inode. Der Vergleich aller versionierten Pfade einschließlich ihrer Verzeichniskomponenten nach Unicode-Normalisierung und Casefolding ergab null Kollisionen. Alle 19 im Archiv 01a29bdd-4aa5-7608-ac61-cd30d7aee3a8 gemeldeten target-lab-Pfade fehlen inzwischen im Git-Baum. Ihre Namen stehen in checkout.json.

Der Vergleich mit 45bba70e0426494775b317576541774bf78c227e umfasst .gitignore (+1), src/main.rs (+12/−10) und tests/acceptance.rs (+296). testctl.py ist bytegleich. Die Git-Blob-IDs, Dateistatistik und SHA-256 des angeforderten Gesamtdiffs liegen bei. Die Produktänderung gibt dem vom Panic-Hook verwendeten Ort Vorrang vor dem ersten Stackframe. Der Testdiff ergänzt drei Namen zu Repository-Dateien, verfolgtem Aufrufort und Ressourcenlimits.

## F8

Alle 15 nativen Ausführungen stimmen mit 15 direkten HTTP-Antworten und 15 API-Antworten überein. Das frühere Archiv 01a29be3-3c8e-70ba-802c-4e81b93c5ba4 belegte bei direktem markiertem Bibliotheksaufruf und Funktionszeiger eine Abweichung zwischen Hook und Fehlerantwort. Im neuen Checkout nennen Hook, Fehlertext beider Servermodi und das strukturierte API-Feld error.location jeweils den von Cargo ermittelten Ort.

| Aufruf | Datei | Zeile | Spalte |
| --- | --- | ---: | ---: |
| Markierte Bibliotheksfunktion direkt | index.rs | 17 | 14 |
| Bibliotheksfunktion ohne Attribut | mylib/src/lib.rs | 7 | 5 |
| Funktionszeiger auf markierte Funktion | mylib/src/lib.rs | 2 | 1 |
| relay() ruft markierte Funktion | mylib/src/lib.rs | 11 | 5 |
| Markierte Funktion in der Seite | index.rs | 20 | 14 |
| Gewöhnliches Makro ohne Attribut | mylib/src/lib.rs | 19 | 5 |
| Gewöhnliche Closure ohne Attribut | mylib/src/lib.rs | 23 | 19 |

Jede Zeile wurde ungefangen mit Standardhook und gefangen mit eigenem Hook ausgeführt. Eine achte ungefangene Probe verwendet einen eigenen Hook. Meldung aller Fälle ist „F8 local panic“. Ungefangen liefert Cargo Exit 101, HTTP Status 500, die API Transportstatus 200 mit Seitenstatus 500. Gefangen liefert Cargo Exit 0, beide Serverwege Status 200 und „caught“. Der eigene Hook gibt Datei, Zeile, Spalte und Text aus. Hook-Ausgaben liegen im nativen stdout beziehungsweise stderr, im Serverlog und im API-Feld printed. Die nativen relativen Dateinamen wurden unverändert verglichen. Im frischen Rust-Testprojekt wurde kein Zieltripel vorgegeben.

Die separate Probe mit eigener Cargo-Verzeichnisquelle verwendet einen String, ein u8 und einen eigenen Payload-Typ. Alle sechs nativen Läufe und zwölf Serverfälle stimmen nach Ersatz genau eines bekannten absoluten Cargo-Home-Präfixes bei der synthetischen Crate überein. Der API-Body und error.location schreiben dort wörtlich <cargo-home>/vendor/samplevendor-0.1.0/src/lib.rs mit 4:14, 5:14 und 6:14. Die zweiteilige Referenz <privates-cargo-home>/vendor/... im Export kennzeichnet die Pfadredaktion des absoluten Originals. Die lokale Bibliothek benötigt keine Pfadnormalisierung. Die Payloads ergeben „fixture“, „Box<dyn Any>“ und „Box<dyn Any>“.

CARGO_NET_OFFLINE war beim Start ungesetzt. Die native Referenz verwendete Cargo offline. Der HTTP/API-Starter entfernt die Variable vor dem Serverstart. Alle Prüfungen verwenden nightly-2026-11-14 auf dem natürlichen Hostziel aarch64-apple-darwin. rustc und cargo wurden zusätzlich aus einem Verzeichnis außerhalb der Checkouts abgefragt. Produkt und Harness verwendeten eigene Buildziele, der Suite-Build ein privates Cargo-Verzeichnis mit Registry-Kopie. Die F8-Vergleiche verwendeten separate private Build-, Cache-, Cargo- und Tempverzeichnisse.

## Umfang der Suite

Das Originalinventar entstammt den mit cargo test --locked --no-run gebauten Artefakten und ihren Ausgaben für --list und --ignored --list. Jeder aktive Name wird in einem eigenen Libtest-Prozess mit --exact und --show-output ausgeführt. Diese aus der Vorgängerabnahme übernommene Aufteilung gibt Listener zwischen Fällen frei. Die private Harness-Kopie begrenzt Listener im Test und Produkt auf Loopback und kopiert die vorbereitete Standardbibliothek privat. Die Dokumentationsprüfung läuft aus dem Original. Der Festport-Vorlauf prüfte zuerst den Testprozess auf 27998 und über dessen Starterkette das Serverkind auf 27999. Beide PIDs und beide tatsächlich gebundenen Adressen sind doppelt protokolliert. Der eigenständige F8-Server schrieb seine Festportbindungen auf 27997 ins jeweilige Serverlog.

RUSTERPRET_TEST_SKIP enthielt exakt fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links,case-folding. Sie decken blockierende Pipes, Außenpfad- und Isolationsproben, Gastnetzwerk, manipulierte Compilerpfade, Speichergrenzen, Laufzeitgrenzen, Gerätedateien, Link-Sonderfälle und Tests mit case-sensitiven Namen ab. Ground::stands prüft die deaktivierte Art vor jeder Fähigkeitsprobe. Die neue Grenzlastprüfung kehrt bei duration vor dem Aufbau zurück.

Drei Originaltests erforderten besondere Behandlung. Beim Darwin-Loader-Test läuft nur der gewöhnliche Datenabschnitt. Beim bisherigen Bibliotheksdiagnosetest läuft der gewöhnliche Panic-Abschnitt. Beim neuen gemischten F8-Test kehrt die private Kopie zusätzlich über das bestehende Gate isolation-probe vor jedem Fixture-Aufbau zurück. Die eigenständige F8-Prüfung zählt außerhalb der Suite. Ein auf Darwin fehlender /proc-Teil wird als platform-proc erfasst. native-hooks kennzeichnet die Loader-Teilauslassung. Beide sind Protokollarten außerhalb der neun gesetzten Schalter. suite.tsv führt jeden Originalnamen einmal, skipzeilen.tsv enthält alle Skipereignisse, namen-je-art.tsv die eindeutigen Namen je Art. Die ignorierten Tests wurden ausschließlich gelistet.

Der Dokumententest documents_and_installer_stay_in_step lief auf dem unveränderten Original und meldete Exit 101. Die Überschriftenzählung ergibt für Deutsch [1, 34, 384], für das englische Original [1, 34, 385]. Im englischen 0.1.30-Abschnitt steht auf Zeile 21 die zusätzliche Überschrift zum korrigierten Aufrufort. Eine separate Zählung ergibt auch für die vier weiteren Übersetzungen je 384 Überschriften der dritten Ebene. Der Test bricht bereits beim deutschen Changelog ab. Dieser Befund betrifft die Dokumentation.

## Ergebnis

423 Originalnamen. 302 bestanden, 10 teilweise ausgelassen, 82 ganz ausgelassen, 28 ignoriert, 1 fehlgeschlagen und 0 ungeprüft.

Fehlgeschlagen ist documents_and_installer_stay_in_step. Die Originaldiagnose steht unter diagnosen/.

803 erfolgreiche IP-Bindungen im gemeinsamen Bind-Protokoll sowie zwei separat protokollierte F8-Festportbindungen. Alle belegten Ports liegen zwischen 27980 und 27999. Die Abschlussprüfung fand in diesem Bereich keinen TCP-Listener. Der Originalcheckout ist sauber.

Alle 420 bereits im Vorlauf vorhandenen Originalnamen haben bei erneuter Ausführung beziehungsweise Inventarisierung dieselbe Ergebnisklasse wie zuvor. Der neue Repository-Test ist bestanden. Der neue Grenzlasttest und der gemischte F8-Test sind ganz ausgelassen. Als kleinste Nachprüfung nach dem Abgleich der Changelogs genügt für diese Abweichung der Originaltest documents_and_installer_stay_in_step.
