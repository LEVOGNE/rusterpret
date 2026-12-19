# Mac-Abnahme für a07c2e6

Die Prozessprüfung schlägt mit dem macOS-Programm `/bin/sleep` fehl. Die beiden angeforderten Panic-Fälle stimmen zwischen nativem Rust, HTTP-API und MCP überein.

## Prüfstand

Der separate Checkout entspricht dem per Fetch bezogenen Zweig v0.1.23 auf a07c2e6ddb7e9607fc0cb9395a3742e6bfffaeaf. Cargo.toml trägt dort noch die Paketversion 0.1.22. Geprüft wurde auf macOS 27.3 arm64 mit nightly-2026-11-14 und rustc 5f4effd57. Cargo-Home, Buildziel, Laufzeitcache und temporäre Dateien lagen im Verzeichnis dieses Threads. Cargo erhielt weder ein Target-Argument noch eine Target-Umgebungsvariable. Einzelne Tests prüfen solche Einstellungen in ihren eigenen Kindprozessen. Der Checkout blieb sauber.

## Prozessprüfung

`the_processes_a_server_leaves_are_found_through_ps_as_through_proc` erwartet als einzigen Treffer die PID seines markierten `sleep 60`. Der erste Einzellauf meldete an tests/acceptance.rs:27441 die leere Trefferliste und erwartete PID 54442. Beim isolierten Wiederholungslauf ohne Portstarter blieb die Liste für PID 57812 leer.

Der tatsächliche Markerpfad beim ersten roten Einzeltest war `~/.az5-runner/tmp/40c2f5c48fde4a47a675fb57cf0b59b4/target/tmp/rusterpret-54397-orphan-ps/descendants-tmp`. Der Kontrolllauf ohne Portstarter verwendete denselben Pfad mit der Prozessnummer 57755. Die vollständig aufgelösten Pfade einschließlich Home-Verzeichnis enthalten kein Leerzeichen. Auch im Serienlauf war der vollständige Pfad mit Prozessnummer 94935 frei von Leerzeichen. pathcheck.json dokumentiert alle drei Pfade.

Die Gegenprobe begrenzte die Abfrage auf die PID eines eigenen Kindes. `ps -Eww` lieferte seine PID und den Exitcode 0. Für `/bin/sleep` fehlte die Markierung in der Ausgabe. Bei einem im Prüfverzeichnis kompilierten Rust-Kind war sie sichtbar, sowohl mit minimaler als auch mit geerbter Umgebung. Mit einem solchen lokalen Programm unter dem Namen `sleep` bestand der unveränderte Einzeltest. Er meldete ausdrücklich den entfallenen Vergleich mit /proc. Der Fehler liegt damit bei der Wahl der Kontroll-Fixture auf diesem Mac. Ein Produktfehler der Prozessbereinigung lässt sich daraus nicht ableiten.

`the_ground_the_tests_stand_on_is_shown_and_not_assumed` bestand. Die vollständige Einzelausgabe liegt unter seinem Testnamen. Symbolische Links, Hardlinks, der Austausch eines geöffneten Verzeichnisses und das Ziel ohne installierte Standardbibliothek wurden nachgewiesen. Die Prozessmarkierung des Systemprogramms blieb unsichtbar. Für diese Prüfung war mkfifo im privaten Suchpfad deaktiviert, damit die Fähigkeitssonde und nachgelagerte Tests keine FIFO erzeugen. Das Ergebnis zur FIFO beschreibt ausschließlich diese Prüfbedingung. Der im Quelltext auf Linux begrenzte Vollständigkeitsassert dieses Tests entfällt auf Darwin.

## Native Panics und Protokolle

Die Prüfbinaries importierten eine bytegleiche Kopie von tests/programs/errors.rs unter dem Dateinamen errors.rs. Beide Standardhook-Aufrufe endeten mit Code 101. Ein zweiter nativer Lauf erfasste Ort und Meldung separat im Panic-Hook. compare.py prüft die normalisierten Hook-Bytes und die kompletten Fehlerobjekte einschließlich Datentypen. Die kurze lokale Autorisierung ist im archivierten HTTP-Request redigiert.

| Eingabe | Kind | Meldung des nativen Hooks und des Fehlerobjekts | Ort |
| --- | --- | --- | --- |
| x=2 | overflow | attempt to add with overflow | errors.rs:35:14 |
| x=29 | index | end byte index 9 is out of bounds for string of length 3 | core/src/str/mod.rs:863:21 |

Bei x=2 stimmen der vollständige Dateiname, Zeile und Spalte bytegenau überein. Bei x=29 nennen der native Hook und der direkte HTTP-Seitenbody den absoluten Standardbibliothekspfad. Das strukturierte Objekt verwendet `<toolchain>/lib/rustlib/src/rust/library/core/src/str/mod.rs`. Nach Ersetzen ausschließlich des Sysroot-Präfixes stimmen die Pfade überein. Der native Standardhook enthält zusätzlich Threadname, Thread-ID und Backtrace-Hinweis. Der Seitenbody beginnt mit „rusterpret: runtime error in `run`: panicked at“.

Für beide Eingaben lieferten API-run, API-get und MCP-run über HTTP dasselbe vollständige error-Objekt. Der Transportstatus war 200, die Ausführung meldete 500. Der gewöhnliche Seitenaufruf antwortete mit HTTP 500, X-Rusterpret-Error runtime und X-Rusterpret-Error-Kind overflow beziehungsweise index. Beide Objekte nennen class runtime, function run und version 1. Bei x=2 enthält trace den Aufruf run an errors.rs:35:14. Bei x=29 enthält trace zuerst core::str::<impl str>::split_at ohne eigenen Ort und dann run an errors.rs:78:15. Beide melden truncated=false und omitted=0. Die Rohprotokolle unterscheiden den Panic-Ort vom Aufrufort.

## Testbestand und Belege

Der Harness meldete 291 ok, 1 fehlgeschlagen und 24 mit Ignore-Attribut. Weitere 52 Tests wurden bei der Quellsichtung ausgenommen. Damit ist jeder der 368 auf Darwin gelisteten Fälle genau einmal abgerechnet. Von den als ok gemeldeten Fällen beendeten 8 die Prüfung am vorgeschalteten FIFO-Gate vor der eigentlichen Assertion. Die effektiv ausgeführten bestandenen Testkörper ergeben deshalb 283. Weitere Plattformmeldungen zu ausgelassenen Teilprüfungen stehen mit Testnamen in Zweigskips.tsv. Die Attribute, die vorangestellten Gates und die zusätzlich ausgenommenen Fälle sind getrennt erfasst.

Die Baseline v0.1.22 auf 20153e5 hatte 362 gelistete Fälle, davon 299 bestanden, 0 fehlgeschlagen, 13 als ignoriert verbucht und 50 ausgenommen. Ihr Archiv ist über die SHA-256-Angabe des Projektberichts verifiziert. Die Auswahl der ausgeführten Testkörper hat sich durch die aktuelle Quellsichtung und die neuen Plattformprüfungen geändert.

Der direkte Seitenaufruf belegte die Header und den Body für beide Fälle. Das Fehlen von /proc betraf auch die Spitzenwertmessung eines Speichertests. Diese Teilprüfung wurde dreimal übersprungen.

Testliste.tsv enthält die verbindliche Einzelabrechnung. Ausnahmen.tsv nennt die Gründe je Fall. Rotfaelle.txt und die zugehörigen batch-Logs enthalten die Originaldiagnosen. Die Einzelprotokolle der Grund- und Prozessprüfung liegen zusätzlich bei. Der private Portstarter ist als C-Quelle enthalten. Auswertung.txt nennt alle zusammengezählten Bindungen. Der Protokollvergleich verwendete separat 127.0.0.1:26259. Zu Beginn und am Ende war der zugewiesene Bereich frei.

Für die nächste Freigabe schlage ich einen Kandidaten vor, dessen Prozessprüfung einen eigenen kompilierten Kindprozess als Kontrolle verwendet. Auf demselben Mac muss der Test beim markierten Kind genau eine PID finden und nach dessen Beendigung eine leere Liste melden.

Beginn und Ende in MEZ: Sat Dec 19 11:21:48 CET 2026 bis Sat Dec 19 11:34:58 CET 2026.
