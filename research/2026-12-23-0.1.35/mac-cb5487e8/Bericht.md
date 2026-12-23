# macOS-Nachprüfung für Rusterpret 0.1.35

Der zuvor fehlgeschlagene Test `documents_and_installer_stay_in_step` bestand in 0,07 Sekunden. Genau ein Test lief mit Exit 0. Libtest filterte 449 Fälle aus.

Geprüft wurde `dev-0.1.35` auf `cb5487e85320c21c3b0c5372a5eb18a21086ff62` im sauberen, privaten Checkout unter macOS 27.3. Cargo nutzte `nightly-2026-11-14` und das natürliche Ziel `aarch64-apple-darwin`. Der Test liest Dateien und startet keine Listener. Zugewiesen waren die Loopback-Ports 23960–23979.

Gegenüber `914b3d643d451b59c5a40747fa35249848dd88e5` wurde die Sperrmeldung für `cache prune --dry-run` in den fünf übersetzten READMEs (ar, de, es, fr, tr) an das englische Original angeglichen. Der Zwischencommit `2e1029a` fügt 49 Prüfbelege unter `research/` hinzu. Die von `git diff --check` gefundenen Leerraumabweichungen betreffen ausschließlich diese Prüfbelege. Der Checkout blieb sauber.

Die übrigen Prüfresultate gelten gemäß Freigabe aus der Prüfung von `914b3d643d451b59c5a40747fa35249848dd88e5` weiter. Das zugehörige Teamarchiv trägt die ID `01a2a114-164d-712d-bea8-b1906f25885f`. Die Suite wurde für den Doku-Nachlauf nicht erneut ausgeführt.

`acceptance.log` enthält die unveränderte Standardausgabe und Fehlerausgabe des Cargo-Aufrufs. Befehl und Toolchain stehen in `umgebung.txt`.
