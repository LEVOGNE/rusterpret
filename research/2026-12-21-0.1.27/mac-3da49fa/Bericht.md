# macOS-Abnahme für dev-0.1.27

Geprüfter Commit `3da49fa430f612625924854ef1a5d33f9efb80f8`. Die Branchspitze war beim Abruf bereits weiter. Der Lauf blieb auf dem beauftragten Commit. Cargo verwendete nightly-2026-11-14 und das native Hostziel mit eigener Registry-Kopie, Cache und Buildverzeichnis.

Inventar mit 402 verschiedenen Originaltests. 281 vollständig bestanden, einer mit Teilauslassung, zwei ganze Testkörper ausgelassen, 28 ignoriert, 90 ausgeschlossen, kein Fehlschlag. Die beiden Einzeltests sind im Inventar einmal enthalten.

- `the_seed_of_a_living_process_stays_when_others_end` – vollständig bestanden
- `a_page_asked_once_more_for_everything_survives_a_teardown_that_fails` – vollständig bestanden

Der unveränderte Checkout liegt getrennt von der privaten Buildkopie. Deren einziger Diff steht in harness.diff. Der Harness ersetzt den zentralen TCP-Start des Servers und beide TCP-Hilfslistener durch eine Funktion, die ausschließlich feste Ports auf IPv4-Loopback an den Kernel übergibt. Nach dem Binden prüft sie local_addr() und schreibt PID, angeforderten Port und tatsächlichen Endpunkt. Damit greift die Grenze auch bei entfernter Prozessumgebung. Die Produktquellen im Zielcheckout sind unverändert. Die Instrumentierung verändert die Portwahl und fügt pro Bindung einen lokalen Logeintrag hinzu.

Build der privaten Kopie mit `CARGO_NET_OFFLINE=true CARGO_HOME=<privat>/cargo CARGO_TARGET_DIR=<privat>/testtarget cargo test --locked --no-run --message-format=json`. Der Python-Starter ruft jedes libtest-Binary unmittelbar auf. commands.jsonl dokumentiert die Argumentlisten einschließlich Inventar und Preflight. Die Suite verwendet `--exact NAME --show-output`, die beiden Einzeltests verwenden `--exact NAME --nocapture`. Die ersten beiden Einträge des Listenerprotokolls belegen die Festportkontrolle im Testprozess und in dessen Serverkind. Der Preflight zählt separat. Ein erster Testanlauf wurde verworfen, nachdem native Unterprozesse im Tempverzeichnis Stable verwendeten und ein vererbter Cargo-Offlinemodus die lokale Registry-Positivkontrolle blockierte. Der endgültige Starter setzt RUSTUP_TOOLCHAIN und den absoluten Nightly-bin-Pfad auch für Kindprozesse. Der Neubeginn lief mit leerem Testcache, erneutem Festport-Preflight und ohne den zusätzlichen Offlinezwang zur Laufzeit. Vorlauf/ bewahrt die Rohdaten des verworfenen Anlaufs. Der frühere DYLD-Ansatz wurde ausschließlich gebaut und für die Suite verworfen.

Die früheren Ausschlussgründe dienten der Auswahl. Die tatsächliche Standardauswahl im Review-Katalog wurde quellseitig kontrolliert. Review-Auswahl.txt nennt alle elf ausgeführten Programme. Der private mkfifo-Starter meldete wie im Referenzaufbau eine fehlende FIFO-Fähigkeit. Inventar.tsv nennt pro Fall den Befund, Beleg oder Grund. skips/ enthält die aktuellen Originalmeldungen.

780 erfolgreiche Bindungen einschließlich Preflight, alle im erlaubten Bereich. Auch alle 238 Bindungen des verworfenen Anlaufs lagen im Bereich. Auf Port 28460 entfielen 577 Bindungen, auf 28461 weitere 195 und auf 28462 sechs. Die beiden Festports des Preflights wurden jeweils einmal gebunden. Endkontrolle.txt dokumentiert den Prozess- und Listenerabgleich.

## Übernommene Ergebnisse von 6992aa6

Messreihe und 40 Funktionsabrufe stammen ausschließlich von `6992aa63769775c2dfcc1b290bc0b37b41424769` im Referenzarchiv `01a29696-37f7-749e-8ac5-5eb8ca0175a3`. Alle 40 Abrufe erfüllten ihre Sollwerte. Der Median der Antwortzeit sank gegenüber v0.1.26 in allen sechs Kombinationen aus Pause und Seitengröße. Bei der großen Seite ohne Pause stieg der p95 von 5,232 auf 5,589 ms. Nach 1.000 Änderungen blieb der Server-RSS des Kandidaten in allen drei Runden unter 35 MiB. Diese Werte wurden auf dem hier geprüften Commit nicht erneut erhoben. Die damalige Suite entfällt wegen der Portabweichung als Abnahmebeleg.
