# Rusterpret 0.1.28 · macOS-Abnahme vom 21. Dezember 2026

**Der Kandidat braucht eine Korrektur für Unix-Sockets.** Die Regression der neu übersetzten Crate besteht mit und ohne aktivierte Schnittstelle sowie im Workspace. Der Test vergleicht die Antworten nach den Änderungen mit nativem Cargo.

## Ergebnis

Das Originalinventar enthält 410 Tests. Lauf 1 hat 343 davon ohne gesetztes RUSTERPRET_TEST_SKIP aufgerufen. 340 Testkörper bestanden vollständig. Zwei bestanden im ausgeführten Umfang, ein Test schlug fehl. Weitere 28 sind im Original auf diesem Host als ignoriert markiert. 39 weitere Körper blieben aufgrund ihres Prüfablaufs bzw. der Portauflage offen. Ein ungefilterter Gesamtlauf ist damit nicht belegt. L1-Inventar.tsv enthält genau eine Zeile pro Originaltest. Einzelaufrufe und Gegenproben erhöhen die Zahl bestandener Körper nicht.

- Beim Einbinden einer eigenen FIFO antwortet der Server mit HTTP 501. Beim Einbinden eines eigenen Unix-Sockets antwortet er mit HTTP 500 statt 501. Das gilt mit und ohne Schnittstelle. macOS liefert beim Öffnen der Socket-Datei errno 102. Sources::special berücksichtigt nur 6 und 29. Der Befund und die Rohantworten stehen in Socketeinordnung.md und Socket-API.txt.
- Bei der Größenprüfung für Cargo-Dateien fehlen auf macOS drei Abfragen des Spitzenspeichers über /proc. Beim Test der Prozessüberwachung entfällt der Vergleich mit /proc. Die jeweiligen übrigen Assertions und die Kontrolle über ps liefen. Die beiden ursprünglichen Skipdateien stehen bytegetreu neben den Laufprotokollen.
- /usr/bin/mkfifo hat im privaten Temporärordner eine echte FIFO erzeugt. Auch der Capability-Test des Kandidaten bestätigt benannte Pipes. Von den acht historisch wegen des ersetzten mkfifo vollständig ausgelassenen Körpern liefen sieben erfolgreich. Der achte enthält zusätzlich Zugriffsversuche über die Grenze des Seitenordners. Die Einzelzuordnung steht in Fruehere-FIFO-Auslassungen.tsv.
- Der Test für die unbekannte Art kontrolliert, dass testctl.py bei fifo,bogus vor dem Start mit Status 2 endet. Eine separate Kontrolle mit process-control demonstriert den Unterschied zwischen Rückgabe und Ausführung. Libtest meldet ok nach der frühen Rückkehr, während die Original-Skipdatei den vollständigen Ausfall des Körpers festhält. Switches.counted ordnet ihn der richtigen Art zu. Diese Kontrolle zählt separat.
- Lauf 2 mit ausgeschalteten Arten entfällt. Der einzige Fehlschlag ist der Produktfehler im Socket-Zweig. Der Schalter fifo erfasst in diesem Test nur den FIFO-Zweig. Die beiden fehlenden /proc-Vergleiche protokolliert der Kandidat schon im ersten Lauf. Keine Art eines technischen Fehlschlags erfordert einen erneuten Gesamtlauf.
- Die geprüften README-, Installations-, Registrierungs- und Befehlsbeispiele bestanden. Der Changelog-Entwurf verspricht 501 auch für Sockets. Der Mac-Lauf widerlegt diese Aussage für den geprüften Stand. Das ist die Dokumentationsfolge des einen Produktfehlers.

## Prüfstand und Portbeleg

origin/dev-0.1.28 stand auf 8cb73fad9095c185d2d957ce16670e0fced43aab. Gegen ad494974dbd7a0140a29665f74753335f2c04d13 kam nur der Changelog-Entwurf hinzu. Der offizielle annotierte Tag v0.1.27 löst auf 355c0659d970a966fc71c56a12e8938f8b45efd7 auf. Der Kandidat nennt in Cargo weiterhin 0.1.27. Der native Vergleich der Crate-Regression genügte. Die Referenz diente zur Identifikation.

macOS 27.3 arm64, rustc nightly-2026-11-14 mit Compilercommit 5f4effd57950. pre.txt enthält die außerhalb der Checkouts ermittelten Werkzeugversionen. Cargo, Target, TMPDIR und Cache lagen im eigenen Threadverzeichnis. Live::CACHE der Tests verwendet den privaten Unterordner testtarget/tmp/cache. Der Originalcheckout blieb sauber. Es gab keinen Commit.

Der Kandidat fordert bei Servern sowie zwei Test-Hilfslistenern Port 0 an. Eine eigene durchgehende Zuweisung fehlt. Die private Prüfkopie verwendet die Bindepunkte des Team-Harness 01a29753-f9e4-7503-83e5-6f72e3b4e43f mit dem Bereich 26040 bis 26059. harness.diff zeigt alle Änderungen. Ein C-Interposer prüft tatsächliche Bindungen und protokolliert die vom Kernel bestätigten Ports. Der Festport-Preflight bestätigte vor den eigentlichen Tests den Testprozess 43554 auf 26058 und sein Serverkind 43555 auf 26059 in beiden Protokollen.

Original und Prüfkopie wurden mit cargo test --locked --no-run gebaut und separat inventarisiert. Die Prüfkopie hatte exakt einen zusätzlichen Test für die Festportkontrolle. Die ausführbare Libtest-Datei wurde direkt aus Python mit gesetzter DYLD_INSERT_LIBRARIES gestartet. Pro Namen lief genau ein Aufruf mit --exact und --show-output bzw. für gezielte Prüfungen --nocapture. Das Zeitlimit betrug acht Minuten pro Körper. Die Rohdateien L1/<Testname>.txt, L1/status.tsv und Einzelpruefungen.tsv belegen die Zuordnung. Die Archive enthalten die originale libtest-Ignore-Liste und die Ignore-Gründe aus der Kandidatenquelle. Die historischen acht Namen dienten erst nach Auswahl der Tests dem Vergleich.

**Nächste Freigabe erbeten:** Fehlerzuordnung für nichtblockierendes Öffnen von Unix-Sockets auf Darwin korrigieren und den vorhandenen Sonderdateitest mit beiden Schnittstellenmodi erneut abnehmen.

Beide Portprotokolle stimmen für alle 989 erfolgreichen Bindungen nach Prozess und Port überein. Belegt sind 26040, 26041, 26042, 26057, 26058 und 26059. Bei der Endkontrolle waren alle Ports frei und alle eigenen Testprozesse beendet.
