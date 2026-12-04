# Zurück im Browser nach Ablauf der Sitzung

Kandidat b2edcb23ec858c3cec896f646e62a8e3d329a8eb, macOS 27.0.1, Chromium 158.0.8127.108. Der zusätzliche Besuchertest schlägt fehl.

1. Im eigenen Tab zuerst eine Startseite und dann den Playground öffnen. In der Vorschau A-101 erledigen.
2. Im Editor den Knopftext in „Nach Pause“ ändern. Bei einer Leerlaufgrenze von 8 Sekunden 9,5 Sekunden ohne Anfrage warten.
3. Mit Cmd+S speichern. Die neue Vorschau zeigt drei offene Vorgänge mit „Nach Pause“. Der Hinweis erklärt, dass die alte Sitzung abgelaufen ist.
4. Einmal im Browser zurückgehen. Die App bleibt im Tab sichtbar. Das geladene Vorschau-Dokument wechselt jedoch auf den alten Schlüssel. Der Browser erhält HTTP 404 und zeigt „This preview has ended. Its session was reset or was not used for a while.“

Beide Bilder und ergebnis.json stammen aus demselben Lauf. Die Browser-Zurück-Funktion wurde über Playwright page.goBack im vorhandenen Chromium aufgerufen. Die Zuordnung „expired-preview“ und „replacement-preview“ stammt aus dem Vergleich der URL des geladenen iframe-Dokuments mit den beiden vom Server gelieferten Vorschauadressen; die Schlüssel selbst wurden nicht gespeichert. Die verbrauchten Sitzungen und der Prüfserver sind beendet.
