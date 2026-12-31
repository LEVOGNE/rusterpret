# macOS-Nachmessung von park_timeout und recv_timeout

Geprüfter Dev-Build `56ff4b5f3222a069a163f57802e8ac9f929adc7c` auf macOS 27.3 arm64 mit `nightly-2026-11-14`. Die Seiten warteten im Hauptstrang. Für `recv_timeout` blieb der Sender bis nach der Rückgabe am Leben. Die nativen Programme verwenden denselben Seitenquelltext mit einer kleinen main-Funktion. Die HTTP-Proben liefen nach Vorbereitung beider Seiten, der Server meldete `X-Rusterpret-Prepared: reused`. Die Clientgrenze lag bei 60 Sekunden.

| Probe | Native Ausgabe | Nativ außen | HTTP | X-Rusterpret-Error / Error-Kind | Ausgabe der Seite | HTTP außen |
|---|---|---:|---:|---|---|---:|
| Park 3 s | returned 3005 ms | 3267,963 ms | 200 | keine | returned 0 ms | 1,696 ms |
| Park 15 s | returned 15005 ms | 15010,761 ms | 200 | keine | returned 0 ms | 1,772 ms |
| Empfang 3 s | Err(Timeout) 3001 ms | 3318,126 ms | 200 | keine | Err(Timeout) 3000 ms | 3001,444 ms |
| Empfang 15 s | Err(Timeout) 15002 ms | 15009,928 ms | 500 | runtime / steps | step limit of 100000000 exceeded | 6732,088 ms |

Alle nativen Läufe endeten mit Exit 0. Die 15-Sekunden-Empfangsprobe konnte wegen der Schrittgrenze keine gemessene innere Dauer ausgeben.

Die CPU-Werte sind Zuwächse der kumulativen CPU-Zeit aus `ps` für den gestarteten Server und seine Kindprozesse während des HTTP-Fensters einschließlich je einer Stichprobe am Rand. Die 3-Sekunden-Empfangsprobe ergab 3,00 CPU-s in 3,001 s, 22 Stichproben während der Antwort. Die 15-Sekunden-Empfangsprobe ergab 6,62 CPU-s in 6,732 s, 46 Stichproben während der Antwort. Die Zuwächse liefen in beiden Fällen auf dem Serverprozess. Für die kurzen Park-Anfragen lag keine CPU-Stichprobe innerhalb des HTTP-Fensters.

Die Kontrollanfrage während der 15-Sekunden-Empfangsprobe begann etwa 286 ms nach der Hauptanfrage und lieferte HTTP 200 mit `42` in 2,349 ms, bevor die Hauptanfrage endete. Die erste Park-Kontrolle begann nach Abschluss der Hauptanfrage. In fünf Wiederholungen wurde die Kontrolle unmittelbar nach dem Senden der Park-Anfrage gestartet. Die Sendezeit der Kontrolle lag jeweils vor Eingang der vollständigen Park-Antwort. Die Kontrollen endeten jeweils zuerst mit HTTP 200 und `42` in 0,259–0,476 ms. Die Park-Seite lieferte in allen fünf Wiederholungen `returned 0 ms`.

Kein 60-Sekunden-Abbruch, kein Serverabsturz. Beide eigenen Server wurden nach ihren Läufen beendet. Der Port war frei, und der Kandidaten-Checkout blieb sauber.
