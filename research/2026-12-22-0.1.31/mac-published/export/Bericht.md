# Rusterpret v0.1.31 auf macOS arm64

Tag-Commit und git.sha1 des Pakets stimmen überein: `38e089f7c64a7e3c60c04dcd756bd1e75f7a4c6b`. Installiert mit `cargo install rusterpret@0.1.31 --locked` in ein frisches Cargo-Home mit separatem Installationspräfix. Die CLI meldete `rusterpret 0.1.31`. Die Tests liefen auf macOS 27.3 mit Rust nightly-2026-11-14 und natürlichem Ziel aarch64-apple-darwin.

Der Produktcode unter src stimmt mit Kandidat bdb15625 überein. Das installierte Binary lieferte HTTP 200 mit `41`, nach der Änderung im selben Prozess HTTP 200 mit `42`.

Das API-Projekt verwendete die Registry-Crate strsim 0.11.1. Die Seite lieferte HTTP 200 mit `1`. Zwei `compile_error!`-Meldungen enthielten die zuvor eigens gesetzten absoluten Pfade von RUSTERPRET_CACHE und CARGO_HOME. Der API-Aufruf lieferte HTTP 200 mit Seitenstatus 500. In der jeweiligen Fehlermeldung stand der vorgegebene Text exakt auf der error-Zeile. Die exportierten Protokolle markieren das gemeinsame temporäre Präfix als <lauf>. Der Vergleich lief auf dem ursprünglichen Text.

`describe` lieferte die tatsächlichen Compilerargumente für die Seite. Sowohl `strsim=<cache>/…` als auch `dependency=<cache>/…` waren enthalten. In den Compilerargumenten stand keiner der beiden absoluten Prüfpfade.

## Suite

428 Originaltests aus `cargo test --locked --no-run`, mit `--list` und `--ignored --list` inventarisiert. Jeder aktive Name wurde in einem eigenen libtest-Prozess ausgeführt. Der Dokumententest am unveränderten Checkout war bestanden. Die übrigen aktiven Tests liefen an einer Kopie desselben Tag-Commits mit Portbegrenzung und privaten Bibliothekskopien. Das archivierte Diff hält zusätzliche frühe Rücksprünge in zwei gemischten Tests fest. Der Tag hat den `isolation-probe`-Schalter für den separaten Test der Pfadmeldung bereits selbst. Die Prüfkopie enthält dort einen identischen vorangestellten Rücksprung.

`RUSTERPRET_TEST_SKIP=fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,duration,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race`. Das entspricht der Kandidatenprüfung auf bdb15625. Es wurden sämtliche Ergebnisse auf dem Tag neu erhoben. Native Cargo-Unterläufe wurden direkt von den Tests gestartet.

- bestanden · 298
- teilweise ausgelassen · 8
- ganz ausgelassen · 94
- ignoriert · 28
- fehlgeschlagen · 0
- ungeprüft · 0

Fehlschläge: keine.

Der Festport-Vortest belegte Testprozess und Serverkind. Alle 794 protokollierten Bindungen der Suite lagen auf Loopback in 25100–25119. Für die installierten Produktproben liegen separate Listener-Belege vor. Am Ende war der Tag-Checkout sauber. Die Abschlussprüfung fand keinen Listener im Bereich und keinen Prozess dieses Laufs.
