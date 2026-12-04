# Erster Start mit Rusterpret 0.1.12 von crates.io

Mac17,6 mit Apple M5 Max, macOS 27.0.1 (26A434). Der öffentliche Installer war bytegleich mit dem Tag v0.1.12, Installation in ein privates Präfix. Codex CLI 0.172.0 und Claude Code 2.1.336 liefen mit ihren interaktiven Oberflächen und dem unveränderten Prompt. Die MCP-Konfiguration enthielt nur den Befehl und seine Argumente. Der Mitschneider übersetzte den gedruckten Port 0 beim Serverstart in den zugeteilten Port 29480. Beide Clients erfuhren die tatsächliche Adresse vom Server.

| Client und Lauf | Prompt nach Start | initialize-Rundlauf | 11 Werkzeuge nach Start |
|---|---:|---:|---:|
| Codex kalt | 0,66 s | 14,885 s | 18,125 s |
| Claude kalt | 1,40 s | 13,764 s | 17,827 s |
| Codex mit 15-s-Schranke | 2,27 s | 15,006 s | 17,078 s |
| Claude mit 15-s-Schranke | 0,70 s | 12,034 s | 15,329 s |
| Codex warm | 2,31 s | 0,016 s | 2,201 s |
| Claude warm | 0,65 s | server/discover in 0,017 s | 0,328 s |

Alle sechs Läufe kamen im ersten Benutzerturn von 500 mit E0308 zu 200 mit Total: 42. Nach jedem Lauf lag ready im Cache. Die Clients erhielten die Werkzeuge bei den frühen Prompts erst während desselben Turns. Die warmen Kontrollen nutzten die bereits vorbereiteten Caches. Darin fanden zwischen Kaltstart und Kontrolle zusätzlich Modellstarts statt. Alle Clients wurden für den Test nach der Beobachtung vom Tester beendet.

Beide Kaltstarts dauerten auf diesem Mac über 10 s. Codex zeigte „Starting MCP servers“, lief schon im Projektordner durch pwd, rg --files und ls und fragte MCP-Ressourcen und Vorlagen ab. Dafür erschien keine Rückfrage. Er fragte im Kaltstart vor beiden write-Aufrufen: „Allow the rusterpret MCP server to run tool "write"?“ Beide Male wurde „Allow“ für diesen Aufruf gewählt. Für get erschien keine Frage. Claude lief mit der bereits eingestellten automatischen Freigabe und zeigte eine laufende Modellantwort, anschließend die Werkzeuge. Die Messung belegt den Zeitpunkt der Werkzeugliste und spätere wirkliche Aufrufe, der private Modellkontext wurde nicht ausgelesen.

Bei der gemeinsamen Schranke gingen Nachrichten des Clients sofort an den Server. Jede Antwort wartete bis 15 s nach der ersten Nachricht. Codex schickte davor nur initialize. Claude schickte server/discover und etwa 2,97 s später initialize. Die zurückgehaltenen Antworten kamen in Serverreihenfolge an. Claude wählte im Schrankenlauf run für die zwei Seitenaufrufe. Das ist ein Zeitmodell auf dem Mac.

Zusätzlich liegen die alten Vergleichsversuche mit einer Verzögerung nur für initialize bei. Bei warmem Claude ging keine solche Nachricht ein, die Verzögerung hatte dort keine Wirkung. Bei einem separaten, ungewerteten Start bestätigte der Terminal-Tester versehentlich das Update von Codex. Der Standard auf dem gemeinsamen Mac wechselte von 0.172.0 auf 0.174.0. Für die Vergleichsläufe wurde anschließend die weiterhin installierte 0.172.0 über einen privaten Suchpfad verwendet. Ein weiterer ungewerteter Start verlor den Prompt beim Schließen des Update-Dialogs. Beim ersten Anlauf von Claude wurde eine Vertrauensfrage für das gesamte Besitzer-Repository abgebrochen, vor dem Start des MCP-Servers. Die gewerteten Claude-Läufe nutzten eigene leere Ordner.

Die JSON-Dateien enthalten relative Zeiten und unveränderte Protokollmerkmale. Die Terminalbelege sind Auszüge ohne Konto- und Statuszeilen.
