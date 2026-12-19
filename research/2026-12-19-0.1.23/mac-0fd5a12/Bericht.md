# Mac-Abnahme für 0fd5a12

Geprüft wurde der fest vorgegebene Commit 0fd5a12632baa2706241992f19cea8065a5663f1 in einer eigenen Arbeitskopie. Beim Abruf zeigte origin/v0.1.23 bereits auf den Nachfahren bdcfc51d1a8d2fef58e0e6d3a8eec01b2399273e. macOS 27.3 (26C62), arm64, Rust nightly-2026-11-14 mit rustc 1.102.0-nightly (5f4effd57) und Cargo 1.102.0-nightly (ede6cefea). Die beiden Schreibweisen Cargo-Home und cargo-home bezeichnen im temporären APFS-Prüfverzeichnis dieselbe Inode.

## Prozesskontrolle und Suite

Beide unveränderten Einzeltests bestanden. Der Negativkontrolltest erkannte die erwarteten Fehler seiner synthetischen Prozesslisten. Im beobachteten Wiederholungslauf blieben die eigenen sleep-Kinder 12056 und 12058 bei identischer Startzeit nach Ende ihrer Eltern-Shell 12040 unter PPID 1 sichtbar. Im aufgelösten Markerpfad kamen keine Leerzeichen vor. Auf Darwin entfiel der /proc-Vergleich.

Von 371 gelisteten Tests meldeten 300 Erfolg, davon 290 ohne gemeldete Auslassung und 10 mit Auslassung. Davon übersprangen 8 den gesamten Testkörper am FIFO-Eingang und 2 nur die plattformspezifische Teilprüfung. 25 Tests waren ignoriert, 46 gezielt ausgeschlossen, 0 fehlgeschlagen. Die separaten Prozessläufe zählen nicht doppelt. Status.tsv enthält jeden Namen, Auslassungen.tsv den jeweiligen Grund.

Die Suite lief seriell mit cargo test --locked -- --show-output --exact je zugelassenem Test, ohne Targetoverride. Der Portstarter begrenzte die Bindungen. Der lokale mkfifo-Starter meldete die Funktion für diesen Lauf als nicht verfügbar. Der gemischte Test für Fehler in Bibliotheken wurde ausgelassen. Zwei gewöhnliche Bibliotheksfälle wurden separat geprüft. Sämtliche Testergebnisse stammen vom festgelegten Commit.

## errors.rs im nativen Programm und über MCP

Die vier Kopien der eingecheckten Seitenquelle waren bytegleich. Das native Programm verwendete dieselbe Nightly samt neu gebauter Standardbibliothek und lief für jeden Wert in einem eigenen Prozess. API run, MCP run, API get und der jeweilige Journaleintrag lieferten identische Fehlerobjekte. Der direkte HTTP-Aufruf ergab jeweils 500.

| x | Art und Meldung | Vergleich |
|---|---|---|
| 39 | panic, Box&lt;dyn Any&gt; | Nativ und MCP melden errors.rs:101:15 für panic_any. Nativer Exit 101. |
| 43 | overflow, attempt to exponentiate with overflow | Beide melden core/src/num/mod.rs:437:5. Der vollständige Dateiname stimmt nach Auflösung von &lt;toolchain&gt; überein. Nativer Exit 101. |
| 36 | abort, the program aborted | Nativ SIGABRT ohne eigenen Ort für den Abort. Der native Hook hatte zuvor den abgefangenen Overflow auf errors.rs:18:5 ausgegeben. MCP nennt den Abortaufruf auf errors.rs:90:25. |

Beim separaten regulären Aufruf von panic_any in der Fixture melden der native Hook und API printed denselben Bibliotheksort src/lib.rs:14:5 und Box&lt;dyn Any&gt;. Das strukturierte MCP-Fehlerobjekt meldet panic und denselben Text, lässt das Ortsfeld aber aus. Der Trace enthält den Bibliotheksaufruf und die aufrufende Seite index.rs:1:44. Der HTTP-Body enthält die allgemeine Panic-Diagnose. Für die Ortstreue kommt es damit auf die Ausgabefläche an.

## Standarddiagnose mit synthetischem Cargo-Home

Der Server lief mit --api und dem synthetischen cargo-home. Die normale Cargo-Konfiguration verwies auf Cargo-Home/vendor. Die lokale Fixture indizierte eine Zweierliste an Position 2. Die Standarddiagnose meldete index out of bounds: the len is 2 but the index is 2. HTTP-Body, API run (Body, printed und location) und Journal (Text und Fehlerobjekt) verwendeten &lt;cargo-home&gt;/vendor/rusterpret-test-faulty-0.1.0/src/lib.rs:2:5. Die geprüften Felder enthielten kein absolutes synthetisches Cargo-Home-Präfix. mask/Ergebnis dokumentiert die Feldprüfungen.

## Playground und Prüfgrenze

Übernommen ist ausschließlich die lesende Playground-Sichtung vom Vorgänger a916e90 aus Teamarchiv 01a28e1a-f1a6-7681-b82c-fa9e631a14fb. Dort übergibt die Vorschau page.report an ein Diagnosefeld mit textContent. Browserdarstellung und D3-Umgehungs-Nachstellung blieben ungeprüft. Der Indexbefund gilt für die normale Standarddiagnose und die geprüften Felder.

781 erfolgreiche protokollierte Bindungen, Ports [28820, 28821, 28822]. Einzelprobe zusätzlich 28839.
Listener: keine
Produkt- oder Testprozesse: []

Ein zweiter Lauf bestätigte den Platzhalter auch bei Durchsicht der vollständigen API-run- und Journalantwort auf das synthetische Präfix.
