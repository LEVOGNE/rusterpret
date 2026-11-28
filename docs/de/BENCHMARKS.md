# Benchmarks

[English](../../BENCHMARKS.md) · **Deutsch** · [Español](../es/BENCHMARKS.md) · [Français](../fr/BENCHMARKS.md) · [Türkçe](../tr/BENCHMARKS.md) · [العربية](../ar/BENCHMARKS.md)

Hier wird jede Messung von Rusterpret festgehalten, Version für Version, mit Methode und Maschine, damit
sich spätere Versionen mit früheren vergleichen lassen. Neueste Version zuerst.

Alle Zahlen stammen aus echten HTTP-Anfragen gegen den echten Server auf dem Loopback-Interface. Nichts
ist geschätzt.

## So wird gemessen

```console
$ cargo test --release --test acceptance benchmark -- --ignored --nocapture
```

Der Benchmark ist der ignorierte Test `benchmark` in `tests/acceptance.rs`. Er baut Rusterpret mit dem
Release-Profil, startet es als eigenen Prozess auf einem freien Port und misst von der Clientseite aus.
Ein Client sendet eine Anfrage nach der anderen, jede über eine neue Verbindung, weil Rusterpret die
Verbindung nach jeder Antwort schließt.

Regeln für vergleichbare Läufe:

- Release-Profil, und die reguläre Testsuite läuft nicht gleichzeitig
- die Last der Maschine notieren (`uptime`). Ein Lauf auf einer ausgelasteten Maschine wird als solcher
  festgehalten
- mehrmals laufen lassen und die Streuung zwischen den Läufen angeben, nicht einen Lauf allein
- Zeiten sind Wall-Clock-Zeiten einer ganzen Anfrage: verbinden, senden, bei Bedarf vorbereiten,
  interpretieren, empfangen
- der Client lässt den Server die Verbindung zuerst schließen, wie es Browser und `curl` tun
- innerhalb eines Laufs Minimum, Median, 95. Perzentil und Maximum angeben, nie nur einen
  Durchschnitt
- einen Lauf nur starten, wenn die Last der Maschine niedrig ist, und die Last davor und danach
  festhalten
- zwei Versionen nur vergleichen, wenn beide nach demselben Start der Maschine gemessen wurden, und die
  ältere Version erneut messen
- nativen Code erst messen, nachdem er eine Weile gelaufen ist, weil ein untätiger Prozessor seinen
  Takt senkt

## 0.0.3

Gemessen am 2026-11-28 auf der unter 0.0.2 beschriebenen Linux-Maschine, mit derselben Toolchain. 0.0.3
hat einen neuen Interpreterkern und interpretiert die Standardbibliothek aus ihrer eigenen MIR (siehe
[`CHANGELOG.md`](CHANGELOG.md)).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`. Die Maschine wurde um 17:40 mit diesem Kernel neu gestartet, nach den Messungen von 0.0.2 weiter unten |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 757,680 Bytes für die Läufe der Tabellen und 757,920 Bytes wie veröffentlicht (siehe „Die veröffentlichte Binärdatei“) |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig: Ein Skript startete jeden Lauf nur, wenn der Load Average der letzten Minute unter 0.6 lag. Er betrug 0.52 bis 0.55 am Anfang der drei Läufe und 0.99 bis 1.12 an ihrem Ende, und das ist der Benchmark selbst |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden, sofern eine
Spalte nichts anderes angibt. Die drei Läufe fanden zwischen 18:28 und 18:36 statt. Nach ihnen wurde
eine Änderung vorgenommen, und der Abschnitt „Die veröffentlichte Binärdatei“ misst sie.

### Der Neustart hat die Maschine verändert

Die Maschine wurde um 17:40 mit einem neuen Kernel neu gestartet. Deshalb wurde 0.0.2 nach dem Neustart
erneut gemessen, zwischen 17:47 und 17:49. Derselbe Build, der vor dem Neustart gemessen worden war,
war in allem langsamer geworden, was der Compiler tut:

| Median von 0.0.2 | Vor dem Neustart, Linux 7.0.0-43 | Nach dem Neustart, Linux 7.0.0-44 |
| --- | ---: | ---: |
| Erste Anfrage eines frischen Prozesses | 13.155 bis 13.957 | 17.011 bis 17.190 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 4.682 bis 4.879 | 5.848 bis 6.068 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 5.921 bis 5.984 | 7.092 bis 7.118 |
| Anfrage nach einer Änderung, Typfehler | 9.092 bis 9.320 | 11.647 bis 11.796 |
| Anfrage auf eine wiederverwendete Version | 0.126 bis 0.156 | 0.128 bis 0.171 |
| Anfrage `fib(27)`, interpretiert | 77.974 bis 81.010 | 80.462 bis 80.860 |

Eine Vorbereitung dauert 19 bis 29 Prozent länger als vor dem Neustart. Anfragen, die nichts
vorbereiten, haben sich nicht verändert. Nach der Ursache wurde nicht gesucht. Alles Folgende
vergleicht nur Messungen, die nach dem Neustart entstanden sind. Der Abschnitt von 0.0.2 behält seine
Zahlen so, wie sie gemessen wurden.

### Anfragen in 0.0.3

| Messung | Messwerte pro Lauf | 0.0.2 Median | 0.0.2 p95 | 0.0.3 Median | 0.0.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 5.888 bis 5.992 | 6.083 bis 6.189 | 6.329 bis 6.458 | 9.749 bis 10.660 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 17.011 bis 17.190 | 17.862 bis 22.815 | 32.701 bis 33.520 | 43.471 bis 49.473 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.128 bis 0.171 | 0.154 bis 0.203 | 0.133 bis 0.148 | 0.169 bis 0.183 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 5.848 bis 6.068 | 6.867 bis 8.188 | 18.119 bis 18.336 | 18.952 bis 19.774 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 7.092 bis 7.118 | 7.538 bis 9.873 | 19.703 bis 20.139 | 20.534 bis 26.322 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 11.647 bis 11.796 | 12.255 bis 18.337 | 9.427 bis 9.622 | 10.066 bis 14.196 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | kann es nicht ausführen | kann es nicht ausführen | 55.143 bis 55.420 | 59.912 bis 61.209 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | kann es nicht ausführen | kann es nicht ausführen | 32.424 bis 32.726 | 35.773 bis 36.699 |
| Anfrage `fib(27)`, interpretiert | 30 | 80.462 bis 80.860 | 82.078 bis 82.330 | 34.144 bis 34.922 | 35.464 bis 46.583 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | so nicht gemessen | so nicht gemessen | 0.568 bis 0.601 | 0.575 bis 0.631 |
| Anfrage, vom Schrittlimit gestoppt (zehnmal so viele Schritte in 0.0.3) | 10 | 102.567 bis 107.540 | 112.162 bis 114.116 | 523.460 bis 525.655 | 534.268 bis 566.413 |

Die langsamste Einzelanfrage nach einer Änderung brauchte 27 bis 34 ms bei den beiden kleinen
Programmen, 44 bis 52 ms bei der Seite mit ihrem Modul und 68 bis 72 ms beim Programm mit 196 Zeilen.

Was die Zahlen sagen:

- **Das Interpretieren ist 2.3- bis 2.4-mal so schnell.** `fib(27)` braucht 6,356,207 Schritte statt
  7,627,449 und läuft mit 182.8 bis 186.9 Millionen Schritten pro Sekunde statt 94.5 bis 94.9. Die
  veröffentlichte Binärdatei ist hier etwas langsamer, siehe „Die veröffentlichte Binärdatei“.
- **Gegenüber nativem Rust ist `fib(27)` 57- bis 61-mal langsamer, nicht 29- bis 30-mal.** Auf der
  veröffentlichten Binärdatei ist es 62- bis 66-mal. Ein früherer Text dieses Abschnitts nannte
  29 bis 30. Der Benchmark hatte die native Funktion dreißigmal direkt
  nach dem Warten auf den Server gemessen, als der Prozessor seinen Takt gesenkt hatte, und 1.1 ms
  gemessen. Nach 300 ms Aufwärmen braucht dieselbe Funktion 0.568 bis 0.601 ms. Die native Zeit von
  0.0.2 wurde auf dieselbe Weise ermittelt und lag in seinen drei Läufen zwischen 0.510 und 1.150 ms.
  Mit der nativen Zeit dieser Tabelle ist 0.0.2 134- bis 142-mal langsamer als natives Rust, nicht 65-
  bis 74-mal. Die 65x bis 75x von 0.0.1 weiter unten wurden auf dieselbe Weise auf einem Mac gemessen
  und lassen sich nicht mehr nachprüfen.
- **Die erste Anfrage nach einer Änderung ist 3.0- bis 3.1-mal langsamer als in 0.0.2 und verfehlt das
  erste Ziel der Roadmap,** ein 95. Perzentil von höchstens 15 ms. Bei der Seite mit 7 Zeilen sind es
  19.0 bis 19.8 ms, bei der Seite mit einem Modul 35.8 bis 36.7 ms und bei einem Programm mit 196
  Zeilen 59.9 bis 61.2 ms. Eine Messung im Analyseprozess, vor dem Neustart genommen, zeigte, wohin die
  Zeit geht: Von 15 bis 19 ms bei der Seite mit 7 Zeilen entfielen 10 bis 12 ms auf die Übersetzung von
  109 Funktionen, von denen etwa hundert zur Standardbibliothek gehören und für jede Seite dieselben
  sind. Übersetzte Bibliotheksfunktionen zwischen Vorbereitungen zu behalten, ist die nächste Arbeit am
  Interpreter.
- **Eine Datei mit einem Typfehler wird schneller beantwortet als eine Datei, die kompiliert,** weil
  nichts übersetzt wird. Sie ist auch schneller als in 0.0.2. Nach dem Grund dafür wurde nicht gesucht.
- **Eine Anfrage nach der vorbereiteten Seite mit 7 Zeilen dauert so lange wie zuvor.**
- **Die erste Anfrage nach dem Start dauert 16 ms länger,** aus demselben Grund wie die Anfrage nach
  einer Änderung.
- **Eine weitere Art von Instruktion kostete 10 Prozent.** Die erste Korrektur für eine `Option` einer
  128-Bit-Zahl fügte der Hauptschleife des Interpreters eine Instruktion hinzu. In drei Läufen damit
  brauchte `fib(27)` 37.171 bis 37.590 ms, 169.8 bis 171.6 Millionen Schritte pro Sekunde. Die
  Korrektur wurde danach aus Instruktionen gebaut, die es schon gab, und die drei Läufe der Tabelle
  folgten.

### Die veröffentlichte Binärdatei

Nach den Läufen der Tabelle bekam die Übersetzung drei Prüfungen, die `f16` und `f128` ablehnen (siehe
Changelog). Sie berühren weder den Interpreter noch den Pfad einer vorbereiteten Anfrage, und die
Binärdatei wuchs von 757,680 auf 757,920 Bytes. Der Benchmark lief danach drei weitere Male auf dieser
Binärdatei, zwischen 19:15 und 19:23, mit einem Load Average von 0.52 bis 0.54 am Anfang der Läufe.
Die Mediane:

| Messung | Läufe der Tabelle | Veröffentlichte Binärdatei |
| --- | ---: | ---: |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 0.133 bis 0.148 | 0.135 bis 0.153 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 18.119 bis 18.336 | 18.047 bis 18.243 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen | 55.143 bis 55.420 | 54.881 bis 55.208 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen | 32.424 bis 32.726 | 32.409 bis 32.577 |
| Anfrage `fib(27)`, interpretiert | 34.144 bis 34.922 | 35.294 bis 35.854 |
| `fib(27)` in nativem Rust, nach 300 ms Aufwärmen | 0.568 bis 0.601 | 0.542 bis 0.565 |
| Anfrage nach `examples/vorgaenge`, vorbereitet | 0.281 bis 0.300 | 0.281 bis 0.306 |
| Anfrage nach `collections.rs`, vorbereitet | 0.998 bis 1.033 | 1.010 bis 1.014 |

Bei sechs der sieben Anfragen überlappen sich die beiden Bereiche. Das interpretierte `fib(27)` ist die
Ausnahme: Es ist in den Läufen auf der veröffentlichten Binärdatei 3 Prozent langsamer, das sind 178.0
bis 180.9 Millionen Schritte pro Sekunde, 62- bis 66-mal langsamer als die native Funktion derselben
Läufe und 2.2- bis 2.3-mal so schnell wie 0.0.2. Ein direkter Vergleich der beiden Binärdateien, fünf abwechselnde Blöcke von je 40
Anfragen, ergab 33.1 bis 34.0 ms für die Binärdatei der Tabelle und 33.9 bis 34.5 ms für die
veröffentlichte, ein Unterschied von 1 bis 4 Prozent. Der Interpreter ist in beiden derselbe
Quellcode. Builds derselben Schleife unterscheiden sich mit der Platzierung ihres Maschinencodes um
einige Prozent, und die anderen Serien dieses Abends zeigen dasselbe: 33.4 bis 34.1 ms um 18:05 und
34.1 bis 34.9 ms um 18:28.

### Gewöhnliche Seiten in 0.0.3

`fib(27)` ruft nur auf und addiert. Diese Tabelle misst die Testprogramme des Projekts und das
Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und als dieselbe Funktion, nativ in den
Testprozess kompiliert. Jedes wird pro Lauf 2,000-mal gemessen, nach 300 ms Aufwärmen. Die nativen
Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage | Median der Anfrage | p95 der Anfrage | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 8 | 0.153 bis 0.178 | 0.181 bis 0.195 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 0.206 bis 0.236 | 0.222 bis 0.303 | 0.33 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,354 | 0.281 bis 0.300 | 0.353 bis 0.486 | 0.50 bis 0.54 |
| `abstractions.rs` | 196 | 24,777 | 0.347 bis 0.362 | 0.439 bis 0.586 | 1.30 bis 1.34 |
| `shapes.rs` | 169 | 25,689 | 0.345 bis 0.381 | 0.443 bis 0.578 | 1.69 bis 1.74 |
| `numbers.rs` | 72 | 34,769 | 0.424 bis 0.431 | 0.484 bis 0.501 | 1.88 bis 1.91 |
| `system.rs` | 101 | 38,533 bis 38,729 | 0.458 bis 0.492 | 0.497 bis 0.542 | 1.28 bis 1.33 |
| `details.rs` | 212 | 81,428 | 0.789 bis 0.790 | 0.921 bis 0.938 | 4.22 bis 4.62 |
| `collections.rs` | 127 | 128,270 | 0.998 bis 1.033 | 1.109 bis 1.140 | 5.33 bis 5.36 |
| `math.rs` | 189 | 387,589 | 3.259 bis 3.271 | 4.090 bis 4.498 | 24.33 bis 25.57 |
| `integers.rs` | 214 | 1,128,705 | 8.602 bis 8.677 | 9.682 bis 9.921 | 83.59 bis 87.55 |

Was die Zahlen sagen:

- **Eine gewöhnliche Seite antwortet in 0.2 bis 1.0 ms.** Die beiden Programme, die dazu da sind, jede
  numerische Operation aufzurufen, `math.rs` und `integers.rs`, brauchen 3.3 und 8.6 bis 8.7 ms.
- **Etwa 0.15 ms jeder Anfrage sind nicht das Programm.** Das ist die kleinste Seite, die 8 Schritte
  ausführt: die Verbindung, ihr Thread und der HTTP-Austausch.
- **Interpretierter Code ist hier etwa 100- bis 250-mal langsamer als nativer Code.** Zieht man die
  kleinste Seite desselben Laufs ab, kostet das Interpretieren 0.18 bis 0.86 ms bei sechs der
  Programme, 3.1 ms bei `math.rs` und 8.4 bis 8.5 ms bei `integers.rs`. Das ist das 97- bis 160-Fache
  der nativen Zeit bei sieben Programmen und das 227- bis 255-Fache bei `system.rs`. Bei den beiden
  kleinsten Programmen, `waiting.rs` und dem Abnahmebeispiel, beträgt die Differenz zweier Anfragen
  0.03 bis 0.15 ms und ist zu klein, um sie gut zu messen: Sie ergibt das 80- bis 294-Fache. Die
  nativen Funktionen sind mit Optimierungen und ohne Überlaufprüfungen kompiliert, und der Interpreter
  prüft jede Rechnung.
- **Ein Schritt ist nicht immer dieselbe Arbeit.** Nach demselben Abzug laufen die acht größeren
  Programme mit 114 bis 152 Millionen Schritten pro Sekunde, `fib(27)` mit 178 bis 187 Millionen. Sie
  kopieren Text und größere Werte, was `fib(27)` nie tut.

### Anfragen behalten ihren Speicher

Die Tabelle der gewöhnlichen Seiten wurde zuerst zwischen 17:50 und 17:56 gemessen, und sie zeigte,
dass der Speicher einer Anfrage nur von Seiten wiederverwendet wurde, die nie allokieren (siehe
Changelog). Die Mediane von drei Läufen vor und nach der Korrektur:

| Programm | Davor | Danach |
| --- | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 0.127 bis 0.156 | 0.153 bis 0.178 |
| `waiting.rs` | 0.471 bis 0.488 | 0.206 bis 0.236 |
| `examples/vorgaenge`, Seite und Modul | 0.583 bis 0.584 | 0.281 bis 0.300 |
| `abstractions.rs` | 0.617 bis 0.627 | 0.347 bis 0.362 |
| `shapes.rs` | 0.612 bis 0.620 | 0.345 bis 0.381 |
| `numbers.rs` | 0.699 bis 1.197 | 0.424 bis 0.431 |
| `system.rs` | 0.728 bis 0.735 | 0.458 bis 0.492 |
| `collections.rs` | 1.274 bis 1.275 | 0.998 bis 1.033 |

Jede Seite, die den Heap nutzt, antwortet 0.23 bis 0.30 ms früher. Die kleinste Seite nutzt keinen Heap
und hat sich nicht verändert: Ihre beiden Bereiche stammen aus sechs Läufen desselben Codepfads.
`numbers.rs` hatte in einem Lauf 0.699 ms und in den beiden anderen 1.182 und 1.197 ms gemessen. Das
wurde nicht erklärt, und mit der Korrektur ist es verschwunden.

### Speicher, Größe und Vorbereitung in 0.0.3

| Messung | 0.0.2 | 0.0.3 |
| --- | ---: | ---: |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen, nach dem Neustart | 27.7 bis 27.8 MiB | 31.0 bis 31.1 MiB |
| Residenter Speicher des Servers danach | 27.7 bis 27.8 MiB | 28.9 bis 29.0 MiB |
| Dasselbe vor dem Neustart | 82.2 bis 82.3 MiB | 82.9 bis 83.5 MiB |
| Release-Binärdatei | 403,256 Bytes | 757,920 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 1.95 s | 3.41 s |
| Build des Programms und des Testprogramms, Debug, bei leerem Target-Verzeichnis | 4.32 s | 6.68 s |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, was die Standardbibliothek vorbereitet | nicht nötig | 14.4 bis 14.6 s in vier Starts |
| Vorbereitete Standardbibliothek im Cache-Ordner | keine | 98 MB |
| `cargo test` mit bereits vorbereiteter Standardbibliothek | 29 Tests, etwa 5.5 s | 38 Tests, etwa 26 s |

Der residente Speicher des Servers sagt wenig aus. Derselbe Build maß 83 MiB vor dem Neustart und 29
bis 31 MiB danach. Eine Ablesung von `/proc/<pid>/smaps_rollup` mit vorbereitetem Abnahmebeispiel
zeigt, warum: Von 29.0 MiB residentem Speicher sind 23.6 MiB Seiten der Compiler-Bibliothek, die der
Server mit dem Analyseprozess teilt und die der Kernel so einblendet, wie er es für richtig hält, und
5.0 MiB gehören dem Server selbst. Nach 1,000 Anfragen war die Ablesung dieselbe. Der Analyseprozess
hatte 85.3 MiB residenten Speicher, davon 18.0 MiB eigene. Der Server wächst über 2,000 Vorbereitungen
nicht. Der Speicher der Analyseprozesse über viele Vorbereitungen wird mit der nächsten Version
gemessen. Die beiden Build-Zeiten von 0.0.2 wurden vor dem Neustart gemessen.

### Frühere Läufe von 0.0.3 auf einer Maschine in Benutzung

Die ersten drei Läufe von 0.0.3 fanden vor dem Neustart statt, auf dem Code vor den Korrekturen oben,
während eine zweite Sitzung auf der Maschine arbeitete (Load Average 1.3 bis 3.2). Sie bleiben als
Protokoll erhalten. Die Spalten von 0.0.2 sind seine Messungen vor dem Neustart.

| Messung | Messwerte pro Lauf | 0.0.2 Median | 0.0.2 p95 | 0.0.3 Median | 0.0.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 4.975 bis 5.074 | 5.050 bis 7.459 | 5.198 bis 5.353 | 5.562 bis 8.458 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 13.155 bis 13.957 | 13.636 bis 18.183 | 27.237 bis 28.976 | 29.169 bis 31.605 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.126 bis 0.156 | 0.166 bis 0.186 | 0.151 bis 0.156 | 0.177 bis 0.179 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 4.682 bis 4.879 | 5.970 bis 6.266 | 15.897 bis 16.516 | 17.431 bis 23.098 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 5.921 bis 5.984 | 6.420 bis 6.968 | 17.785 bis 18.049 | 18.680 bis 22.970 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 9.092 bis 9.320 | 9.935 bis 10.076 | 7.829 bis 8.596 | 9.150 bis 12.465 |
| Anfrage `fib(27)`, interpretiert | 30 | 77.974 bis 81.010 | 81.983 bis 82.229 | 33.920 bis 34.428 | 35.037 bis 45.898 |
| Anfrage, vom Schrittlimit gestoppt (zehnmal so viele Schritte in 0.0.3) | 10 | 101.580 bis 106.729 | 107.247 bis 111.898 | 522.038 bis 535.775 | 546.454 bis 601.369 |

Drei weitere Läufe, gestartet um 17:29, fanden statt, während die zweite Sitzung alle 32 Prozessoren
für eine eigene Messung auslastete (Load Average 3.5 bis 5.8). Sie sind verworfen. Neun ruhige Läufe
nach dem Neustart, entstanden, während der Benchmark erweitert wurde, stimmen mit der Tabelle weiter
oben überein: 18.0 bis 18.4 ms im Median für die Änderung des Programms mit 7 Zeilen und 33.2 bis
34.2 ms für `fib(27)`.

In diesen ersten Läufen hatte eine Anfrage nach einer vorbereiteten Seite zunächst 0.22 bis 0.41 ms
gemessen, weil jede Anfrage sich vom System einen neuen Speicherblock mit einem Stack von 4 MiB holte.
Blöcke wurden dann behalten und wiederverwendet, was die Seite mit 7 Zeilen auf 0.151 bis 0.156 ms
zurückbrachte, und nur diese Art von Seite, wie der Abschnitt oben zeigt.

## 0.0.2

Gemessen am 2026-11-28 auf einer zweiten Maschine, einem Linux-Tower. Die Zahlen von 0.0.1 weiter unten
stammen von einem Mac und lassen sich mit diesen nicht vergleichen. Deshalb wurde das veröffentlichte
0.0.1 zuerst auf dieser Maschine erneut gemessen, und jeder Vergleich unten ist einer zwischen zwei
Builds auf derselben Maschine am selben Nachmittag.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-43, `x86_64-unknown-linux-gnu` |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo |
| Limits | 10,000,000 Schritte und 1,000 verschachtelte Aufrufe pro Anfrage |
| Last | ruhig: Load Average 0.1 bis 1.1, sonst lief nichts |

### Der eigene Analyseprozess

Das Compiler-Frontend ist aus dem Serverprozess in einen langlebigen Analyseprozess umgezogen (siehe
[`CHANGELOG.md`](CHANGELOG.md)). Die Frage war, was das für die erste Anfrage nach einer Änderung
kostet. Jeder Build ließ den Benchmark dreimal laufen, 0.0.2 auf seinem endgültigen Code. Die Tabelle
nennt den niedrigsten und den höchsten Wert der drei Läufe, in Millisekunden.

| Messung | Messwerte pro Lauf | 0.0.1 Median | 0.0.1 p95 | 0.0.2 Median | 0.0.2 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 4.971 bis 5.002 | 5.211 bis 5.636 | 4.975 bis 5.074 | 5.050 bis 7.459 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 8.402 bis 8.591 | 8.840 bis 9.356 | 13.155 bis 13.957 | 13.636 bis 18.183 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.129 bis 0.147 | 0.161 bis 0.163 | 0.126 bis 0.156 | 0.166 bis 0.186 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.100 bis 6.312 | 7.223 bis 7.629 | 4.682 bis 4.879 | 5.970 bis 6.266 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 6.999 bis 7.594 | 8.561 bis 9.293 | 5.921 bis 5.984 | 6.420 bis 6.968 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 8.706 bis 9.056 | 10.909 bis 13.462 | 9.092 bis 9.320 | 9.935 bis 10.076 |
| Anfrage `fib(27)`, interpretiert | 30 | 75.558 bis 76.202 | 77.351 bis 77.890 | 77.974 bis 81.010 | 81.983 bis 82.229 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 95.609 bis 101.246 | 103.001 bis 106.004 | 101.580 bis 106.729 | 107.247 bis 111.898 |

Die Programme sind dieselben wie bei 0.0.1: `tests/programs/doubled.rs` (7 Zeilen), `scope.rs`
(59 Zeilen) und `fib.rs`.

Was die Zahlen sagen:

- **Die erste Anfrage nach einer Änderung ist nicht langsamer geworden.** Ihr Median sank bei den beiden
  Programmen, die kompilieren, um 1.0 bis 1.7 ms und stieg bei der Datei mit einem Typfehler um 0.0 bis
  0.6 ms. Die Datei an den anderen Prozess zu senden und das übersetzte Programm zu empfangen kostet
  weniger, als gespart wird: Die Analyse läuft jetzt auf einem Thread, der bleibt, während 0.0.1 sie
  auf dem neuen Thread jeder Verbindung laufen ließ. Diese Erklärung passt zu den Zahlen und wurde
  nicht gesondert gemessen.
- **Die allererste Anfrage nach dem Start ist 4.6 bis 5.6 ms langsamer geworden.** Der Analyseprozess
  wird zusammen mit dem Server gestartet und lädt noch die Compiler-Bibliothek, wenn eine Anfrage
  innerhalb der ersten Millisekunden eintrifft.
- **Die langsamsten Einzelanfragen sind ähnlich.** Die langsamste von 300 Anfragen nach einer Änderung
  brauchte 15 bis 38 ms in 0.0.2 und 11 bis 28 ms in 0.0.1. Eine frühere Serie von drei Läufen zeigte
  Einzelanfragen von bis zu 147 ms, aber zu dieser Zeit liefen auf der Maschine ein Download und ein
  Entpacken, deshalb wurde diese Serie verworfen und neu gemessen.
- **`fib(27)` ist 2 bis 7 Prozent langsamer.** Die Interpreterschleife hat sich nicht geändert,
  abgesehen von einer weiteren Art von Wert. Nach der Ursache wurde nicht gesucht, weil der Interpreter
  in der nächsten Version ersetzt wird.

### Speicher mit dem eigenen Prozess

| Messung | 0.0.1 | 0.0.2 |
| --- | ---: | ---: |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 134.1 bis 141.4 MiB | 82.2 bis 82.3 MiB |
| Residenter Speicher des Servers nach 2,000 weiteren Vorbereitungen | 136.1 bis 148.7 MiB | 82.2 bis 82.3 MiB |
| Wachstum des Servers pro Vorbereitung | -1.71 bis 3.75 KiB | 0.00 KiB |
| Release-Binärdatei | 329,696 Bytes | 403,256 Bytes |

Der Server wächst nicht mehr mit den Vorbereitungen, weil der Speicher des Compilers jetzt dem
Analyseprozess gehört. Der Speicher des Analyseprozesses selbst ist **noch nicht gemessen**: Eine
einzelne Ablesung während eines Laufs zeigte 198 MiB residenten Speicher für einen Analyseprozess. Ob er
über viele Vorbereitungen wächst, ist offen.

### Build und Größe unter Linux

| Messung | Ergebnis |
| --- | ---: |
| `cargo build --release` bei leerem Target-Verzeichnis | 1.95 s |
| Build des Programms und des Testprogramms, Debug, bei leerem Target-Verzeichnis | 4.32 s |
| Release-Binärdatei `target/release/rusterpret` | 403,256 Bytes |
| Toolchain `nightly-2026-11-14` mit den Komponenten, die Rusterpret braucht, auf dem Datenträger | 1.4 GB |
| `cargo test`, 29 Tests | etwa 5.5 s |

## 0.0.1

Gemessen am 2026-11-28.

| Umgebung | Wert |
| --- | --- |
| Maschine | MacBook Pro `Mac17,6`, Apple M5 Max, 18 Kerne, 64 GB |
| System | macOS 27.0.1 (26A434) |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo |
| Limits | 10,000,000 Schritte und 1,000 verschachtelte Aufrufe pro Anfrage |
| Last | **nicht ruhig**: Die Maschine wurde interaktiv benutzt (Browser, Load Average 4 bis 7.5) |

Weil die Maschine in Benutzung war, sind diese Zahlen ein ehrliches Protokoll dieses Tages und eine
vorsichtige Ausgangsbasis. Ein Lauf auf einer ruhigen Maschine steht noch aus.

### Anfragen, ein Lauf vor Seiten und Websites

| Messung | Messwerte | Min ms | Median ms | p95 ms | Max ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 15.796 | 16.533 | 17.556 | 28.724 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 5.465 | 5.942 | 6.489 | 6.880 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.133 | 0.161 | 0.185 | 2.557 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 2.178 | 2.477 | 2.966 | 8.784 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 2.896 | 3.292 | 3.709 | 4.933 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 4.047 | 4.804 | 5.992 | 7.077 |
| Anfrage `fib(27)`, interpretiert | 30 | 19.676 | 20.067 | 21.108 | 21.276 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess | 30 | 0.262 | 0.269 | 0.321 | 0.325 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 25.815 | 26.573 | 30.033 | 30.033 |

„Anfrage nach einer Änderung“ bedeutet: Der Dateiinhalt hat sich geändert, also liest diese Anfrage die
Datei, lässt das Compiler-Frontend laufen (Parsen, Typprüfung, Borrow-Prüfung), übersetzt die MIR und
interpretiert dann. Die Programme sind `tests/programs/doubled.rs` (7 Zeilen), `scope.rs` (59 Zeilen)
und `fib.rs`.

### Anfragen mit Seiten und Websites

Seit Seiten und Websites hinzugekommen sind, kennt der Interpreter Text, Tupel und Referenzen, und seine
Werte sind größer geworden. Der Benchmark lief dreimal auf dem endgültigen Code von 0.0.1, wieder auf
einer Maschine in Benutzung (Load Average 3.4 bis 3.6). Ein Lauf vollständig:

| Messung | Messwerte | Min ms | Median ms | p95 ms | Max ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 17.806 | 18.663 | 19.298 | 260.485 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 6.285 | 6.600 | 6.679 | 6.788 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.132 | 0.150 | 0.182 | 2.953 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 2.397 | 2.921 | 3.575 | 12.588 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 3.306 | 3.713 | 4.268 | 6.752 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 4.571 | 5.190 | 5.815 | 6.338 |
| Anfrage `fib(27)`, interpretiert | 30 | 21.188 | 21.646 | 22.030 | 23.394 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess | 30 | 0.281 | 0.284 | 0.329 | 0.336 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 27.896 | 28.239 | 32.016 | 32.016 |

Die Mediane der drei Läufe:

| Messung | Niedrigster Median | Höchster Median |
| --- | ---: | ---: |
| Anfrage auf eine wiederverwendete Version | 0.150 ms | 0.161 ms |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 2.921 ms | 3.295 ms |
| Anfrage `fib(27)`, interpretiert | 21.345 ms | 21.646 ms |
| Anfrage, vom Schrittlimit gestoppt | 28.060 ms | 28.239 ms |
| Verlangsamung gegenüber nativem Rust bei `fib(27)` | 75x | 76x |
| Geschwindigkeit des Interpreters | 355 Millionen Schritte pro Sekunde | 360 Millionen Schritte pro Sekunde |
| Speicherwachstum pro Vorbereitung | 0.24 KiB | 1.58 KiB |

`fib(27)` braucht weiterhin 7,627,449 Schritte. Das Interpretieren wurde etwa 7 Prozent langsamer als in
den Läufen vor Seiten und Websites, und das Schrittlimit ist jetzt nach etwa 28 ms erreicht. Der eine
Start mit 260 ms ist ein einzelner Ausreißer unter zwanzig. Er wurde nicht reproduziert, und es wird
nichts daraus abgeleitet.

### Streuung zwischen den Läufen vor Seiten und Websites

An diesem Tag gab es acht Läufe. Die Mediane der einzelnen Läufe:

| Messung | Niedrigster Median | Höchster Median | Bemerkung |
| --- | ---: | ---: | --- |
| Anfrage auf eine wiederverwendete Version | 0.076 ms | 0.175 ms | sieben Läufe zwischen 0.159 und 0.175 ms, ein Lauf bei 0.076 ms |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 2.079 ms | 3.732 ms | |
| Anfrage `fib(27)`, interpretiert | 18.635 ms | 21.634 ms | |
| `fib(27)` nativ | 0.261 ms | 0.289 ms | |
| Anfrage, vom Schrittlimit gestoppt | 24.502 ms | 27.890 ms | |
| Speicherwachstum pro Vorbereitung | 0.02 KiB | 1.43 KiB | residenter Speicher 69 bis 72 MiB in den vier Läufen, in denen er notiert wurde |

Die ersten drei Läufe verwendeten den Code vor den letzten beiden Änderungen des Tages (Wurzeladresse,
stilles Schließen ungenutzter Verbindungen). Der gemessene Anfragepfad ist derselbe.

Der eine Lauf mit 0.076 ms für eine Anfrage auf eine wiederverwendete Version ist ungeklärt. Er ist
festgehalten, aber es wird nichts daraus abgeleitet. Die wahrscheinlichste Ursache ist die schwankende
Last der Maschine, das wurde aber nicht überprüft.

### Abgeleitete Werte

| Wert | Ergebnis | Berechnet aus |
| --- | ---: | --- |
| Anfragen pro Sekunde, ein Client, wiederverwendete Version | 5,700 bis 6,300 | 1 / Median einer Anfrage auf eine wiederverwendete Version, sieben von acht Läufen |
| Kosten der Vorbereitung des Programms mit 7 Zeilen nach einer Änderung | 2 bis 3.6 ms | Median nach einer Änderung minus Median bei Wiederverwendung |
| Interpreterschritte für `fib(27)` | 7,627,449 | Header `X-Rusterpret-Steps` |
| Geschwindigkeit des Interpreters | 355 bis 411 Millionen Schritte pro Sekunde | Schritte / (Median der `fib(27)`-Anfrage minus Median der Anfrage bei Wiederverwendung) |
| Verlangsamung gegenüber nativem Rust bei `fib(27)` | 65x bis 75x | interpretierte Zeit / nativer Median |
| Längste Zeit, die eine außer Kontrolle geratene Anfrage einen Thread belegen kann | 25 bis 28 ms | Median der Anfrage mit Schrittlimit |

### Speicher

Der residente Speicher wird mit `ps -o rss=` gelesen, vor und nach 2,000 weiteren Vorbereitungen des
Programms mit 59 Zeilen im selben Serverprozess. Im oben gezeigten Lauf stieg er von 69.0 MiB auf 71.8 MiB
(1.43 KiB pro Vorbereitung, der höchste Wert des Tages). Über alle acht Läufe lag das Wachstum zwischen
0.02 und 1.43 KiB pro Vorbereitung. Der Wert schwankt zwischen den Läufen ohne Trend, es gibt also kein
Anzeichen für ein Leck pro Vorbereitung. Läufe mit mehr als 2,000 Vorbereitungen sind noch nicht
gemessen.

### Build und Größe

| Messung | Ergebnis |
| --- | ---: |
| `cargo build --release` bei leerem Target-Verzeichnis | 4.07 s |
| Build des Programms und des Testprogramms, Debug, bei leerem Target-Verzeichnis | 2.23 s |
| Release-Binärdatei `target/release/rusterpret` | 243,776 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis, mit Seiten und Websites | 1.64 s |
| Release-Binärdatei mit Seiten und Websites | 332,640 Bytes |
| Toolchain `nightly-2026-11-14` mit allen Komponenten auf dem Datenträger | 1.0 GB |
| `cargo test`, 20 Tests | etwa 5 s |
| Umfang des Quellcodes | 1 Programmdatei, 1 Testdatei, 0 Abhängigkeiten von crates.io |

Die beiden Build-Zeiten wurden vor den letzten Änderungen des Tages gemessen und danach nicht
wiederholt.

Die Binärdatei ist klein, weil der Compiler nicht darin steckt. Rusterpret lädt `librustc_driver` beim
Start aus der installierten Toolchain. Das ist der wahrscheinliche Grund für die 16 ms Prozessstart und
die 70 MiB Speicher, wurde aber nicht gesondert gemessen.

`cargo test` dauert 5 Sekunden, weil zwei Tests auf das 5-Sekunden-Timeout eines absichtlich langsamen
oder stummen Clients warten. Alle Tests laufen parallel.

### Vertiefter Zufallslauf

`testctl.py` führt die Vergleichstests und den Test mit Zufallsanfragen mit frischem Seed und je 20,000
Runden aus (Profile `nightly` und `full`). Auf dieser Maschine sind das etwa 80,000 Anfragen in
4 bis 7 Sekunden gegen den Debug-Build, alle beantwortet und alle mit demselben Ergebnis wie natives
Rust.

### Wie diese Zahlen zu lesen sind

- **Auf den Änderungszyklus kommt es an.** Eine Datei zu speichern und die neue Antwort zu sehen kostet
  auf dieser Maschine 2 bis 4 ms, einschließlich des kompletten Compiler-Frontends. Das kann ein Mensch
  nicht wahrnehmen.
- **Der native Vergleich schmeichelt nativem Rust.** Das native `fib` wird von LLVM mit Optimierungen
  kompiliert und im Release-Profil ohne Überlaufprüfungen. Rusterpret prüft jede Addition und Subtraktion
  auf Überlauf, wie es ein Debug-Build tut. Die 65x bis 75x sind der ehrliche Preis des Interpretierens
  heute, kein Vergleich unter gleichen Bedingungen.
- **Der Interpreter ist noch nicht optimiert.** Er läuft Basisblöcke ab und kopiert Werte. Bisher hat
  keine Messung eine Optimierung angestoßen. Diese Zahlen sind die Ausgangsbasis.
- **Ein Programm, eine Maschine, ein Nachmittag unter Last.** `fib(27)` ist ein aufruflastiger
  Mikrobenchmark. Er sagt wenig über andere Programme und nichts über andere Maschinen.
- **Noch nicht gemessen:** eine ruhige Maschine, mehrere Clients gleichzeitig, große Quelldateien, lange
  laufende Server, andere Plattformen.

### Ein falscher Schluss, als Warnung aufbewahrt

Nach dem dritten Lauf, der 0.076 ms statt 0.159 ms für eine Anfrage auf eine wiederverwendete Version
zeigte, behauptete diese Datei, die früheren Zahlen seien zu hoch gewesen, weil der Testclient seine
Senderichtung zuerst geschlossen hatte. Der Client war zwischen diesen Läufen tatsächlich korrigiert
worden. Fünf weitere Läufe mit dem korrigierten Client zeigten wieder 0.161 bis 0.175 ms, die Behauptung
war also falsch und wurde entfernt. Was der alte Client wirklich verursachte, war etwas anderes: Er
verbrauchte in langen Läufen die ephemeren Ports des Clients (siehe `CHANGELOG.md`).
