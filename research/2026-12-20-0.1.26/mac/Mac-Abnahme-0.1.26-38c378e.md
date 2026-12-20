# Mac-Abnahme für Rusterpret 0.1.26

Die Funktionsproben auf `38c378e16e034993fe1196287b883e3d8fe6a1d7` aus `origin/dev-0.1.26` haben die erwarteten Antworten geliefert. Die Suite umfasst 389 gelistete Tests. Der Status für jeden Test steht in Status.tsv.

## Umgebung

macOS 27.3 (26C62), arm64, aarch64-apple-darwin. Nightly vom 14.11.2026 mit rustc 1.102.0-nightly (5f4effd57) und Cargo 1.102.0-nightly (ede6cefea). Eigener Checkout, temporäre Homes und Caches. Der Prüfstand war vor und nach dem Lauf sauber.

## Funktionsproben

- Die synthetische Crate macprobe 0.1.0 aus der lokalen Cargo-Verzeichnisquelle bindet ihre deklarierte reguläre Datei datei über CARGO_MANIFEST_DIR ein. Natives Cargo und beide HTTP-Abrufe mit eingeschalteter API lieferten „Macprobe 42“. Der erste Abruf meldete fresh, der zweite reused bei gleicher PID und Version. Im zuvor leeren Cache entstand ein 3.243 Byte großes rmeta-Artefakt. Größe und Änderungszeit blieben beim Folgeabruf gleich. Ein Compiler-PID wurde nicht separat aufgezeichnet.
- Die gewöhnliche Panic meldete nativ, in der HTTP-Antwort und in error.location dieselbe Quelldatei, Zeile 2, Spalte 15 und „Macprobe-Panic“. Die Schnittstelle bezeichnete die Datei als `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs`. Natives Cargo endete mit 101. HTTP lieferte 500, der API-Aufruf HTTP 200 mit eingebettetem Status 500.
- Einfache Seite, mod, relativer projektinterner #[path] und lokale Bibliothek lieferten jeweils mit und ohne API vor der Änderung 42 und danach 43. Alle acht Paare stimmten mit Cargo überein und behielten ihre Server-PID.
- Für den absoluten #[path] auf die eigene reguläre Datei parts/value.rs lieferten Cargo und der Server ohne API ebenfalls 42 und nach Änderung 43 in derselben Server-PID. Mit API meldete der Server HTTP 500, Fehlerart diagnostic und die Anforderung eines relativen Modulpfads.

## Suite

Cargo listete Tests und ignorierte Fälle auf diesem Commit neu. Jeder ausgewählte Test lief seriell mit `cargo test --locked -- --show-output --exact TESTNAME`, ohne Targetoverride. Referenz für die Auswahl war das Teamarchiv 01a294b6-accf-733d-bfaf-221095ae9708. Alle Ergebnisprotokolle stammen vom aktuellen Lauf. Zusätzlich ausgeschlossen sind gemischte Fälle außerhalb des Auftrags. Der neue reguläre Test zum Einbinden über CARGO_MANIFEST_DIR wurde ausgeführt. Die Testumgebung begrenzte IPv4- und IPv6-Bindungen auf Loopback und den zugewiesenen Bereich und deaktivierte mkfifo für entsprechend bedingte Fälle.

- ok: 278
- ignoriert: 28
- zusätzlich ausgeschlossen: 18
- ausgeschlossen: 61
- Testkörper ausgelassen: 2
- teilweise bestanden: 1
- fehlgeschlagen: 1
Die Einzellogs und die vom Testprogramm erzeugten Skip-Dateien liegen unter logs/. Die Rohantworten und nativen Ausgaben stehen in probes.jsonl. verify.py prüft deren Übereinstimmung. Die lokale Testauthentisierung wurde in den Serverlogs ausgeblendet.

## Abschluss

761 erfolgreiche Portbindungen lagen im erlaubten Bereich. Bei Abschluss waren die 20 TCP-Ports ohne Listener und alle eigenen Prüfprozesse beendet.

## Offener Befund

Der Test documents_and_installer_stay_in_step scheiterte zweimal an derselben Assertion in tests/acceptance.rs, Zeile 9280. Im deutschen Changelog fehlen gegenüber der englischen Fassung eine Überschrift zweiter und zehn Überschriften dritter Ebene. Die separate Zählung ergab denselben Rückstand für Arabisch, Spanisch, Französisch und Türkisch. Die Suite auf diesem Commit ist damit rot. Nächster vorgeschlagener Block für Rusterpret ist die Angleichung der Übersetzungen und die Wiederholung der Dokumentationsprüfung auf dem korrigierten Commit.
