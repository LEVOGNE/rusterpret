# Rusterpret v0.1.33 auf macOS arm64

Tag-Commit und git.sha1 des Pakets stimmen überein: `1fd1771c3aa69c785805451f9b65f53a8129168b`. Installiert mit `cargo install rusterpret@0.1.33 --locked` in ein frisches Cargo-Home mit separatem Installationspräfix. Die CLI meldete `rusterpret 0.1.33`. Die Tests liefen auf macOS 27.3 mit Rust nightly-2026-11-14 und natürlichem Ziel aarch64-apple-darwin.

Der Produktcode unter src stimmt mit Kandidat 8c51c100 überein.

Im Paket `tag-check` lieferte das installierte Binary für alle drei angefragten Seiten HTTP 200. Der Body stimmte jeweils mit der Ausgabe von `module_path!()` unter `cargo run --locked --offline --bin …` überein.

| Quelldatei | Cargo-Binary | Antwort |
|---|---|---|
| `src/lib.rs` | `through` ruft die Bibliothek auf | `tag_check` |
| `src/main.rs` | `tag-check` | `tag_check` |
| `src/bin/x.rs` | `x` | `x` |

Nach Änderung von `src/main.rs` lieferte derselbe Serverprozess HTTP 200 mit `tag_check:edited`. Die neue native Ausgabe war bytegleich bis auf den von `println!` angehängten Zeilenumbruch. Das erste Prüfskript überschrieb den Modulnamen des HTTP-Clients durch eine Antwortvariable. Nach Umbenennung der Variable lief die vollständige Probe erneut. Beide Protokolle liegen bei.

## Suite

433 Originaltests aus `cargo test --locked --no-run`, mit `--list` und `--ignored --list` inventarisiert. Jeder aktive Name wurde in einem eigenen libtest-Prozess ausgeführt. Der Dokumententest am unveränderten Checkout war bestanden. Die übrigen aktiven Tests liefen an einer Kopie desselben Tag-Commits mit Portbegrenzung und privaten Bibliothekskopien. Das archivierte Diff hält diese Änderungen fest.

`RUSTERPRET_TEST_SKIP=fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race`. Das entspricht der Kandidatenprüfung auf 8c51c100. Dauerprüfungen liefen. Es wurden sämtliche Ergebnisse auf dem Tag neu erhoben. Native Cargo-Unterläufe wurden direkt von den Tests gestartet.

- bestanden · 304
- teilweise ausgelassen · 10
- ganz ausgelassen · 90
- ignoriert · 29
- fehlgeschlagen · 0
- ungeprüft · 0

Fehlschläge: keine.

Der Festport-Vortest belegte Testprozess und Serverkind. Alle 816 protokollierten Bindungen der Suite lagen auf Loopback in 25100–25119. Für die Probe am installierten Binary liegt ein eigener Listener-Beleg vor. Am Ende war der Tag-Checkout sauber. Die Abschlussprüfung fand keinen Listener im Bereich und keinen Prozess dieses Laufs.
