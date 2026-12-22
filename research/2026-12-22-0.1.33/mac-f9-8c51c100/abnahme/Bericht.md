# Mac-Abnahme 0.1.33 – F9

Auf dem privaten frischen Checkout von dev-0.1.33, Commit 8c51c100957020222b35518060670c26a32b8d8a, bestanden alle fünf Fälle geteilter Quelldateien. Gegen 76b38d8fcd38876a4540ee03d2fea84e87ec0c79 ändern sich src/main.rs und tests/acceptance.rs (+22/−15). Der Rang berücksichtigt den Namen in der passenden Zieltabelle. Der Diff liegt bei.

| Binärziele im Manifest | Besonderheit | Cargo (Exit 0) | HTTP (200) |
| --- | --- | --- | --- |
| second, first | Paket twice | second | second |
| first, second | Paket twice | first | first |
| second, first | Bibliothek am selben Quellpfad | second | twice |
| first, second | Paket heißt second | first | first |
| first, second | vorangestelltes Beispiel heißt second | first | first |

Alle fünf Manifeste enthalten auch den Beschreibungstext „name = second“. Der separat mit --nocapture ausgeführte Zielarten-Test protokolliert jeden tatsächlich durchlaufenen Fall. Er zählt im Inventar einmal. Der Vergleich gilt für den HTTP-Modus des Originaltests.

## Suite

cargo test --locked -- --show-output, Exit 1. 433 eindeutige Originaltests. 303 bestanden; 1 fehlgeschlagen; 90 ganz ausgelassen; 29 ignoriert; 10 teilweise ausgelassen. Fehlgeschlagen: documents_and_installer_stay_in_step. Details unter raw/ und die Positionen der CHANGELOG-Platzhalter unter platzhalter.

Die Skipdateien unter skips/ sind die Originalmeldungen. Meldungen je Art: case-folding 1, compiler-redirect 10, device-files 1, fifo 18, fs-links 7, fs-race 10, guest-network 1, isolation-probe 41, limit-memory 2, limit-time 3, native-hooks 1, platform-proc 3, process-control 5. Die Suite lief seriell nach libtest-Inventar, mit den in methode/suite.py angegebenen dokumentierten Gates. Die mit Darwin-ignore oder Gate ausgeschlossenen Zweige sind offen. Unter tests änderte sich gegenüber der Vorprüfung nur der Zielarten-Test. Die Pfadratezweige am Ende von acceptance.rs liegen hinter isolation-probe, die externen Compiler-Leseproben hinter Darwin-ignore. 

## Umgebung und Grenzen

macOS 27.3 arm64, nightly-2026-11-14, natürliches aarch64-apple-darwin. Der unveränderte Checkout und die instrumentierte private Prüfkopie sind getrennt. pruefkopie.patch dokumentiert die drei eingeschränkten Bindestellen, die private APFS-Kopie der Testbibliothek, den Festporttest und die Ausgabe der fünf Fälle. Der native Cargo-Vortest lieferte exakt „reference darwin“ und Exit 17. Testprozess 5426 band 29038, Serverkind 5436 band 29039. 816 erfolgreiche Bindungen im Rust-Protokoll und 816 erfolgreiche Bindungen im Systemprotokoll innerhalb des zugewiesenen Bereichs. Alle 20 Ports zum Abschluss gleichzeitig frei. Kein Commit.

Frühere manuelle Ergebnisse sind übernommen. F2 mit und ohne API auf 76b38d8f gehört zum Teamarchiv 01a29f3d-06ff-767a-a51b-9f4f6894933a. F1 auf 14ccb560 gehört zum Teamarchiv 01a29f2d-aa1d-773a-8211-ffcfa2179a0d. Dieser Lauf enthält ausschließlich die angeforderten automatisierten Prüfungen.
