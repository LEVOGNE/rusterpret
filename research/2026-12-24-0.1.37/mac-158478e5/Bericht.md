# Mac-Nachlauf für dev-0.1.37

Geprüfter Commit `158478e53fde6acd7974c1da9b533e7e4699f515`. Vergleichsbasis `d0011709287c38c75880dd387d2e468f15ba0433`. Der private Checkout war vor und nach der Suite sauber. Die Produktquellen, Builddateien, Toolchain und alle Testdateien außer tests/acceptance.rs sind gleich. Dort betreffen die Änderungen genau drei Testfunktionen. Der zusätzliche Variablenname im dritten Fall steht hinter isolation-probe.

## F13 und PWD

Der Originaltest F13 prüfte Modus 0600 und den fest im Test definierten synthetischen Wert in der Datei des eigenen Servers. Er beendete sein Kind über dessen Prozesshandle. Beim Neustart lieferte GET / den Status 200. Die zuvor anhand der alten PID gefundenen Aufrufverzeichnisse einschließlich snapshot.toml waren entfernt.

Der reguläre Variablenkatalog ohne --api verglich PWD wörtlich mit dem übergebenen Verzeichnis. Der vollständige Originaltestlauf enthält einen erfolgreichen regulären Abschnitt und eine Skipzeile für den API-Abschnitt. Der Linktausch blieb über fs-links/fs-race abgeschaltet. Der Starter schreibt den ersten zutreffenden Grund. Die Änderungen an F13 und PWD wurden gezielt als einzelne libtest-Aufrufe innerhalb der Suite ausgeführt und einmal gezählt.

## F14 aus d0011709 übernommen

Die native Vergleichsmessung mit logischem PWD unter /var und über einen eigenen Alias ergab in beiden Lagen Cargo-Exit 0 und HTTP 200 mit demselben wörtlichen Pfad. Die Messdaten stehen in Vorbefunde-d0011709/f14.jsonl. Der Testkörper und die zugehörigen Eingaben sind laut Diff gleich.

## F12 aus d0011709 übernommen

Alle vier Kombinationen der relativen Pfade aus Projekt, Elternordner und Cargo-Home ergaben im Vorlauf Cargo-Exit 0 und HTTP 200 mit übereinstimmendem normalisiertem Inhalt. Die Vergleichsdaten stehen in Vorbefunde-d0011709/f12-native. Der Diff enthält keine Änderung an den relevanten Eingaben. Für F12 und F14 entfiel jeweils ein zusätzlicher Sonderlauf.

## Defensive Suite

cargo test --locked -- --show-output endete mit Exit 1. 491 eindeutige Integrationsfälle. {'voll': 328, 'fehlgeschlagen': 1, 'teilweise': 14, 'ausgelassen': 114, 'ignoriert': 34}. Die Unit-Binärdatei listete null Tests. Fehlgeschlagene Fälle: documents_and_installer_stay_in_step. Der Dokumententest bestand die Strukturprüfung sämtlicher Übersetzungen und scheiterte am Releaseplatzhalter in CHANGELOG.md, tests/acceptance.rs:10892. Eine getrennte Gegenprobe ersetzte ausschließlich in einer privaten Kopie je sechs Releaseplatzhalter im Original und in fünf Übersetzungen durch Pruefwert. Der Dokumententest bestand dort. Diese Gegenprobe zählt außerhalb des Inventars. Rohbelege enthalten die libtest-Ergebnisse pro Fall und die unveränderten Skipzeilen. Ignorierte Fälle stammen aus libtest --ignored --list. Die Liste der abgeschalteten Kategorien entspricht dem Vorlaufarchiv 01a2a60d-d01a-77f6-b44b-dffd0648d533.

## Ports

Privater portbegrenzender Starter auf macOS mit nightly-2026-11-14 und natürlichem Hostziel. Der Vorabtest belegte die Festports 25758 im Testprozess und 25759 im Serverkind. Der native Cargo-Probelauf lieferte probe abc und Exit 17. Alle 936 erfolgreichen protokollierten Bindungen lagen zwischen 25740 und 25759. Zum Abschluss waren alle 20 Ports auf beiden Loopback-Adressen frei.

Die beiden Cargo-Home-Include-Fälle hatten im Vorlauf zusätzliche freigegebene Einzelmessungen. In diesem Nachlauf greifen die Suite-Gates für beide Fälle. Das Inventar zählt sie als ausgelassen.
