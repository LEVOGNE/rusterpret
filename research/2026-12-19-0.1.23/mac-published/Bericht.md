# Mac-Abnahme von Rusterpret 0.1.23

Das veröffentlichte Paket und der aufgelöste annotierte Tag v0.1.23 enthalten denselben Commit aa8f23bb80840d56b72696653bcce45201e1cd07. cargo install rusterpret@0.1.23 --locked installierte das Binary aus crates.io in ein frisches CARGO_HOME. Es meldet rusterpret 0.1.23. macOS 27.3 arm64, nightly-2026-11-14. Ein erster Checkout hatte den gleichnamigen Branch gewählt. Für die gewertete Suite wurde die vollständige Tagreferenz ausgecheckt.

Der installierte Server mit PID 54428 lieferte auf dieselbe URL erst 113 und nach dem Überschreiben der Seite 227, beide Male mit HTTP 200. logprobe enthält die HTTP-Rohantworten und MCP-Aufrufe.

| x | Natives Rust | Installiertes Rusterpret über MCP |
|---|---|---|
| 39 | Panic, Box<dyn Any>, errors.rs:101:15, Exit 101 | panic, gleicher Text und Ort |
| 43 | Panic, attempt to exponentiate with overflow, lib/rustlib/src/rust/library/core/src/num/mod.rs:437:5 unter dem Sysroot, Exit 101 | overflow, gleicher Text und Ort mit dem Präfix <toolchain> |
| 36 | Zuvor abgefangene Panic „attempt to add with overflow“ bei errors.rs:18:5. Anschließend SIGABRT ohne eigenen Ort oder Meldung | abort, the program aborted, errors.rs:90:25 |

Die unveränderte Standarddiagnose beim Indexzugriff erschien im HTTP-Body, in run einschließlich printed und im Journal mit <cargo-home>/vendor/rusterpret-test-faulty-0.1.0/src/lib.rs:2:5. Cargo-Home und cargo-home bezeichnen denselben Verzeichniseintrag. Der Originalpräfix fehlte in allen geprüften Ausgaben.

Die Suite lief mit cargo test --locked -- --show-output --exact je ausgewähltem Test, ohne Targetvorgabe. Die Auswahl folgt dem Mac-Lauf auf 0fd5a12. Der Teststarter begrenzte IPv4- und IPv6-Bindungen auf Loopback. Der temporäre mkfifo-Ersatz verhinderte FIFO-Hänger. Die separat wiederholten Prozess- und Auslassungsprüfungen zählen jeweils nur einmal. Ergebnisse.tsv führt alle Testnamen und Auslassungsgründe auf. Die Cargo-Ausgaben stehen unter logs, die originalen PID-Auslassungsdateien unter pid.

Von 372 gelisteten Tests bestanden 290 vollständig. Zwei bestanden mit Teilauslassung (Spitzenspeicher und Prozessvergleich über Linux-/proc). Acht meldeten am FIFO-Eingang ein ok bei vollständig ausgelassenem Testkörper. Kein Test schlug fehl, 25 waren ignoriert und 47 zusätzlich ausgeschlossen. Gegenüber 0fd5a12 kam ein ausgeschlossener Test zum Auslesen des Bibliotheksorts hinzu. Die zehn PID-Dateien aus den Wiederholungen stimmen bytegenau mit den Auslassungsprotokollen des Hauptlaufs überein.

784 erfolgreiche protokollierte Bindungen der Suite und Wiederholungen lagen auf 29680–29682, die installierten Serverproben auf 29699. Der Checkout blieb sauber. Bei der Endkontrolle waren alle zugewiesenen Ports frei und die eigenen Produkt- und Testprozesse beendet.
