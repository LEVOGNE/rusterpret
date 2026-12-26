# Rusterpret v0.1.42 auf macOS 27.3 arm64

Sauberer privater Checkout des offiziellen Tags und VCS-Metadaten des mit cargo install rusterpret@0.1.42 --locked installierten Pakets stimmen auf ae2426d6680fddc95c758a6c193dbdae9144838e überein. Das installierte Binary lieferte alle Produktantworten. Prüfliste, Originaltests und measure.py stammen vom Tag. Rust nightly-2026-11-14, Host aarch64-apple-darwin. Cargo- und Produktcache, Build-, Installations-, Test- und Home-Verzeichnisse waren getrennt vom Arbeitsprojekt. Die vorhandene gepinnte Rust-Toolchain wurde mitbenutzt.

| Fall | Status | Beobachtung |
|---|---|---|
| B6 | Bestanden | Ohne RUSTERPRET_CACHE legte serve unter dem privaten HOME genau Library/Caches/rusterpret mit dem Versionsordner an. |
| C5 | Bestanden | Drei serielle erste Starts mit leeren Produktcaches dauerten 7,405 / 8,138 / 8,457 s. Median 8,138 s. Netzstrom in allen Läufen. |
| B4 | Bestanden | Beide Makros in getrennten Cargo-Seiten, Variable in der Startumgebung ungesetzt. Mit und ohne --api je HTTP 501 und Name DYLD_FALLBACK_LIBRARY_PATH. Die Erklärung unterscheidet Cargo-Build und Zugriff hinter der Schnittstelle. |
| B5 | Bestanden (4), nicht ausführbar (2) | __DATA,__mod_init_func und __DATA,__mod_term_func je in Seite und lokaler Abhängigkeit. Alle vier HTTP 501 mit Abschnitt und Herkunft. Der Apple-Zweig enthält keinen crates.io-Fall. Für beide Registry-Teilfälle fehlt eine veröffentlichte inerte Fixture. |
| B16/C3 | B16 bestanden, C3 rot | util meldete 501 mit „a native library the loader would load (`util`), named by the page“. pthread und dl lieferten HTTP 200 mit „1“. Je Name eigener Prozess, mit und ohne Cargo-Manifest, jeweils regulär und mit --api. Alle drei nativen Cargo-Programme linkten und lieferten „1“. Die README-Aussage der dreifachen Ablehnung trifft für diesen Tag nicht zu. |
| B11 | Aussage zum xattr bestanden, native Gleichheit rot | Beide kopierten die acht Bytes von a nach b. Am Quellobjekt stand k: v. Nach fs::copy blieb xattr -l b bei der Seite leer, nativ stand k: v am Ziel. ACLs ausgelassen. |
| B15 | Dokumentierter Unterschied bestätigt, native Gleichheit rot | 33 relative Links zum Byte x innerhalb der Fixture. Derselbe Rust-Aufruf fs::read lieferte interpretiert Ok([120]), nativ Err(FilesystemLoop). |
| B12 | Bestanden (4), Gerät nicht ausführbar | Eigene FIFO und eigener lauschender Unix-Socket als part.rs. Je mit und ohne --api HTTP 501 in 24–26 ms, Originalgrenze 5 s. |
| B7 | Bestanden | serve auf das private HOME mit --api endete mit Exit 2. Der Cache liegt im bedienten Baum unter dem sichtbaren Namen Library. Vollständiger Wortlaut in raw/B7.jsonl. |
| B10 | Rot für die geprüfte Aussage | Ohne /proc erkannte measure.Server.analysers() einen Analyseprozess. measure.Others.scan() zählte ihn in dieser Probe weder während des ersten Requests noch danach zur Fremdlast. Server und beobachtetes Kind hatten dieselbe Prozessgruppe. Gemessen wurden die Funktionen des Tags, keine komplette Benchmarkphase. |
| B8, B9, B13, B14, C2, C6 und DYLD_INSERT_LIBRARIES-Ladeprobe | Ausgelassen | Außerhalb des freigegebenen Blocks. |

C5 begann unmittelbar vor dem Prozessstart mit der monotonen Uhr und endete nach Lesen der vollständigen Adresszeile einschließlich Zeilenende. Alle drei Starts bereiteten die Standardbibliothek vor. Es lief keine weitere Probe dieses Prüflaufs parallel. Auf dem geteilten Runner lag das 1-Minuten-Lastmittel vor und nach den Starts zwischen 1,68 und 4,27. Die Lastmittel in raw/C5.jsonl umfassen eigene und fremde Prozesse. Einzelne fremde Jobs oder deren CPU-Anteil wurden nicht erfasst. Die Werte sind drei Stichproben bei Netzstrom.

B5 verwendet je Abschnitt einen referenzierten #[used]-Marker vom Typ [u8; 0] ohne Funktionszeiger. Die lokale Crate wurde über eine Cargo-Pfadabhängigkeit eingebunden. Der Originaltest prüft zuerst Ground::runs mit native-hooks und platform-elf. Die Schalter der Liste RUSTERPRET_TEST_SKIP können ihn vor dem Apple-Zweig beenden. Im Apple-Zweig sind Init für Seite und lokale Crate sowie Term für die Seite enthalten. Der Test kehrt danach vor der Registry-Fixture zurück. Die vier HTTP-Proben liefen separat.

B12 verwendet die direkte Modulvariante des Originaltests a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once. Der Socket ist ein Grundfall, die FIFO hängt im Original von Ground::stands mit PIPE ab, die Gerätefälle von device-files. Letztere verweisen auf Systemgeräte. Eine eigene zulässige Geräte-Fixture lag nicht vor. Die zusätzlichen FIFO-Varianten des Originaltests (Link, geänderte Rechte und include_str!) waren keine ausgeführten Fälle.

Die JSONL-Dateien enthalten je Versuch Status, Antwort und die erfassten Vergleichsdaten. Die Programme in den nativen Cargo-Fixtures riefen denselben run-Einstieg auf. Der finale Bindetest für alle 20 zugewiesenen Loopback-Ports gelang.
