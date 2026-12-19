# Mac-Abnahme für den Kandidaten a916e90

Geprüft wurde a916e90a37611f21182a56bae4b70245fe6307b2 auf macOS 27.3 (26C62), arm64. Das Paket im Kandidaten meldet 0.1.22. Rust nightly-2026-11-14, rustc 1.102.0-nightly (5f4effd579500175af844241eb179e756190f1e7), Cargo 1.102.0-nightly (ede6cefea). Der Quellstand stammt aus git archive. Kein Commit und keine Produktänderungen.

## Prozesskontrolle

Beide unveränderten Einzeltests bestanden. Der markierte Helfer war die Testbinärdatei. Im beobachteten Wiederholungslauf blieben sleep 61 und sleep 62 (59242 und 59243) bei identischer Startzeit nach Ende der Eltern-Shell 59226 unter PPID 1 sichtbar. Beide wurden vom Test beendet. Der Vergleich mit /proc entfiel auf Darwin. Der neue Kontrolltest erkannte die erwarteten Fehler seiner synthetischen Prozesslisten. Seine abgefangenen Panics gehören zur erfolgreichen Kontrolle.

## Rust-Fehler

Die eingecheckte Quelle liegt unter tests/programs/errors.rs. Native Cargo-Anwendung und Interpreter erhielten byteidentische Kopien. Für die native Anwendung wurde std für aarch64-apple-darwin aus denselben gepinnten rust-src-Quellen gebaut. Beide Panics lieferten nativ Exit 101. Der native Abort lief mit 180 Sekunden Zeitlimit, eigener Prozessgruppe und Core-Limit null und endete durch SIGABRT. Das Fehlerobjekt stimmte zwischen API-run, MCP-run, API-get und Serverjournal überein. Direkte GETs lieferten HTTP 500 und text/plain.

| x | Art und Meldung | Befund |
|---|---|---|
| 39 | panic, Box&lt;dyn Any&gt; | Nativ und interpretiert errors.rs:101:15. |
| 43 | overflow, attempt to exponentiate with overflow | Beide melden core/src/num/mod.rs:437:5. Der native Dateiname stimmt nach Auflösung des API-Platzhalters für die Toolchain überein. Im Interpreter-Trace steht zusätzlich der Aufruf errors.rs:105:15. |
| 36 | abort, the program aborted | Der native Hook meldet den vorher abgefangenen Overflow auf errors.rs:18:5. Für SIGABRT selbst liefert er keinen Ort. Das Fehlerobjekt verweist auf den Abortaufruf in run auf errors.rs:90:25. Weder Meldung noch Trace übernehmen den früheren Overflow. |

Im Playground reicht der gelesene Code page.report an Preview.report weiter und schreibt mit textContent in das Diagnosefeld. Die HTTP-Antworten und der Logvergleich decken die Auslieferung ab. Der Browserlauf und die sichtbare Darstellung im DOM bleiben offen. Es gab keine Browserautomation und keinen Skript-Payload.

## Testumfang

Cargo lief ohne Compilerziel und ohne Auswahl eines Testtargets mit --locked und --show-output. Jeder zugelassene Fall erhielt über --exact einen eigenen Prozess. Status.tsv erfasst jeden gelisteten Namen einschließlich ausgeschlossener und ignorierter Fälle. Die .skips-Dateien neben den Einzellogs protokollieren ganz oder teilweise ausgelassene Prüfungen. Der Starter begrenzte IP-Bindungen auf Loopback und die zugewiesenen Ports. Ein lokaler mkfifo-Starter meldete die Funktion als nicht verfügbar. Cargo- und Interpreter-Caches lagen innerhalb der temporären Umgebung. Aus früheren Prüfungen wurden die Testauswahl und Starter als Hilfsmittel verwendet. Sämtliche hier gewerteten Ergebnisse wurden am neuen Stand erhoben.

Von 371 gelisteten Tests meldeten 292 Erfolg ohne protokollierte Auslassung. Zehn weitere meldeten Erfolg mit Auslassung. Acht davon kehrten bereits bei der FIFO-Voraussetzung zurück. Beim Speichertest entfiel die Messung über /proc, beim Prozesstest nur der Vergleich über /proc. 25 Tests waren von der Suite als ignoriert markiert, 44 weitere wurden in diesem Block ausgeschlossen. Kein ausgeführter Test meldete einen Fehler. Die 302 grünen Harness-Ergebnisse umfassen die acht vollständig übersprungenen Testkörper.

Alle 786 erfolgreichen Bindungen des Portstarters lagen auf 25980 bis 25982. Die gesonderte HTTP/MCP-Probe nutzte 25999. Die Endkontrolle fand im zugewiesenen Bereich keinen TCP-Listener und keinen verbliebenen Produkt- oder Testprozess der temporären Umgebung.

Der Mac-Block ist im dokumentierten Umfang bestanden. Der separat beauftragte Browserlauf bleibt zur eigenständigen Bewertung offen.
