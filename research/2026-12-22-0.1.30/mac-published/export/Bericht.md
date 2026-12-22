# Rusterpret v0.1.30 auf macOS arm64

Tag-Commit und git.sha1 des Pakets stimmen überein: `8919f1d81629028f5926e7e643907de4406031f2`. Installiert mit `cargo install rusterpret@0.1.30 --locked` in ein frisches Cargo-Home mit separatem Installationspräfix. Die CLI meldete `rusterpret 0.1.30`. Die Tests liefen auf macOS 27.3 mit Rust nightly-2026-11-14 und natürlichem Ziel aarch64-apple-darwin.

Das installierte Binary lieferte HTTP 200 mit `41`, nach der Änderung im selben Prozess HTTP 200 mit `42`. Mit API entstand ein zweiter Bibliothekscache mit Suffix `-placed`. Die Kapazitätsgrenze meldete in beiden Servermodi HTTP 500 und capacity overflow. Der API-Modus verwendete den Platzhalter <toolchain>.

F8: 15 Ausführungen mit `cargo run --quiet --offline --locked`, verglichen mit 15 direkten HTTP-Antworten und 15 API-Antworten des installierten Pakets. Status, Meldung, Hook und der jeweilige Datei-, Zeilen- und Spaltenwert stimmten überein. Bei gefangenen Panics meldete der eigene Hook den Ort. Bei ungefangenen Panics stimmten auch HTTP-Text und das strukturierte Feld error.location überein.

## Suite

423 Originaltests aus `cargo test --locked --no-run`, mit `--list` und `--ignored --list` inventarisiert. Jeder aktive Name wurde in einem eigenen libtest-Prozess ausgeführt. Der Dokumententest am unveränderten Checkout war bestanden. Die übrigen Tests liefen an einer Kopie desselben Tag-Commits mit Portbegrenzung und privaten Bibliothekskopien. Das archivierte Diff hält außerdem die Teilabdeckung des Darwin-Loader- und Bibliotheksdiagnosetests und den vollständigen Ausschluss des gemischten F8-Tests fest. Die separate F8-Probe zählt außerhalb der Suite.

`RUSTERPRET_TEST_SKIP=fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links,case-folding`. Der geänderte Test der Schritt- und Speichergrenzen kehrte über duration zurück.

- bestanden · 303
- teilweise ausgelassen · 10
- ganz ausgelassen · 82
- ignoriert · 28
- fehlgeschlagen · 0
- ungeprüft · 0

Fehlschläge: keine.

Der Festport-Vortest belegte Testprozess und Serverkind. Alle 801 protokollierten Bindungen der Suite lagen auf Loopback in 25100–25119. Für die installierten Produktproben liegen separate Listener-Belege vor. Am Ende war der Tag-Checkout sauber. Die Abschlussprüfung fand keinen Listener im Bereich und keinen Prozess dieses Laufs.
