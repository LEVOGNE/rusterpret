# macOS-Abnahme des WIP-Kandidaten für Rusterpret 0.1.46

Geprüft wurde `5adb838b2a99540d819f4151acfaebd37d2c71d5` im sauberen privaten Checkout. Der beim Abruf beobachtete Origin-Zweig `wip-0.1.46-setrlimit` stand auf `d50a34d10537b7570ec36d90a6811c28183a8adb`; der geprüfte Commit ist ein Vorfahr. Cargo baute im Debug-Testprofil mit `nightly-2026-11-14` auf macOS 27.3 arm64. Manifest und Binary tragen auf diesem WIP-Stand die Versionsnummer 0.1.45.

| Prüfung | Ergebnis | Exit |
| --- | --- | --- |
| Acceptance 1. Dateiöffnungen, benachbarte Anfrage, Reserve und Warntext | 1 bestanden (38,18 s) | 0 |
| Acceptance 2. Alte lokale Cargo-Laufordner derselben PID | 1 bestanden (1,52 s) | 0 |
| Acceptance 3. Einziger Unsafe-Block, ausschließlich die zwei Ressourcenlimit-Deklarationen | 1 bestanden (0,04 s) | 0 |
| Unit. Limit lesen und mögliche zweite Anhebung berechnen | 2 bestanden | 0 |
| Serverstart mit geerbtem Softlimit 65.536, Port 27098 | Listener des eigenen Prozesses bestätigt, kein `could be raised by` | 0 |
| Serverstart mit geerbtem Softlimit 256, Port 27099 | Listener des eigenen Prozesses bestätigt, kein `could be raised by` | 0 |

Jeder Acceptance-Fall lief in einem eigenen Aufruf mit `--exact --nocapture`. Die Unit-Suite lief mit `cargo test --locked --bin rusterpret`. Der erste Unit-Test setzte nur das weiche Limit des eigenen Testprozesses auf 300 und belegte, dass das Auslesen den Wert gleich lässt. Der zweite Test prüfte die berechneten Anhebungsversuche einschließlich der Fälle an der Darwin-Grenze.

| Geerbtes Softlimit | Native Gegenprobe | Interpreter durch die bestandene Assertion |
| ---: | ---: | ---: |
| 64 | 61 | 61 |
| 256 | 253 | 253 |
| 1.024 | 1.021 | 1.021 |
| 4.096 | 4.093 | 1.021 |
| 16.384 | 16.381 | 1.021 |

Die unabhängige native Gegenprobe verwendete denselben Seitenquelltext. Libtest druckt die erfolgreichen HTTP-Werte nicht aus. Die Assertion prüft den kleineren Wert aus nativer Zahl und 1.021, den Fehlercode `Some(24)` und eine beantwortete Anfrage während geöffneter Dateien. Darwins `lsof`-Pfad zählt die belegten Deskriptoren. Linux-spezifische `/proc`-Assertions im selben Test liefen wegen der Plattformverzweigung nicht.

Acceptance 2 erzeugt ein eigenes Cargo-Minimalprojekt und Rückstände ausschließlich unter dem zu diesem Debug-Lauf gehörenden privaten Cargo-Zielverzeichnis. Die Platzhalterdaten sind harmlose Textdateien. Der Test prüft die normale Vorbereitung nach liegen gebliebenem Zustand und drei HTTP-Antworten mit Wert 7. Die Vorprüfung ergab keinen Exploit und keine Umgehung einer Schutzmaßnahme.

Der bereits geprüfte Starter setzt den Bind-Schutz hinter dem Shell-Übergang und führt den Server per `exec` aus. Der Bereich wurde auf 27080–27099 gesetzt. Die Vorprobe belegte einen festen Port, die Umleitung von Port 0, einen relativen Unix-Socket im privaten Prüfordner und die Ablehnung eines zweiten Listeners auf dem belegten Port. Die drei Acceptance-Aufrufe ergaben insgesamt sieben TCP-Bindungen, alle auf Loopback in diesem Bereich. Für den Portnachweis nach den Versuchen konnten alle 20 zugewiesenen Ports erneut gebunden und in LISTEN versetzt werden.

Beide eigenständigen Starts nutzten je einen anfangs leeren Ordner und leeren Cache. Die Shell senkte das Limit für den zweiten Start nur in dessen eigener Subshell. Die Werte 65.536 und 256 sind geerbte Startgrenzen. **Weiche Grenze des laufenden Servers auf macOS: nicht lesbar.** Auf diesem Runner wurde keine geeignete dokumentierte Schnittstelle für das Auslesen des laufenden fremden Prozesses verifiziert. `getrlimit` arbeitet im aufrufenden Prozess, `ps lim` betrifft Speicher und `lsof` bestätigt hier den Listener. Die Server wurden nach dem Beobachtungsfenster mit SIGTERM beendet (Python-Rückgabe −15). Die Start-Gates zählen separat.

Der erste manuelle Durchlauf erreichte beide Startadressen, scheiterte aber an der Auswertung des Listener-Belegs. `lsof` lieferte zusätzlich die Deskriptornummer und löste Loopback zu `localhost` auf. Die gewertete Wiederholung nutzte numerische Adressen, wertete nur Adresszeilen aus und startete erneut aus zwei leeren Ordnern mit leeren Caches. Rohbelege des ersten Durchlaufs tragen das Präfix `erster-`.

Ausgelassen wurden die Linux-Fälle zur harten Prozessgrenze, zur geerbten Grenze bei Cargo und Analyse sowie der Playground-Dateiöffnungsfall. Ihre Testkörper kehren auf macOS direkt zurück. Sie sind außerhalb der Auswahl und zählen nicht als bestanden.
