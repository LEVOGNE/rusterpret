# Mac-Abnahme für 0.1.37

Geprüfter Commit 3760904c82a205e905af4402b59a6674fea06070, privater Checkout, am Ende sauber. Git-Vergleich gegen 158478e5 für src und tests siehe Diffstat.txt. Geändert wurden Pfadnormalisierung, Lebenszyklus der Aufrufsperren, der Haltepunkt nach dem Entfernen des Snapshots und die Akzeptanztests. Die Prozessprüfung fand keinen aktiven Build oder Test des abgebrochenen Auftrags. Sämtliche Messergebnisse stammen vom neuen Stand.

## Ergebnisse

T2 bestand mit einer privaten Fixture. Nach dem Start des zweiten Servers blieben die gehaltene Sperre und der zugehörige Lauf erhalten. Die freie Sperre und ihr Lauf wurden entfernt. T3 bestand. Am Haltepunkt after-snapshot existierte mindestens ein Aufrufordner der Server-PID. In allen diesen Ordnern war snapshot.toml entfernt. Die anschließende Anfrage lieferte HTTP 200.

F16 blieb im Originaltest durch isolation-probe vollständig ausgeklammert. Der separate Vergleich mit regulären Dateien im bedienten Ordner über missing/../inward.toml lieferte ohne und mit API jeweils HTTP 200 und den Inhalt 1. Natives Cargo gab für dieselbe Fixture jeweils 1 zurück.

Der Originaltest für Fehlerorte der lokalen Bibliothek und der Registry verglich die ersten drei Fälle gegen natives Cargo. Der Schalter isolation-probe beendet ihn vor weiteren Zweigen, darunter dem regulären Fall relative. In einer eigenen Fixture bestand derselbe relative-Fall mit CARGO_HOME=../site/../cargo-home und dem erwarteten Registry-Ort unter <cargo-home>/vendor/. Alle Schalter blieben bei den Zusatzprüfungen gesetzt.

T1 blieb durch fs-race und der Linktausch durch fs-links ungeprüft. Beide Rücksprünge stehen vor der Fixture. Die Original-Skipzeilen zeigen den jeweils ersten wirksamen Schalter. Der Dokumententest erreichte nach dem Überschriftenvergleich den noch offenen Platzhalter in CHANGELOG.md.

## Suite und Ports

cargo test --locked -- --show-output mit der Schalterliste aus gates. 494 eindeutige Integrationsfälle, 330 vollständig bestanden, 14 teilweise bestanden, 115 ausgelassen, 34 ignoriert und 1 fehlgeschlagen. Der einzige Fehlschlag war documents_and_installer_stay_in_step. Cargo endete mit Exit 1. Inventar und 131 Original-Skipzeilen liegen bei. Außerhalb der Suite erfasste der Filter der Zusatzprüfung einmal zusätzlich den Sprachvergleich ordinary_rust_answers_like_native_rust. Er zählt im Inventar einmal. Der Unit-Teststarter listete null Fälle.

Vor der ersten dynamischen Bindung bestätigten Testelternprozess und Serverkind ihre Festports 23498 und 23499. Die native Cargo-Probe gab das Argument abc aus und reichte Exit 17 durch. 944 erfolgreiche protokollierte Bindungen lagen zwischen 23480 und 23499. Anschließend ließen sich alle 20 Ports auf beiden Loopback-Adressen binden.
