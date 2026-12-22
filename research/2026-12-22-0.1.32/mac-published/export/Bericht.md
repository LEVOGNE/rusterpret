# Rusterpret v0.1.32 auf macOS arm64

Tag-Commit und git.sha1 des Pakets stimmen überein: `dda578ce02f08645c424c8cf94e44d4d5d72e13d`. Installiert mit `cargo install rusterpret@0.1.32 --locked` in ein frisches Cargo-Home mit separatem Installationspräfix. Die CLI meldete `rusterpret 0.1.32`. Die Tests liefen auf macOS 27.3 mit Rust nightly-2026-11-14 und natürlichem Ziel aarch64-apple-darwin.

Der Produktcode unter src stimmt mit Kandidat d2a08c3c überein.

Zwei Prozesse am selben frischen Cache im gleichen Modus. Über beide Logs zusammen eine Vorbereitung und eine Wartezeile. Beide Prozesse lieferten HTTP 200 mit `42`. Nach Änderung lieferte der erste im selben Prozess HTTP 200 mit `43`. Im separaten Mischlauf mit und ohne API entstanden zwei Bibliotheksordner, davon einer mit Suffix `-placed`. Beide Prozesse antworteten 200, jeder bereitete seine Variante vor.

### Von einem eigenen Fremdprozess gehaltene Sperre

| Modus | TCP erreichbar ab Start | Startmeldung ab Start | HTTP-Anfrage nach Startmeldung |
|---|---:|---:|---:|
| Ohne API | 0.022 s | 3.071 s | 503 nach 3.057 s |
| Mit API | 0.021 s | 3.039 s | 503 nach 3.010 s |

Der zusätzliche API-Aufruf `run` lieferte nach 3.055 s außen HTTP 200 und im JSON Seitenstatus 503, Fehlerklasse compiler. Mit API enthielten Body und Fehlertext die allgemeine Meldung zur fehlgeschlagenen Vorbereitung. Die Wartefrist der gehaltenen Sperre stand im Betreiberlog. Ohne API war der konkrete Grund auch in der Antwort sichtbar. Das Betreiberlog enthielt unter der gehaltenen Sperre keine Vorbereitungsmeldung. Der erste Sperrlauf brach bei einem case-sensitiven HTTP-Headervergleich im Prüfstarter ab. Der Wiederholungslauf verglich Headernamen nach HTTP-Regeln unabhängig von Groß- und Kleinschreibung. Das Erstprotokoll liegt bei.

Nach der Freigabe wurde der jeweilige Originalprozess erneut angefragt. Beide kalten Vorbereitungen überschritten das kurze Limit. Je ein Hilfsserver mit längerem Limit füllte den Cache. Beide ursprünglichen Server lieferten danach ohne Neustart HTTP 200 mit `42`.

## Suite

432 Originaltests aus `cargo test --locked --no-run`, mit `--list` und `--ignored --list` inventarisiert. Jeder aktive Name wurde in einem eigenen libtest-Prozess ausgeführt. Der Dokumententest am unveränderten Checkout war bestanden. Die übrigen aktiven Tests liefen an einer Kopie desselben Tag-Commits mit Portbegrenzung und privaten Bibliothekskopien. Das archivierte Diff hält diese Änderungen fest.

`RUSTERPRET_TEST_SKIP=fifo,isolation-probe,guest-network,compiler-redirect,limit-memory,device-files,fs-links,case-folding,limit-time,process-control,native-hooks,fs-race`. Das entspricht der Kandidatenprüfung auf d2a08c3c. Dauerprüfungen liefen. Es wurden sämtliche Ergebnisse auf dem Tag neu erhoben. Native Cargo-Unterläufe wurden direkt von den Tests gestartet.

- bestanden · 303
- teilweise ausgelassen · 10
- ganz ausgelassen · 90
- ignoriert · 29
- fehlgeschlagen · 0
- ungeprüft · 0

Fehlschläge: keine.

Der Festport-Vortest belegte Testprozess und Serverkind. Alle 805 protokollierten Bindungen der Suite lagen auf Loopback in 25100–25119. Für die installierten Produktproben liegen separate Listener-Belege vor. Am Ende war der Tag-Checkout sauber. Die Abschlussprüfung fand keinen Listener im Bereich und keinen Prozess dieses Laufs.
