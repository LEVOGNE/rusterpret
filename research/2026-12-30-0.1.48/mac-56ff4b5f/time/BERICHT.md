# Mac-Prüfung der Zeitfunktionen für Rusterpret 0.1.48

Der geprüfte Kandidat `56ff4b5f3222a069a163f57802e8ac9f929adc7c` stammt aus `origin/wip-0.1.48-time`. Im Manifest steht 0.1.47. Der Lauf nutzte macOS 27.3 arm64 und `nightly-2026-11-14`.

`cargo test --locked -- --show-output` bestand im Dev-Profil. Der stabile Portstarter begrenzte IPv4-Listener auf 127.0.0.1 und Ports 21900–21919 und ließ private Unix-Sockets zu. Die Acceptance-Tests liefen in 73 seriellen Gruppen mit den bisherigen 15 expliziten Filtern und 18 abgeschalteten Testarten. Vier Unit-Tests und 543 Acceptance-Tests bestanden. Davon liefen 384 voll, 22 teilweise und 141 kehrten an einer Schranke zurück. 37 waren ignoriert, 15 ausgefiltert. Gegenüber dem gleich konfigurierten Mac-Block auf `c394852e` liefen drei zusätzliche Fälle voll und sechs zusätzliche Fälle kehrten an einer Schranke zurück.

Die sechs Zeitfälle in `time-gates.tsv` schrieben jeweils genau eine Zeile `platform-linux`. Im Quelltext steht bei jedem dieser sechs Fälle der Rücksprung vor dem eigentlichen Test. Schnittstelle und lokale Bibliothek bilden gemeinsam einen Test. Der sechste Test prüft unter Linux die Warteschlange des Playgrounds.

| Direkte Probe | macOS |
|---|---|
| Thread-Start mit join | 501 unsupported, Start eines Threads |
| cores.rs, available_parallelism | 501 unsupported, `libc::unix::sysconf` |
| naps.rs, sleep(0) | 200 `true 1` |
| naps.rs, sleep(30 ms) | 501 unsupported, `libc::unix::nanosleep` |

| Einzelprobe | Natives Rust, Exit 0 | Interpreter | HTTP-Dauer |
|---|---|---|---:|
| park_timeout(20 ms) | returned | 200 returned | 20,546 ms |
| recv_timeout(20 ms) bei offenem Sender | Err(Timeout) | 200 Err(Timeout) | 74,242 ms |
| Condvar::wait_timeout(20 ms) | 0 true | 501 unsupported, `pthread_cond_timedwait_relative_np` | 33,459 ms |
| Instant::now() zweimal | true | 200 true | 24,854 ms |
| SystemTime::now() | true | 200 true | 26,142 ms |

Die Instant-Probe prüfte Reihenfolge und ob sich der zweite Zeitpunkt aus dem ersten und der berechneten Differenz zusammensetzen lässt. Die SystemTime-Probe prüfte die Sekunden seit der Unix-Epoche gegen denselben beim Start erfassten Referenzwert mit 10 Sekunden Toleranz. Alle fünf Kontrollanfragen nach den Einzelproben lieferten 200 und 42. Keine abweichende 200-Antwort, kein 10-Sekunden-Timeout und kein Serverabsturz. Die Vorprüfung der eigenen Seiten wurde wegen abweichender HTTP-Parameternamen und eines unzulässigen bool-Rückgabetyps verworfen. Die Tabelle verwendet den anschließenden Lauf mit passenden Einstiegssignaturen.

Die sechs Linux-Pfade und ihre Zeit- und Reihenfolgegarantien wurden auf dem Mac an der Plattformschranke ausgelassen. Der Nachlauf für `cache prune` ist ein eigener Prüfblock. Die gemessenen HTTP-Zeiten beinhalten die Vorbereitung der jeweiligen Seite und dienen als Nachweis des Hänger-Limits.

Der Checkout blieb sauber und die zugewiesenen Ports waren am Ende frei. Die Rohprotokolle und Prüfskripte sind mit anonymisierten lokalen Pfaden enthalten.
