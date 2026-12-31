# Mac-Nachlauf für 0.1.48

Kandidat `4ce6cf09f2458392ce710daf6babf063bba5a88e` auf `origin/wip-0.1.48-time`, Manifest noch 0.1.47, macOS 27.3 arm64 und `nightly-2026-11-14`.

`cargo test --locked -- --show-output` bestand in 72 seriellen Acceptance-Gruppen mit den bisherigen Mac-Filtern und separater Skip-Datei. Vier Unit-Tests und 545 Acceptance-Tests bestanden. Davon liefen 385 voll, 22 teilweise und 142 endeten an einer Schranke. 37 waren ignoriert, 15 ausgefiltert. Null Fehler. Der neue Warte-Test prüfte fünf Sofortfälle mit 200 und vier benannte Ablehnungen. Die beiden Cache-Regressionstests bestanden. Die sechs bisherigen Linux-Zeitfälle behielten ihre Skip-Zeilen. Die neue Zeile steht in `prune-gate.tsv`. Die dortige Linux-Prüfung liest den blockierenden Schreibvorgang über `/proc`.

Parken ohne Wecksignal und Empfang auf leerem Kanal lieferten bei positiver Frist 501 mit `X-Rusterpret-Error: unsupported` und der Meldung ``a wait for a time on macOS (`dispatch_semaphore_wait` with a time)``. Die Hauptfälle liefen auf derselben vorbereiteten Seite `lingers.rs` aus dem Kandidaten.

| API | Frist | HTTP-Dauer | Server-CPU |
|---|---:|---:|---:|
| park_timeout | 20 ms | 0,402 ms | 0,000271 s |
| park_timeout | 3 s | 0,426 ms | 0,000312 s |
| park_timeout | 15 s | 0,491 ms | 0,000398 s |
| recv_timeout | 20 ms | 0,643 ms | 0,000496 s |
| recv_timeout | 3 s | 0,692 ms | 0,000513 s |
| recv_timeout | 15 s | 0,609 ms | 0,000457 s |

Die Zuwächse sind CPU-Zeit des Serverprozesses direkt vor und nach der jeweiligen Anfrage. Der erste Export behandelte die rohen Mach-Ticks als Nanosekunden. Die Kalibrierung in `cpu-calibration.json` belegt den Laufzeitfaktor 125/3. Die Tabelle und `wait-http.jsonl` verwenden die korrigierten Werte. Die unveränderten ursprünglichen Werte liegen in `wait-http-original.jsonl`. Alle Kontrollanfragen nach den Ablehnungen ergaben HTTP 200 mit `42`. Keine Schrittgrenze, kein Hänger und kein Serverabsturz.

Nullzeit und Sofortpfade lieferten HTTP 200. Parken mit Null ergab `returned true`, Empfang mit Null `Err(Timeout) true`, Empfang nach Einlegen einer Nachricht `Ok(3000) true`. Parken nach `unpark` des eigenen Threads ergab `returned` in 0,360 ms HTTP-Zeit.

Beide zusätzlichen APIs ließen sich mit dem gepinnten Nightly bauen. `SyncSender::send_timeout` mit vollem Kanal ergab nativ `Err("SendTimeoutError(..)")` und `Receiver::recv_deadline` mit leerem Kanal `Err(Timeout)`. Beide liefen nativ mit Exit 0 und lieferten im Interpreter nach 0,692 bzw. 0,669 ms dieselbe benannte HTTP-501-Ablehnung. Die prüfenden Nullzeit-Abrufe erreichten jeweils die API.

`Condvar::wait_timeout` lieferte HTTP 501 und nannte `pthread_cond_timedwait_relative_np`. `Instant::now` und `SystemTime::now` lieferten HTTP 200 mit `true`. Schlafen mit Null lieferte HTTP 200 `true 1`. Schlafen mit 30 ms, Threadstart und `available_parallelism` lieferten HTTP 501 `unsupported`.

Privater Cache mit 2-MB-Ordner der eigenen Version. `cache prune --dry-run` meldete `kept 0.1.47-2-nightly-own: this version`. `cache` meldete `0.1.47-2-nightly-own (2 MB): this version`.

C32 wurde in 20 Durchgängen mit je vier hinter derselben Startschranke bereitstehenden `cache prune --all`-Prozessen geprüft. Jeder Durchgang hatte einen frischen synthetischen Ordner einer anderen Version. 80-mal Exit 0, leeres stderr, je ein `removed` und keine Rückstände. `Directory not empty` trat in diesem Aufbau nicht auf.

Der Checkout blieb sauber und die zugewiesenen Ports waren frei. Die Linux-spezifische Schreibreihenfolge aus dem neuen Test bleibt auf dem Mac an der Plattformschranke. Die Stände vor der Änderung sind in den beiden `before-56ff4b5f-*.jsonl`-Dateien als Vergleich enthalten.
