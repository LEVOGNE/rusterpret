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
