# Rusterpret auf macOS · Prüfung von 50f6ad9

Die auf dem Mac lokal bereitgestellte Crate rusterpret-test-faulty 0.1.0 wurde hinter `--api` erfolgreich kompiliert. Der native Aufruf und beide HTTP-Aufrufe lieferten für 35 die Zahl 42. Auch die API-Operation run meldete Status 200 und Body 42.

Geprüft wurde 50f6ad9a4c992847d0df96cc8fe19ba9beec130b von origin/dev-0.1.24 auf macOS 27.3 (26C62), arm64, mit nightly-2026-11-14, rustc 1.102.0-nightly (5f4effd57), Cargo 1.102.0-nightly (ede6cefea). Das Binary dieses Entwicklungsstands meldet 0.1.23.

## Compiler und Cache

Die Probe nutzt eine lokale Verzeichnisquelle für eine Registry-Abhängigkeit, offline und mit eigenen Verzeichnissen für Cargo, den nativen Build und Rusterpret. Diese Form der Abhängigkeit durchläuft die Filterung für externe Crates. Der Wrapper unterscheidet Projektmitglieder und externe Crates in src/main.rs ab Zeile 11990. Vor der Metadatenübersetzung einer externen Crate mit aktivierter Schnittstelle ruft er in Zeile 12070 veil auf. Zeile 11976 leert die Umgebung. Die Positivliste ab Zeile 11821 erlaubt ausgewählte Cargo-Paketdaten. Manifestpfade werden als Platzhalter ergänzt. PATH und DYLD_* fehlen in der Positivliste. Dieser Befund stammt aus dem Quellcode. Die Laufzeitbelege stammen aus dem normalen Compilerlauf.

Der Rusterpret-Cache war leer. Das Serverprotokoll meldet einmal die vorbereitete Abhängigkeit. Das Metadatenartefakt librusterpret_test_faulty-….rmeta entstand im eigenen Cache. Die Antworten trugen nacheinander fresh und reused für Version 1. Die Dateilisten des Caches nach beiden Abrufen stimmen überein. Beim ersten, separat abgelegten Vorversuch löste CARGO_NET_OFFLINE am Server eine vorgelagerte Ablehnung aus. Für den gewerteten Lauf wurde die Option ausschließlich beim nativen Cargo-Aufruf als --offline gesetzt.

## Standarddiagnose

Der Zugriff auf Index 2 eines Arrays mit zwei Elementen lieferte HTTP 500. Das strukturierte API-Ergebnis meldete kind=index und als Ort `<cargo-home>/vendor/rusterpret-test-faulty-0.1.0/src/lib.rs:2:5`. Der Platzhalter erschien in HTTP, API, Journal und Serverprotokoll. Beide Schreibweisen des selbst angelegten Cargo-Home waren in diesen Ausgaben abwesend. Das CARGO_HOME des Servers nutzte /tmp, die lokale Cargo-Verzeichnisquelle /private/tmp. Beide Schreibweisen bezeichneten dasselbe neu angelegte Verzeichnis. Die Seite hat ausschließlich Zahlen verarbeitet.

## Suite

Die Testauswahl baut auf dem Vergleichsarchiv 01a28f2c-8784-773b-941d-4588c5d5501b auf. Cargo lief seriell mit --locked und --show-output sowie --exact je ausgewähltem Körper, ohne Zielvorgabe. Der Teststarter begrenzte seine Listener auf Loopback. Ein temporärer mkfifo-Ersatz verhinderte blockierende FIFOs. Der Home-Ordner der Tests war synthetisch. Ergebnisse.tsv führt alle gelisteten Tests mit Ergebnis oder Ausschlussgrund auf. Testgruppen.tsv zeigt die vier angefragten Namensgruppen. Skip-Zuordnung-final.tsv ordnet jede Meldung aus den unveränderten PID-Dateien dem Test zu. Die beiden am FIFO-Eingang endenden Zusatzläufe und die reguläre Negativdiagnose für eine mitgelieferte Textdatei stehen in Nachtrag.tsv. Jeder gelistete Test zählt einmal.

Auch die Projektbibliothek als Pfadabhängigkeit bestand ihren regulären Vergleich. Der Test ab tests/acceptance.rs:15907 prüfte die native Rückgabe vor und nach einer Funktionsänderung über die API und die beiden MCP-Zugänge. Für den Nachweis der geleerten Compilerumgebung ist die lokale Registry-Crate maßgeblich, da der Wrapper Projektmitglieder gesondert behandelt.

Von 381 gelisteten Tests bestanden 290 vollständig. Ein Test bestand mit ausgelassener Linux-Spitzenspeichermessung. Acht Testkörper endeten an ihrer FIFO-Voraussetzung. Null Tests schlugen fehl, 25 waren ignoriert und 57 zusätzlich ausgeschlossen. Die neun neuen PID-Skipdateien sind mit Zuordnung beigefügt. 774 erfolgreiche Bindungen im Teststarter lagen auf den Ports 20220 bis 20222. Bei der Endkontrolle waren alle Ports 20220 bis 20239 frei von TCP-Listenern.
