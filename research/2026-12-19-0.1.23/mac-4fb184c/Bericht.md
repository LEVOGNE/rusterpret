# macOS-Abnahme für 4fb184c

**Die Abnahme ist fehlgeschlagen.** Der unveränderte Prozess-Test findet seinen eigenen Testhelfer über PID und Eltern-PID. An der folgenden Prüfung des TMPDIR-Markers für das Systemprogramm sleep scheitert er reproduzierbar auf diesem Mac. Die unmarkierten Kinder waren über Eltern-PID, Prozessgruppe und Startzeit vor und nach Ende ihrer Shell eindeutig identifizierbar.

Geprüfter Branch ist origin/v0.1.23 auf Commit `4fb184c7a06bc41810b42994269f15650b00f7be`. Das Paketmanifest trägt Version 0.1.22. Die Umgebung war macOS 27.3 auf arm64 mit nightly-2026-11-14 und rustc 1.102.0-nightly. Den Compiler-Commit und die Cargo-Version enthält Stand.txt.

## Umfang und Ergebnis

| Status | Direkt auf 4fb184c | Beleg von acdd58b | Inventar ohne Testlauf | Gesamt |
| --- | ---: | ---: | ---: | ---: |
| Bestanden | 10 | 280 | 0 | 290 |
| ok mit Auslassung | 9 | 0 | 0 | 9 |
| Fehlgeschlagen | 1 | 0 | 0 | 1 |
| Per Attribut ignoriert | 0 | 0 | 25 | 25 |
| Zusätzlich ausgeschlossen | 0 | 0 | 45 | 45 |
| Gesamt | 20 | 280 | 70 | 370 |

Zwischen den Ständen änderten sich ausschließlich CONTRIBUTING.md und tests/acceptance.rs. Produktcode, Cargo-Dateien, Toolchain und die beiden Inventare der gelisteten und ignorierten Tests stimmen überein. Deshalb wurden die 280 unveränderten erfolgreichen Prüfungen aus dem unmittelbar vorangegangenen Lauf übernommen. Dazu gehören die Transportvergleiche API, MCP/HTTP und MCP/stdio sowie der native Fehlerkatalog. Testliste.tsv nennt für jeden Test den Belegstand. Neu liefen die betroffenen zulässigen Prozess-, Fähigkeits- und Auslassungsprüfungen sowie fünf zusätzlich zugelassene Funktionsprüfungen zu Hostnamen und Compilerdiagnostik. Die einzelnen Tests liefen seriell mit `cargo test --locked -- --show-output --test-threads=1 --exact …` auf dem Hostziel. Cargo-Zielordner und Teststarter sind isoliert. Es wurde kein Compilerziel vorgegeben.

## Auslassungen

Die **11 neuen Meldungen gehören zu neun Tests**. Acht Tests kehrten am FIFO-Eingangsgate zurück. Der mkfifo-Teststarter war bewusst deaktiviert. Drei weitere Meldungen kommen von einem Test für große Cargo-Dateien. Seine funktionalen Prüfungen liefen, die drei Messungen des Spitzenspeichers über /proc entfielen. Auslassungen.tsv ordnet jede Meldung einem Test, seiner PID, der Originaldatei und deren Zeile zu. Die PID-Dateien unter Skips enthalten ausschließlich die gewerteten Testprozesse. Bei PID 50412 wurde die Umgebungsvariable weggelassen, damit der neue Standardpfad tatsächlich geprüft wird. Die Datei skipped-50412.txt wurde vom Test selbst angelegt. Bei den übrigen Testprozessen erhielt RUSTERPRET_TEST_SKIPS einen frischen PID-spezifischen Pfad. Leere Dateien der Inventur und der Unit-Testprozesse sowie der separate Kontrolllauf liegen in eigenen Ordnern.

## Prozessbelege

- **Originaltest, Test-00.log.** Der eigene Kontrollhelfer hatte PID 49471 unter Testprozess 49463. Das Systemprogramm sleep 60 hatte PID 49490, PPID 49463 und PGID 49460. Beide waren in der gruppenbeschränkten Ausgabe von ps sichtbar. In tests/acceptance.rs, Zeile 27627, erwartete die Markerprüfung PID 49490 und erhielt eine leere Liste. Der nachfolgende Eltern-Kind-Teil wurde in diesem Lauf nicht erreicht.
- **Unveränderter Test mit Ersatz für markiertes sleep 60.** Nur der Aufruf mit Argument 60 verwendete ein lokal kompiliertes Warteprogramm. Die beiden unmarkierten Aufrufe führten /bin/sleep aus. Der Test beobachtete PID 50316 und 50318 zuerst unter Shell 50312, nach deren Ende unter PPID 1. PGID 50236 und Startzeit blieben gleich. Er bestand mit einer getrennt erfassten Auslassung für /proc. In der Gesamtinventur bleibt der Originaltest fehlgeschlagen.
- **Unabhängige Systemkontrolle.** Eine eigene /bin/sh mit minimaler Umgebung startete zwei kurzlebige /bin/sleep ohne Marker. PID 53950 und 53951 wurden vor Ende der Shell mit PPID 53949 und danach mit PPID 1 beobachtet. Beide behielten PGID 53946 und dieselbe Startzeit und endeten regulär. Die Abfragen erfassten ausschließlich die bekannten PIDs. Die Rohdaten stehen in Kontrolle/Systemkinder.txt.
- **Cargo- und Worker-Fälle.** Sechs der sieben namentlich angeforderten Cargo-Fälle kehrten am FIFO-Gate vor Serverstart zurück. Der siebte Fall paths_in_a_configuration… ist auf macOS per Attribut ignoriert. In diesen Fällen wurde weder der erwartete Cargo-Unterprozess noch der erwartete Worker beobachtet. Prozessfaelle.tsv ordnet jedem Fall die erwartete Programmart und den konkreten Befund zu. Die Quelländerung vergleicht PID und Startzeit, prüft die beobachtete Befehlszeile in Orphan::met und setzt im Beobachter eine Wartezeit von 25 ms. Die Wirksamkeit von Orphan::met in diesen sieben Fällen bleibt offen.

## Endkontrolle und nächster Schritt

Alle 101 erfolgreichen Bindungen auf dem gewerteten Stand lagen auf Loopback-Port 21600 bis 21602. Alle 20 zugewiesenen Ports waren am Ende wieder für einen Listener verfügbar. Der isolierte Git-Checkout war sauber. Der Prozessstarter beschränkte ps auf die private Prozessgruppe des jeweiligen Cargo-Aufrufs. Prozesssicht.bereinigt.tsv enthält die eindeutigen relevanten Beobachtungen aus dem Rohprotokoll. Die Bereinigung entfernt die darin mit aufgeführten eigenen awk-Prozesse.

Zur Freigabe durch Rusterpret vorgeschlagen ist eine Änderung allein am Darwin-Test. Der mit TMPDIR markierte Helfer sollte als eigenes Testprogramm gestartet werden. Das Erfolgskriterium ist ein bestandener regulärer ps-Test auf dem neuen Commit einschließlich beider unmarkierter Systemkinder vor und nach Ende der Eltern-Shell.

Das Vergleichsarchiv macOS-acdd58b-Vergleich.tar.gz liegt separat in der Teambibliothek unter Rusterpret/0.1.23. Team-ID `01a28df3-ca72-7588-830a-17204c72b277`, 221647 Bytes, SHA-256 `ce8bf58fb60403d898445dc11f32730b27d6707f2e580eb673b5065b53b8523a`.
