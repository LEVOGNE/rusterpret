# Mac-Nachtest des Rusterpret Playground

Die lokale Besucherstufe auf Commit `fba5524360ffff02852bf218854e7f827691cd29` ist für Chromium unter macOS abgenommen. Die 19 Prüfungen des Hauptlaufs und die beiden separaten Verlaufstests bestanden.

## Zur Laufzeit belegt

Der unveränderte Commit wurde mit `cargo build --release` auf macOS 27.0.1 (26A434), arm64, Mac17,6 gebaut. Chromium 158.0.8127.108 lief mit einer Fensterfläche von 1376 × 900. Der Hauptlauf verwendete die Loopback-Ports 29484 und 29485, die beiden Verlaufstests 29486/29487 und 29488/29489. Jeder Server hatte einen eigenen temporären Sitzungsordner. Die drei Server nutzten denselben eigens für diesen Commit angelegten Rusterpret-Cache.

| Prüffall | Beobachtung |
| --- | --- |
| Reset und Bedienung | Nach „Reset“ und Bestätigung waren die Beispielquelle und drei offene Vorgänge wieder da. 1,2 Sekunden nach Schließen des Dialogs zeigte der Editor „Ready“. Sowohl das iframe-Attribut als auch die URL des tatsächlich geladenen Dokuments gehörten zur neuen Sitzung. Ein Klick auf „Erledigt“ setzte A-102 auf erledigt. A-101 und A-103 blieben offen. Das Formular antwortete mit 303 und die neue Vorschau mit 200. |
| Leerlauf und Speichern | In einem eigenen Tab wurde A-102 erledigt und die Knopfbeschriftung im Editor ungespeichert geändert. Nach 26,5 Sekunden ohne Anfrage bei einer Leerlaufgrenze von 25 Sekunden antworteten das alte Token mit 401 und die alte Vorschau mit 404. Cmd+S speicherte „Nach Pause“ in einer neuen Sitzung. Die Liste war wieder frisch. Der sichtbare Hinweis erklärte, was mit den alten Daten geschehen war. |
| Einmal Zurück nach Leerlauf | In einem weiteren Tab und Serverlauf mit einer Leerlaufgrenze von 8 Sekunden wurde nach 9,5 Sekunden gespeichert. Vor und nach einmal Browser-Zurück stand im Editor „Saved“. Das geladene Dokument blieb die Ersatzsitzung. Alle drei Knöpfe zeigten „Nach Pause“. Beim Zurückgehen wurde keine Vorschau erneut abgerufen. |
| Ganzer Verlauf nach Formularklick und Reset | Ein neuer Tab besuchte zuerst eine bekannte Seite und dann den Playground. „Erledigt“ für A-101 erhöhte den Chromium-Verlaufsindex von 2 auf 3. Nach Reset stand der Index weiter auf 3 und die frische Liste war sichtbar. Drei native Browser-Zurück-Schritte erreichten Index 0. Bei Index 2 war weiterhin die neue Vorschau mit drei offenen Vorgängen sichtbar, bei 1 die vorherige Seite und bei 0 der leere Tab. Kein Schritt forderte die alte Vorschau an oder zeigte ihr Dokument. |

Die restlichen Prüfungen bestätigten Bearbeiten, Einrücken mit Tab, Speichern mit Cmd+S, die sichtbare Compilerdiagnose E0308 in index.rs:110:21 und die wiederhergestellte Seite nach der Korrektur. Das Umbenennen der Buttons erhielt den Formularzustand auch beim Neuladen. Ein zweiter Tab begann mit der ursprünglichen Quelle und frischen Daten. Abbrechen des Resetdialogs ließ die Sitzung bestehen. Lesezugriff, Host und Origin lieferten die erwarteten Statuscodes. Alle 14 vom Browser im Hauptlauf beobachteten Vorschauantworten trugen die Sandbox-Richtlinie. Die direkte Anfrage an die absichtlich abgelaufene Vorschau ergab ebenfalls 404 mit dieser Richtlinie.

## Im Code belegt

Preview.swap in src/playground/app.js ersetzt für jede Adresse und beim Wechsel zur Diagnose den iframe. Auf die neuen Vorschauframes übernimmt die Seite das sandbox-Attribut. Session::call in src/main.rs setzt den Zeitpunkt der letzten Benutzung nach der Antwort des Sitzungsprozesses. Die Browserläufe oben messen das beobachtete Ablaufverhalten. Das exakte Fristverhalten während einer langen laufenden Anfrage wurde nicht separat gemessen.

## Belege und Umfang

- hauptlauf/checks.json enthält die 19 Einzelprüfungen. In Prüfung 17 stehen die geladene Dokumentadresse, der Editorstatus, der Zustand vor und nach dem Formularklick sowie die Folge der Rahmennavigationen. Die Bilder 06 und 06b zeigen die frische und die anschließend bediente Vorschau.
- leerlauf-zurueck/ergebnis.json und die zwei Bilder belegen den Zustand unmittelbar vor und nach einem Zurück-Schritt.
- formular-reset-zurueck/history-steps.json enthält den tatsächlichen Chromium-Index und die vorhandenen Einträge bei jedem Schritt. navigation.json enthält die Navigationen, Anfragen, Weiterleitungen und HTTP-Status. result.json fasst den Verlauf zusammen.
- logs/ enthält den Commit, das Bauprotokoll und die drei Serverprotokolle. Lokale Verzeichnisse und Sitzungsschlüssel sind durch Platzhalter ersetzt. Die Bilder sind unverändert.

Der Block umfasst den lokalen Chromium-Besuchertest. Firefox, Safari, ein Browserlauf auf dem Tower sowie die MicroVM-Isolation bleiben offen. Die drei Mac-Prüfserver sind beendet.
