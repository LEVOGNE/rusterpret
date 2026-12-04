# Besuchertest des Rusterpret Playground auf dem Mac

**Ergebnis vom 4. Dezember 2026.** Auf Commit `b2edcb23ec858c3cec896f646e62a8e3d329a8eb` bestehen 18 von 19 Einzelprüfungen. Nach dem bestätigten Reset endet die sichtbare Vorschau auf HTTP 404. Damit bleibt die Abnahme von Stufe 1 offen.

## Zur Laufzeit belegt

Release-Build des unveränderten Zweigs auf macOS 27.0.1 (26A434), Mac17,6, arm64. Chromium 158.0.8127.108, Fensterinhalt 1376 × 900. Editor und Vorschau liefen auf den Loopback-Ports 29484 und 29485. Der Server erhielt einen eigenen zunächst leeren Rusterpret-Cache und einen eigenen temporären Sitzungsordner. Die Ergebnisse stammen von echten Browseraktionen und HTTP-Antworten.

| Besucherschritt | Beobachtung |
| --- | --- |
| Öffnen | Links stand die editierbare index.rs, rechts die Vorgangsliste auf der zweiten Origin. A-101, A-102 und A-103 waren offen. |
| Bearbeiten | Tab fügte vier Leerzeichen ein. Cmd+S speicherte den Typfehler. Rechts zeigte der Compiler E0308 in index.rs:109:21, erwartet u16, gefunden &str. Nach Korrektur von "303" auf 303 und einem Klick auf Save erschien die Liste wieder. |
| Zustand und Reload | A-101 ließ sich per Formular erledigen. Nach Umbenennen von KNOPF auf „Abschließen“ blieb A-101 erledigt. A-102 und A-103 zeigten den neuen Knopftext. Ein Reload im selben Tab behielt Quelle, Zustände und Vorschau-Adresse. |
| Zweiter Besucher | Ein unabhängig geöffneter zweiter Tab desselben Browserprofils erhielt einen eigenen Schlüssel und eine eigene Session. Alle drei Einträge waren offen, alle drei Knöpfe hießen „Erledigt“. |
| Reset | Abbrechen ließ Code und Zustand bestehen. Bestätigen stellte die Beispielquelle und die frische Liste her. Mit dem alten Token ergab Lesen 401, die alte Vorschau ergab 404. Nach Schließen des Dialogs zeigte der Browser wieder die abgelaufene Vorschau. |
| Leerlauf | In einem unabhängigen Tab war A-102 erledigt. Nach 26,5 s ohne Anfrage bei einer Grenze von 25 s ergaben altes Token und Vorschau 401 bzw. 404. Cmd+S öffnete eine neue Sitzung mit dem noch ungespeicherten Knopftext „Nach Pause“. Alle drei Vorgänge waren wieder offen. Der Hinweis erklärte die neue Sitzung und den Verlust des alten Datenstands. |

## Reset im Vordergrund

Die bestätigte neue Sitzung antwortete zunächst mit HTTP 200 für die Vorschau. Nach dem Schließen des Dialogs wechselte das geladene iframe-Dokument von der neuen URL auf die alte. Es antwortete mit HTTP 404. Der Editor meldete weiterhin „Ready“. Im DOM zeigte das src-Attribut des iframe weiterhin auf die neue Vorschau. Rechts las der Besucher „This preview has ended. Its session was reset or was not used for a while.“ Das Bildschirmfoto 06 und der Eintrag „After the dialog closes …“ in checks.json halten diesen Endzustand fest. Die ersten beiden Durchläufe stoppten beim anschließenden Versuch, im zurückgesetzten Fenster einen weiteren Vorgang zu erledigen. Der vollständige dritte Durchlauf kontrollierte die tatsächliche Dokumentadresse und prüfte den Leerlauf in einem unabhängigen Tab.

Für die Nachprüfung den ersten Vorgang erledigen, die Buttonbeschriftung im Editor ändern und speichern, neu laden und Reset bestätigen. Nach Schließen des Dialogs warten, bis der iframe-Navigationsvorgang beendet ist. Die drei offenen Vorgänge müssen weiter sichtbar sein und das Formular muss wieder bedienbar sein.

## Schnittstelle und Browser

Eine reguläre Leseanfrage mit Sitzungstoken ergab 200, ohne Token 401. Mit einer fremden Origin beziehungsweise einem unbekannten Host ergab dieselbe Abfrage jeweils 403. Die Vorschau-Adresse auf dem App-Port und die App-Startseite auf dem Vorschau-Port ergaben jeweils 404. Die 13 im Browser beobachteten Vorschau-Antworten einschließlich der Formularweiterleitungen (303) und der abgelaufenen Vorschau (404) enthielten die Content-Security-Policy mit sandbox. requests.json dokumentiert die Header-Ausschnitte. Browser- und Serverprotokolle ersetzen Sitzungsschlüssel durch Platzhalter.

## Im Code belegt und offen

In src/playground/app.js löst Modal.confirm das Bestätigungsversprechen vor Ende von close() auf. Beim Schließen gibt Modal.closeNow den BackGesture-Eintrag frei. BackGesture.sync ruft history.back() auf. App.reset lädt inzwischen die neue Vorschau. Diese Reihenfolge passt zum beobachteten Rücksprung. Der konkrete Auslöser muss mit der Korrektur überprüft werden.

Die geprüfte Fassung startet je Sitzung einen lokalen Prozess desselben Nutzers (src/main.rs, Border::Local) und legt die Arbeitsordner im temporären Verzeichnis an. Der Lauf belegt die Trennung der sichtbaren Sitzungsdaten und die genannten HTTP-Prüfungen. MicroVM-Isolation, ein erzwungenes RAM-Dateisystem, harte Ressourcenlimits und öffentlicher Betrieb sind offen. Eine Nachprüfung des Resets braucht den Korrekturcommit.

Die Bilder 01 bis 07, checks.json und requests.json stammen aus dem vollständigen dritten Durchlauf. Das bereinigte Serverlog umfasst alle drei Durchläufe. Die Sitzungen sind beendet, der lokale Server wurde nach der Prüfung gestoppt.
