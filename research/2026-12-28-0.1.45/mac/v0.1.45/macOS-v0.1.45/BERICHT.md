# Rusterpret v0.1.45 auf macOS

**Bestanden.** 29. Dezember 2026, macOS 27.3 (26C62), arm64, `nightly-2026-11-14`.

## Herkunft

- Der offizielle annotierte Tag hat das Objekt `1b60528d0369876652f4631516294f9bf0c30eb9` und zeigt auf `619d0bfb985b97ae01794d15c80b8f0a00e2f1cd`. Das veröffentlichte Paket nennt denselben Commit in `.cargo_vcs_info.json`. Seine SHA-256 `86036c64b78471b810b4b8981f6450ea0df8b1e1fc589ec125b200a422286861` stimmt mit dem öffentlichen Crate-Index und allen drei Cargo-Downloads der Abschlussläufe überein.
- `src`, `tests`, `Cargo.toml` und `Cargo.lock` haben dieselben Git-Objekte wie `e27d2df0eac630728143d821eb93dc057a1a2036`. Der Diff war leer. Der private Checkout blieb am Release-Commit und laut `git status --porcelain` sauber.

## Installation

| Weg | Exit | Dauer | Versionsausgabe |
| --- | ---: | ---: | --- |
| Installer aus dem Tag | 0 | 25,205 s | rusterpret 0.1.45 |
| `cargo install --locked rusterpret --version 0.1.45` | 0 | 23,674 s | rusterpret 0.1.45 |
| README-Einzeiler | 0 | 25,068 s | rusterpret 0.1.45 |

Jeder Abschlusslauf nutzte ein frisches privates Home, eigenes Cargo-Home, eigenes `RUSTERPRET_CACHE` und eine private Kopie der vorhandenen Nightly-Toolchain. Die ersten zwei Wege nutzten je ein eigenes `--root`. Die Zeiten messen den Installationsbefehl nach dem Kopieren der Toolchain bis zum Prozessende. Der README-Befehl lief wörtlich wie am Tag. Die Skriptbytes am README-Downloadpfad stimmten unmittelbar vor und nach dem Lauf mit dem Tag-Skript überein. Zwischen den Durchgängen wechselte `main` von `619d0bfb` auf `ce09d602`. Die erste Wiederholung stoppte beim vorsorglichen Vergleich des Branch-Commits vor der Ausführung. Beim Abschlusslauf wurden die Bytes zusätzlich gegen das Skript am jeweils ermittelten Main-Commit geprüft. Das Archiv maskiert den Kontonamen in der Befehlsabschrift. Die SHA-256 der wörtlichen Befehlszeile einschließlich abschließendem Zeilenumbruch ist `7814547b32574757ee14790cdf5f2e3ddf4e5c2268b78449618ec79b4e2bd052`.

SHA-256 des mit `--locked` installierten Binarys im Abschlusslauf ist `3c465bb70a028a29b323b1c1d6380e6ef2551b18b103f3afe53b6f3e9ef471fe`. Die Laufzeitproben nutzten das Binary mit derselben SHA-256.

## Kaltstarts

Je Lauf neuer leerer Rusterpret-Cache, dieselbe Beispielseite, Zeit ab Prozessstart. Beide Antworten lieferten HTTP 200 mit `42`.

| Lauf | Adressausgabe | Vollständige Antwort | Vorherige Dateizugriffe |
| --- | ---: | ---: | --- |
| 1 | 12,143 s | 12,347 s | Die Paketinstallation hatte die Toolchain bereits gelesen. |
| 2 | 12,531 s | 12,740 s | Paketinstallation und Lauf 1 hatten die Toolchain bereits gelesen. |

Die Toolchain konnte in beiden Läufen bereits im macOS-Dateicache liegen. Der Systemcache wurde nicht geleert. Beide Messpaare liegen über der macOS-Referenzmessung für 0.1.44 von 7,872/8,015 s. Aus den Messungen mit unterschiedlichen Cache-Vorgeschichten lässt sich keine Versionsregression ableiten. Linux meldete für 0.1.45 zunächst 29,5 s gegenüber 17,3 s nach Schreiblast. Im Linux-Nachlauf lagen die Zeiten bei 14,9/14,7/14,7 s für 0.1.45 und 40,9/14,9/14,3 s für 0.1.44. Beim ersten der 0.1.44-Nachläufe wurde die Toolchain zuvor nicht gelesen. Die Linux-Zahlen stammen aus Rusterprets Übergabe.

## Crate-Proben

| Probe | Natives Cargo | Ohne API | Mit API |
| --- | --- | --- | --- |
| smallvec 1.13.2, `may_dangle` | Exit 0, 42 | 501 `unsupported` | 501 `unsupported` |
| smallvec 1.13.2, `specialization` | Exit 0, 42 | 501 `unsupported` | 501 `unsupported` |
| traitobject 0.1.0 | Exit 101, 3× `E0119` | 500 `diagnostic` | 500 `diagnostic` |

Die Originalarchive stammen von crates.io. Die Prüfsummen stimmen mit den Lockfiles überein. Nach den HTTP-Proben waren alle Archivdateien in den entpackten Crates bytegleich. Die vier HTTP-501-Antworten nennen `smallvec`. Das private Cargo-Home der traitobject-Probe trug denselben inerten SPECIAL-Satz als Ordnernamen wie im Versuch zu v0.1.44. Die Projekte stammen aus dem damaligen macOS-Bericht. Die HTTP-Proben verwendeten nur `127.0.0.1` auf zugewiesenen Ports. Auf 27880–27899 gab es am Ende keine Listener.

## Abweichungen und Umfang

Die drei Installationen wurden nach Korrektur des Namens der Cache-Variable in frischen privaten Verzeichnissen wiederholt. Schon beim ersten Durchgang lagen Homes und Cargo-Caches privat. Beim nativen smallvec-Vergleich wurde das erwartete Abschluss-Newline im Prüfstarter ergänzt. Beide Kaltstartmessungen blieben aus dem ersten Messpaar erhalten. Vollsuite, Dokumententest und Updatepfad von v0.1.44 waren außerhalb der fünf freigegebenen Schritte. Das Archiv maskiert private Pfade, Kontonamen und temporäre API-Tokens.
