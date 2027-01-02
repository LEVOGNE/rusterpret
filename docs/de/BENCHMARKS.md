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
- bevor zwei Versionen verglichen werden, die vorbereiteten Standardbibliotheken beider in denselben
  Zustand des Page Cache bringen und sagen, welcher Zustand es ist
- festhalten, wie viel Prozessorzeit die anderen Prozesse der Maschine während eines Laufs verbraucht
  haben

Seit 0.1.1 erledigt das das Skript `measure.py` aus dem Repository: Es lässt den Benchmark im Wechsel
mit einem älteren Programm laufen, stellt vor jedem Lauf den Zustand des Page Cache her, zählt, was
andere Prozesse verbrauchen, und führt die übrigen Messungen eines Abschnitts aus. `CONTRIBUTING.md`
beschreibt seine Phasen.

## Was ein Unterschied von bis zu 2.5 Prozent in den älteren Abschnitten wert ist

Ergänzt am 2026-12-26, mit 0.1.41. Bis 0.1.39 wurde der Release-Build von Rusterpret in 16 Einheiten
geteilt, und die Teilung hing vom Ordner des Builds ab: Dieselbe Quelle, in zwei Ordnern gebaut, führte
Code, der nur interpretiert, bis zu etwa 2.5 Prozent verschieden schnell aus (0.1.40, „Veröffentlichung“
im Changelog). Die Abschnitte unten wurden alle mit solchen Builds gemessen, die meisten als Build
eines Checkouts gegen ein von crates.io installiertes Programm. Ein Unterschied dieser Größe zwischen
zwei Versionen, bei einer Anfrage, deren Zeit die Zeit des Interpreters ist, ist also durch keinen von
ihnen als Unterschied der Programme gezeigt. Die alten Zahlen bleiben, wie sie gemessen wurden; dieser
Absatz sagt, wie sie zu lesen sind.

Alle Abschnitte und die Bestandsaufnahme wurden nach Sätzen durchgesehen, die einen Gewinn, einen
Verlust oder einen Preis zwischen zwei Versionen oder zwei Builds nennen: 140 Stellen
(`research/2026-12-26-0.1.41/retrospective.md`, mit jeder Stelle, ihren Zahlen und dem Unterschied in
Prozent; die Tabellen wurden nur gelesen, wo eine Stelle auf eine verweist, und die Rohdateien gar
nicht).

- **46 stehen:** Der Unterschied liegt weit über 2.5 Prozent oder hängt nicht an der Geschwindigkeit
  des Interpreters. Darunter die 2.6 ms je Vorbereitung von 0.1.23, etwa 40 Prozent, mit ihrer Ursache
  im Code und nach der Korrektur verschwunden; die frühe Antwort von 0.1.27, 7 bis 8 Prozent, auch mit
  beiden Programmen auf dieselbe Weise gebaut und auf dem Mac; die 113 ms je Vorbereitung der
  Abhängigkeiten von 0.1.39.
- **57 haben die Größe, die ein Build ergibt.** 30 davon sagen das selbst („folgt dem Build“, „kein
  Gewinn“). 27 stehen ohne das oder nennen eine Ursache im Programm und sind nicht gezeigt: allen voran
  `math.rs` in 0.1.6, wo „die andere Hälfte“ eines Unterschieds dem Code zugeschrieben wurde, 2.7 Prozent
  zwischen zwei Builds, neben 3.7 Prozent zwischen zwei Builds derselben Quelle in derselben Tabelle;
  die Anfrage nach einer Änderung einer kleinen Seite in 0.1.17, 1.1 bis 1.9 Prozent, „der Prüfung der
  Seite bei jeder Vorbereitung“ zugeschrieben; und die 2.3 Prozent von 0.1.39, dem neuen Code der
  Vorbereitung zugeschrieben im Abschnitt von 0.1.39 unten, in der Bestandsaufnahme und in den Fehlern
  von 0.1.40, wo die Berichtigung neben dem Satz steht. Ohne Ursache und ohne Vorbehalt stehen fib(27)
  und das Schrittlimit von 0.1.35, 3.3 und 3.6 Prozent niedriger, acht Zeilen von 0.1.24, die
  „schneller waren und denen nicht nachgegangen wurde“, und fib(27) von 0.1.30, 2.6 Prozent niedriger.
- **37 sind offen:** größer, als ein Build erklärt, und nie erklärt. Die größte zwischen zwei
  installierten Versionen ist das Schrittlimit von 0.1.23, das von 517 bis 524 ms auf 489 bis 498 ms
  fiel und dort blieb. Der Abend, an dem das installierte 0.1.36 fib(27) in 36.6 bis 37.7 ms ausführte,
  wo es am Morgen 31.5 bis 31.7 ms gebraucht hatte, ist auch keine Frage eines Builds: ein Programm,
  15 Prozent.

Seit 0.1.40 ist der Build eine Einheit, und seit 0.1.41 wird ein Release mit beiden Programmen so
gemessen, wie sie installiert werden.

## Was die Länge eines Textes im Programm wert ist

Ergänzt am 2026-12-30, mit der Arbeit an 0.1.47. Eine Seite, die 1,000 Zeilen mit `println!`
ausgibt, lief mit dem Stand der Threads 2.7 und 2.8 Prozent langsamer als mit 0.1.46, beide
Programme aus einem gepackten Crate installiert, in Runden im Wechsel. Ein Abstand derselben Art,
1.1 bis 4.4 Prozent über vier Läufe, zeigte sich auf einer Seite ohne jeden thread-lokalen Wert,
fib(24), und auf einer Seite, die 1,000 Zeilen formatiert und nichts ausgibt, mit derselben Zahl von
Schritten in beiden Programmen. Er gehörte also nicht zu den Zellen der thread-lokalen Werte.

Die Suche nach einer Ursache änderte je Build eine Stelle des neuen Codes, und kein solcher Build
erreichte 0.1.46 auf allen drei Seiten. Dann wurden Builds gemacht, die keinen Code ändern, der
läuft: Der Text einer Meldung, die keine dieser Seiten je ausgibt, wurde länger oder kürzer gemacht,
in der Quelle von 0.1.46 und im Stand der Threads. Alle Builds sind `cargo install --locked --path`
aus einem Ordner mit einem Zielordner; 15 Runden im Wechsel und 15 in umgekehrter Reihenfolge, jede
Runde der Median von 30 Anfragen nach 3 zum Aufwärmen; der Druck auf die Platte lag über 300 s unter
3 Prozent und die Last bei 1.2 (`research/2026-12-29-0.1.46/threads/cells-time/arms/`,
`neutral-1.txt` und `neutral-2-reversed.txt`). Die Mediane der Runden, in Millisekunden, vorwärts
und in umgekehrter Reihenfolge:

| Build | `println!`, 1,000 Zeilen | fib(24) | `format!`, 1,000 Zeilen |
| --- | --- | --- | --- |
| 0.1.46 | 18.266 / 18.191 | 7.605 / 7.597 | 5.618 / 5.602 |
| 0.1.46, ein Text 16 Zeichen länger | 18.588 / 18.642 | 7.690 / 7.826 | 5.666 / 5.699 |
| 0.1.46, der Text 25 Zeichen kürzer | 18.378 / 18.192 | 7.623 / 7.652 | 5.963 / 5.724 |
| Threads, `4715645b` | 18.636 / 18.754 | 7.739 / 7.689 | 5.965 / 5.789 |
| Threads, ein Text 27 Zeichen länger | 17.889 / 17.779 | 7.668 / 7.683 | 5.521 / 5.482 |
| Threads, der Text 79 Zeichen länger | 18.967 / 18.748 | 8.027 / 7.959 | 6.115 / 6.059 |
| Threads, der Text 26 Zeichen kürzer | 17.801 / 17.884 | 7.631 / 7.642 | 5.313 / 5.318 |

Zwischen den drei Builds von 0.1.46 liegen die Mediane 1.8 und 2.5 Prozent auseinander für
`println!`, 1.1 und 3.0 Prozent für fib(24) und 6.1 und 2.2 Prozent für `format!`. Zwischen den
vier Builds des Stands der Threads liegen sie 6.6 und 5.5 Prozent auseinander, 5.2 und 4.1 Prozent
und 15.1 und 13.9 Prozent. Der unveränderte Stand der Threads ist gegen das unveränderte 0.1.46 2.0
und 3.1 Prozent langsamer, 1.8 und 1.2 Prozent und 6.2 und 3.3 Prozent, jeweils innerhalb der Spanne
der Builds der Threads; zwei der drei geänderten Builds der Threads sind für `println!` und
`format!` schneller als 0.1.46. Innerhalb jedes der beiden Stände ist die Reihenfolge der Builds
in beiden Läufen dieselbe für fib(24) und `format!`; für `println!` tauschen die zwei schnellsten
und die zwei langsamsten Builds der Threads die Plätze. Das ist also mehr als das Rauschen eines
Laufs: Die Länge eines Textes verschiebt, was ihm im Programm folgt, und die Zeit einer Anfrage
verschiebt sich mit. Warum eine Stelle Code schneller oder langsamer
macht, wurde nicht untersucht.

Was daraus für das Lesen der Abschnitte folgt: Ein Abstand zwischen zwei Versionen innerhalb dieser
Spanne ist nicht als einer der Programme gezeigt. Er löst keine Suche nach einer Ursache aus und
wird trotzdem mit seinen Zahlen genannt. Die Schwelle von 4 Prozent gegen 0.1.40 wie installiert
bleibt. Danach gilt der Stand der Threads als ohne gezeigten Verlust.

Eine Einstellung wurde für einen Build versucht, dessen Zeit sich mit einem solchen Text nicht
verschiebt, ohne eine Änderung des Produkts: Link-Time-Optimierung
(`CARGO_PROFILE_RELEASE_LTO=fat`), auf dem Stand der Threads mit drei Längen des Textes
(`lto-1.txt`). Die Spannen wurden kleiner, 2.0 Prozent für `println!`, 3.1 für fib(24) und 6.0 für
`format!`, wo dieselben drei Builds ohne sie in diesem Lauf 5.5, 3.8 und 14.5 Prozent
auseinanderlagen, und die Builds fielen nicht zusammen; mit und ohne sie war der Build mit dem
längsten Text auf jeder Seite der langsamste. `cargo install` dauerte mit ihr 28.1 bis 28.8 s und
ohne sie 25.2 bis 26.0 s, und das Programm hatte 2,859,776 Bytes gegen 2,871,520. Der Lauf in
umgekehrter Reihenfolge zeigte dieselbe Reihenfolge und lief, während die Prüfung des Systems die
Platte beanspruchte, mit 28 bis 33 Prozent über 60 s (`lto-2-reversed.txt`). Das Profil des Release
ist unverändert: eine Einheit, wie seit 0.1.40.

## 0.1.49

0.1.49 ändert, was der Server in seinem Cache-Ordner behält, was er dort bei einem Start entfernt
und wie seine Analyseprozesse enden. Nichts davon liegt auf dem Pfad einer Anfrage an eine Seite,
die vorbereitet ist. Gemessen am 2027-01-02 mit dem aus dem paketierten Crate installierten
Programm, 2,909,872 Bytes (sha256 `b2540bbd5b8d6f3c`), gegen 0.1.48, wie von crates.io installiert,
2,894,168 Bytes (sha256 `6df5fed7d1184598`). Das Programm ist 15,704 Bytes größer.

**Die Maschine wurde mitten in dieser Messung neu gestartet, mit einem anderen Kernel, und keine
Zahl dieses Abschnitts lässt sich mit einer Zahl eines Abschnitts davor vergleichen.** Bis 05:32 am
2027-01-02 lief die Maschine mit dem Kernel 7.0.0-48-generic unter der stetigen Last eines anderen
Nutzers, wie in den Abschnitten von 0.1.47 und 0.1.48. Um 05:32 wurde sie neu gestartet, nicht von
diesem Projekt, mit dem Kernel 7.0.0-56-generic, und die stetige Last war fort: Die Last lag bis
10:17 bei 1.1 bis 9.0, und gegen Ende kamen die Builds eines anderen Agenten und dann die Last des
anderen Nutzers zurück, was die Abschnitte unten nennen, wo es sie berührt. Alles, was dieser
Abschnitt über 0.1.48 gegenüber 0.1.49 sagt, beruht auf Läufen nach diesem Start, in denen beide
Programme im Wechsel liefen. Die Läufe davor sind als eigene Zeilen angegeben, mit ihrem Kernel und
ihrer Last. Ob ein Vergleich zählt, entscheidet wie bisher die Kontrolle in der Messung selbst:
Dieselben Bytes laufen als zwei Dateien, und die beiden liegen höchstens 2 Prozent auseinander, mit
Spannen, die überlappen; und ein Unterschied, den ein Dokument nennt, wird in zwei Läufen mit neu
angelegten Ordnern gemessen.

### Die installierten Programme im Wechsel in 0.1.49

| | |
| --- | --- |
| Datum | 2027-01-02, von 05:39 bis 05:47 und von 05:47 bis 05:54, nach dem Start der Maschine |
| Hardware | die Linux-Testmaschine, siehe „So wird gemessen“; Kernel 7.0.0-56-generic |
| Programme | 0.1.40 und 0.1.48, wie von crates.io installiert; eine Kopie der Datei von 0.1.48; 0.1.49 aus seinem paketierten Crate außerhalb des Checkouts installiert; eine Kopie seiner Datei; jedes auf einen Pfad derselben Länge kopiert |
| Last | `fib(27)`, 30 Anfragen; 5 Anfragen, die das Schrittlimit beendet; 300 Anfragen von `/vorgaenge?status=offen` (`vorgaenge.rs` mit `records.rs`); jedes Programm in jeder Runde neu gestartet |
| Läufe | zwei Läufe mit neu angelegten Ordnern, je eine Runde, die nicht zählt, und 15 Runden in einer in jeder Runde neu gezogenen Reihenfolge (Seeds 20270105 und 20270106); der Median der Mediane der Runden, für fib(27) mit der niedrigsten und der höchsten Runde |
| Die Maschine | Last 1.9 bis 3.0 im ersten Lauf und 2.7 bis 5.6 im zweiten, bei jeder Runde gelesen; Druck der Platte 2.4 bis 8.2 und 1.9 bis 6.2 Prozent über 300 s, fallend nach dem Start (`research/2027-01-01-0.1.49/measurement/`) |

Millisekunden, weniger ist besser:

| Programm | fib(27), erster Lauf | zweiter Lauf | Schrittlimit, erster Lauf | zweiter Lauf | `vorgaenge.rs`, erster Lauf | zweiter Lauf |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 wie installiert | 32.249 (31.812 bis 32.535) | 32.534 (31.905 bis 32.818) | 491.442 | 494.434 | 0.447 | 0.446 |
| 0.1.48 wie installiert | 33.051 (32.477 bis 33.879) | 33.598 (32.517 bis 33.982) | 505.099 | 507.936 | 0.446 | 0.445 |
| 0.1.48, eine Kopie derselben Datei | 33.266 (32.500 bis 33.670) | 33.495 (32.899 bis 34.707) | 504.046 | 507.939 | 0.445 | 0.446 |
| 0.1.49 aus seinem paketierten Crate | 32.258 (31.657 bis 33.551) | 32.304 (31.945 bis 32.997) | 493.424 | 495.556 | 0.444 | 0.443 |
| 0.1.49, eine Kopie derselben Datei | 32.053 (31.331 bis 33.038) | 32.388 (31.910 bis 32.968) | 494.487 | 494.473 | 0.446 | 0.445 |

- **Die Kontrolle hält in beiden Läufen.** Die beiden Dateien von 0.1.48 liegen für fib(27) 0.65 und
  0.31 Prozent auseinander und 0.21 und 0.00 Prozent für das Schrittlimit; die beiden Dateien von
  0.1.49 liegen für fib(27) 0.64 und 0.26 Prozent auseinander und in beiden Läufen 0.22 Prozent für
  das Schrittlimit. Alle Spannen überlappen.
- **fib(27):** 0.1.49 liegt 2.40 und 3.85 Prozent unter 0.1.48 wie installiert und zwischen 0.03
  Prozent über und 0.71 Prozent unter der festen Version 0.1.40. Das liegt unter der Schwelle von 4
  Prozent und wird nicht Gewinn genannt: `src` ist auf diesem Pfad unverändert, nach einer Ursache
  wurde nicht gesucht, und der Abschnitt „Was die Länge eines Textes im Programm wert ist“ zeigt
  Builds einer Quelle, die 1.6 Prozent auseinanderliegen. Die Spannen der Runden der beiden
  Versionen überlappen an ihren Rändern.
- **Die vom Schrittlimit gestoppte Anfrage:** 2.31 und 2.44 Prozent unter 0.1.48, 0.40 und 0.23
  Prozent über 0.1.40.
- **`vorgaenge.rs`:** 0.443 bis 0.447 ms mit jedem Programm, mit denselben 9957 Schritten.

**Drei Läufe vor dem Start der Maschine, Kernel 7.0.0-48-generic, unter der fremden Last.** Sie sind
eigene Zeilen und tragen keine Aussage dieses Abschnitts; der erste lief in eine Last, die auf 44.6
stieg, und wurde als dritter wiederholt (Seeds 20270102, 20270103 und 20270104; von 04:15 bis 04:24,
von 04:24 bis 04:33 und von 04:39 bis 04:48). Der Median der Mediane der Runden für fib(27),
Millisekunden, weniger ist besser:

| Lauf | Last | 0.1.40 | 0.1.48 | 0.1.48, Kopie | 0.1.49 | 0.1.49, Kopie | die Kopie von 0.1.48 gegen es, Prozent | 0.1.49 gegen 0.1.48, Prozent |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| erster, unter einer steigenden Last | 21.1 bis 44.6 | 35.643 | 39.281 | 40.463 | 36.016 | 36.513 | +3.01 | -8.31 |
| zweiter | 15.6 bis 20.9 | 35.402 | 36.078 | 36.400 | 35.290 | 35.690 | +0.89 | -2.18 |
| dritter | 15.7 bis 27.0 | 34.984 | 36.240 | 35.642 | 35.679 | 35.708 | -1.65 | -1.55 |

### Die Anfrage nach einer Änderung im Wechsel in 0.1.49

| | |
| --- | --- |
| Datum | 2027-01-02, von 05:54 bis 06:28 und von 06:28 bis 06:49, nach dem Start der Maschine |
| Programme | 0.1.48, wie von crates.io installiert, eine Kopie seiner Datei, 0.1.49 aus seinem paketierten Crate, eine Kopie seiner Datei; jedes auf einem Pfad derselben Länge |
| Last | wie im Abschnitt von 0.1.47: 100 Anfragen nach einer Änderung von `doubled.rs` (7 Zeilen), von `scope.rs` (59 Zeilen) und von `abstractions.rs` (196 Zeilen); 100 nach einer Änderung von `records.rs` neben `vorgaenge.rs`; 20 nach einer Änderung der Seite des Projekts von `research/2026-12-04-first-crate/`; für jede der drei in jeder Runde ein neu gestarteter Server |
| Läufe | zwei Läufe mit neu angelegten Ordnern, je eine Runde, die nicht zählt, und 30 Runden in einer in jeder Runde neu gezogenen Reihenfolge (Seeds 20270102 und 20270103); der Median der Mediane der Runden mit der niedrigsten und der höchsten Runde |
| Die Maschine | Last 2.7 bis 7.7 im ersten Lauf und 2.1 bis 7.2 im zweiten; **die Platte stand in beiden unter Druck:** Die tägliche Prüfung des Systems (`aide`) lief nach dem Start der Maschine, und der Druck über 60 s lag im ersten Lauf bei 13.3 bis 63.3 Prozent und im zweiten bei 9.8 bis 35.0 Prozent (6.2 bis 42.5 und 18.9 bis 37.6 Prozent über 300 s). `aide` wurde um 06:29 in der Liste der Prozesse gesehen. Der erste Lauf brauchte 34 Minuten für seine Runden und der zweite 21 (`research/2027-01-01-0.1.49/measurement/`) |

Millisekunden, weniger ist besser; erster Lauf:

| Anfrage nach einer Änderung von | 0.1.48 | 0.1.48, Kopie | 0.1.49 | 0.1.49, Kopie |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | 6.093 (5.651 bis 6.433) | 6.088 (5.657 bis 6.505) | 6.109 (5.610 bis 6.344) | 6.099 (5.638 bis 6.677) |
| 59 Zeilen | 7.574 (7.112 bis 7.771) | 7.566 (7.106 bis 7.899) | 7.571 (7.112 bis 7.843) | 7.561 (7.197 bis 8.051) |
| 196 Zeilen | 33.203 (32.369 bis 36.029) | 33.106 (32.063 bis 34.164) | 33.213 (32.587 bis 34.699) | 33.128 (32.381 bis 35.039) |
| einem Modul, Seite und Modul mit 101 Zeilen | 21.920 (21.419 bis 22.781) | 21.927 (21.576 bis 22.635) | 21.925 (21.690 bis 22.791) | 21.897 (21.527 bis 22.927) |
| der Seite eines Projekts mit einem Crate | 6.960 (6.443 bis 7.333) | 6.927 (6.446 bis 7.253) | 7.013 (6.506 bis 7.405) | 6.881 (6.446 bis 7.313) |

Zweiter Lauf:

| Anfrage nach einer Änderung von | 0.1.48 | 0.1.48, Kopie | 0.1.49 | 0.1.49, Kopie |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | 5.759 (5.670 bis 6.262) | 5.796 (5.650 bis 6.429) | 5.781 (5.624 bis 6.475) | 5.754 (5.706 bis 6.279) |
| 59 Zeilen | 7.273 (7.095 bis 7.834) | 7.304 (7.112 bis 7.916) | 7.264 (7.024 bis 7.957) | 7.277 (7.007 bis 8.172) |
| 196 Zeilen | 33.816 (33.102 bis 36.065) | 33.822 (33.023 bis 37.056) | 33.843 (32.701 bis 36.636) | 33.618 (33.096 bis 35.108) |
| einem Modul, Seite und Modul mit 101 Zeilen | 22.779 (22.280 bis 23.341) | 22.883 (21.853 bis 23.396) | 22.818 (22.267 bis 23.654) | 22.740 (22.306 bis 23.215) |
| der Seite eines Projekts mit einem Crate | 6.621 (6.282 bis 7.022) | 6.669 (6.379 bis 7.269) | 6.688 (6.455 bis 7.219) | 6.608 (6.435 bis 8.418) |

Abstände der Mediane in Prozent, erster Lauf und zweiter Lauf:

| Anfrage nach einer Änderung von | 0.1.48, seine Kopie gegen es | 0.1.49, seine Kopie gegen es | 0.1.49 gegen 0.1.48 | 0.1.49 gegen die Kopie von 0.1.48 |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | -0.08 und +0.64 | -0.16 und -0.47 | +0.26 und +0.38 | +0.34 und -0.26 |
| 59 Zeilen | -0.11 und +0.43 | -0.13 und +0.18 | -0.04 und -0.12 | +0.07 und -0.55 |
| 196 Zeilen | -0.29 und +0.02 | -0.26 und -0.66 | +0.03 und +0.08 | +0.32 und +0.06 |
| einem Modul, Seite und Modul mit 101 Zeilen | +0.03 und +0.46 | -0.13 und -0.34 | +0.02 und +0.17 | -0.01 und -0.28 |
| der Seite eines Projekts mit einem Crate | -0.47 und +0.72 | -1.88 und -1.20 | +0.76 und +1.01 | +1.24 und +0.28 |

- **Die Kontrolle hält für alle fünf, in beiden Läufen.** Die beiden Dateien jeder Version liegen
  höchstens 1.88 Prozent auseinander (die Seite mit einem Crate, 0.1.49) und höchstens 0.72 Prozent
  für die anderen vier; jede Spanne überlappt. Im Abschnitt von 0.1.48 hielten dieselben zwei Läufe,
  unter der Last eines anderen Nutzers, nicht.
- **Kein Unterschied zwischen 0.1.48 und 0.1.49 ist gezeigt.** 0.1.49 liegt zwischen 0.12 Prozent
  unter und 1.01 Prozent über 0.1.48 und zwischen 0.55 Prozent unter und 1.24 Prozent über der Kopie
  von 0.1.48: innerhalb des Abstands eines Programms zu sich selbst.
- **Der Druck der Platte hat die Mediane der Anfragen nicht verschoben,** soweit die Kontrolle es
  zeigt. Er machte die Runden des ersten Laufs länger, die je drei Server starten, und beide Läufe
  werden mit ihm angegeben.
- **Ein Lauf vor dem Start der Maschine ist unvollständig:** Der erste dieser Form begann um 04:48
  unter dem Kernel 7.0.0-48-generic und wurde vom Start der Maschine nach 20 seiner 30 Runden
  abgeschnitten, unter einem Druck der Platte von 25 bis 40 Prozent über 60 s. Er trägt hier keine
  Zahl.

### Die Anfrage nach einer Änderung, Programme und Ordner gekreuzt, in 0.1.49

Der gekreuzte Aufbau des Abschnitts von 0.1.48, unverändert: vier Programme und vier Plätze, wobei
ein Platz ein Cache-Ordner und die Ordner der Seiten ist; acht lateinische Quadrate, sodass in 32
Runden jedes Programm 8-mal auf jedem Platz lief; die Reihenfolge mit dem Seed 20270107 gezogen,
vorher notiert; ein Quadrat, das nicht zählt; für jede Seite ein neu gestarteter Server. Um als
Beleg zu zählen: beide Paare derselben Bytes höchstens 2 Prozent auseinander mit Spannen, die
überlappen, für 7 Zeilen, 196 Zeilen und das Modul. 2027-01-02, von 11:21 bis 11:54, nach dem Start
der Maschine. **Dieser Lauf lag unter einer fremden Last, die zurückgekommen war, und seine
Bedingung hält nicht:** Die Last des anderen Nutzers kehrte um 11:18 zurück, die Last lag im Lauf
bei 5.0 bis 21.3, und ab etwa 11:40 hielt die tägliche Prüfung des Systems die Platte wieder, mit
einem Druck von 4.5 bis 47.7 Prozent über 60 s
(`research/2027-01-01-0.1.49/measurement/crossed.txt`). Er wurde nicht wiederholt: Die zwei Läufe im
Wechsel oben halten ihre Kontrolle, und für den Fall, dass sie es nicht tun, war der gekreuzte
Aufbau gemacht.

Der Median von 32 Runden mit der niedrigsten und der höchsten, Millisekunden, weniger ist besser:

| Anfrage nach einer Änderung von | 0.1.48 | 0.1.48, Kopie | 0.1.49 | 0.1.49, Kopie |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | 6.268 (5.412 bis 6.840) | 6.209 (5.813 bis 7.281) | 6.245 (5.443 bis 9.804) | 6.258 (5.360 bis 7.240) |
| 59 Zeilen | 7.764 (7.024 bis 8.609) | 7.744 (6.962 bis 8.842) | 7.744 (6.994 bis 11.386) | 7.701 (6.947 bis 8.903) |
| 196 Zeilen | 33.685 (32.472 bis 46.813) | 33.819 (31.305 bis 38.968) | 34.360 (32.411 bis 44.448) | 33.653 (29.520 bis 42.437) |
| einem Modul, Seite und Modul mit 101 Zeilen | 22.926 (21.781 bis 27.502) | 22.538 (20.418 bis 32.794) | 22.882 (21.845 bis 30.910) | 22.557 (21.555 bis 32.765) |
| der Seite eines Projekts mit einem Crate | 7.142 (6.382 bis 8.244) | 7.183 (6.183 bis 8.993) | 7.154 (6.156 bis 8.189) | 7.152 (6.366 bis 10.030) |

Abstände der Mediane in Prozent:

| Anfrage nach einer Änderung von | 0.1.48, seine Kopie gegen es | 0.1.49, seine Kopie gegen es | 0.1.49 gegen 0.1.48 | 0.1.49, Kopie, gegen 0.1.48, Kopie | 0.1.49, Kopie, gegen 0.1.48 | 0.1.49 gegen 0.1.48, Kopie |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 Zeilen | -0.94 | +0.21 | -0.37 | +0.79 | -0.16 | +0.58 |
| 59 Zeilen | -0.26 | -0.56 | -0.26 | -0.56 | -0.81 | +0.00 |
| 196 Zeilen | +0.40 | -2.06 | +2.00 | -0.49 | -0.09 | +1.60 |
| einem Modul, Seite und Modul mit 101 Zeilen | -1.69 | -1.42 | -0.19 | +0.08 | -1.61 | +1.53 |
| der Seite eines Projekts mit einem Crate | +0.57 | -0.03 | +0.17 | -0.43 | +0.14 | -0.40 |

Der Median der 32 Runden, die jeder Platz sah, über alle vier Programme:

| Anfrage nach einer Änderung von | Platz 0 | Platz 1 | Platz 2 | Platz 3 | höchster gegen niedrigsten, Prozent |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 Zeilen | 6.262 | 6.291 | 6.237 | 6.250 | 0.87 |
| 59 Zeilen | 7.725 | 7.726 | 7.771 | 7.764 | 0.60 |
| 196 Zeilen | 33.895 | 33.699 | 34.061 | 34.030 | 1.07 |
| einem Modul, Seite und Modul mit 101 Zeilen | 22.699 | 22.609 | 22.889 | 22.717 | 1.24 |
| der Seite eines Projekts mit einem Crate | 7.170 | 7.142 | 7.056 | 7.217 | 2.28 |

- **Die Kontrolle hält für 196 Zeilen nicht:** Die beiden Dateien von 0.1.49 liegen 2.06 Prozent
  auseinander, 34.360 und 33.653 ms, wo die beiden Dateien von 0.1.48 0.40 Prozent
  auseinanderliegen. Für 7 Zeilen liegen die Paare 0.94 und 0.21 Prozent auseinander und für das
  Modul 1.69 und 1.42 Prozent. Nach der festgelegten Bedingung ist der Lauf ein Suchlauf.
- **0.1.49 gegen 0.1.48:** zwischen 1.61 Prozent darunter und 2.00 Prozent darüber, über alle vier
  Paarungen einer Datei der einen Version mit einer Datei der anderen: innerhalb des Abstands von
  0.1.49 zu sich selbst in diesem Lauf. Er zeigt keinen Unterschied und schließt keinen unter etwa 2
  Prozent aus.
- **Die Plätze** unterscheiden sich um höchstens 1.24 Prozent für die drei Seiten der Bedingung und
  um 2.28 Prozent für die Seite mit einem Crate.

### Die vollständige Messung von 0.1.49

Jede Phase von `measure.py` lief zweimal, jedes Mal in einem eigens dafür neu angelegten Checkout
mit einem eigenen Cache-Ordner, auf `413cefbf`, dessen `src` das des Kandidaten ist: eine Kontrolle
von 06:51 bis 07:25 und die Messung von 07:32 bis 09:00, dann eine Kontrolle von 09:02 bis 09:35 und
die Messung von 09:35 bis 11:21 am 2027-01-02, alle nach dem Start der Maschine. Die Programme sind
0.1.48, wie von crates.io installiert, und 0.1.49 aus seinem paketierten Crate, auf Pfaden derselben
Länge; die Kontrolle ist 0.1.48 gegen eine Kopie seiner Datei. Gestartet über
`research/2026-12-30-0.1.47/measurement/measure047.py` mit `--load 24`, wie für 0.1.47 und 0.1.48;
kein Lauf musste auf diese Last warten. Das Protokoll nennt, was andere Prozesse in jedem Lauf
nutzten: 0.09 bis 3.11 Prozessoren in den 30 Läufen der ersten Messung und 0.62 bis 4.72 in den 12
Läufen ihrer Kontrolle; 0.09 bis 4.01 in den 12 Läufen der zweiten Kontrolle. **Die zweite Messung
endete unter einer fremden Last:** Ihre ersten 20 Läufe sahen 0.09 bis 3.02 Prozessoren von anderen
genutzt, und ihre letzten zehn, von 11:18 bis 11:21, 4.76 bis 19.25, bei einer Last von bis zu
22.19. Diese zehn sind der dritte Lauf der Schnittstelle und je drei Läufe des Playgrounds, des
Projekts mit einem Crate und der Instanzen; keiner von ihnen steht in den Tabellen unten, und wo sie
weiter unten in eine Spanne eingehen, wird diese Spanne für die erste Messung allein angegeben.

Bei drei Läufen hält die Kontrolle für 10 der 25 Zeilen in der ersten Messung und für 12 in der
zweiten, wenn die Bibliotheken vor jedem Lauf aus dem Seitencache entfernt wurden, und für 19 und
18, wenn die Bibliotheken neu geschrieben wurden. Eine Zeile, deren Kontrolle nicht hält, ist ein
Suchlauf, was immer sie zeigt; auf einer Maschine fast ohne fremde Last sind das mit den entfernten
Bibliotheken immer noch mehr als die Hälfte der Zeilen, die meisten davon die Anfragen von 0.15 bis
0.5 ms: Dieselben Bytes liegen dort bis 18.6 Prozent auseinander (`waiting.rs` in der ersten
Messung). Der Median der Mediane von drei Läufen im Wechsel mit dem niedrigsten und dem höchsten,
Millisekunden, weniger ist besser, Bibliotheken entfernt; die erste Messung:

| Messung | Messwerte | 0.1.48, Median von drei Läufen | 0.1.49, Median von drei Läufen | 0.1.49 gegen 0.1.48, Prozent | dasselbe Programm zweimal, Prozent | zählt als |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Prozessstart, bis der Port offen ist | 20 | 7.486 (7.064 bis 7.548) | 7.138 (7.083 bis 7.144) | -4.6 | -3.7 | Suchlauf |
| Erste Anfrage eines frischen Prozesses | 20 | 41.294 (34.593 bis 41.975) | 34.913 (34.591 bis 36.191) | -15.5 | -2.0 | Beleg¹ |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.175 (0.167 bis 0.190) | 0.190 (0.151 bis 0.206) | +8.6 | -4.1 | Suchlauf |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.514 (6.496 bis 6.627) | 6.558 (6.345 bis 6.569) | +0.7 | -0.3 | Beleg |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 8.224 (8.126 bis 8.283) | 8.245 (8.072 bis 8.270) | +0.3 | -0.1 | Beleg |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.653 (10.652 bis 10.747) | 10.580 (10.138 bis 10.640) | -0.7, Spannen getrennt | +0.7 | Beleg |
| Anfrage fib(27), interpretiert | 30 | 32.767 (32.539 bis 33.026) | 31.471 (31.464 bis 32.509) | -4.0, Spannen getrennt | +2.1 | Suchlauf |
| fib(27) natives Rust, im Prozess | 300 | 0.548 (0.533 bis 0.562) | 0.561 (0.550 bis 0.565) | +2.4 | +0.0 | Beleg |
| Anfrage, vom Schrittlimit gestoppt | 10 | 500.750 (498.888 bis 502.737) | 490.051 (487.653 bis 494.233) | -2.1, Spannen getrennt | -0.6 | Beleg |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 36.627 (36.046 bis 37.035) | 36.317 (35.871 bis 36.594) | -0.8 | +0.2 | Beleg |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 25.338 (25.137 bis 26.095) | 25.312 (24.576 bis 25.317) | -0.1 | +0.7 | Beleg |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 144.784 (133.569 bis 155.947) | 155.921 (144.837 bis 157.120) | +7.7 | -8.4 | Suchlauf |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.440 (0.438 bis 0.448) | 0.429 (0.418 bis 0.436) | -2.5, Spannen getrennt | -2.2 | Suchlauf |
| Liste, aus der Ablage gelesen | 300 | 0.416 (0.396 bis 0.428) | 0.394 (0.393 bis 0.394) | -5.3, Spannen getrennt | -9.1 | Suchlauf |
| `doubled.rs` | 2,000 | 0.166 (0.163 bis 0.184) | 0.166 (0.159 bis 0.185) | +0.0 | +14.0 | Suchlauf |
| `numbers.rs` | 2,000 | 0.461 (0.457 bis 0.500) | 0.451 (0.450 bis 0.495) | -2.2 | -6.7 | Suchlauf |
| `shapes.rs` | 2,000 | 0.378 (0.370 bis 0.379) | 0.372 (0.370 bis 0.410) | -1.6 | -8.6 | Suchlauf |
| `collections.rs` | 2,000 | 1.031 (1.019 bis 1.036) | 1.021 (1.018 bis 1.093) | -1.0 | -5.5 | Suchlauf |
| `abstractions.rs` | 2,000 | 0.387 (0.374 bis 0.389) | 0.383 (0.378 bis 0.390) | -1.0 | -3.8 | Suchlauf |
| `system.rs` | 2,000 | 0.483 (0.480 bis 0.486) | 0.487 (0.484 bis 0.493) | +0.8 | -8.1, Spannen getrennt | Suchlauf |
| `waiting.rs` | 2,000 | 0.250 (0.221 bis 0.259) | 0.225 (0.224 bis 0.233) | -10.0 | -18.6 | Suchlauf |
| `details.rs` | 2,000 | 0.826 (0.802 bis 0.844) | 0.800 (0.798 bis 0.815) | -3.1 | +2.8 | Suchlauf |
| `math.rs` | 2,000 | 3.264 (3.168 bis 3.366) | 3.128 (3.110 bis 3.159) | -4.2, Spannen getrennt | +0.6 | Beleg |
| `integers.rs` | 2,000 | 8.425 (8.307 bis 8.471) | 8.443 (8.292 bis 8.462) | +0.2 | +0.7 | Beleg |
| `vorgaenge.rs` mit `records.rs` | 2,000 | 0.328 (0.320 bis 0.343) | 0.337 (0.331 bis 0.338) | +2.7 | -5.6 | Suchlauf |

¹ Die Kontrolle hält, aber der Abstand kommt nicht von der Version: Die erste Anfrage eines frischen
Prozesses hat in diesen Tabellen zwei Stufen, etwa 34.6 bis 36.2 ms und etwa 40.3 bis 42.0 ms. Hier
lagen zwei der drei Läufe von 0.1.48 auf der höheren; in der zweiten Messung waren es zwei der drei
Läufe von 0.1.49.

Die zweite Messung:

| Messung | Messwerte | 0.1.48, Median von drei Läufen | 0.1.49, Median von drei Läufen | 0.1.49 gegen 0.1.48, Prozent | dasselbe Programm zweimal, Prozent | zählt als |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Prozessstart, bis der Port offen ist | 20 | 7.114 (7.060 bis 7.168) | 7.403 (7.054 bis 7.698) | +4.1 | -1.7 | Beleg² |
| Erste Anfrage eines frischen Prozesses | 20 | 35.223 (34.318 bis 35.957) | 40.324 (35.489 bis 40.542) | +14.5 | +2.5 | Suchlauf |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.194 (0.153 bis 0.206) | 0.190 (0.189 bis 0.210) | -2.1 | -15.5 | Suchlauf |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.556 (6.482 bis 6.571) | 6.463 (6.461 bis 6.601) | -1.4 | -2.2 | Suchlauf |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 8.264 (8.222 bis 8.268) | 8.252 (8.233 bis 8.290) | -0.1 | -0.1 | Beleg |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.654 (10.643 bis 10.803) | 10.623 (10.369 bis 10.718) | -0.3 | -0.1 | Beleg |
| Anfrage fib(27), interpretiert | 30 | 32.810 (32.621 bis 33.240) | 31.577 (31.152 bis 31.767) | -3.8, Spannen getrennt | -2.6 | Suchlauf |
| fib(27) natives Rust, im Prozess | 300 | 0.559 (0.544 bis 0.575) | 0.553 (0.537 bis 0.575) | -1.1 | +2.1 | Suchlauf |
| Anfrage, vom Schrittlimit gestoppt | 10 | 507.737 (495.259 bis 510.564) | 488.353 (488.145 bis 488.655) | -3.8, Spannen getrennt | -1.4 | Beleg |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 36.503 (36.115 bis 36.812) | 36.499 (36.224 bis 36.788) | -0.0 | +1.1 | Beleg |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 25.211 (25.194 bis 25.275) | 25.223 (25.202 bis 25.388) | +0.0 | +1.6 | Beleg |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 166.850 (133.955 bis 167.046) | 167.250 (155.888 bis 168.582) | +0.2 | -0.0 | Beleg |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.423 (0.421 bis 0.424) | 0.431 (0.431 bis 0.452) | +1.9, Spannen getrennt | +3.6 | Suchlauf |
| Liste, aus der Ablage gelesen | 300 | 0.393 (0.391 bis 0.436) | 0.388 (0.381 bis 0.427) | -1.3 | +5.6 | Suchlauf |
| `doubled.rs` | 2,000 | 0.171 (0.170 bis 0.172) | 0.191 (0.188 bis 0.194) | +11.7, Spannen getrennt | +3.6 | Suchlauf |
| `numbers.rs` | 2,000 | 0.451 (0.446 bis 0.500) | 0.454 (0.446 bis 0.465) | +0.7 | +0.9, Spannen getrennt | Suchlauf |
| `shapes.rs` | 2,000 | 0.377 (0.371 bis 0.416) | 0.364 (0.364 bis 0.372) | -3.4 | -2.9 | Suchlauf |
| `collections.rs` | 2,000 | 1.077 (1.027 bis 1.089) | 1.022 (1.016 bis 1.097) | -5.1 | +0.6 | Beleg |
| `abstractions.rs` | 2,000 | 0.381 (0.378 bis 0.383) | 0.382 (0.381 bis 0.387) | +0.3 | -1.3 | Beleg |
| `system.rs` | 2,000 | 0.487 (0.482 bis 0.529) | 0.484 (0.479 bis 0.492) | -0.6 | -0.2 | Beleg |
| `waiting.rs` | 2,000 | 0.257 (0.229 bis 0.264) | 0.228 (0.226 bis 0.254) | -11.3 | -5.2 | Suchlauf |
| `details.rs` | 2,000 | 0.809 (0.801 bis 0.824) | 0.824 (0.794 bis 0.849) | +1.9 | -0.4 | Beleg |
| `math.rs` | 2,000 | 3.267 (3.240 bis 3.271) | 3.224 (3.214 bis 3.339) | -1.3 | -2.3 | Suchlauf |
| `integers.rs` | 2,000 | 8.479 (8.248 bis 8.546) | 8.778 (8.588 bis 8.993) | +3.5, Spannen getrennt | -0.5 | Beleg |
| `vorgaenge.rs` mit `records.rs` | 2,000 | 0.379 (0.360 bis 0.379) | 0.352 (0.348 bis 0.353) | -7.1, Spannen getrennt | +8.7 | Suchlauf |

² Die Kontrolle hält, aber die Zeile zeigt keine Richtung: Dieselbe Zeile lautet -4.6 Prozent in der
ersten Messung, wo ihre Kontrolle nicht hält, und +0.1 und -1.3 Prozent mit den Bibliotheken
geschrieben.

- **fib(27) liegt in allen vier Tabellen unter 0.1.48,** 1.4 bis 4.0 Prozent, mit getrennten
  Spannen, wie in den Runden oben; die Kontrolle dieser Form hält dafür in den zwei Tabellen mit den
  Bibliotheken geschrieben (0.4 und 0.5 Prozent zwischen denselben Bytes) und nicht in den zwei mit
  den Bibliotheken entfernt (2.1 und 2.6 Prozent). Die vom Schrittlimit gestoppte Anfrage liegt 1.6
  bis 3.8 Prozent darunter, und ihre Kontrolle hält in allen vier Tabellen (0.6 bis 2.0 Prozent).
  Keines von beiden wird Gewinn genannt: `src` ist auf diesem Pfad unverändert, und nach einer
  Ursache wurde nicht gesucht.
- **Die erste Anfrage eines frischen Prozesses hat zwei Stufen und zeigt keine Richtung.** Mit den
  Bibliotheken entfernt liegt ein Lauf bei etwa 35 ms oder bei etwa 41 ms, und die Zeilen lauten
  -15.5 und +14.5 Prozent, weil die höhere Stufe in der ersten Messung auf 0.1.48 fiel und in der
  zweiten auf 0.1.49: Sie sagen nichts über die Versionen. Mit den Bibliotheken geschrieben lauten
  sie +1.0 Prozent mit getrennten Spannen, 33.099 neben 32.770 ms, wo die Kontrolle 1.8 Prozent
  auseinanderlag, und +0.6 Prozent, 34.238 neben 34.039 ms, wo die Kontrolle nicht hält. Die 2.1 bis
  2.6 Prozent, die der Abschnitt von 0.1.48 gegenüber 0.1.47 fand, werden dadurch weder bestätigt
  noch widerlegt. M20 in `CONTRIBUTING.md` bleibt offen, und die zwei Stufen, deren Ursache nicht
  bekannt ist, sind sein neuer Teil.
- **Die Anfragen nach einer Änderung zeigen keinen Unterschied:** für 7 Zeilen +0.7, -0.5, -1.4 und
  +0.8 Prozent über die vier Tabellen, für 196 Zeilen -0.8, -0.7, -0.0 und -0.1 Prozent, für das
  Modul -0.1, +0.7, +0.0 und -0.7 Prozent. Das Stocken der Platte und die zwei Stufen, die der
  Abschnitt von 0.1.48 für diese Zeilen beschreibt, traten nicht auf.
- **Der Prozessstart, bis der Port offen ist:** -4.6 und +4.1 Prozent mit den Bibliotheken entfernt,
  +0.1 und -1.3 Prozent mit ihnen geschrieben, 7.009 bis 7.486 ms in jedem Median. Keine Richtung.
- **Mit den Bibliotheken vor jedem Lauf neu geschrieben** sind die Tabellen `table-a-written.txt`
  und `table-b-written.txt` neben der Rohausgabe.

Die Phasen, die ein Programm messen, haben keinen zweiten Arm und damit keine Kontrolle. Die erste
Messung lief fast ohne fremde Last und das Ende der zweiten unter ihr, wie oben gesagt:

- **`endurance`, sechs Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.7 bis 36.4 ms
  mit einem Client und 36.0 bis 38.4 ms mit vier Clients auf vier Seiten, und 99.3 bis 103.6 ms,
  während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines Clients hält der
  Analyseprozess 52.4 bis 63.6 MiB anonymen Speicher.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen in beiden Messungen 43.5 MiB anonymen Speicher, der Analyseprozess
  106.2 und 113.3 MiB mit 0.1.49 und 107.0 und 105.9 MiB mit 0.1.48.
- **Der lange Lauf, vier Clients auf vier Seiten:** 100,000 Vorbereitungen mit 0.1.49 und 20,000 mit
  0.1.48, wie es die Phase tut. Nach 20,000 Vorbereitungen halten der Server und seine vier
  Analyseprozesse 227.5 und 238.0 MiB anonymen Speicher mit 0.1.49 neben 222.9 und 220.2 MiB mit
  0.1.48 in denselben zwei Messungen: 2 und 8 Prozent mehr, wobei die zwei Werte von 0.1.49 10.5 MiB
  auseinanderliegen und die von 0.1.48 2.7 MiB; der höchste Wert von 0.1.48 in der ersten Messung
  war 239.1 MiB, bei 12,000 Vorbereitungen. Zwei Läufe jeder Version zeigen weder einen Unterschied,
  noch schließen sie einen aus. Nach 100,000 Vorbereitungen hält 0.1.49 246.2 und 252.3 MiB, mit dem
  höchsten Wert am Ende in der ersten Messung und 253.7 MiB bei 96,000 in der zweiten. 0.1.48 lief
  hier nicht so weit; sein Abschnitt nennt 235.0 und 248.8 MiB, gemessen unter einem anderen Kernel
  und unter der fremden Last, und die beiden lassen sich nicht nebeneinanderstellen. Offen als M21
  in `CONTRIBUTING.md`.
- **Die Schnittstelle, drei Läufe der ersten Messung:** Die erste Anfrage nach einer Änderung der
  Seite mit 8 Zeilen dauert im Median über die vier Wege 6.072 bis 7.050 ms, mit einem Lauf der
  Schnittstelle über HTTP bei 12.468 ms; der Seite mit 196 Zeilen 33.446 bis 35.639 ms, mit einem
  Lauf über MCP auf der Standardeingabe bei 46.201 ms. In der zweiten Messung, deren dritter Lauf
  unter der fremden Last lag, sind die Spannen 5.865 bis 41.959 ms und 34.241 bis 44.562 ms.
- **Der Playground, drei Läufe mit 15 Sitzungen in der ersten Messung:** Ein Speichern, bis die
  Vorschau es zeigt, dauert im Median 21.49 bis 21.69 ms; beide Prozesse einer Sitzung halten nach
  ihrer ersten Vorschau 133.6 bis 133.7 MiB, wo der Abschnitt von 0.1.48 133.4 bis 133.6 MiB nennt.
  Gemessen mit dem Release-Build des Checkouts, wie es die Phase tut. Unter der fremden Last der
  zweiten Messung: 20.60 bis 22.92 ms.
- **Ein Projekt mit einem Crate, drei Läufe in der ersten Messung:** Der erste Start bereitet die
  Abhängigkeiten in 375 bis 516 ms vor, spätere Starts dauern 132.84 bis 136.73 ms; die Anfrage nach
  einer Änderung der Seite dauert im Median 6.68 bis 7.24 ms, nach einer Änderung von `Cargo.toml`
  133.08 bis 137.00 ms. Mit einem Paket mit anderen Überlaufprüfungen dauert die erste Vorbereitung
  696 bis 707 ms, spätere Starts 250.64 bis 258.41 ms und die Anfrage nach einer Änderung von
  `Cargo.toml` 249.06 bis 252.19 ms. Unter der fremden Last der zweiten Messung lauten dieselben
  Zeilen 599 bis 933 ms, 150.76 bis 395.29 ms, 8.49 bis 9.17 ms und 167.63 bis 176.59 ms, und sie
  sagen nichts über die Version. **Nicht getrennt gemessen:** was die neue Prüfung des Ordners eines
  Projekts und das Entfernen der Läufe beendeter Server bei der ersten Vorbereitung eines Servers
  kosten; sie liegen in diesen Zeilen, die keinen zweiten Arm haben.

### Der Start von 0.1.49

Die Phase `pause`, 15 Starts je Pause vor der ersten Anfrage, Mediane in Millisekunden, weniger ist
besser, ohne eigene Kontrolle; in den zwei Kontrollen ergaben die beiden Dateien von 0.1.48 34.4 und
31.9 ms und 33.2 und 34.5 ms ohne Pause und 21.2 bis 23.4 ms mit einer:

| Pause vor der ersten Anfrage, s | 0.1.48, erste Messung | 0.1.49, erste Messung | 0.1.48, zweite Messung | 0.1.49, zweite Messung |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 35.0 | 37.3 | 34.5 | 34.4 |
| 0.2 | 23.1 | 23.1 | 22.9 | 23.1 |
| 0.5 | 23.1 | 23.2 | 23.3 | 22.8 |
| 1.0 | 23.2 | 23.1 | 23.1 | 23.0 |

Ohne Pause ergibt 0.1.49 in der ersten Messung 37.3 neben 35.0 ms und in der zweiten 34.4 neben 34.5
ms, und die beiden Dateien von 0.1.48 lagen in der ersten Kontrolle 2.5 ms auseinander. Kein
Unterschied zwischen den Versionen ist gezeigt.

## 0.1.48

0.1.48 lässt eine Seite unter Linux auf eine Zeit warten (`thread::sleep`, `park_timeout`,
`Condvar::wait_timeout`, `recv_timeout`), beantwortet `available_parallelism` und schreibt die Zeile
von `cache prune`, bevor es einen Ordner entfernt. Nichts davon liegt auf dem Pfad einer Anfrage,
die nicht wartet. Gemessen am 2026-12-31 mit dem aus dem paketierten Crate installierten Programm,
2,894,088 Bytes (sha256 `e5591899024984dd`, dieselben Bytes aus dem Checkout und aus
`cargo install --path`), gegen 0.1.47, wie von crates.io installiert, 2,872,176 Bytes (sha256
`4c8659e5772fe3b7`).

**Die Maschine war nicht ruhig, wie für 0.1.47, und keine Zahl dieses Abschnitts lässt sich mit
einer Zahl eines Abschnitts vor 0.1.47 vergleichen.** Ein anderer Nutzer der Maschine ließ den
ganzen Tag eine stetige Last von etwa 16 auf 32 logischen Prozessoren laufen; die Last lag während
der Runden im Wechsel am Nachmittag bei 17.6 bis 25.7 und der Druck der Platte bei 4.4 bis 16.4
Prozent über 300 s, höher als am Tag davor; der gekreuzte Lauf am Abend hatte eine Last von 16.1 bis
17.8 und fast keinen Druck der Platte, und die vollständige Messung dazwischen ist mit ihren eigenen
Zahlen beschrieben. Ob ein Vergleich zählt, entscheidet wie im Abschnitt von 0.1.47 die Kontrolle in
der Messung selbst: Dieselben Bytes laufen als zwei Dateien, und die beiden liegen höchstens 2
Prozent auseinander, mit Spannen, die überlappen. Und nach der Regel, der diese Version als erste
folgt (`CONTRIBUTING.md`, „Profiles“): Eine Kontrolle ist eine Ziehung, deshalb wird ein
Unterschied, den ein Dokument nennt, in zwei Läufen mit neu angelegten Ordnern gemessen.

### Die installierten Programme im Wechsel in 0.1.48

| | |
| --- | --- |
| Datum | 2026-12-31, von 14:52 bis 15:00 und von 15:00 bis 15:08 |
| Hardware | die Linux-Testmaschine, siehe „So wird gemessen“ |
| Programme | 0.1.40 und 0.1.47, wie von crates.io installiert; eine Kopie der Datei von 0.1.47; 0.1.48 aus seinem paketierten Crate außerhalb des Checkouts installiert; eine Kopie seiner Datei; jedes auf einen Pfad derselben Länge kopiert |
| Last | `fib(27)`, 30 Anfragen; 5 Anfragen, die das Schrittlimit beendet; 300 Anfragen von `/vorgaenge?status=offen` (`vorgaenge.rs` mit `records.rs`); jedes Programm in jeder Runde neu gestartet |
| Läufe | zwei Läufe mit neu angelegten Ordnern, je eine Runde, die nicht zählt, und 15 Runden in einer in jeder Runde neu gezogenen Reihenfolge (Seeds 20261231 und 20270101, vorher notiert); der Median der Mediane der Runden, für fib(27) mit der niedrigsten und der höchsten Runde |
| Die Maschine | fremde stetige Last: 17.9 bis 22.1 im ersten Lauf, 17.9 bis 22.6 im zweiten; Druck der Platte 10.3 bis 16.4 und 9.0 bis 10.7 Prozent über 300 s (`research/2026-12-30-0.1.48/measurement/`) |

Millisekunden, weniger ist besser:

| Programm | fib(27), erster Lauf | zweiter Lauf | Schrittlimit, erster Lauf | zweiter Lauf | `vorgaenge.rs`, erster Lauf | zweiter Lauf |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 wie installiert | 32.972 (32.700 bis 36.607) | 32.858 (32.684 bis 48.942) | 510.640 | 508.179 | 0.477 | 0.475 |
| 0.1.47 wie installiert | 33.967 (33.445 bis 42.267) | 33.960 (33.302 bis 47.552) | 522.509 | 522.178 | 0.477 | 0.477 |
| 0.1.47, eine Kopie derselben Datei | 33.799 (33.467 bis 47.634) | 33.829 (33.399 bis 50.761) | 520.960 | 521.617 | 0.478 | 0.482 |
| 0.1.48 aus seinem paketierten Crate | 32.957 (32.650 bis 44.840) | 32.871 (32.622 bis 48.757) | 509.118 | 513.030 | 0.475 | 0.475 |
| 0.1.48, eine Kopie derselben Datei | 32.977 (32.616 bis 46.204) | 32.927 (32.591 bis 34.420) | 510.972 | 509.588 | 0.477 | 0.475 |

-  **Die Kontrolle hält in beiden Läufen.** Die beiden Dateien von 0.1.47 liegen für fib(27) 0.5 und
  0.4 Prozent auseinander und 0.3 und 0.1 Prozent für das Schrittlimit; die beiden Dateien von
  0.1.48 liegen für fib(27) 0.06 und 0.17 Prozent auseinander und 0.4 und 0.7 Prozent für das
  Schrittlimit. Alle Spannen überlappen.
-  **fib(27):** 0.1.48 liegt in beiden Läufen 3.0 und 3.2 Prozent unter 0.1.47 wie installiert und
  innerhalb von 0.05 Prozent der festen Version 0.1.40 (0.05 darunter und 0.04 darüber). Das liegt
  unter der Schwelle von 4 Prozent und wird nicht Gewinn genannt: Nichts in 0.1.48 ändert diesen
  Pfad, und der Abschnitt „Was die Länge eines Textes im Programm wert ist“ zeigt Builds einer
  Quelle, die 1.6 Prozent auseinanderliegen.
-  **Die vom Schrittlimit gestoppte Anfrage:** 2.6 und 1.7 Prozent unter 0.1.47, 0.3 Prozent unter
  und 1.0 Prozent über 0.1.40.
-  **0.1.47, wie von crates.io installiert, liegt hier für fib(27) 3.0 und 3.4 Prozent über
  0.1.40.** Der Abschnitt von 0.1.47 maß das Programm aus seinem paketierten Crate, 2,872,096 Bytes,
  und fand es 0.2 und 1.2 Prozent über 0.1.40; das Programm, das crates.io ausliefert, hat 2,872,176
  Bytes, und dies ist seine erste Messung in Runden. Weiterhin unter 4 Prozent, und genannt, weil es
  mehr ist, als der Abschnitt von 0.1.47 sagt.
-  **`vorgaenge.rs`:** 0.475 bis 0.482 ms mit jedem Programm, mit denselben 9957 Schritten.
-  Einzelne Runden liegen in beiden Läufen hoch, bis 50.761 ms für fib(27) und 801.156 ms am
  Schrittlimit. Die Mediane der Runden verschieben sie nicht.

### Die Anfrage nach einer Änderung im Wechsel in 0.1.48

| | |
| --- | --- |
| Datum | 2026-12-31, von 15:09 bis 15:32 und von 15:33 bis 16:11 |
| Programme | 0.1.47, wie von crates.io installiert, eine Kopie seiner Datei, 0.1.48 aus seinem paketierten Crate, eine Kopie seiner Datei; jedes auf einem Pfad derselben Länge |
| Last | wie im Abschnitt von 0.1.47: 100 Anfragen nach einer Änderung von `doubled.rs` (7 Zeilen), von `scope.rs` (59 Zeilen) und von `abstractions.rs` (196 Zeilen); 100 nach einer Änderung von `records.rs` neben `vorgaenge.rs`; 20 nach einer Änderung der Seite des Projekts von `research/2026-12-04-first-crate/`; für jede der drei in jeder Runde ein neu gestarteter Server; ein Ordner der Seite für alle Programme, die Cache-Ordner mit Namen derselben Länge |
| Läufe | zwei Läufe mit neu angelegten Ordnern, je eine Runde, die nicht zählt, und 30 Runden in einer in jeder Runde neu gezogenen Reihenfolge (Seeds 20261231 und 20270101); der Median der Mediane der Runden mit der niedrigsten und der höchsten Runde |
| Die Maschine | fremde stetige Last 17.6 bis 25.7 im ersten Lauf und 18.1 bis 22.3 im zweiten; Druck der Platte 4.4 bis 9.0 und 5.3 bis 10.1 Prozent über 300 s (`research/2026-12-30-0.1.48/measurement/`) |

Millisekunden, weniger ist besser; erster Lauf:

| Anfrage nach einer Änderung von | 0.1.47 | 0.1.47, Kopie | 0.1.48 | 0.1.48, Kopie |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | 6.238 (5.525 bis 8.105) | 6.837 (5.706 bis 8.378) | 6.626 (5.347 bis 8.509) | 6.467 (5.703 bis 7.918) |
| 59 Zeilen | 7.718 (6.685 bis 10.099) | 8.105 (7.147 bis 10.802) | 7.893 (6.907 bis 10.800) | 7.912 (6.937 bis 10.122) |
| 196 Zeilen | 34.393 (28.585 bis 44.378) | 36.573 (30.346 bis 48.359) | 35.478 (29.028 bis 46.297) | 35.898 (29.569 bis 45.470) |
| einem Modul, Seite und Modul mit 101 Zeilen | 23.852 (19.516 bis 29.084) | 24.750 (21.150 bis 30.453) | 24.598 (20.929 bis 60.544) | 24.973 (20.631 bis 30.468) |
| der Seite eines Projekts mit einem Crate | 7.140 (6.271 bis 9.705) | 7.271 (6.553 bis 9.547) | 7.221 (6.302 bis 9.170) | 7.206 (6.407 bis 9.501) |

Zweiter Lauf:

| Anfrage nach einer Änderung von | 0.1.47 | 0.1.47, Kopie | 0.1.48 | 0.1.48, Kopie |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | 5.999 (5.549 bis 6.422) | 6.016 (5.726 bis 6.616) | 5.975 (5.647 bis 7.086) | 6.014 (5.773 bis 7.619) |
| 59 Zeilen | 7.325 (6.922 bis 8.263) | 7.460 (7.117 bis 8.863) | 7.489 (6.962 bis 9.351) | 7.413 (7.013 bis 9.528) |
| 196 Zeilen | 30.109 (28.351 bis 38.982) | 32.194 (29.164 bis 41.898) | 32.446 (28.884 bis 43.643) | 32.048 (28.927 bis 34.122) |
| einem Modul, Seite und Modul mit 101 Zeilen | 20.234 (19.420 bis 28.833) | 21.309 (19.621 bis 27.953) | 20.996 (19.801 bis 28.452) | 21.658 (19.744 bis 22.615) |
| der Seite eines Projekts mit einem Crate | 6.701 (6.395 bis 8.771) | 6.860 (6.445 bis 7.529) | 6.860 (6.345 bis 7.888) | 6.852 (6.619 bis 7.476) |

Abstände der Mediane in Prozent, erster Lauf und zweiter Lauf:

| Anfrage nach einer Änderung von | 0.1.47, seine Kopie gegen es | 0.1.48, seine Kopie gegen es | 0.1.48 gegen 0.1.47 | 0.1.48 gegen die Kopie von 0.1.47 |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | +9.60 und +0.28 | -2.40 und +0.65 | +6.22 und -0.40 | -3.09 und -0.68 |
| 59 Zeilen | +5.01 und +1.84 | +0.24 und -1.01 | +2.27 und +2.24 | -2.62 und +0.39 |
| 196 Zeilen | +6.34 und +6.92 | +1.18 und -1.23 | +3.15 und +7.76 | -2.99 und +0.78 |
| einem Modul, Seite und Modul mit 101 Zeilen | +3.76 und +5.31 | +1.52 und +3.15 | +3.13 und +3.77 | -0.61 und -1.47 |
| der Seite eines Projekts mit einem Crate | +1.83 und +2.37 | -0.21 und -0.12 | +1.13 und +2.37 | -0.69 und +0.00 |

-  **Die Kontrolle hält nicht, in keinem der beiden Läufe.** Die beiden Dateien von 0.1.47 liegen im
  ersten Lauf bis 9.60 Prozent auseinander und im zweiten bis 6.92 Prozent, und in beiden für 196
  Zeilen. Nach der Regel sind beide Läufe Suchläufe.
-  **Kein Unterschied zwischen 0.1.47 und 0.1.48 ist gezeigt.** 0.1.48 liegt zwischen 0.40 Prozent
  unter und 7.76 Prozent über 0.1.47 und zwischen 3.09 Prozent unter und 0.78 Prozent über der Kopie
  von 0.1.47: innerhalb des Abstands von 0.1.47 zu sich selbst. Weder ein Gewinn noch ein Verlust
  wird behauptet.
-  **Was diese zwei Läufe nicht ausschließen:** einen Unterschied bis zur Größe der Kontrolle, etwa
  10 Prozent für die kleinen Seiten und etwa 7 Prozent für 196 Zeilen.
-  **Ein Arm liegt einen ganzen Lauf lang niedrig, zweimal derselbe.** 0.1.47 wie installiert liegt
  in beiden Läufen für jede Seite unter seiner eigenen Kopie. Das ist, was M19 in `CONTRIBUTING.md`
  beschreibt: Ein Arm kann über einen Lauf mehrere Prozent tragen, die weder seine Bytes noch seine
  Pfade sind.

### Die Anfrage nach einer Änderung, Programme und Ordner gekreuzt, in 0.1.48

Weil die zwei Läufe oben nicht hielten, wurde ein weiterer Versuch festgelegt, bevor er lief, mit
seiner Lesart und dem, was zählen würde: Ein Arm ist ein Programm und seine Ordner, also wurden die
beiden gekreuzt. Vier Programme und vier Plätze, wobei ein Platz ein Cache-Ordner und die Ordner der
Seiten ist; acht lateinische Quadrate, sodass in 32 Runden jedes Programm 8-mal auf jedem Platz
lief; die Reihenfolge der Runden, die Reihenfolge innerhalb einer Runde und die Quadrate mit dem
Seed 20270102 gezogen, vorher notiert; ein Quadrat, das nicht zählt, in dem jedes Programm auf jedem
Platz seine Bibliothek vorbereitete; wie bisher für jede Seite ein neu gestarteter Server. Um als
Beleg zu zählen: beide Paare derselben Bytes höchstens 2 Prozent auseinander mit Spannen, die
überlappen, für 7 Zeilen, 196 Zeilen und das Modul. 2026-12-31, von 22:00 bis 22:22, fremde stetige
Last 16.1 bis 17.8, fast kein Druck der Platte (höchstens 0.1 Prozent über 60 s), was die zwei Läufe
oben nicht hatten (`research/2026-12-30-0.1.48/measurement/crossed.txt`).

Der Median von 32 Runden mit der niedrigsten und der höchsten, Millisekunden, weniger ist besser:

| Anfrage nach einer Änderung von | 0.1.47 | 0.1.47, Kopie | 0.1.48 | 0.1.48, Kopie |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | 5.793 (5.329 bis 8.281) | 5.758 (5.427 bis 7.336) | 5.814 (5.521 bis 7.923) | 5.840 (5.568 bis 7.867) |
| 59 Zeilen | 7.114 (6.704 bis 9.817) | 7.099 (6.770 bis 8.770) | 7.156 (6.765 bis 9.520) | 7.193 (6.810 bis 9.634) |
| 196 Zeilen | 30.271 (28.689 bis 43.315) | 30.319 (28.663 bis 40.974) | 30.319 (28.832 bis 43.849) | 30.474 (28.943 bis 44.068) |
| einem Modul, Seite und Modul mit 101 Zeilen | 21.097 (19.508 bis 28.513) | 21.012 (19.696 bis 28.693) | 21.144 (19.797 bis 29.862) | 21.123 (19.738 bis 29.335) |
| der Seite eines Projekts mit einem Crate | 6.543 (6.192 bis 8.091) | 6.518 (6.323 bis 8.618) | 6.542 (6.353 bis 8.000) | 6.546 (6.374 bis 8.683) |

Abstände der Mediane in Prozent:

| Anfrage nach einer Änderung von | 0.1.47, seine Kopie gegen es | 0.1.48, seine Kopie gegen es | 0.1.48 gegen 0.1.47 | 0.1.48, Kopie, gegen 0.1.47, Kopie |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | -0.60 | +0.45 | +0.36 | +1.42 |
| 59 Zeilen | -0.21 | +0.52 | +0.59 | +1.32 |
| 196 Zeilen | +0.16 | +0.51 | +0.16 | +0.51 |
| einem Modul, Seite und Modul mit 101 Zeilen | -0.40 | -0.10 | +0.22 | +0.53 |
| der Seite eines Projekts mit einem Crate | -0.38 | +0.06 | -0.02 | +0.43 |

Der Median der 32 Runden, die jeder Platz sah, über alle vier Programme:

| Anfrage nach einer Änderung von | Platz 0 | Platz 1 | Platz 2 | Platz 3 | höchster gegen niedrigsten, Prozent |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 Zeilen | 5.800 | 5.810 | 5.800 | 5.784 | 0.45 |
| 59 Zeilen | 7.127 | 7.143 | 7.106 | 7.119 | 0.52 |
| 196 Zeilen | 30.500 | 30.214 | 30.128 | 30.438 | 1.23 |
| einem Modul, Seite und Modul mit 101 Zeilen | 21.196 | 21.033 | 21.017 | 21.175 | 0.85 |
| der Seite eines Projekts mit einem Crate | 6.544 | 6.555 | 6.528 | 6.520 | 0.54 |

-  **Die Kontrolle hält für alle fünf.** Beide Paare derselben Bytes liegen höchstens 0.60 Prozent
  auseinander, und jede Spanne überlappt.
-  **0.1.48 gegen 0.1.47:** zwischen 0.02 Prozent darunter und 1.42 Prozent darüber, über alle vier
  Paarungen einer Datei der einen Version mit einer Datei der anderen. Für die Anfrage nach einer
  Änderung ist kein Unterschied gezeigt; die höchste Paarung bleibt unter den 2 Prozent, die als
  Bedingung festgelegt waren.
-  **Kein Platz liegt abseits:** Die vier Plätze unterscheiden sich um höchstens 1.23 Prozent (196
  Zeilen). In diesem Lauf trat die Wirkung von M19 nicht auf, weder mit einem Programm noch mit
  einem Ordner; er lief ohne Druck auf der Platte und sagt deshalb nicht, was in den zwei Läufen
  oben die 6 bis 10 Prozent eines Arms trug.

### Die vollständige Messung von 0.1.48

Jede Phase von `measure.py` lief zweimal, jedes Mal in einem eigens dafür neu angelegten Checkout
mit einem eigenen Cache-Ordner, auf `eb81b35c`: eine Kontrolle von 17:05 bis 17:39 und die Messung
von 17:43 bis 19:16, dann eine Kontrolle von 19:33 bis 20:10 und die Messung von 20:10 bis 22:00 am
2026-12-31. Die Programme sind 0.1.47, wie von crates.io installiert, und 0.1.48 aus seinem
paketierten Crate, auf Pfaden derselben Länge; die Kontrolle ist 0.1.47 gegen eine Kopie seiner
Datei. Gestartet über `research/2026-12-30-0.1.47/measurement/measure047.py` mit `--load 24`, wie
für 0.1.47. Das Protokoll nennt, was andere Prozesse in jedem Lauf nutzten: 13.2 bis 15.1
Prozessoren in den 30 Läufen der ersten Messung und 13.2 bis 16.2 in denen der zweiten, 14.5 bis
15.2 und 14.1 bis 15.3 in den 12 Läufen jeder Kontrolle.

Eine erste Kontrolle um 16:14 endete nach 11 Minuten ohne eine Tabelle: Ein in dieser Version zu den
Hilfen der Tests hinzugefügter Wächter hatte die zwei Tests zerbrochen, die die Messung startet
(siehe „Fehler“ im Changelog). Sie wurden in `eb81b35c` repariert, in drei Zeilen zweier Tests;
`src` ist das von `a3d7b138`, und das gemessene Programm ist das des paketierten Crates.

Bei drei Läufen hält die Kontrolle für 10 der 25 Zeilen in der ersten Messung und für 13 in der
zweiten, wenn die Bibliotheken vor jedem Lauf aus dem Seitencache entfernt wurden, und für 13 und
11, wenn die Bibliotheken neu geschrieben wurden. Eine Zeile, deren Kontrolle nicht hält, ist ein
Suchlauf, was immer sie zeigt. Der Median der Mediane von drei Läufen im Wechsel mit dem niedrigsten
und dem höchsten, Millisekunden, weniger ist besser, Bibliotheken entfernt; die erste Messung:

| Messung | Messwerte | 0.1.47, Median von drei Läufen | 0.1.48, Median von drei Läufen | 0.1.48 gegen 0.1.47, Prozent | dasselbe Programm zweimal, Prozent | zählt als |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Prozessstart, bis der Port offen ist | 20 | 7.368 (7.139 bis 8.829) | 8.605 (7.253 bis 8.649) | +16.8 | +0.4 | Beleg¹ |
| Erste Anfrage eines frischen Prozesses | 20 | 34.675 (33.704 bis 35.495) | 35.410 (34.716 bis 35.776) | +2.1 | +0.8 | Beleg |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.165 (0.160 bis 0.171) | 0.168 (0.167 bis 0.175) | +1.8 | +7.0 | Suchlauf |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.351 (6.157 bis 6.357) | 6.417 (6.295 bis 6.743) | +1.0 | -1.6 | Beleg |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.988 (7.492 bis 8.171) | 8.213 (8.042 bis 8.642) | +2.8 | -0.7 | Beleg |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.283 (10.085 bis 10.805) | 10.293 (10.257 bis 11.130) | +0.1 | -0.7 | Beleg |
| Anfrage fib(27), interpretiert | 30 | 34.406 (34.311 bis 35.773) | 33.149 (32.995 bis 33.297) | -3.7, Spannen getrennt | +3.4, Spannen getrennt | Suchlauf |
| fib(27) natives Rust, im Prozess | 300 | 0.652 (0.605 bis 0.665) | 0.609 (0.606 bis 0.658) | -6.6 | -7.5 | Suchlauf |
| Anfrage, vom Schrittlimit gestoppt | 10 | 533.482 (518.783 bis 548.783) | 536.811 (511.464 bis 561.557) | +0.6 | +1.1, Spannen getrennt | Suchlauf |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 37.054 (31.819 bis 37.065) | 39.376 (36.508 bis 39.474) | +6.3 | +0.7 | Beleg² |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 25.570 (22.428 bis 25.644) | 26.299 (25.401 bis 26.413) | +2.9 | -6.8 | Suchlauf |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 155.896 (144.906 bis 166.846) | 167.013 (155.849 bis 167.110) | +7.1 | +27.1 | Suchlauf |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.423 (0.419 bis 0.459) | 0.418 (0.409 bis 0.439) | -1.2 | +10.0 | Suchlauf |
| Liste, aus der Ablage gelesen | 300 | 0.402 (0.399 bis 0.435) | 0.414 (0.382 bis 0.418) | +3.0 | +2.8 | Suchlauf |
| `doubled.rs` | 2,000 | 0.169 (0.169 bis 0.174) | 0.163 (0.153 bis 0.186) | -3.6 | -10.6 | Suchlauf |
| `numbers.rs` | 2,000 | 0.464 (0.457 bis 0.476) | 0.445 (0.440 bis 0.466) | -4.1 | -3.0 | Suchlauf |
| `shapes.rs` | 2,000 | 0.376 (0.372 bis 0.411) | 0.362 (0.361 bis 0.370) | -3.7, Spannen getrennt | -0.5 | Beleg |
| `collections.rs` | 2,000 | 1.071 (1.071 bis 1.077) | 1.046 (1.042 bis 1.067) | -2.3, Spannen getrennt | -1.7 | Beleg |
| `abstractions.rs` | 2,000 | 0.390 (0.380 bis 0.394) | 0.368 (0.364 bis 0.406) | -5.6 | -2.2 | Suchlauf |
| `system.rs` | 2,000 | 0.502 (0.490 bis 0.511) | 0.475 (0.468 bis 0.516) | -5.4 | -2.5 | Suchlauf |
| `waiting.rs` | 2,000 | 0.222 (0.219 bis 0.229) | 0.215 (0.211 bis 0.252) | -3.2 | +4.9 | Suchlauf |
| `details.rs` | 2,000 | 0.835 (0.830 bis 0.838) | 0.823 (0.811 bis 0.841) | -1.4 | +2.6 | Suchlauf |
| `math.rs` | 2,000 | 3.287 (3.254 bis 3.301) | 3.241 (3.170 bis 3.287) | -1.4 | -1.0 | Beleg |
| `integers.rs` | 2,000 | 8.883 (8.705 bis 9.552) | 8.786 (8.764 bis 8.854) | -1.1 | -1.4, Spannen getrennt | Suchlauf |
| `vorgaenge.rs` mit `records.rs` | 2,000 | 0.343 (0.342 bis 0.345) | 0.347 (0.336 bis 0.347) | +1.2 | +0.9 | Beleg |

¹ Die Kontrolle hält, aber der Abstand kommt nicht von der Version: Der Start hat zwei Stufen, mit
beiden Programmen und in der Kontrolle der anderen Tabelle, und die Zeile lautet -9.7 Prozent mit
den Bibliotheken geschrieben. Was die Stufen sind, ist nicht bekannt.

² Die Kontrolle hält, aber der Abstand kommt nicht von der Version: Mit den Bibliotheken geschrieben
lautet dieselbe Zeile -16.5 Prozent. Das sind die zwei Stufen von M19, deren Ursache nicht bekannt
ist.

Die zweite Messung:

| Messung | Messwerte | 0.1.47, Median von drei Läufen | 0.1.48, Median von drei Läufen | 0.1.48 gegen 0.1.47, Prozent | dasselbe Programm zweimal, Prozent | zählt als |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Prozessstart, bis der Port offen ist | 20 | 7.127 (7.121 bis 7.248) | 7.338 (7.208 bis 8.972) | +3.0 | +2.4 | Suchlauf |
| Erste Anfrage eines frischen Prozesses | 20 | 34.273 (34.234 bis 34.425) | 35.177 (34.582 bis 37.028) | +2.6, Spannen getrennt | +1.4 | Beleg |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.153 (0.146 bis 0.159) | 0.168 (0.165 bis 0.170) | +9.8, Spannen getrennt | -10.2 | Suchlauf |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 42.363 (6.181 bis 44.652) | 7.192 (6.446 bis 7.917) | -83.0 | +0.4 | BelegBeleg³ |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 23.040 (7.973 bis 45.960) | 9.010 (8.154 bis 9.982) | -60.9 | +0.2 | BelegBeleg³ |
| Anfrage nach einer Änderung, Typfehler | 300 | 39.769 (9.969 bis 47.383) | 12.697 (10.988 bis 13.064) | -68.1 | +0.1 | BelegBeleg³ |
| Anfrage fib(27), interpretiert | 30 | 33.568 (33.343 bis 34.997) | 32.934 (32.744 bis 46.048) | -1.9 | +5.0 | Suchlauf |
| fib(27) natives Rust, im Prozess | 300 | 0.653 (0.614 bis 0.660) | 0.662 (0.606 bis 0.719) | +1.4 | +7.5 | Suchlauf |
| Anfrage, vom Schrittlimit gestoppt | 10 | 539.596 (522.599 bis 540.614) | 536.848 (515.232 bis 621.084) | -0.5 | +3.1 | Suchlauf |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 38.371 (37.531 bis 40.760) | 37.490 (36.032 bis 37.645) | -2.3 | -0.6 | Beleg |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 31.064 (25.739 bis 33.798) | 27.075 (26.003 bis 47.545) | -12.8 | +0.1 | Beleg |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 178.389 (157.413 bis 255.492) | 225.941 (155.729 bis 245.551) | +26.7 | +15.2, Spannen getrennt | Suchlauf |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.415 (0.408 bis 0.423) | 0.420 (0.408 bis 0.462) | +1.2 | -1.7 | Beleg |
| Liste, aus der Ablage gelesen | 300 | 0.390 (0.384 bis 0.394) | 0.384 (0.378 bis 0.462) | -1.5 | -7.3 | Suchlauf |
| `doubled.rs` | 2,000 | 0.152 (0.150 bis 0.165) | 0.152 (0.147 bis 0.155) | +0.0 | -5.4 | Suchlauf |
| `numbers.rs` | 2,000 | 0.452 (0.447 bis 0.466) | 0.450 (0.442 bis 0.455) | -0.4 | +1.8 | Beleg |
| `shapes.rs` | 2,000 | 0.363 (0.362 bis 0.383) | 0.366 (0.356 bis 0.368) | +0.8 | +1.9, Spannen getrennt | Suchlauf |
| `collections.rs` | 2,000 | 1.066 (1.060 bis 1.082) | 1.033 (1.020 bis 1.047) | -3.1, Spannen getrennt | +2.5 | Suchlauf |
| `abstractions.rs` | 2,000 | 0.379 (0.372 bis 0.393) | 0.371 (0.363 bis 0.376) | -2.1 | +1.9 | Beleg |
| `system.rs` | 2,000 | 0.494 (0.491 bis 0.508) | 0.473 (0.466 bis 0.491) | -4.3 | +3.1 | Suchlauf |
| `waiting.rs` | 2,000 | 0.222 (0.212 bis 0.230) | 0.212 (0.207 bis 0.222) | -4.5 | +6.5, Spannen getrennt | Suchlauf |
| `details.rs` | 2,000 | 0.820 (0.819 bis 0.862) | 0.807 (0.794 bis 0.850) | -1.6 | +1.4 | Beleg |
| `math.rs` | 2,000 | 3.327 (3.273 bis 3.377) | 3.225 (3.187 bis 3.284) | -3.1 | -1.2 | Beleg |
| `integers.rs` | 2,000 | 8.883 (8.871 bis 8.988) | 8.768 (8.719 bis 8.836) | -1.3, Spannen getrennt | +0.0 | Beleg |
| `vorgaenge.rs` mit `records.rs` | 2,000 | 0.345 (0.345 bis 0.375) | 0.339 (0.326 bis 0.341) | -1.7, Spannen getrennt | +0.0 | Beleg |

³ Die Kontrolle hält, aber der Abstand kommt nicht von der Version: In zwei der drei Läufe von
0.1.47 warteten die Anfragen nach einer Änderung auf die Platte (42.363 und 44.652 ms neben 6.181 ms
für 7 Zeilen), und die Läufe von 0.1.48 Minuten später nicht. Warum die Platte damals stockte, ist
nicht bekannt.

-  **Die erste Anfrage eines frischen Prozesses ist um 2.1 bis 2.6 Prozent langsamer.** 35.410 neben
  34.675 ms und 35.177 neben 34.273 ms mit den Bibliotheken entfernt, die zweite mit getrennten
  Spannen, und 34.594 neben 33.708 ms mit den Bibliotheken geschrieben in der zweiten Messung; die
  Kontrolle lag 0.8, 1.4 und 0.9 Prozent auseinander. In der vierten Tabelle (erste Messung,
  Bibliotheken geschrieben) sind es 34.351 neben 34.279 ms, 0.2 Prozent, wo die Kontrolle nicht
  hält. Unter der Schwelle von 4 Prozent, und dreimal in dieselbe Richtung. Nach einer Ursache wurde
  nicht gesucht (M20 in `CONTRIBUTING.md`).
-  **fib(27) liegt in allen vier Tabellen unter 0.1.47,** 1.9 bis 3.7 Prozent, wie in den Runden
  oben; die Kontrolle dieser Form hält dafür in zwei der vier (1.6 und 0.1 Prozent) und in den
  anderen zwei nicht (3.4 und 5.0 Prozent zwischen denselben Bytes).
-  **Der Prozessstart, bis der Port offen ist, hat zwei Stufen,** etwa 7.1 bis 7.4 ms und etwa 8.2
  bis 8.8 ms, mit beiden Programmen und in der Kontrolle (10.9 Prozent zwischen denselben Bytes in
  der ersten Messung mit den Bibliotheken geschrieben). Die Zeilen lauten +16.8 und +3.0 Prozent mit
  den Bibliotheken entfernt und -9.7 und +12.7 Prozent mit ihnen geschrieben: keine Richtung. Auch
  die Phase `pause` unten zeigt keinen Unterschied.
-  **Die Anfrage nach einer Änderung von 7 Zeilen in der zweiten Messung ist ein Stocken der Platte,
  kein Gewinn.** Mit 0.1.47 ergaben zwei der drei Läufe 42.363 und 44.652 ms, wo der dritte 6.181 ms
  ergab, und der Typfehler 39.769 und 47.383 neben 9.969 ms; mit 0.1.48, Minuten später gelaufen,
  6.446 bis 7.917 ms. Die Zeilen lauten -83.0, -60.9 und -68.1 Prozent und sagen nichts über die
  Versionen.
-  **Die Anfrage nach einer Änderung von 196 Zeilen** lautet +6.3 und -2.3 Prozent mit den
  Bibliotheken entfernt und -16.5 und -5.3 Prozent mit ihnen geschrieben: die zwei Stufen von M19,
  in beide Richtungen.
-  **`integers.rs`,** das 0.1.47 2.7 Prozent langsamer als 0.1.46 gefunden hatte, liegt hier 1.1 und
  1.3 Prozent unter 0.1.47, das zweite mit getrennten Spannen.
-  **Mit den Bibliotheken vor jedem Lauf neu geschrieben** sind die Tabellen `table-a-written.txt`
  und `table-b-written.txt` neben der Rohausgabe.

Die Phasen, die ein Programm messen, haben keinen zweiten Arm und damit keine Kontrolle. Beide
Messungen zusammen, unter der oben genannten Last:

-  **`endurance`, sechs Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 31.4 bis 36.5 ms
  mit einem Client und 37.1 bis 43.4 ms mit vier Clients auf vier Seiten, und 96.9 bis 105.6 ms,
  während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines Clients hält der
  Analyseprozess 47.4 bis 67.1 MiB anonymen Speicher, wo 0.1.47 47.5 bis 65.9 MiB hielt.
-  **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen in beiden Messungen 43.5 MiB anonymen Speicher, der Analyseprozess
  105.8 und 105.1 MiB mit 0.1.48 und 106.8 und 105.5 MiB mit 0.1.47.
-  **Der lange Lauf, vier Clients auf vier Seiten:** 100,000 Vorbereitungen mit 0.1.48 und 20,000
  mit 0.1.47. Nach 100,000 halten der Server und seine vier Analyseprozesse 235.0 und 248.8 MiB
  anonymen Speicher, mit dem höchsten Wert 241.9 MiB bei 88,000 und 251.7 MiB bei 96,000
  Vorbereitungen; 0.1.47 hielt 239.8 MiB am Ende und höchstens 244.9 MiB am 2026-12-30. Nach 20,000
  sind es 221.4 und 224.0 MiB mit 0.1.48 neben 245.3 und 206.4 MiB mit 0.1.47.
-  **Die Schnittstelle, sechs Läufe:** Die erste Anfrage nach einer Änderung der Seite mit 8 Zeilen
  dauert im Median über die vier Wege 5.659 bis 7.087 ms, der Seite mit 196 Zeilen 29.025 bis 34.697
  ms.
-  **Der Playground, sechs Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt,
  dauert im Median 18.36 bis 19.23 ms; beide Prozesse einer Sitzung halten nach ihrer ersten
  Vorschau 133.4 bis 133.6 MiB, wie mit 0.1.47. Gemessen mit dem Release-Build des Checkouts von
  `eb81b35c`, dessen `src` das des Kandidaten ist, wie es die Phase tut.
-  **Ein Projekt mit einem Crate, sechs Läufe:** Der erste Start bereitet die Abhängigkeiten in 413
  bis 663 ms vor, spätere Starts dauern 135.88 bis 159.51 ms; die Anfrage nach einer Änderung der
  Seite dauert im Median 7.02 bis 7.08 ms, nach einer Änderung von `Cargo.toml` 133.91 bis 135.63
  ms. Mit einem Paket mit anderen Überlaufprüfungen dauert die erste Vorbereitung 713 bis 1,268 ms,
  spätere Starts 247.90 bis 250.66 ms und die Anfrage nach einer Änderung von `Cargo.toml` 246.09
  bis 248.42 ms.

### Der Start von 0.1.48

Die Phase `pause`, 15 Starts je Pause vor der ersten Anfrage, Mediane in Millisekunden, weniger ist
besser, ohne eigene Kontrolle; in den zwei Kontrollen ergaben die beiden Dateien von 0.1.47 34.6 und
34.7 ms und 33.3 und 34.2 ms ohne Pause und 22.9 bis 24.8 ms mit einer:

| Pause vor der ersten Anfrage, s | 0.1.47, erste Messung | 0.1.48, erste Messung | 0.1.47, zweite Messung | 0.1.48, zweite Messung |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 33.7 | 33.6 | 43.9 | 43.9 |
| 0.2 | 22.7 | 23.9 | 29.2 | 27.3 |
| 0.5 | 23.2 | 23.3 | 28.4 | 28.1 |
| 1.0 | 23.7 | 23.3 | 28.6 | 28.5 |

Die zweite Messung liegt für beide Programme auf einer höheren Stufe. Kein Unterschied zwischen den
Versionen ist gezeigt.

### Ein Entfernen durch `cache prune`, gezählt

Ein Lauf, und er wird mit all seinen Grenzen angegeben: `cache prune --all` des Debug-Builds an
einem Cache-Ordner mit vier Ordnern von 0.1.47, unter `strace -c`, was jeden Aufruf des Systems
verlangsamt, mit den Ordnern warm im Speicher des Systems, unter einer fremden Last von 16 und einem
Druck der Platte von 4.5 Prozent über 60 s davor und 7.1 Prozent danach. Es entfernte 488,461
Einträge mit 1,160 MB in 253.7 s: 148.6 s gingen in das Zusammenzählen der Ordner und 105.1 s in ihr
Entfernen, etwa 4,600 Einträge in der Sekunde
(`research/2026-12-30-0.1.48/c27/counted-removal.txt`). Die Zeile `removing <folder>`, die 0.1.48
ausgibt, bevor ein Ordner zusammengezählt wird, ist wegen der ersten Zahl da: Ohne sie sagte der
Befehl 148.6 s lang nichts. Nicht gemessen: ein Entfernen von Ordnern, die die Platte in letzter
Zeit nicht gelesen hat, mit gezählten Einträgen; ein solches Entfernen dauerte einmal mindestens
3,824 s (C27 in `CONTRIBUTING.md`).

## 0.1.47

0.1.47 führt die Threads einer Seite unter Linux aus und startet den Analyseprozess mit zwei Arenen
des Allokators. Keines von beiden liegt auf dem Pfad einer Anfrage ohne Threads; das Zweite liegt
auf dem Pfad jeder Vorbereitung. Gemessen am 2026-12-30 und 2026-12-31 mit dem aus dem paketierten
Crate installierten Programm, 2,872,096 Bytes, dieselben Bytes aus den Paketen von `a24533e9`,
`63235edd` und `d8d96761` (sha256 `8e15968845bb440e`), als Runden im Wechsel installierter
Programme, als Runden im Wechsel der Anfrage nach einer Änderung, mit gesetzter und leer gelassener
Variablen der Arenen und mit jeder Phase von `measure.py`.

**Die Maschine war nicht ruhig, und keine Zahl dieses Abschnitts lässt sich mit einer Zahl eines
älteren Abschnitts vergleichen.** Während der ganzen Messung ließ ein anderer Nutzer der Maschine 14
Prozesse von je einem Kern laufen: eine stetige fremde Last von etwa 16 auf 32 logischen
Prozessoren. Die Regel der älteren Abschnitte, eine Last unter 0.9, ließ sich in einem Tag des
Wartens nicht erfüllen. Ob ein Vergleich zählt, entscheidet hier deshalb eine Kontrolle in der
Messung selbst: Dasselbe Programm läuft zweimal, als zwei Dateien mit denselben Bytes, im Wechsel
mit den anderen, und eine Messung zählt als Beleg, wenn die beiden im Median höchstens 2 Prozent
auseinanderliegen und ihre Spannen überlappen. Wo die Kontrolle nicht hält, heißt die Zeile
Suchlauf, und aus ihr wird nichts geschlossen. Nur der im selben Lauf gemessene Abstand zu 0.1.46
zählt; die absoluten Zeiten liegen etwa 5 Prozent über denen vom 2026-12-29. Die Last und der Druck
auf die Platte wurden alle 10 s notiert (`research/2026-12-30-0.1.47/measurement/load.log`).

### Die installierten Programme im Wechsel in 0.1.47

| | |
| --- | --- |
| Datum | 2026-12-30, von 21:42 bis 22:08 |
| Hardware | die Linux-Testmaschine, siehe „So wird gemessen“ |
| Programme | 0.1.40 und 0.1.46, wie von crates.io installiert; eine Kopie der Datei von 0.1.46; 0.1.47 aus seinem paketierten Crate außerhalb des Checkouts installiert; und je drei Builds von 0.1.46 und von 0.1.47, die sich nur in der Länge eines Textes unterscheiden (siehe „Was die Länge eines Textes im Programm wert ist“), der unveränderte von 0.1.47 mit den Bytes des paketierten |
| Last | `fib(27)`, 30 Anfragen; 5 Anfragen, die das Schrittlimit beendet; 300 Anfragen von `/vorgaenge?status=offen` (`vorgaenge.rs` mit `records.rs`); jedes Programm in jeder Runde neu gestartet |
| Läufe | 15 Runden im Wechsel, zweimal, beim zweiten Mal in umgekehrter Reihenfolge; der Median der Mediane der Runden, für fib(27) mit der niedrigsten und der höchsten Runde |
| Die Maschine | fremde stetige Last: 16.1 bis 21.5 im ersten Durchgang, 15.9 bis 16.3 im umgekehrten; Druck der Platte 4.0 bis 5.1 Prozent über 300 s (`research/2026-12-30-0.1.47/measurement/`) |

| Programm | fib(27), erster Durchgang, ms | umgekehrt, ms | Schrittlimit, erster Durchgang, ms | umgekehrt, ms | `vorgaenge.rs`, erster Durchgang, ms | umgekehrt, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 wie installiert | 32.825 (32.456 bis 33.647) | 32.651 (32.461 bis 32.930) | 506.159 | 504.351 | 0.450 | 0.461 |
| 0.1.46 wie installiert | 33.274 (32.929 bis 37.881) | 33.149 (32.865 bis 33.640) | 513.670 | 510.594 | 0.455 | 0.457 |
| 0.1.46, eine Kopie derselben Datei | 33.199 (32.955 bis 35.259) | 33.071 (32.848 bis 33.418) | 512.501 | 510.877 | 0.456 | 0.458 |
| 0.1.47 aus seinem paketierten Crate | 32.894 (32.663 bis 40.491) | 33.032 (32.662 bis 33.299) | 509.778 | 509.670 | 0.458 | 0.451 |
| 0.1.46 gebaut, Text unverändert | 32.784 (32.538 bis 33.841) | 32.819 (32.568 bis 33.421) | 506.340 | 507.230 | 0.451 | 0.459 |
| 0.1.46 gebaut, Text länger | 33.099 (32.780 bis 38.345) | 33.035 (32.850 bis 33.628) | 510.587 | 510.309 | 0.447 | 0.457 |
| 0.1.46 gebaut, Text kürzer | 32.698 (32.447 bis 38.756) | 32.574 (32.301 bis 32.957) | 504.659 | 502.528 | 0.457 | 0.459 |
| 0.1.47 gebaut, Text unverändert | 33.036 (32.730 bis 40.125) | 32.889 (32.622 bis 33.696) | 509.902 | 510.038 | 0.448 | 0.458 |
| 0.1.47 gebaut, Text länger | 32.945 (32.624 bis 45.679) | 32.787 (32.423 bis 33.338) | 510.322 | 505.641 | 0.455 | 0.459 |
| 0.1.47 gebaut, Text kürzer | 33.119 (32.596 bis 42.052) | 32.906 (32.684 bis 33.447) | 513.738 | 509.676 | 0.452 | 0.458 |

- **Die Kontrolle hält.** Die beiden Dateien von 0.1.46 liegen für fib(27) in beiden Durchgängen 0.2
  Prozent auseinander (33.274 und 33.199 ms, 33.149 und 33.071 ms) und 0.2 und 0.1 Prozent für das
  Schrittlimit; die beiden Dateien von 0.1.47 liegen für fib(27) 0.4 Prozent auseinander (32.894 und
  33.036 ms, 33.032 und 32.889 ms) und 0.02 und 0.07 Prozent für das Schrittlimit. Alle Spannen
  überlappen.
- **fib(27):** 0.1.47 liegt 1.1 und 0.4 Prozent unter 0.1.46 wie installiert und 0.2 und 1.2 Prozent
  über der festen Version 0.1.40.
- **Die vom Schrittlimit gestoppte Anfrage:** 0.8 und 0.2 Prozent unter 0.1.46, 0.7 und 1.1 Prozent
  über 0.1.40.
- **Die Länge eines Textes verschiebt so viel wie die Version.** Die drei Builds von 0.1.46 brauchen
  für fib(27) 32.574 bis 33.099 ms, 1.6 Prozent zwischen dem niedrigsten und dem höchsten; die drei
  von 0.1.47 brauchen 32.787 bis 33.119 ms, 1.0 Prozent, fast dieselbe Spanne. Kein Unterschied, den
  diese Messung erkennen kann, und alles weit unter der Schwelle von 4 Prozent.
- **`vorgaenge.rs`:** 0.447 bis 0.461 ms mit jedem Programm, mit denselben 9957 Schritten.
- Einzelne Runden des ersten Durchgangs liegen hoch, bis 45.679 ms für fib(27) und 732.204 ms am
  Schrittlimit: Die Last stieg zwischen 21:44 und 21:47 von 16 auf 21.5. Die Mediane der Runden
  verschieben sie nicht.

### Die Anfrage nach einer Änderung im Wechsel in 0.1.47

Die vollständige Messung unten konnte die Anfrage nach einer Änderung zweier Versionen unter dieser
Last nicht unterscheiden: Bei drei Läufen lag dasselbe Programm für 196 Zeilen 2.0 Prozent von sich
selbst entfernt, mit getrennten Spannen. Deshalb wurde diese Anfrage in Runden im Wechsel gemessen,
und das brauchte zwei Versuche. Beide werden angegeben.

| | |
| --- | --- |
| Datum | 2026-12-31, von 02:23 bis 02:41 |
| Programme | 0.1.46 wie installiert, eine Kopie seiner Datei, 0.1.47 aus seinem paketierten Crate und der Build von 0.1.47 mit denselben Bytes; jedes auf einen Pfad derselben Länge kopiert (`bin/arm-a/rusterpret` bis `bin/arm-d/rusterpret`) |
| Last | 100 Anfragen nach einer Änderung von `doubled.rs` (7 Zeilen), von `scope.rs` (59 Zeilen) und von `abstractions.rs` (196 Zeilen); 100 nach einer Änderung von `records.rs` neben `vorgaenge.rs`; 20 nach einer Änderung der Seite des Projekts von `research/2026-12-04-first-crate/`; für jede der drei in jeder Runde ein neu gestarteter Server; ein Ordner der Seite für alle Programme, die Cache-Ordner mit Namen derselben Länge |
| Läufe | eine Runde, die nicht zählt, dann 30 Runden in einem Stück; die Reihenfolge der vier Programme in jeder Runde neu gezogen, mit dem vor dem Lauf notierten Seed 20261231; der Median der Mediane der Runden mit der niedrigsten und der höchsten Runde |
| Die Maschine | fremde stetige Last 15.9 bis 17.3; Druck der Platte 3.5 bis 4.6 Prozent über 300 s (`research/2026-12-30-0.1.47/measurement/edits/`) |

| Anfrage nach einer Änderung von | 0.1.46, ms | 0.1.46, Kopie, ms | 0.1.47, ms | 0.1.47, dieselben Bytes, ms |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | 5.598 (5.506 bis 6.040) | 5.583 (5.473 bis 6.046) | 5.597 (5.365 bis 6.066) | 5.566 (5.388 bis 6.073) |
| 59 Zeilen | 6.846 (6.735 bis 7.544) | 6.814 (6.708 bis 7.590) | 6.834 (6.714 bis 7.420) | 6.813 (6.704 bis 7.548) |
| 196 Zeilen | 29.038 (28.654 bis 35.237) | 28.907 (28.467 bis 33.510) | 29.022 (28.634 bis 33.839) | 28.952 (28.460 bis 34.000) |
| einem Modul, Seite und Modul mit 101 Zeilen | 19.798 (19.518 bis 23.189) | 19.680 (19.429 bis 23.378) | 19.860 (19.441 bis 23.300) | 19.809 (19.355 bis 23.263) |
| der Seite eines Projekts mit einem Crate | 6.400 (6.236 bis 6.968) | 6.346 (6.238 bis 6.903) | 6.368 (6.269 bis 6.923) | 6.340 (6.275 bis 6.933) |

Abstände der Mediane in Prozent:

| Anfrage nach einer Änderung von | 0.1.46 gegen seine Kopie | 0.1.47 gegen dieselben Bytes | 0.1.47 gegen 0.1.46 |
| --- | ---: | ---: | ---: |
| 7 Zeilen | -0.27 | -0.56 | -0.02 |
| 59 Zeilen | -0.46 | -0.30 | -0.17 |
| 196 Zeilen | -0.45 | -0.24 | -0.06 |
| einem Modul, Seite und Modul mit 101 Zeilen | -0.60 | -0.26 | +0.31 |
| der Seite eines Projekts mit einem Crate | -0.84 | -0.44 | -0.50 |

- **Die Kontrolle hält für alle fünf.** Beide Paare derselben Bytes liegen weniger als 1 Prozent
  auseinander, und jede Spanne überlappt.
- **0.1.47 gegen 0.1.46:** zwischen 0.50 Prozent darunter und 0.31 Prozent darüber, weniger, als
  dasselbe Programm von sich selbst abweicht. Unter der Schwelle von 2 Prozent für die Anfrage nach
  einer Änderung.
- **Der erste Versuch hielt nicht, und warum, ist nicht gezeigt.** Von 00:47 bis 01:07 liefen
  dieselben vier Programme von ihren eigenen Pfaden verschiedener Länge, mit Armen namens `pub046`,
  `pub046-same`, `cand047` und `c47`, einem Ordner der Seite je Arm, 15 Runden in fester Reihenfolge
  und 15 umgekehrt. Dieselben Bytes lagen 3 bis 8 Prozent auseinander, und nicht zufällig: In beiden
  Reihenfolgen und Runde für Runde lagen dieselben zwei Arme hoch und dieselben zwei niedrig, je
  einer jeder Version (Tabelle unten). Mit Armen, deren Namen dieselbe Länge haben, in einer anderen
  Reihenfolge, 8 Runden um 01:08, lagen die zwei Dateien von 0.1.46 beieinander (6.156 und 6.151 ms
  für 7 Zeilen) und die zwei von 0.1.47 4.6 Prozent auseinander (5.901 und 6.172 ms), alle auf einer
  dritten, höheren Stufe, 34.1 bis 35.2 ms für 196 Zeilen. Mit Pfaden derselben Länge, einem Ordner
  der Seite und einer gezogenen Reihenfolge war der Abstand verschwunden. Das passt zur Länge eines
  Pfads als einer Ursache; sie wurde nicht allein variiert und wird nicht behauptet.
- **Die Stufe ändert sich auch mit der Zeit, für alle Programme zugleich.** In den 30 Runden dauerte
  die Anfrage nach einer Änderung von 196 Zeilen mit 0.1.46 wie installiert 31.9 bis 35.2 ms in den
  Runden 1 bis 5, 28.7 bis 29.1 ms in den Runden 6 bis 23 und 33.6 bis 34.0 ms in drei der Runden 24
  bis 27; die anderen drei Programme bewegten sich in denselben Runden. Gesehen, nicht untersucht
  (M19 in `CONTRIBUTING.md`).

Der erste Versuch, Mediane von 15 Runden in Millisekunden, erster Durchgang und umgekehrt, kein
Beleg:

| Anfrage nach einer Änderung von | 0.1.46 | 0.1.46, Kopie | 0.1.47 | 0.1.47, dieselben Bytes |
| --- | ---: | ---: | ---: | ---: |
| 7 Zeilen | 5.899 und 6.026 | 5.622 und 5.679 | 5.640 und 5.684 | 5.910 und 6.007 |
| 59 Zeilen | 7.204 und 7.611 | 6.842 und 6.956 | 6.846 und 7.139 | 7.249 und 7.544 |
| 196 Zeilen | 30.651 und 34.687 | 29.194 und 32.231 | 29.241 und 32.291 | 30.901 und 33.350 |
| einem Modul, Seite und Modul mit 101 Zeilen | 21.531 und 23.691 | 19.975 und 21.999 | 20.101 und 20.591 | 21.576 und 23.149 |
| der Seite eines Projekts mit einem Crate | 6.599 und 6.789 | 6.419 und 6.640 | 6.385 und 6.471 | 6.629 und 6.755 |

### Die vollständige Messung von 0.1.47

Gemessen von 23:17 am 2026-12-30 bis 00:47 am 2026-12-31, nach einer Kontrolle von 22:42 bis 23:16.
Jede Phase von `measure.py` lief mit beiden Programmen installiert, 0.1.46 von crates.io durch den
einzeiligen Installer mit 2,839,256 Bytes und 0.1.47 aus seinem paketierten Crate mit 2,872,096
Bytes. `measure.py` wiederholt einen Lauf, während dessen andere Prozesse mehr als 0.25 Prozessoren
nutzten, und wartet auf eine Last unter 0.9; unter einer stetigen Last von 16 findet keine
Wiederholung einen ruhigeren Lauf. Deshalb wurde es über
`research/2026-12-30-0.1.47/measurement/measure047.py` gestartet, das beide Grenzen auf 24 setzt und
sonst nichts ändert, und mit `--load 24`. Sein Protokoll nennt, was andere Prozesse in jedem Lauf
nutzten: 13.1 bis 14.2 Prozessoren in den 30 Läufen der Messung, 14.1 bis 14.9 in den 12 der
Kontrolle. Die Last lag bei 16.1 bis 20.5 außerhalb der Phase `endurance`, die selbst jeden
Prozessor belastet (bis 41.0), der Druck der Platte bei 2.9 bis 6.7 Prozent über 300 s.

Die Kontrolle ist dieselbe Messung mit 0.1.46 wie installiert gegen eine Kopie seiner Datei, für die
Phasen, die zwei Programme vergleichen. Ihre Spalte sagt, wie weit dasselbe Programm von sich selbst
entfernt lag. Bei drei Läufen hält sie für 13 der 25 Zeilen, wenn die Bibliotheken vor jedem Lauf
aus dem Seitencache entfernt wurden, und für 7 von 25, wenn die Bibliotheken vor jedem Lauf neu in
den Seitencache geschrieben wurden: Die Zeilen mit mehreren Millisekunden Rechnen halten, die Zeilen
unter 1 ms, die Zeilen der Platte und die größeren Änderungen nicht. Eine Zeile, deren Kontrolle
nicht hält, ist ein Suchlauf, was immer sie zeigt. Der Median der Mediane von drei Läufen im Wechsel
mit dem niedrigsten und dem höchsten, Millisekunden, Bibliotheken entfernt:

| Messung | Messwerte | 0.1.46, Median von drei Läufen | 0.1.47, Median von drei Läufen | 0.1.47 gegen 0.1.46, Prozent | dasselbe Programm zweimal, Prozent | zählt als |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Prozessstart, bis der Port offen ist | 20 | 7.157 (7.133 bis 7.193) | 7.168 (7.120 bis 7.241) | +0.2 | +0.5 | Beleg |
| Erste Anfrage eines frischen Prozesses | 20 | 35.744 (35.663 bis 35.826) | 34.370 (34.247 bis 34.450) | -3.8, Spannen getrennt | +0.6 | Beleg |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.156 (0.148 bis 0.170) | 0.162 (0.151 bis 0.181) | +3.8 | +2.5 | Suchlauf |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.183 (6.018 bis 6.209) | 6.188 (6.060 bis 6.364) | +0.1 | -1.0 | Beleg |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.608 (7.604 bis 7.848) | 7.833 (7.764 bis 8.001) | +3.0 | +0.9 | Beleg |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.234 (9.970 bis 10.298) | 10.486 (9.888 bis 10.646) | +2.5 | +1.6 | Beleg |
| Anfrage fib(27), interpretiert | 30 | 32.976 (32.878 bis 33.139) | 32.780 (32.408 bis 33.127) | -0.6 | +0.2 | Beleg |
| fib(27) natives Rust, im Prozess | 300 | 0.655 (0.637 bis 0.660) | 0.643 (0.630 bis 0.643) | -1.8 | +2.9 | Suchlauf |
| Anfrage, vom Schrittlimit gestoppt | 10 | 512.532 (509.059 bis 521.020) | 512.989 (510.328 bis 535.971) | +0.1 | +0.4 | Beleg |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.192 (32.301 bis 35.926) | 35.263 (31.867 bis 36.041) | +0.2 | +2.0, Spannen getrennt | Suchlauf |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 22.601 (22.528 bis 24.199) | 24.262 (22.299 bis 24.668) | +7.3 | +2.1 | Suchlauf |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 155.964 (133.894 bis 167.208) | 156.031 (144.842 bis 167.110) | +0.0 | +39.8 | Suchlauf |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.433 (0.423 bis 0.435) | 0.410 (0.403 bis 0.425) | -5.3 | -2.7 | Suchlauf |
| Liste, aus der Ablage gelesen | 300 | 0.399 (0.387 bis 0.414) | 0.398 (0.396 bis 0.487) | -0.3 | -3.3, Spannen getrennt | Suchlauf |
| `doubled.rs` | 2,000 | 0.172 (0.142 bis 0.182) | 0.148 (0.145 bis 0.166) | -14.0 | -5.7 | Suchlauf |
| `numbers.rs` | 2,000 | 0.468 (0.444 bis 0.469) | 0.447 (0.445 bis 0.451) | -4.5 | +2.0 | Beleg |
| `shapes.rs` | 2,000 | 0.381 (0.356 bis 0.387) | 0.359 (0.358 bis 0.362) | -5.8 | +1.7 | Beleg |
| `collections.rs` | 2,000 | 1.052 (1.041 bis 1.065) | 1.061 (1.052 bis 1.085) | +0.9 | -0.8 | Beleg |
| `abstractions.rs` | 2,000 | 0.387 (0.369 bis 0.396) | 0.369 (0.366 bis 0.370) | -4.7 | -2.1 | Suchlauf |
| `system.rs` | 2,000 | 0.495 (0.482 bis 0.507) | 0.483 (0.478 bis 0.486) | -2.4 | +1.0 | Beleg |
| `waiting.rs` | 2,000 | 0.224 (0.194 bis 0.226) | 0.202 (0.191 bis 0.210) | -9.8 | -10.3 | Suchlauf |
| `details.rs` | 2,000 | 0.823 (0.814 bis 0.845) | 0.826 (0.820 bis 0.842) | +0.4 | +0.0 | Beleg |
| `math.rs` | 2,000 | 3.267 (3.202 bis 3.280) | 3.297 (3.243 bis 3.352) | +0.9 | -2.1 | Suchlauf |
| `integers.rs` | 2,000 | 8.732 (8.728 bis 8.827) | 8.972 (8.906 bis 9.013) | +2.7, Spannen getrennt | -0.8 | Beleg |
| `vorgaenge.rs` mit `records.rs` | 2,000 | 0.341 (0.324 bis 0.352) | 0.331 (0.330 bis 0.332) | -2.9 | -5.2 | Suchlauf |

- **Die erste Anfrage eines frischen Prozesses ist schneller,** 34.370 ms neben 35.744 ms mit
  getrennten Spannen, 3.8 Prozent, wo dasselbe Programm 0.6 Prozent von sich selbst entfernt lag;
  mit den Bibliotheken neu geschrieben 33.324 neben 35.189 ms, 5.3 Prozent, bei einer Kontrolle von
  1.0 Prozent. Nach einer Ursache wurde nicht gesucht; die zwei Arenen sind die einzige Änderung auf
  diesem Pfad.
- **`integers.rs` ist langsamer,** 8.972 ms neben 8.732 ms mit getrennten Spannen, 2.7 Prozent, und
  9.005 neben 8.805 ms, 2.3 Prozent, mit den Bibliotheken geschrieben; die Kontrolle lag 0.8 Prozent
  darunter und 1.9 Prozent darüber. Unter der Schwelle von 4 Prozent, und fib(27) und das
  Schrittlimit, die denselben Interpreter ausführen, liegen 0.6 Prozent darunter und 0.1 Prozent
  darüber. Eine Ursache wird nicht behauptet.
- **Das Formular, das einen Vorgang speichert,** zeigt, was drei Läufe unter dieser Last wert sind:
  Dasselbe Programm brauchte im Median von drei Läufen 111.557 und 155.910 ms, 39.8 Prozent
  auseinander, mit einzelnen Läufen zwischen 111.5 und 156.0 ms.
- **Die Anfragen nach einer Änderung** von 7 Zeilen und mit dem Typfehler sind hier Beleg und liegen
  0.1 und 2.5 Prozent darüber; 59 Zeilen liegen 3.0 Prozent darüber mit überlappenden Spannen, und
  0.5 Prozent mit den Bibliotheken geschrieben. Die Runden im Wechsel oben wurden für diese Frage
  gemacht und ergeben höchstens 0.31 Prozent.
- **Mit den Bibliotheken vor jedem Lauf neu geschrieben** hält die Kontrolle für 7 Zeilen; die
  Tabelle ist `main-pairs-written.txt` neben der Rohausgabe. Von diesen Zeilen liegt die erste
  Anfrage eines frischen Prozesses getrennt darunter, und `collections.rs` (3.6 Prozent) und
  `integers.rs` (2.3 Prozent) getrennt darüber.

Die Phasen, die ein Programm messen, haben keinen zweiten Arm und damit keine Kontrolle. Sie liefen
unter der bei jeder genannten Last und stehen neben den Zahlen von 0.1.46 nur mit diesem Hinweis:

- **`endurance`, drei Läufe, ohne Kontrolle, Last 16.2 bis 41.0:** Eine Vorbereitung von 196 Zeilen
  dauert im Median 31.2 bis 34.7 ms mit einem Client und 40.3 bis 41.6 ms mit vier Clients auf vier
  Seiten, und 98.0 bis 101.3 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen
  eines Clients hält der Analyseprozess 47.5 bis 65.9 MiB anonymen Speicher, wo 0.1.46 am 2026-12-29
  63.2 bis 63.8 MiB hielt.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle, ohne Kontrolle,
  Last 19.3 bis 19.9:** Der Server hält am Ende mit beiden Programmen 43.5 MiB anonymen Speicher,
  der Analyseprozess 105.8 MiB mit 0.1.47 und 132.4 MiB mit 0.1.46.
- **Der lange Lauf, vier Clients auf vier Seiten, ohne Kontrolle, Last 19 bis 21:** 100,000
  Vorbereitungen mit 0.1.47 und 20,000 mit 0.1.46. Nach 20,000 halten die Analyseprozesse zusammen
  186.6 MiB anonymen Speicher, wo 0.1.46 337.5 MiB hält, und 212.4 MiB nach 100,000; mit dem Server
  212.4, 363.1 und 239.8 MiB. Der höchste Wert des Servers und seiner vier Analyseprozesse lag bei
  244.9 MiB bei 40,000 Vorbereitungen. Das ist das Programm von 0.1.47, das die zwei Arenen selbst
  setzt, und es stimmt mit den vier Läufen unten überein, in denen die Variable von Hand gesetzt
  war.
- **Die Schnittstelle, drei Läufe, ohne Kontrolle, Last 20.8:** Die erste Anfrage nach einer
  Änderung der Seite mit 8 Zeilen dauert im Median über die vier Wege und drei Läufe 6.029 bis 7.107
  ms, wo 0.1.46 auf einer ruhigen Maschine 5.976 bis 6.633 ms ergab.
- **Der Playground, drei Läufe mit 15 Sitzungen, ohne Kontrolle, Last 16.8:** Ein Speichern, bis die
  Vorschau es zeigt, dauert im Median 18.81 bis 21.22 ms; beide Prozesse einer Sitzung halten nach
  ihrer ersten Vorschau 133.4 bis 133.6 MiB, wo 0.1.46 131.1 bis 131.2 MiB hielt. Gemessen mit dem
  Release-Build des Checkouts von `4cd32035`, dessen `src` das des Kandidaten ist, wie es die Phase
  tut.
- **Ein Projekt mit einem Crate, drei Läufe, ohne Kontrolle, Last 16.5:** Der erste Start bereitet
  die Abhängigkeiten in 562 bis 1,928 ms vor, spätere Starts dauern 134.59 bis 136.11 ms; die
  Anfrage nach einer Änderung der Seite dauert im Median 7.06 bis 7.08 ms, nach einer Änderung von
  `Cargo.toml` 132.88 bis 134.29 ms. Mit einem Paket mit anderen Überlaufprüfungen dauert die erste
  Vorbereitung 824 bis 876 ms, spätere Starts 248.82 bis 249.96 ms und die Anfrage nach einer
  Änderung von `Cargo.toml` 246.46 bis 248.14 ms. Die erste Vorbereitung führt cargo und seine
  Compiler neben der fremden Last aus; 0.1.46 brauchte dafür auf einer ruhigen Maschine 435 bis 443
  ms, und die beiden liefen hier nicht im Wechsel.

### Der Start von 0.1.47

Der Prozessstart, bis der Port offen ist, dauert 7.168 ms neben 7.157 ms in der Tabelle oben. Die
Phase `pause`, 15 Starts je Pause vor der ersten Anfrage, Mediane in Millisekunden, ohne Kontrolle,
Last 16.2; in der Kontrolle ergaben die beiden Dateien von 0.1.46 34.9 und 35.5 ms ohne Pause und
24.9 bis 25.6 ms mit einer:

| Pause vor der ersten Anfrage, s | 0.1.46 | 0.1.47 |
| ---: | ---: | ---: |
| 0.0 | 35.8 | 34.9 |
| 0.2 | 25.5 | 24.4 |
| 0.5 | 25.5 | 24.5 |
| 1.0 | 26.0 | 24.3 |

### Was die zwei Arenen mit 0.1.47 an Zeit kosten

0.1.46 hat den Preis einer Grenze der Arenen mit von Hand gesetzter Variable gemessen. Hier wurde
der Kandidat selbst in drei Einstellungen im Wechsel gemessen: die Variable in der Umgebung des
Servers nicht gesetzt, sodass Rusterpret zwei Arenen setzt (zweimal, A und B, die Kontrolle), und
die Variable vom Betreiber leer gesetzt, was den Analyseprozess unverändert erreicht und nichts
begrenzt. 2026-12-30, von 22:11 bis 22:39, 15 Runden im Wechsel und 15 umgekehrt, mit
`research/2026-12-30-0.1.47/measurement/arenas047.py`; Last 18.6 bis 20.8, wovon die Messung selbst
etwa 4 ausmacht, Druck der Platte 2.9 bis 4.5 Prozent über 300 s. Der Median der Runden mit der
niedrigsten und der höchsten:

| Messung | Reihenfolge | von Rusterpret gesetzt, A | leer vom Betreiber | von Rusterpret gesetzt, B | A gegen B, Prozent |
| --- | --- | ---: | ---: | ---: | ---: |
| Anfrage nach einer Änderung einer Seite von 196 Zeilen neben dem größten Programm, ms | erster Durchgang | 34.31 (29.94 bis 35.13) | 34.36 (33.21 bis 35.38) | 34.48 (30.51 bis 35.11) | 0.5 |
| Anfrage nach einer Änderung einer Seite von 196 Zeilen neben dem größten Programm, ms | umgekehrt | 30.89 (29.63 bis 34.90) | 31.16 (29.80 bis 35.13) | 30.73 (30.13 bis 35.20) | 0.5 |
| erste Anfrage für das größte Programm, ms | erster Durchgang | 113.19 (103.62 bis 118.03) | 116.48 (114.87 bis 120.79) | 112.62 (103.83 bis 120.05) | 0.5 |
| erste Anfrage für das größte Programm, ms | umgekehrt | 109.28 (102.05 bis 119.87) | 111.84 (104.81 bis 131.08) | 105.12 (101.56 bis 131.87) | 4.0 |
| Anfrage nach einer Änderung der Seite eines Projekts mit einem Crate, ms | erster Durchgang | 6.62 (6.32 bis 7.07) | 6.69 (6.47 bis 7.27) | 6.96 (6.48 bis 7.37) | 5.2 |
| Anfrage nach einer Änderung der Seite eines Projekts mit einem Crate, ms | umgekehrt | 6.65 (6.43 bis 7.17) | 6.71 (6.57 bis 7.31) | 6.75 (6.52 bis 7.19) | 1.5 |
| Vorbereitungen je Sekunde, vier Clients auf vier Seiten | erster Durchgang | 95.17 (89.25 bis 97.17) | 94.98 (91.80 bis 97.03) | 95.30 (88.71 bis 99.19) | 0.1 |
| Vorbereitungen je Sekunde, vier Clients auf vier Seiten | umgekehrt | 92.33 (85.38 bis 97.15) | 93.45 (89.89 bis 96.62) | 92.19 (86.74 bis 98.12) | 0.2 |
| Vorbereitungen je Sekunde, acht Clients auf acht Seiten | erster Durchgang | 94.41 (90.35 bis 95.77) | 91.85 (89.59 bis 94.87) | 93.94 (92.54 bis 96.76) | 0.5 |
| Vorbereitungen je Sekunde, acht Clients auf acht Seiten | umgekehrt | 92.95 (90.95 bis 95.18) | 90.74 (86.08 bis 93.05) | 91.52 (90.22 bis 97.16) | 1.6 |

- **Die Kontrolle hält in beiden Reihenfolgen für drei der fünf:** die Anfrage nach einer Änderung
  und die zwei mit mehreren Clients. Für die erste Anfrage des größten Programms hält sie in der
  ersten Reihenfolge (0.5 Prozent) und nicht in der umgekehrten (4.0 Prozent), für das Projekt mit
  einem Crate in der umgekehrten Reihenfolge (1.5 Prozent) und nicht in der ersten (5.2 Prozent);
  diese zwei Hälften sind Suchläufe.
- **Die Anfrage nach einer Änderung:** 34.36 neben 34.31 und 34.48 ms, und 31.16 neben 30.89 und
  30.73 ms. Kein Abstand.
- **Die erste Anfrage des größten Programms, erste Reihenfolge:** mit zwei Arenen 112.62 und 113.19
  ms, ohne Grenze 116.48 ms, 2.9 bis 3.4 Prozent mehr ohne die Grenze; die Spannen überlappen.
- **Acht Clients auf acht Seiten:** mit zwei Arenen 94.41 und 93.94 Vorbereitungen je Sekunde, ohne
  Grenze 91.85, und 92.95 und 91.52 neben 90.74. Als Vorbereitungen je Sekunde gelesen, ist die
  Grenze hier 0.9 bis 2.8 Prozent schneller, nicht langsamer; die Kontrolle liegt bei 0.5 und 1.6
  Prozent.
- **Kein klarer Preis.** Nichts in dieser Messung zeigt, dass die zwei Arenen Zeit kosten. Was sie
  nicht ausschließen kann, ist ein kleiner Unterschied in die eine oder andere Richtung bei acht
  Vorbereitungen zur selben Zeit.
- **Die Anfrage nach einer Änderung hat zwei Stufen.** Ihr Median liegt in der ersten Reihenfolge
  bei 34.3 bis 34.5 ms und in der umgekehrten bei 30.7 bis 31.2 ms, mit derselben Spanne von etwa 30
  bis 35 ms in beiden. Gesehen, nicht untersucht (M19).

### Zwei Arenen für den Analyseprozess unter Linux

0.1.46 hat gemessen, was es an Zeit kostet, die Arenen von glibc im Analyseprozess zu begrenzen, und
fand, dass zwei Arenen nichts kosten („Die Arenen des Analyseprozesses“ unter 0.1.46). Der zweite
Teil dieser Regel blieb offen: der Speicher nach 100,000 Vorbereitungen mit zwei Arenen gegen keine.
Gemessen am 2026-12-30 von 11:02 bis 12:39 mit 0.1.46, wie es der einzeilige Installer installiert
(2,839,256 Bytes), mit der Phase `long` von `measure.py`: vier Clients auf vier Seiten, jede
Vorbereitung eine Änderung einer Seite von 196 Zeilen, 100,000 Vorbereitungen je Lauf, der Speicher
gelesen nach je 4,000. `MALLOC_ARENA_MAX` war für den Server gesetzt und wurde so von seinen vier
Analyseprozessen geerbt. Vier Läufe in der Reihenfolge keine, 2, 2, keine
(`research/2026-12-30-0.1.47/arenas/memory/`). Anonymer Speicher in MiB:

| Lauf | ein Analyseprozess, höchster Wert | Server und vier Analyseprozesse, höchster Wert | Server und vier Analyseprozesse, am Ende |
| --- | ---: | ---: | ---: |
| ohne Grenze, erster | 124.0 | 469.2 | 355.7 |
| `MALLOC_ARENA_MAX=2`, erster | 56.7 | 247.9 | 200.8 |
| `MALLOC_ARENA_MAX=2`, zweiter | 56.9 | 243.2 | 239.2 |
| ohne Grenze, zweiter | 110.0 | 431.6 | 430.5 |

Mit zwei Arenen hielten der Server und seine vier Analyseprozesse höchstens 243.2 und 247.9 MiB,
ohne Grenze 431.6 und 469.2 MiB: 43 bis 48 Prozent weniger, und kein Lauf mit zwei Arenen erreichte
einen Lauf ohne. Ein Analyseprozess hielt höchstens 56.9 MiB gegen 110.0 und 124.0 MiB.

Die Zeiten dieser vier Läufe zählen nicht und sind nicht angegeben: Die Arbeit eines anderen
Nutzers bestimmte die Last der Maschine, 17 bis 28 an den Enden der Läufe. Der Druck der Platte über
300 s lag bei 5 bis 22 Prozent. Ein erster Lauf ohne Grenze wurde abgebrochen und ist nicht unter
den vier, weil daneben ein Ordner mit seinem Cache gelöscht wurde.

Nach der Regel ist zwei die kleinste Zahl von Arenen ohne Preis an Zeit, und sie nimmt 43 bis 48
Prozent des Speichers weg. Deshalb startet der Server ab 0.1.47 seinen Analyseprozess unter Linux
mit `MALLOC_ARENA_MAX=2`, wenn die Variable in seiner eigenen Umgebung nicht gesetzt ist. Ein Wert,
den der Betreiber setzt, auch ein leerer, erreicht den Analyseprozess unverändert. Der Speicher wurde
mit der von Hand gesetzten Variablen für 0.1.46 gemessen, nicht mit dem Programm von 0.1.47; was die
erste Anfrage nach einer Änderung mit dem Kandidaten selbst kostet, steht in den Runden dieser
Version. Unter macOS wird nichts gesetzt: Dort wurde mit dieser Variablen nichts gemessen.

## 0.1.46

0.1.46 hebt beim Start des Servers die Grenze offener Dateien an, entfernt, was ein beendeter Server
derselben Prozessnummer im Cache-Ordner zurückgelassen hat, und lässt die Shell, die cargo startet,
die Grenze von `--analysis-memory` setzen. Nichts davon liegt auf dem Pfad des Interpreters; das
Letzte liegt auf dem Pfad jedes Aufrufs von cargo. Gemessen auf `a17d97c7`, dessen `src` das des
Kandidaten `88d3e346` ist, als Runden im Wechsel installierter Programme, als Preis der Grenze für
cargo, mit jeder Phase von `measure.py` und mit den Arenen des Analyseprozesses, die 0.1.45 offen
gelassen hatte.

### Die installierten Programme im Wechsel in 0.1.46

| | |
| --- | --- |
| Datum | 2026-12-29, von 20:27 bis 20:33 |
| Hardware | die Linux-Testmaschine, siehe „So wird gemessen“ |
| Programme | 0.1.40 und 0.1.45, wie von crates.io installiert, 0.1.46 aus seinem paketierten Crate von `a17d97c7` außerhalb des Checkouts installiert, 2,839,176 Bytes, dieselben Bytes wie ein Release-Build des Checkouts |
| Last | `fib(27)`, 30 Anfragen; 5 Anfragen, die das Schrittlimit beendet; 300 Anfragen von `/vorgaenge?status=offen` (`vorgaenge.rs` mit `records.rs`); jedes Programm in jeder Runde neu gestartet |
| Läufe | 15 Runden im Wechsel, zweimal, beim zweiten Mal in umgekehrter Reihenfolge; der Median der Mediane der Runden |
| Die Maschine | ruhig: Last 0.93 bis 1.96, Druck der Platte höchstens 9.3 Prozent über 300 s (`research/2026-12-29-0.1.46/rounds/`) |

| Programm | fib(27), erster Durchgang, ms | umgekehrt, ms | Schrittlimit, erster Durchgang, ms | umgekehrt, ms | `vorgaenge.rs`, erster Durchgang, ms | umgekehrt, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.558 (31.088 bis 32.078) | 31.407 (30.955 bis 31.740) | 478.137 | 478.544 | 0.434 | 0.434 |
| 0.1.45 | 31.498 (31.095 bis 34.898) | 31.545 (31.115 bis 32.340) | 477.627 | 480.040 | 0.434 | 0.434 |
| 0.1.46 | 31.548 (31.129 bis 32.026) | 31.633 (31.235 bis 32.449) | 481.770 | 473.865 | 0.435 | 0.434 |

-  **fib(27):** 0.1.46 liegt 0.2 und 0.3 Prozent über 0.1.45; neben der festen Version 0.1.40 liegt
  es 0.03 Prozent darunter und 0.7 Prozent darüber.
-  **Die vom Schrittlimit gestoppte Anfrage:** 0.9 Prozent über und 1.3 Prozent unter 0.1.45, 0.8
  Prozent über und 1.0 Prozent unter 0.1.40. Alles unter der Schwelle von 4 Prozent: kein
  Unterschied, den diese Messung erkennen kann.
-  **`vorgaenge.rs`:** Die drei Versionen brauchen 0.434 bis 0.435 ms mit denselben 9957 Schritten.
  Die 2.7 bis 6.0 Prozent, um die 0.1.45 in seiner vollständigen Messung über 0.1.44 lag, kamen
  nicht wieder; M18 in `CONTRIBUTING.md` ist damit geschlossen.

### Die vollständige Messung von 0.1.46

Gemessen von 20:46 bis 22:25 am 2026-12-29 auf einer ruhigen Maschine, vor dem Tag. Jede Phase von
`measure.py` lief mit beiden Programmen installiert, 0.1.45 von crates.io mit 2,830,128 Bytes und
0.1.46 aus seinem paketierten Crate mit 2,839,176 Bytes (`research/2026-12-29-0.1.46/measurement/`).
Alle 30 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 285 s, und andere
Prozesse nutzten während eines Laufs bis zu 0.10 Prozessoren. Der Druck von Ein- und Ausgabe, den
der Kernel meldet, wurde etwa alle fünf Minuten von Hand gelesen: 0.1 bis 13.3 Prozent über 300 s
und höchstens 45.0 Prozent über 10 s. Der niedrigste und der höchste Median und p95 von drei Läufen
im Wechsel, wobei die Bibliotheken vor jedem aus dem Seitencache entfernt wurden, in Millisekunden.

| Messung | Messwerte | 0.1.45 Median | 0.1.45 p95 | 0.1.46 Median | 0.1.46 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.997 bis 7.311 | 8.180 bis 11.377 | 7.068 bis 7.201 | 7.848 bis 8.171 |
| Erste Anfrage eines frischen Prozesses | 20 | 35.705 bis 37.110 | 44.177 bis 59.278 | 36.459 bis 37.914 | 49.530 bis 57.041 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.148 bis 0.168 | 0.183 bis 0.229 | 0.150 bis 0.162 | 0.188 bis 0.225 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.282 bis 6.403 | 7.329 bis 9.128 | 6.272 bis 6.375 | 7.085 bis 9.417 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.936 bis 8.070 | 8.894 bis 11.032 | 7.917 bis 8.168 | 8.571 bis 11.116 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.476 bis 10.597 | 11.764 bis 15.763 | 10.401 bis 10.448 | 11.093 bis 14.923 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.375 bis 35.526 | 43.731 bis 46.322 | 35.508 bis 35.813 | 45.976 bis 47.815 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.610 bis 24.863 | 32.120 bis 33.874 | 24.678 bis 24.789 | 31.890 bis 33.917 |
| Anfrage fib(27), interpretiert | 30 | 30.489 bis 31.093 | 32.079 bis 32.649 | 31.459 bis 31.646 | 32.876 bis 33.165 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 464.662 bis 480.367 | 482.516 bis 490.815 | 480.947 bis 490.833 | 492.264 bis 504.371 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 78.066 bis 78.204 | 79.087 bis 79.418 | 77.936 bis 78.194 | 79.072 bis 113.157 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.401 bis 0.422 | 0.487 bis 0.754 | 0.437 bis 0.439 | 0.773 bis 0.780 |
| Liste, aus der Ablage gelesen | 300 | 0.375 bis 0.398 | 0.400 bis 0.458 | 0.374 bis 0.403 | 0.430 bis 0.458 |

-  **Die Anfragen nach einer Änderung überlappen,** für 7, 59 und 196 Zeilen und das Modul; der
  Typfehler liegt niedriger, 10.401 bis 10.448 ms neben 10.476 bis 10.597 ms, 0.7 bis 1.4 Prozent
  weniger. Die 1.1 bis 4.0 Prozent, um die 0.1.45 in diesen Zeilen über 0.1.44 lag (M18), wurden
  zuvor mit gleich gebauten Programmen aufgeschlüsselt, 20 Runden im Wechsel und 20 umgekehrt: 1.0
  und 1.2 Prozent für 7 Zeilen, unter der Schwelle von 2 Prozent (`CONTRIBUTING.md`).
-  **Die Zeilen des Interpreters liegen in dieser Messung auseinander:** fib(27) 31.459 bis 31.646
  ms neben 30.489 bis 31.093 ms, 1.8 bis 3.2 Prozent mehr, und die vom Schrittlimit gestoppte
  Anfrage 480.947 bis 490.833 ms neben 464.662 bis 480.367 ms, 2.2 bis 3.5 Prozent mehr. Unter der
  Schwelle von 4 Prozent. Die Runden im Wechsel oben, für diese Frage gemacht, ergeben 0.2 und 0.3
  Prozent für fib(27); und 0.1.45 brauchte in seiner eigenen vollständigen Messung am Vortag 31.078
  bis 31.655 ms. Eine Ursache wird nicht behauptet.
-  **Die elf Beispielprogramme überlappen,** `vorgaenge.rs` mit `records.rs` 0.323 bis 0.369 ms mit
  0.1.46 neben 0.334 bis 0.369 ms mit 0.1.45, mit denselben Schritten.
-  **Das Formular für einen Vorgang, der schon gespeichert ist,** dauert 0.437 bis 0.439 ms neben
  0.401 bis 0.422 ms, die Spannen getrennt, 0.017 bis 0.036 ms mehr; die aus derselben Ablage
  gelesene Liste überlappt. Diese Messung ließ die Programme nicht im Wechsel laufen. In Runden im
  Wechsel der installierten 0.1.40, 0.1.45 und 0.1.46, denselben 15 Runden und 15 umgekehrt wie bei
  `vorgaenge.rs` und mit derselben Seite von `examples/ablage`, dauert der Median von 300 solchen
  Formularen je Runde 0.526 und 0.524 ms mit 0.1.46, 0.528 und 0.525 ms mit 0.1.45 und 0.526 und
  0.525 ms mit 0.1.40, die Liste 0.494 und 0.491 ms, 0.494 und 0.493 ms, 0.495 und 0.494 ms; kein
  Unterschied (`research/2026-12-29-0.1.46/form/`). Der Client dieser Runden ist ein Skript in
  Python und nicht der Test, daher sind seine Zeiten nicht die der Tabelle.
-  **Das Binary ist 9,048 Bytes größer** als das des installierten 0.1.45, 2,839,176 neben 2,830,128
  Bytes; eine Ursache wird nicht behauptet.
-  **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.1 bis 35.4 ms
  mit einem Client und 35.6 bis 35.8 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 100.1 bis 100.9 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines
  Clients hält der Analyseprozess 63.2 bis 63.8 MiB anonymen Speicher.
-  **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 134.2 MiB mit 0.1.46
  und 136.1 MiB mit 0.1.45.
-  **Der lange Lauf, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit 0.1.46 und 20,000
  mit 0.1.45: Nach 20,000 halten die Analyseprozesse zusammen 290.7 MiB anonymen Speicher, wo 0.1.45
  292.5 MiB hält, und 314.1 MiB nach 100,000; mit dem Server 316.8, 318.2 und 344.4 MiB. Ein
  Analyseprozess hielt 73.5 MiB bei 44,000 Vorbereitungen und 93.0 MiB bei 52,000 und blieb in deren
  Nähe, eine Stufe der unter 0.1.44 beschriebenen Art (M1).
-  **Die Schnittstelle:** Die erste Anfrage nach einer Änderung der Seite mit 8 Zeilen dauert im
  Median über die vier Wege und drei Läufe 5.976 bis 6.633 ms, wo 0.1.45 5.985 bis 6.776 ms ergab.
-  **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 21.30 bis 21.56 ms; beide Prozesse einer Sitzung halten nach ihrer ersten Vorschau 131.1
  bis 131.2 MiB. Gemessen mit dem Release-Build des Checkouts von `a17d97c7`, wie es die Phase tut.
-  **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 435
  bis 443 ms vor, spätere Starts dauern 134.71 bis 138.18 ms; die Anfrage nach einer Änderung der
  Seite dauert im Median 6.87 bis 7.02 ms, nach einer Änderung von `Cargo.toml` 133.35 bis 134.08
  ms. Mit einem Paket mit anderen Überlaufprüfungen dauern spätere Starts 250.61 bis 252.41 ms und
  die Anfrage nach einer Änderung von `Cargo.toml` 246.81 bis 247.12 ms. Die erste Vorbereitung der
  Abhängigkeiten dauerte 396 bis 423 ms mit 0.1.45 am Abend zuvor, und diese Messung ließ die beiden
  nicht im Wechsel laufen. In 15 Runden im Wechsel und 15 umgekehrt, jeder Start mit einem frischen
  Cache-Ordner, einem frischen Projekt und einem frischen `CARGO_HOME` (die vorbereitete
  Standardbibliothek in den frischen Ordner verlinkt), dauert die erste Vorbereitung der
  Abhängigkeiten im Median der Runden 412.0 und 400.0 ms mit 0.1.46 und 422.0 und 415.0 ms mit
  0.1.45, 2.4 und 3.6 Prozent weniger; ein Start dauerte 2.2 s mit 0.1.46 im ersten Lauf und einer
  2.6 s mit 0.1.45 im umgekehrten, beide gezählt (`research/2026-12-29-0.1.46/crate-start/`).

### Der Start von 0.1.46

Der Start hebt die Grenze offener Dateien mit zwei Aufrufen des Systems an; die Messung zeigt keine
Änderung: Der Prozessstart, bis der Port offen ist, dauert 7.068 bis 7.201 ms neben 6.997 bis 7.311
ms, die erste Anfrage eines frischen Prozesses 36.459 bis 37.914 ms neben 35.705 bis 37.110 ms. Die
Phase `pause`, 15 Starts je Pause vor der ersten Anfrage, Mediane in Millisekunden:

| Pause vor der ersten Anfrage, s | 0.1.45 | 0.1.46 |
| ---: | ---: | ---: |
| 0.0 | 36.2 | 36.5 |
| 0.2 | 24.8 | 24.8 |
| 0.5 | 24.7 | 24.6 |
| 1.0 | 24.8 | 24.8 |

### Der Preis der Speichergrenze für cargo (H8)

Jeder Aufruf von cargo geht jetzt durch eine Shell, die die Grenze setzt oder, ohne die Option,
nichts. Das installierte 0.1.45, das installierte 0.1.46 und 0.1.46 mit `--analysis-memory 4096`,
auf dem Projekt mit einem Crate von `research/2026-12-04-first-crate/project`: 15 Runden im Wechsel
nach einer zum Aufwärmen, dann 15 in umgekehrter Reihenfolge; je Runde die erste Anfrage nach dem
Start eines Servers und der Median von 10 Anfragen nach einer Änderung von `Cargo.toml`, die cargo
erneut ausführt (`research/2026-12-29-0.1.46/h8-price/`). Mediane der Runden, in Millisekunden.

| Programm | nach einer Änderung von `Cargo.toml`, erster Durchgang | umgekehrt | erste Anfrage, erster Durchgang | umgekehrt |
| --- | ---: | ---: | ---: | ---: |
| 0.1.45 | 124.9 | 125.6 | 37.8 | 38.6 |
| 0.1.46 | 125.6 | 125.8 | 37.3 | 37.7 |
| 0.1.46 mit `--analysis-memory 4096` | 126.4 | 125.9 | 38.0 | 38.5 |

Die Anfrage nach einer Änderung von `Cargo.toml` dauert ohne die Option 0.2 und 0.6 Prozent länger
und mit ihr 0.2 und 1.2 Prozent länger. Der erste Start mit einem leeren Cache-Ordner, der die
Standardbibliothek durch dieselbe Shell vorbereitet, bis zur Antwort `42`, dreimal im Wechsel:
14.14, 15.06 und 15.07 s mit 0.1.45, 14.96, 14.95 und 14.79 s mit 0.1.46, 15.00, 14.73 und 14.82 s
mit der Option; kein Unterschied, den die Messung bei drei Läufen zeigen kann.

### Die Arenen des Analyseprozesses

Gemessen für die Frage, die 0.1.45 offen ließ (M1 in `CONTRIBUTING.md`): was es an Zeit kostet, die
Arenen von glibc im Analyseprozess mit `MALLOC_ARENA_MAX` zu begrenzen. In 0.1.46 wurde nichts
geändert; das sind Messungen. Das installierte 0.1.45 aus seinem paketierten Crate von `e27d2df0`,
die Variable für den Server gesetzt und so vom Analyseprozess geerbt, fünf Einstellungen je Runde:
keine, 1, 2, 4 und wieder keine, die beiden ohne als Kontrolle. 15 Runden und 15 weitere in
umgekehrter Reihenfolge, am 2026-12-29 von 19:36 bis 20:23, der Druck der Platte höchstens 10.6
Prozent über 300 s (`research/2026-12-29-0.1.46/arenas/`). Je Runde: die erste Anfrage eines
frischen Prozesses, der `forms.rs` vorbereitet, das größte Programm der Tests, der Median von 30
Änderungen einer Seite von 196 Zeilen, der Median von 10 Änderungen der Seite des Projekts mit einem
Crate und die Vorbereitungen je Sekunde von vier und von acht Clients, jeder auf einer eigenen
Seite. Eine Einstellung hat einen Preis, wenn sie schlechter als der Mittelwert der beiden
Kontrollen ist, und zwar um mehr, als diese auseinanderliegen.

| Einstellung | Änderung, ms | erste Anfrage, ms | Änderung mit einem Crate, ms | vier Clients, je s | acht Clients, je s |
| --- | ---: | ---: | ---: | ---: | ---: |
| keine (A), erster Durchgang / umgekehrt | 34.64 / 34.71 | 113.08 / 114.52 | 7.06 / 6.97 | 109.33 / 108.57 | 103.63 / 103.56 |
| keine (B) | 35.05 / 34.54 | 114.00 / 114.61 | 6.91 / 6.93 | 109.68 / 108.87 | 104.67 / 103.79 |
| 1 | 39.53 / 39.52 | 127.28 / 127.55 | 6.87 / 6.98 | 97.62 / 97.53 | 94.72 / 94.88 |
| 2 | 34.10 / 34.58 | 112.40 / 110.68 | 6.98 / 6.89 | 109.36 / 110.10 | 107.51 / 106.71 |
| 4 | 34.66 / 34.81 | 114.07 / 114.60 | 6.92 / 7.01 | 108.75 / 108.40 | 103.78 / 103.56 |

Die beiden Kontrollen liegen 0.08 bis 2.07 Prozent auseinander. Eine Arena kostet 8.5 bis 14.1
Prozent in jedem Maß außer der Änderung mit einem Crate. Zwei Arenen kosten in keinem Maß und in
keiner Reihenfolge etwas: −3.4 bis +0.1 Prozent, und acht Clients bereiten 2.9 und 3.2 Prozent mehr
je Sekunde vor. Vier Arenen liegen innerhalb des Abstands der Kontrollen. Nach der Regel ist zwei
die kleinste Zahl ohne Preis. Der zweite Teil der Regel, der Speicher nach 100,000 Vorbereitungen
mit zwei Arenen gegen keine, wurde nicht gemessen; er entscheidet, ob 0.1.47 die Variable für den
Analyseprozess setzt.

## 0.1.45

0.1.45 ändert, welche Werte eine Seite und ein Crate aus der Umgebung lesen, wie einige Grenzen eines
Projekts beantwortet werden und was der Interpreter aus dem Puffer der Standardausgabe schreibt,
nachdem er eine Seite gestoppt hat (W6). Diese Rettung braucht die Stellen der Felder des Puffers,
die die Analyse im Layout der Standardbibliothek findet, also berührt sie den Pfad einer
Vorbereitung. Gemessen auf dem Code des Tags, `e27d2df0`, als Runden im Wechsel installierter
Programme und mit jeder Phase von `measure.py`; die Arenen des Analyseprozesses wurden für diese
Version nicht gemessen.

### Die installierten Programme im Wechsel in 0.1.45

| | |
| --- | --- |
| Datum | 2026-12-28, von 22:53 bis 22:59 |
| Hardware | die Linux-Testmaschine, siehe „So wird gemessen“ |
| Programme | 0.1.40 und 0.1.44, wie von crates.io installiert, 0.1.45 aus seinem paketierten Crate von `e27d2df0` außerhalb des Checkouts installiert, 2,830,048 Bytes, dieselben Bytes wie ein Release-Build des Checkouts |
| Last | `fib(27)`, 30 Anfragen nach 3 zum Aufwärmen, und 5 Anfragen, die das Schrittlimit beendet; jedes Programm in jeder Runde neu gestartet |
| Läufe | 15 Runden im Wechsel, zweimal, beim zweiten Mal in umgekehrter Reihenfolge; der Median der Mediane der Runden |
| Die Maschine | ruhig: kein anderer Prozess über 1 Prozent eines Prozessors, Last 0.95 bis 0.97, Druck der Platte 0.01 bis 0.16 Prozent über 60 s (`research/2026-12-28-0.1.45/measurement/`) |

| Programm | fib(27), erster Durchgang, ms | umgekehrt, ms | Schrittlimit, erster Durchgang, ms | umgekehrt, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.501 (31.034 bis 31.868) | 31.496 (31.368 bis 31.692) | 466.291 | 478.431 |
| 0.1.44 | 31.955 (31.579 bis 32.515) | 32.124 (31.727 bis 32.879) | 483.788 | 485.420 |
| 0.1.45 | 31.788 (31.475 bis 32.612) | 31.884 (31.668 bis 32.328) | 482.883 | 483.691 |

- **fib(27):** 0.1.45 liegt 0.5 und 0.7 Prozent unter 0.1.44 und 0.9 und 1.2 Prozent über der festen
  Version 0.1.40.
- **Die vom Schrittlimit gestoppte Anfrage:** 0.2 und 0.4 Prozent unter 0.1.44; neben 0.1.40 483.3 ms
  gegen 472.4 ms als Median der Mediane, 2.3 Prozent höher (3.6 und 1.1 Prozent in den beiden
  Durchgängen). Alles unter der Schwelle von 4 Prozent: kein Unterschied, den diese Messung erkennen
  kann.

### Die vollständige Messung von 0.1.45

Gemessen von 23:00 am 2026-12-28 bis 00:37 auf einer ruhigen Maschine, vor dem Tag. Jede Phase von
`measure.py` lief mit beiden Programmen installiert, 0.1.44 von crates.io mit 2,762,608 Bytes und
0.1.45 aus seinem paketierten Crate mit 2,830,048 Bytes (`research/2026-12-28-0.1.45/measurement/`).
Alle 37 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 125 s, und andere
Prozesse nutzten während eines Laufs bis zu 0.11 Prozessoren. Der Druck von Ein- und Ausgabe, den
der Kernel meldet, alle 30 s über den ganzen Lauf gelesen, lag im Median bei 0.1 Prozent der letzten
10 s, beim p95 bei 28.4 Prozent und höchstens bei 55.2 Prozent. Der niedrigste und der höchste Median
und p95 von drei Läufen im Wechsel, wobei die Bibliotheken vor jedem aus dem Seitencache entfernt
wurden, in Millisekunden.

| Messung | Messwerte | 0.1.44 Median | 0.1.44 p95 | 0.1.45 Median | 0.1.45 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.974 bis 7.784 | 9.999 bis 11.043 | 7.028 bis 7.173 | 7.685 bis 11.003 |
| Erste Anfrage eines frischen Prozesses | 20 | 35.262 bis 37.382 | 49.304 bis 58.307 | 36.252 bis 36.917 | 50.879 bis 59.642 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.167 bis 0.200 | 0.197 bis 0.252 | 0.148 bis 0.176 | 0.181 bis 0.231 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.143 bis 6.203 | 9.105 bis 9.381 | 6.208 bis 6.450 | 7.504 bis 8.737 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.769 bis 7.912 | 8.497 bis 8.912 | 7.876 bis 8.159 | 9.009 bis 11.254 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.445 bis 10.482 | 11.168 bis 11.411 | 10.469 bis 10.522 | 13.318 bis 15.243 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.239 bis 35.772 | 44.437 bis 47.943 | 35.422 bis 35.684 | 42.924 bis 47.300 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.710 bis 24.878 | 32.844 bis 34.179 | 24.653 bis 24.690 | 33.160 bis 34.858 |
| Anfrage fib(27), interpretiert | 30 | 31.613 bis 32.749 | 33.185 bis 37.940 | 31.078 bis 31.655 | 32.827 bis 33.251 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 475.449 bis 491.510 | 495.587 bis 503.619 | 476.523 bis 486.511 | 492.364 bis 579.681 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.011 bis 67.030 | 68.068 bis 78.263 | 67.008 bis 67.049 | 67.997 bis 92.767 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.408 bis 0.444 | 0.772 bis 0.785 | 0.433 bis 0.442 | 0.701 bis 0.803 |
| Liste, aus der Ablage gelesen | 300 | 0.378 bis 0.398 | 0.424 bis 0.671 | 0.376 bis 0.436 | 0.432 bis 0.477 |

- **Die Anfrage nach einer Änderung einer kleinen Seite liegt über 0.1.44,** der niedrigste Median
  gegen den niedrigsten und der höchste gegen den höchsten: 6.208 bis 6.450 ms neben 6.143 bis 6.203
  ms für 7 Zeilen, 7.876 bis 8.159 ms neben 7.769 bis 7.912 ms für 59 Zeilen, 0.065 bis 0.247 ms
  oder 1.1 bis 4.0 Prozent mehr. Mit den Bibliotheken kurz zuvor in den Seitencache geschrieben,
  5.496 bis 5.643 ms neben 5.461 bis 5.566 ms und 7.266 bis 7.369 ms neben 7.181 bis 7.269 ms, 0.035
  bis 0.100 ms oder 0.6 bis 1.4 Prozent mehr. Die Suche nach der Adresse der Standardausgabe, die in
  jeder Vorbereitung bleibt, erklärt laut der Probe unten etwa 0.05 ms; der Rest ist nicht erklärt
  und offen für 0.1.46 (M18 in `CONTRIBUTING.md`). Der Preis von 4 bis 5 ms, den der erste Stand von
  W6 hatte, ist weg; siehe „Ein Preis, vor dem Tag gefunden“.
- **Die Zeilen des Interpreters überlappen oder liegen niedriger:** fib(27) dauert 31.078 bis 31.655
  ms neben 31.613 bis 32.749 ms, die vom Schrittlimit gestoppte Anfrage 476.523 bis 486.511 ms neben
  475.449 bis 491.510 ms. Das stimmt mit den Runden im Wechsel oben überein.
- **Von den elf Beispielprogrammen liegt eines außerhalb,** `vorgaenge.rs` mit `records.rs`: 0.335
  bis 0.340 ms mit 0.1.45 neben 0.316 bis 0.331 ms mit 0.1.44, mit denselben Schritten, 2.7 bis 6.0
  Prozent mehr. Die Spannen überlappen nicht. In der Messung von `5fd440a0`, deren Interpreter
  derselbe Code ist, lag es unter 0.1.44 (0.327 bis 0.342 ms neben 0.341 bis 0.373 ms); das spricht
  für eine Streuung zwischen Läufen und zeigt sie nicht. Nicht entschieden; es ist offen für 0.1.46
  (M18 in `CONTRIBUTING.md`).
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.25, 14.83 und 14.78 s mit 0.1.45 und
  14.91, 14.98 und 14.58 s mit 0.1.44, je drei Starts im Wechsel.
- **Das Binary ist 67,440 Bytes größer** als das des installierten 0.1.44, 2,830,048 neben 2,762,608
  Bytes; eine Ursache wird nicht behauptet.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.4 bis 35.7 ms
  mit einem Client und 35.5 bis 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 100.3 bis 102.5 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines
  Clients hält der Analyseprozess 62.5 bis 63.6 MiB anonymen Speicher.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 133.8 MiB mit 0.1.45
  und 134.6 MiB mit 0.1.44.
- **Der lange Lauf, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit 0.1.45 und 20,000
  mit 0.1.44: Nach 20,000 halten die Analyseprozesse zusammen 292.7 MiB anonymen Speicher, wo 0.1.44
  277.7 MiB hält, und 353.5 MiB nach 100,000; mit dem Server 319.9, 306.1 und 380.4 MiB. Einzelne
  Läufe aus der unter 0.1.44 beschriebenen Streuung (M1); sie zeigen keinen Unterschied zwischen den
  Versionen.
- **Die Schnittstelle:** Die erste Anfrage nach einer Änderung der Seite mit 8 Zeilen dauert im
  Median über die vier Wege und drei Läufe 5.985 bis 6.776 ms, wo die Messung von `5fd440a0` in
  ihrem ersten Lauf 10.078 bis 11.129 ms ergab.
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 21.99 bis 22.33 ms; beide Prozesse einer Sitzung halten nach ihrer ersten Vorschau 131.0
  bis 131.1 MiB. Gemessen mit dem Release-Build des Checkouts von `e27d2df0`, wie es die Phase tut.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 396
  bis 423 ms vor, spätere Starts dauern 134.16 bis 137.40 ms; die Anfrage nach einer Änderung der
  Seite dauert im Median 6.86 bis 7.14 ms, nach einer Änderung von `Cargo.toml` 132.59 bis 133.25 ms.
  Mit einem Paket mit anderen Überlaufprüfungen dauern spätere Starts 246.58 bis 255.86 ms und die
  Anfrage nach einer Änderung von `Cargo.toml` 245.54 bis 248.78 ms.

### Der Start von 0.1.45

0.1.45 ändert nichts am Start des Servers, und die Messung zeigt nichts: Der Prozessstart, bis der
Port offen ist, dauert 7.028 bis 7.173 ms neben 6.974 bis 7.784 ms, die erste Anfrage eines frischen
Prozesses 36.252 bis 36.917 ms neben 35.262 bis 37.382 ms, der erste Start mit einem leeren
Cache-Ordner 14.25 bis 14.83 s neben 14.58 bis 14.98 s. Die Phase `pause`, 15 Starts je Pause vor
der ersten Anfrage, Mediane in Millisekunden:

| Pause vor der ersten Anfrage, s | 0.1.44 | 0.1.45 |
| ---: | ---: | ---: |
| 0.0 | 35.1 | 35.3 |
| 0.2 | 24.5 | 24.2 |
| 0.5 | 24.7 | 24.4 |
| 1.0 | 24.3 | 24.5 |

### Ein Preis, vor dem Tag gefunden

Der erste Kandidat von 0.1.45, `5fd440a0`, wurde am selben Abend auf dieselbe Weise gemessen, ab
17:46 (`research/2026-12-28-0.1.45/measurement-5fd440a0/`), und seine Anfrage nach einer Änderung
dauerte 9.798 bis 11.651 ms für 7 Zeilen und 11.480 bis 13.283 ms für 59 Zeilen, wo 0.1.44 5.457
bis 6.189 ms und 7.235 bis 8.022 ms brauchte. Die Zeilen des Interpreters, der Start und das
Programm mit 196 Zeilen waren unverändert. Diese Zahlen sind nicht die von 0.1.45; sie sind der
Grund für die Korrektur. Die Ursache war der erste Stand der Rettung W6, der das Layout der
Standardausgabe bei jeder Vorbereitung durchsuchte und den Compiler die sichtbaren Pfade jedes
Crates für den Namen von `flush_buf` berechnen ließ. Gleich gebaute Programme aus `164c2e36`,
`ef90dc9e` und der Korrektur, 5 Runden im Wechsel zu je 100 Änderungen, Median in Millisekunden
(`research/2026-12-28-0.1.45/edit/`):

| Programm | vor der Rettung | der erste Stand der Rettung | 0.1.45 |
| --- | ---: | ---: | ---: |
| 7 Zeilen | 5.435 | 9.588 | 5.505 |
| 59 Zeilen | 6.963 | 11.163 | 6.989 |
| 196 Zeilen | 32.768 | 33.240 | 32.773 |

Eine Probe jedes Teils der Suche ergab für die Seite mit 7 Zeilen 2.97 ms für `visible_parent_map`
und 0.46 ms für das Layout der Sperre; für die Seite mit 196 Zeilen, deren Vorbereitung diese
Tabelle schon berechnet hatte, 0.32 ms insgesamt. Die Suche nach der Adresse, die in jeder
Vorbereitung bleibt, brauchte dort 0.05 ms. Wie das Programm mit 196 Zeilen dazu kommt, die Tabelle
früher zu berechnen, wurde nicht einzeln ausgeführt.

### Die Arenen des Analyseprozesses

Für 0.1.45 nicht gemessen. Ein Lauf auf `5fd440a0` liegt vor
(`research/2026-12-28-0.1.45/measurement-5fd440a0/arenas/`) und wird nicht als Ergebnis für diese
Version gelesen; die Messung folgt mit 0.1.46.

### Der Speicher der Analyseprozesse unter macOS (0.1.44 wie installiert, gemessen für 0.1.45)

Ausgeführt vom Agenten „Rusterpret Debugger“ auf einem Mac17,6 (Apple M5 Max, 18 logische Prozessoren, 64 GiB), macOS 27.3, am 2026-12-28 ab 02:30, mit `rusterpret` 0.1.44, installiert durch `cargo +nightly-2026-11-14 install rusterpret@0.1.44 --locked` (`research/2026-12-28-0.1.45/mac/memory/evidence/`). Das Verfahren der Phase `long` von `measure.py`: vier Clients, jeder speichert seine eigene Kopie einer Seite von 196 Zeilen und fragt sie ab, 100,000 Vorbereitungen insgesamt, eine Probe nach je 4,000. Zwei Serien. Jede Vorbereitung wurde im Journal des Servers bestätigt, keine Antwort außer 200 und kein Fehler des Transports. Der ganze Mac nutzte über 10 s 13.4 bis 56.3 Prozent seiner Prozessoren, Median 19.1, die Messung eingeschlossen.

macOS hat keinen anonymen Speicher, den man lesen kann wie unter Linux. Zwei Zahlen stehen an seiner Stelle: der Footprint (`phys_footprint`, der Speicher, den das System einem Prozess anrechnet) und die residente Größe von `ps`. Keine ist mit dem anonymen Speicher der Linux-Zeilen oben vergleichbar, und keine Summe hier schließt den Server ein.

| | Serie 1 | Serie 2 |
| --- | ---: | ---: |
| Vorbereitungen, Zeit | 100,000 in 1,237.3 s | 100,000 in 1,004.6 s |
| Footprint jedes Analyseprozesses ab 20,000 Vorbereitungen, MiB | 24.8 bis 31.8 | 28.4 bis 33.1 |
| Footprint der vier zusammen bei 20,000 und bei 100,000, MiB | 108.4 und 105.8 | 117.3 und 115.2 |
| residente Größe der vier zusammen bei 20,000 und bei 100,000, MiB | 433.2 und 501.5 | 481.3 und 533.7 |
| residente Größe des Servers bei 100,000, MiB | 50.7 | 52.3 |

Der Footprint bleibt zwischen 24.8 und 33.1 MiB je Prozess und zeigt nach der Regel der Messung keine Stufe (ein Abstand von mindestens 1 MiB zwischen zwei Paaren von Punkten, deren eigene Streuung höchstens 0.25 MiB beträgt); zwei Prozesse in jeder Serie streuten an einzelnen Punkten um mehr als 3 MiB und kamen zurück, was die Regel als offen liest. Die residente Größe steigt in beiden Serien, um 12.3 bis 20.3 MiB je Prozess von 20,000 bis 100,000 Vorbereitungen, und flacht innerhalb des Laufs nicht ab. Woraus sie besteht, wurde nicht untersucht; das ist offen.

### 0.1.45 auf einem Mac, ergänzt am 2026-12-29

Einzelne Läufe des veröffentlichten 0.1.45 auf einem Mac mit Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), aufgenommen vom Agenten „Rusterpret Debugger“ bei der Abnahme des Tags,
nicht mit `measure.py` und nicht auf einer Maschine, die als ruhig bekannt ist
(`research/2026-12-28-0.1.45/mac/v0.1.45/`).

| Was | Sekunden | 0.1.44, zwei Tage zuvor |
| --- | ---: | ---: |
| Installer des Tags, in einen leeren Ort | 25.205 | 25.90 |
| `cargo install --locked rusterpret --version 0.1.45` | 23.674 | 18.87 |
| die eine Zeile der README | 25.068 | 19.10 |
| erster Start mit einem leeren Cache-Ordner, bis die Adresse ausgegeben ist | 12.143 | 7.872 |
| derselbe Start, bis die erste Antwort vollständig ist | 12.347 | 8.015 |
| ein zweiter Start mit einem leeren Cache-Ordner, bis die Adresse ausgegeben ist | 12.531 | nicht ausgeführt |
| derselbe Start, bis die erste Antwort vollständig ist | 12.740 | nicht ausgeführt |

Der erste Start dauerte 4.3 Sekunden länger als der von 0.1.44 zwei Tage zuvor, und die beiden Wege
der Installation über cargo etwa 5 Sekunden länger. Die beiden Versionen liefen nicht im Wechsel,
und der Datei-Cache des Systems wurde vor keiner geleert; der Prüfer liest daraus keinen Verlust
einer Version. Unter Linux ist der erste Start mit beiden Versionen gleich (siehe „Die vollständige
Messung von 0.1.45“).

Danach liefen beide Versionen im Wechsel auf diesem Mac (Mac17,6, Apple M5 Max, 18 Prozessoren,
64 GiB Speicher), jede aus ihrem Tag mit `cargo install --locked --path` installiert, durch ein
Skript des Prüfers und nicht mit `measure.py` (`research/2026-12-28-0.1.45/mac/coldstart-ab/`). Die
Seite ist `pub fn run() -> i32 { 6 * 7 }`. Jeder Start hatte einen neuen leeren Cache-Ordner, der
Datei-Cache des Systems blieb, wie er war, die Reihenfolge innerhalb eines Paares wechselte von Paar
zu Paar, und zwei Starts je Serie, die zum Aufwärmen dienten, werden nicht gezählt. Eine Serie
verwendete die Toolchain von rustup und eine eine Kopie davon. Zehn Paare je Serie, der Median und
die ganze Spanne in Sekunden; bei zehn Läufen wird kein p95 angegeben, und die Änderung ist aus
den Medianen vor dem Runden berechnet. Jeder Start antwortete mit 200 und `42`.

| Serie | Bis | 0.1.44 | Spanne | 0.1.45 | Spanne | Änderung |
| --- | --- | ---: | --- | ---: | --- | ---: |
| Toolchain von rustup | die Adresse ist ausgegeben | 9.132 | 8.805 bis 9.793 | 9.081 | 8.839 bis 9.400 | −0.55 % |
| Toolchain von rustup | die erste Antwort ist vollständig | 9.307 | 8.969 bis 9.963 | 9.252 | 9.002 bis 9.566 | −0.59 % |
| eine Kopie der Toolchain | die Adresse ist ausgegeben | 8.868 | 8.659 bis 10.297 | 8.824 | 8.680 bis 9.553 | −0.50 % |
| eine Kopie der Toolchain | die erste Antwort ist vollständig | 9.037 | 8.829 bis 10.503 | 8.991 | 8.842 bis 9.734 | −0.51 % |

Auf dem Mac ist kein Verlust zu sehen. Die vor dem Lauf festgelegte Regel liest einen Verlust ab
mehr als 5 Prozent im Median bei getrennten Spannen, und „nicht entschieden“, sobald in einem
gezählten Start fremde Last erkannt wird. Virtuelle Maschinen und ein Browser anderer Arbeit liefen
während jedes der 40 gezählten Starts, bei einer Last von 7.4 bis 12.6 über eine Minute, also lautet
das Urteil nach der Regel „nicht entschieden“. Die 12.1 und 12.5 Sekunden der Abnahme gehörten nicht
zur Version; die Ursache dieser beiden Starts ist nicht bekannt.

## 0.1.44

0.1.44 ändert, was eine Seite eines Projekts in einigen Fällen einer instabilen Funktion antwortet,
und nichts am Interpreter. Vor dem Tag wurde es als Runden im Wechsel installierter Programme und
mit der Phase `crates` von `measure.py` gemessen; der vollständige Lauf von `measure.py` folgt und
wird in diesem Abschnitt ergänzt.

### Die installierten Programme im Wechsel in 0.1.44

| | |
| --- | --- |
| Datum | 2026-12-27, von 16:07 bis 16:14 |
| Hardware | die Linux-Testmaschine, siehe „So wird gemessen“ |
| Programme | 0.1.40 und 0.1.43, wie von crates.io installiert (0.1.43: 2,732,456 Bytes), 0.1.44 aus seinem paketierten Crate von `751b8159` außerhalb des Checkouts installiert, 2,762,512 Bytes, dieselben Bytes wie ein aus dem Checkout installierter Build |
| Last | `fib(27)`, 30 Anfragen nach 3 zum Aufwärmen, und 5 Anfragen, die das Schrittlimit beendet; jedes Programm in jeder Runde neu gestartet |
| Läufe | 15 Runden im Wechsel, zweimal, beim zweiten Mal in umgekehrter Reihenfolge; der Median der Mediane der Runden |
| Die Maschine | Platte ruhig (Druck 0 bis 3 Prozent); **sonst nicht ruhig:** Ein Lauf von Miri eines anderen Nutzers belegte die ganze Zeit einen von 32 Prozessoren, Last 2.0 bis 2.1 |

| Programm | fib(27), erster Durchgang, ms | umgekehrt, ms | Schrittlimit, erster Durchgang, ms | umgekehrt, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 32.179 (31.981 bis 32.681) | 32.084 (31.801 bis 32.394) | 486.597 | 485.713 |
| 0.1.43 | 32.039 (31.595 bis 32.323) | 31.978 (31.671 bis 32.180) | 485.783 | 484.918 |
| 0.1.44 | 32.317 (32.061 bis 32.749) | 32.331 (32.001 bis 33.186) | 489.880 | 488.997 |

- **fib(27):** 0.1.44 liegt 0.9 und 1.1 Prozent über 0.1.43 und 0.4 und 0.8 Prozent über der festen
  Version 0.1.40; die vom Schrittlimit gestoppte Anfrage in beiden Durchgängen 0.8 Prozent über
  0.1.43. Alles unter der Schwelle von 4 Prozent: kein Unterschied, den diese Messung erkennen kann.
- **Alle drei Programme** brauchten etwa 1.6 Prozent länger als am Tag zuvor auf der ruhigen
  Maschine (0.1.40: damals 31.619 und 31.647 ms). Das ist der Prozessor, den ein anderer Nutzer
  belegte, oder der Tag; danach wurde nicht gesucht.
  Die absoluten Zahlen lassen sich nicht mit denen des Vortags vergleichen; die Abstände innerhalb
  der Runden schon, weil die Programme im Wechsel unter derselben Last liefen.
- **In allen vier Läufen liegt 0.1.44 0.4 bis 1.1 Prozent über den Versionen, mit denen es
  verglichen wird.** Das wird genannt und nicht als Verlust gelesen: Am Interpreter änderte sich
  nichts, und es hat die Größe, die M16 dafür zeigt, wo der Code zu liegen kommt.
- Für diese Zeilen ist kein p95 angegeben: Eine Runde ist der Median von 30 Anfragen, und die
  Spanne der 15 Runden steht in Klammern.

### Ein Projekt mit einem Crate in 0.1.44

Eine einzelne Messung des Kandidaten, keine Runden im Wechsel: die Phase `crates` von `measure.py`, drei Läufe von 0.1.44 allein, von 16:20 bis 16:22 am selben
Tag, dasselbe Programm, Last 1.0 bis 1.3 vom selben Lauf eines anderen Nutzers; keine der drei
Wartezeiten auf eine Last unter 0.9 erreichte sie.

| Messung | Anzahl je Lauf | Median, drei Läufe, ms | p95, drei Läufe, ms |
| --- | ---: | ---: | ---: |
| erster Start auf dem Projekt, bis die Adresse ausgegeben ist | 1 | 424.58 bis 426.86 | dasselbe |
| seine Vorbereitung der Abhängigkeiten, laut Protokoll | 1 | 416 bis 418 | dasselbe |
| spätere Starts auf demselben Projekt | 4 | 132.63 bis 135.04 | 134.53 bis 136.31 |
| ihre Vorbereitung der Abhängigkeiten, laut Protokoll | 4 | 124 bis 125 | 124 bis 127 |
| eine unveränderte Anfrage | 2,000 | 0.42 bis 0.43 | 0.51 bis 0.56 |
| die erste Anfrage nach einer Änderung der Seite | 200 | 6.50 bis 6.66 | 7.27 bis 9.76 |
| die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 132.14 bis 133.81 | 134.51 bis 136.13 |

Die vollständige Messung von 0.1.43 ergab 392 bis 412 ms für die erste Vorbereitung, 125 bis 129 ms
für die späteren, 6.82 bis 6.92 ms nach einer Änderung der Seite und 131.7 bis 133.4 ms nach einer
Änderung von `Cargo.toml`, an einem anderen Tag und auf einer ruhigen Maschine. Die beiden wurden
nicht im Wechsel gemessen, also ist das kein Vergleich.

### Der Speicher der Analyseprozesse, erneut gemessen am 2026-12-27

Eine Korrektur dessen, was diese Datei über den Speicher der Analyseprozesse im langen Lauf sagte.
Sie nannte einzelne Läufe: 319.7 MiB mit 0.1.42 und 338.9 MiB mit 0.1.43 nach 20,000
Vorbereitungen, 353.3 MiB nach 100,000, und nannte sie den Speicher der Analyseprozesse, obwohl der
Server mitgezählt war. Das waren Punkte einer Streuung und kein Unterschied zwischen Versionen.

**Das gilt für jede Summe des langen Laufs in dieser Datei bis zur vollständigen Messung von 0.1.43:**
Wo ein Satz sagt, dass die Analyseprozesse nach 20,000 oder 100,000 Vorbereitungen eine Zahl von MiB
halten, ist die Zahl die Spalte „anonymous sum“ von `measure.py`, die seit 0.1.1 den anonymen
Speicher des Servers, 19 bis 29 MiB in den Läufen vom 2026-12-27, zu dem der Analyseprozesse
addiert. Jeder solche Satz verweist hierher. Die Zahlen wurden nicht neu berechnet; die Tabellen der
Läufe unter `research/` enthalten den Wert jedes Prozesses.

Hardware wie in „So wird gemessen“; vier Clients auf vier Seiten von 196 Zeilen, jede Vorbereitung
eine Änderung; der anonyme Speicher des Servers und seiner vier Analyseprozesse, gelesen nach je
4,000 Vorbereitungen (der Server hält 19 bis 29 MiB der Summen unten); 0.1.42, 0.1.43 und 0.1.44 wie
installiert. 36 Läufe von 17:28 bis 22:15 mit der Phase `long` von `measure.py`
(`research/2026-12-27-0.1.45/memory/`). Die Maschine war nicht ruhig, daher ist keine Zeit dieser
Läufe angegeben.

| Was | Läufe | Der Server und seine vier Analyseprozesse, MiB | Ein Analyseprozess, MiB |
| --- | ---: | --- | --- |
| 0.1.42 nach 20,000 | 8 | 303.6 bis 344.1 | 65.8 bis 101.1 |
| 0.1.43 nach 20,000 | 8 | 310.3 bis 375.1 | 65.2 bis 93.0 |
| 0.1.44 nach 20,000 | 8 | 301.2 bis 387.1 | 53.8 bis 105.2 |
| 0.1.42 nach 100,000 | 1 | 386.1 | 82.3 bis 95.2 |
| 0.1.43 nach 100,000 | 1 | 358.6 | 73.6 bis 93.5 |
| 0.1.44 nach 100,000 | 2 | 338.3 und 441.2 | 74.2 bis 112.8 |
| 0.1.44 nach 500,000 | 1 | 405.3 | 93.6 bis 94.9 |
| 0.1.44 nach 100,000 mit `MALLOC_ARENA_MAX=1` | 2 | 169.5 und 169.6 | 37.5 bis 37.6 |
| 0.1.44 nach 100,000 mit `MALLOC_ARENA_MAX=2` | 1 | 226.4 | 38.3 bis 56.5 |
| 0.1.44 nach 100,000 mit `MALLOC_ARENA_MAX=4` | 1 | 333.8 | 75.8 bis 78.4 |

- **Kein Unterschied zwischen den Versionen.** Nach 20,000 Vorbereitungen streut jede Version von
  Lauf zu Lauf so weit, wie die Versionen auseinanderliegen. Fünf der Läufe hatten einen festen Build
  neben sich; die hohen Werte kamen auch ohne ihn.
- **Der Speicher steht auf Stufen.** Ein Prozess steht nahe 73 MiB, nahe 93 oder nahe 112 und
  wechselt die Stufe zu irgendeinem Zeitpunkt des Laufs, nach oben und auch nach unten; der höchste
  gesehene Einzelwert ist 113.3 MiB. Die Zahl nach 20,000 sagt also zu wenig: In jedem der vier Läufe
  über 100,000 ohne Einstellung stieg die Summe weiter, um 2 bis 27 Prozent.
- **Die Stufen sind Arenen des Speicherallokators von glibc.** Mit einer Arena hält jeder Prozess
  37.5 MiB über 100,000 Vorbereitungen, in beiden Läufen, ohne Stufe; mit zwei Arenen sind die
  Stufen 38 und 56 MiB. Eine Arena mehr kostet etwa 18 bis 19 MiB, und der Allokator legt eine an,
  wenn zwei Threads des Compilers im selben Moment anfragen, weshalb die Höhe eine Frage des
  Zeitpunkts ist.
- **Keine Obergrenze wurde gesehen.** Über 500,000 Vorbereitungen ging kein Prozess über 95.4 MiB,
  aber einer wechselte seine Stufe noch nach 400,000, und ein anderer Lauf erreichte 112 MiB
  innerhalb von 24,000. Rusterpret erneuert einen Analyseprozess nie wegen seines Alters, und
  `--analysis-memory` begrenzt Adressraum ab 1,024 MiB, verhindert das also nicht.
- **Für einen Betreiber:** Ohne die Schnittstelle für Programme gibt der Server seine Umgebung
  weiter, und `MALLOC_ARENA_MAX`, für den Server gesetzt, begrenzt die Arenen der Analyseprozesse.
  Was das an Zeit kostet, wurde nicht gemessen: Die Läufe mit einer Arena dauerten etwa 10 Prozent
  länger als die anderen, der Lauf mit zwei nicht, auf einer Maschine, die nicht ruhig war. Hinter
  der Schnittstelle erreicht die Variable den Analyseprozess nicht.
- **Gemessen unter Linux mit glibc.** Nicht gemessen unter macOS, wo diese Variable keine Bedeutung
  hat.

### 0.1.44 auf einem Mac, ergänzt am 2026-12-27

Einzelne Läufe des veröffentlichten 0.1.44 auf einem Mac mit Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), aufgenommen vom Agenten „Rusterpret Debugger“ bei der Abnahme des Tags,
nicht mit `measure.py` und nicht auf einer Maschine, die als ruhig bekannt ist
(`research/2026-12-27-0.1.44/mac/v0.1.44/`).

| Was | Sekunden |
| --- | ---: |
| Installer des Tags, in einen leeren Ort | 25.90 |
| `cargo install rusterpret@0.1.44 --locked` | 18.87 |
| die eine Zeile der README | 19.10 |
| erster Start mit einem leeren Cache-Ordner, bis die Adresse ausgegeben ist | 7.872 |
| derselbe Start, bis die erste Antwort vollständig ist | 8.015 |

### Die Ausrichtung der Schleifen (M16): unter Linux gefunden, nicht übernommen

Keine Messung eines Release: eine Suche nach der Ursache der Streuung, die 0.1.43 fand, mit
Programmen, die aus dem Quelltext von 0.1.42 gebaut wurden. Hardware und Methode wie in „Eine
Funktion ohne Bedeutung“ von 0.1.43: die Linux-Testmaschine, `fib(27)`, die Programme im Wechsel mit
`ab.py` gefragt, 15 Runden, jeder Lauf einmal in umgekehrter Reihenfolge wiederholt; die Rohausgabe in
`research/2026-12-27-0.1.44/alignment/`.

| Build der elf Quellen (eine unverändert, zehn mit einer Funktion ohne Bedeutung) | Streuung der Mediane | Größe des Programms |
| --- | ---: | ---: |
| wie veröffentlicht | 3.7 Prozent (0.1.43) | wie veröffentlicht |
| Schleifen auf 64 Bytes ausgerichtet (`-C llvm-args=-align-loops=64`) | 0.5 bis 0.8 Prozent | 119 KB mehr |
| Schleifen auf 32 Bytes ausgerichtet, drei der Quellen | 0.4 bis 0.6 Prozent | 39 KB mehr |
| nur Funktionen auf 64 Bytes ausgerichtet, fünf der Quellen | 0.8 bis 1.0 Prozent | hier nicht festgehalten, siehe die Dateien |
| nur die heiße Funktion durch ein Attribut ausgerichtet, fünf der Quellen | wie ohne | wie veröffentlicht |

- **Was es sagt:** Auf dieser Maschine verschiebt sich die Zeit des Interpreters damit, wo der
  Maschinencode seiner Schleifen zu liegen kommt, und eine Funktion, die irgendwo hinzukommt,
  verschiebt das. Mit 16 Bytes sind die Builds Byte für Byte die üblichen.
- **Unter welchen Bedingungen:** Die Läufe der elf Quellen mit beiden Flags, der Funktionen und
  Schleifen getrennt und des Attributs liefen auf einer ruhigen Maschine zwischen 02:48 und 04:19 am
  2026-12-27. Der Lauf der elf Quellen nur mit den Schleifen und der Lauf der Stufen 32 und 64 liefen
  von 04:27 bis 05:24, während die tägliche Prüfung des Systems die Platte belastete; sie sind
  Suchen, und die Zahlen von 32 Bytes oben kommen aus einem solchen Lauf.
- **Auf einem Mac macht dasselbe Flag es schlechter.** Fünf der Quellen, auf einem Mac mit Apple
  Silicon (`aarch64-apple-darwin`) vom Agenten „Rusterpret Debugger“ gebaut, 15 Runden, vorwärts und
  umgekehrt, auf einer Maschine, die nicht ruhig war (Median der Last 3.5 und 2.1):

| Schleifen ausgerichtet auf | Streuung der fünf Mediane, vorwärts und umgekehrt | Median, vorwärts und umgekehrt |
| --- | ---: | ---: |
| gar nicht | 0.983 und 1.108 ms (5.5 und 6.4 Prozent) | 18.240 und 17.471 ms |
| 32 Bytes | 3.250 und 3.083 ms | 20.923 und 20.489 ms |
| 64 Bytes | 3.030 und 2.697 ms | 18.719 und 18.125 ms |

- **Deshalb wurde kein Build geändert.** Ein Flag in einem Profil gilt für jedes Ziel, und ein
  Manifest, das es trägt, hält jedes Projekt unterhalb eines Checkouts von Rusterpret an (siehe den
  Changelog). Ein Release-Build von 0.1.44 wird gebaut wie der von 0.1.43.

### Die Schwelle gilt nur für Linux auf x86_64

Die Schwelle von 4 Prozent beruht auf elf Builds auf der Linux-Testmaschine. Auf dem Mac lagen die
fünf Builds ohne Flag 5.5 und 6.4 Prozent auseinander, auf einer Maschine, die nicht ruhig war. Bis
ein Versuch auf einem ruhigen Mac eine eigene Zahl liefert, vergleicht diese Datei die
Geschwindigkeit des Interpreters zwischen zwei Versionen unter macOS in keiner Aussage unterhalb
dieser Streuung (M17 der Bestandsaufnahme).

## 0.1.43

Gemessen am 2026-12-26 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain.
**Nicht die vollständige Messung eines Release:** 0.1.43 korrigiert zwei falsche Antworten, und der
Koordinator entschied, dass es nicht auf `measure.py` wartet, dessen Phasen folgen und unten ergänzt
werden. Was hier steht, sind Runden im Wechsel installierter Programme und der Versuch hinter der
Schwelle, die das Release-Verfahren ab dieser Version hat.

### Die installierten Programme im Wechsel in 0.1.43

15 Runden, jedes Programm im Wechsel gestartet, je Runde der Median von 30 Anfragen fib(27) und von
5 Anfragen, die das Schrittlimit beendet; der Median der Runden, Millisekunden. Zweimal, beim
zweiten Mal in umgekehrter Reihenfolge, von 21:18 bis 21:27, bei einer Last von 1.1 bis 1.2. 0.1.40
bis 0.1.42 wie von crates.io installiert, 0.1.43 aus seinem paketierten Crate von `084df2e4`,
außerhalb des Checkouts installiert (2,732,376 Bytes) (`research/2026-12-26-0.1.43/rounds/`).

| Programm | fib(27), erster Durchgang | fib(27), umgekehrt | Schrittlimit, erster Durchgang | Schrittlimit, umgekehrt |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.619 | 31.647 | 477.877 | 480.983 |
| 0.1.41 | 31.908 | 31.997 | 485.836 | 484.701 |
| 0.1.42 | 31.919 | 31.936 | 483.655 | 482.837 |
| 0.1.43 | 31.737 | 32.028 | 483.645 | 485.103 |

- **0.1.43 neben 0.1.42:** fib(27) 0.6 Prozent niedriger und 0.3 Prozent höher, das Schrittlimit
  gleich und 0.5 Prozent höher. Neben der festen Version 0.1.40: fib(27) 0.4 und 1.2 Prozent höher,
  das Schrittlimit 1.2 und 0.9 Prozent höher. Alles unter der Schwelle von 4 Prozent: kein
  Unterschied, den diese Messung erkennen kann.
- **Die 3 Prozent von 0.1.42 sind hier nicht zu sehen.** Die vollständige Messung von 0.1.42 zeigte
  fib(27) etwa 3 Prozent über 0.1.41, und die Runden jenes Nachmittags 1 bis 2.5 Prozent. In diesen
  Runden brauchen die beiden 31.908 und 31.919 ms, dann 31.997 und 31.936 ms. Die Programme sind
  dieselben Dateien wie damals.
- **Einen Stand des Programms früher,** vor der letzten Korrektur der Prüfung, von 20:58 bis 21:07:
  31.931, 31.986, 32.033 und 31.858 ms für die vier Versionen, dann 31.625, 31.977, 31.991 und
  31.937 ms (`research/2026-12-26-0.1.43/rounds/before-f25/`).

### Eine Funktion ohne Bedeutung (M16)

Die Frage war, wie weit sich die Geschwindigkeit eines Interpreters verschiebt, wenn neben ihm Code
hinzukommt. Elf Programme wurden aus dem Quelltext von 0.1.42 mit `cargo install --locked --path`
gebaut, eines nach dem anderen aus demselben Ordner: der Quelltext unverändert und zehnmal der
Quelltext mit einer hinzugefügten Funktion, die von nichts gebraucht wird, einer kleinen (ein
Ausdruck) oder einer großen (eine Schleife mit fünf Armen, die Text formatieren), an einer von fünf
Stellen der Datei (vor dem Interpreter, vor den Prozessen der Analyse, vor der Vorbereitung von
Crates, vor der Kommandozeile, am Ende), einmal beim Start des Programms aufgerufen. Das
unveränderte Programm hat die Bytes des installierten 0.1.42 aus seinem paketierten Crate, und
zweimal gebaut hatte es dieselben Bytes. Es lief als zwei der zwölf Programme einer Runde. 15 Runden
im Wechsel, zweimal, beim zweiten Mal in umgekehrter Reihenfolge, von 19:52 bis 20:21, bei einer
Last von 1.1; fib(27), der Median der Runden, Millisekunden
(`research/2026-12-26-0.1.43/one-function/`).

| Programm | erster Durchgang | umgekehrt |
| --- | ---: | ---: |
| unverändert | 32.126 | 32.376 |
| unverändert, dieselbe Datei noch einmal | 32.589 | 32.071 |
| klein, vor dem Interpreter | 31.426 | 31.464 |
| groß, vor dem Interpreter | 31.497 | 31.558 |
| klein, vor den Prozessen der Analyse | 31.835 | 31.757 |
| groß, vor den Prozessen der Analyse | 32.033 | 31.959 |
| klein, vor der Vorbereitung von Crates | 31.785 | 31.810 |
| groß, vor der Vorbereitung von Crates | 32.094 | 32.065 |
| klein, vor der Kommandozeile | 31.865 | 31.897 |
| groß, vor der Kommandozeile | 32.032 | 32.027 |
| klein, am Ende | 31.804 | 31.814 |
| groß, am Ende | 32.060 | 31.939 |

- **Ein Programm neben sich selbst:** Die beiden Starts derselben Datei liegen im ersten Durchgang
  1.4 Prozent auseinander und im zweiten 1.0 Prozent, und einer von ihnen verschiebt sich zwischen
  den Durchgängen um 1.6 Prozent.
- **Eine Funktion verschiebt den Interpreter um etwa 2 Prozent:** Mit der Funktion vor dem
  Interpreter, klein oder groß, braucht fib(27) in beiden Durchgängen 31.4 bis 31.6 ms, neben 32.1
  bis 32.6 ms des unveränderten Programms. Die Reihenfolge der Programme in einer Runde ist nicht
  der Grund: Der umgekehrte Durchgang zeigt dasselbe.
- **Die ganze Streuung** der elf Programme reicht von 31.426 bis 32.589 ms, 3.7 Prozent des
  niedrigsten.
- **Die Schwelle.** Ab 0.1.43 zählt für eine Zeile, deren Zeit die Zeit des Interpreters ist, ein
  Unterschied zwischen zwei Versionen erst über 4 Prozent als Verlust oder Gewinn, in Runden im
  Wechsel installierter Programme, einmal in umgekehrter Reihenfolge wiederholt. Die Runden laufen
  auch gegen eine feste Version, 0.1.40 wie installiert, mit derselben Schwelle für den Abstand zu
  ihr. Die Regel sagt, was diese Messung nicht auseinanderhalten kann; sie sagt nicht, dass darunter
  nichts ist.
- **Nicht gesucht:** welche Eigenschaft des Maschinencodes die Zeit verschiebt. Die Ansätze dafür,
  die Ausrichtung der Schleife und der Funktionen und die Reihenfolge der Funktionen, sind offen
  (M16). **In 0.1.44 gesucht:** Unter Linux ist es, wo die Schleifen zu liegen kommen, siehe „Die
  Ausrichtung der Schleifen“ in 0.1.44, und die Schwelle ist nur für Linux auf x86_64 belegt.

### Die vollständige Messung von 0.1.43, ergänzt am 2026-12-27

Gemessen von 23:04 am 2026-12-26 bis 00:39 auf einer ruhigen Maschine, nach der Veröffentlichung.
Jede Phase von `measure.py` lief mit beiden Programmen, wie von crates.io installiert, 0.1.42 mit
2,713,472 Bytes und 0.1.43 mit 2,732,456 Bytes; das Protokoll sagt „built alike“
(`research/2026-12-26-0.1.43/measurement-full/`). Alle 37 Wartezeiten auf eine Last unter 0.9
erreichten sie, die längste nach 125 s, und andere Prozesse nutzten während eines Laufs 0.02 bis
0.06 Prozessoren. Der Druck von Ein- und Ausgabe, den der Kernel meldet, alle 30 s über den ganzen
Lauf gelesen, lag im Median bei 0.1 Prozent der letzten 10 s, beim p95 bei 32.5 Prozent und
höchstens bei 67.6 Prozent. Der niedrigste und der höchste Median und p95 von drei Läufen im
Wechsel, in Millisekunden.

| Messung | Messwerte | 0.1.42 Median | 0.1.42 p95 | 0.1.43 Median | 0.1.43 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.440 bis 7.734 | 7.844 bis 9.228 | 7.261 bis 7.405 | 8.131 bis 10.013 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.762 bis 43.773 | 55.036 bis 59.571 | 36.113 bis 38.825 | 45.850 bis 53.892 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.182 bis 0.190 | 0.240 bis 0.254 | 0.161 bis 0.199 | 0.202 bis 0.239 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.239 bis 6.281 | 8.779 bis 9.139 | 6.167 bis 6.279 | 7.710 bis 9.616 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.925 bis 8.017 | 10.648 bis 11.719 | 7.951 bis 8.020 | 9.214 bis 11.012 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.395 bis 10.568 | 11.598 bis 14.906 | 10.399 bis 10.516 | 12.537 bis 15.151 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.620 bis 36.155 | 45.862 bis 48.930 | 35.727 bis 36.115 | 45.803 bis 50.111 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.802 bis 24.908 | 33.791 bis 34.264 | 24.771 bis 24.868 | 32.709 bis 33.838 |
| Anfrage fib(27), interpretiert | 30 | 31.549 bis 32.250 | 33.128 bis 34.580 | 31.696 bis 31.764 | 32.655 bis 33.166 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 484.081 bis 491.646 | 496.290 bis 505.831 | 477.198 bis 486.877 | 486.261 bis 507.262 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 66.984 bis 67.043 | 78.158 bis 78.186 | 66.993 bis 67.096 | 78.152 bis 100.675 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.424 bis 0.460 | 0.528 bis 0.769 | 0.414 bis 0.422 | 0.705 bis 0.735 |

- **Die Mediane von zehn Zeilen überlappen mit denen von 0.1.42, zwei liegen niedriger und keine
  höher:** der Prozessstart, 7.261 bis 7.405 ms neben 7.440 bis 7.734 ms, und das Formular für einen
  Vorgang, der schon gespeichert ist, 0.414 bis 0.422 ms neben 0.424 bis 0.460 ms. An keinem der
  beiden wurde in 0.1.43 etwas geändert, und keines gilt als Gewinn.
- **Die Zeilen des Interpreters überlappen:** fib(27) dauert 31.696 bis 31.764 ms neben 31.549 bis
  32.250 ms, die vom Schrittlimit gestoppte Anfrage 477.198 bis 486.877 ms neben 484.081 bis 491.646
  ms. Das stimmt mit den Runden im Wechsel oben überein.
- **Von den elf Beispielprogrammen liegt eines außerhalb,** `math.rs` mit 3.267 bis 3.315 ms neben
  3.215 bis 3.252 ms, 1.6 Prozent höher mit denselben Schritten: unter der Schwelle von 4 Prozent,
  genannt und nicht als Verlust gelesen.
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.29 bis 14.96 s mit 0.1.43 und 14.61
  bis 14.74 s mit 0.1.42, je drei Starts im Wechsel.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.4 bis 35.6 ms
  mit einem Client und 35.5 bis 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 100.9 bis 101.6 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines
  Clients hält der Analyseprozess 62.2 bis 62.7 MiB anonymen Speicher.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 132.2 MiB mit 0.1.43
  und 135.1 MiB mit 0.1.42.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.43 und 20,000 mit 0.1.42: Nach 20,000 halten die Analyseprozesse 338.9 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.42 319.7 MiB hält, und 353.3 MiB nach 100,000. Einer der vier von 0.1.43 stand ab 20,000
  auf der höheren Stufe von etwa 93 MiB, die anderen nahe 73 MiB, wie die vier von 0.1.42 (M1 der
  Bestandsaufnahme). **Korrigiert am 2026-12-27:** Das sind einzelne Läufe aus einer Streuung, und
  sie zeigen keinen Unterschied zwischen den Versionen; siehe „Der Speicher der Analyseprozesse,
  erneut gemessen“ in 0.1.44.
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 20.9 bis 21.1 ms; beide Prozesse einer Sitzung halten 147.3 bis 147.9 MiB nach 200
  Speichervorgängen.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 392
  bis 412 ms vor, spätere Starts dauern 125 bis 129 ms; die Anfrage nach einer Änderung der Seite
  dauert im Median 6.82 bis 6.92 ms, nach einer Änderung von `Cargo.toml` 131.7 bis 133.4 ms. Mit
  einem Paket mit anderen Überlaufprüfungen dauern spätere Starts 248.48 bis 248.94 ms und die
  Anfrage nach einer Änderung von `Cargo.toml` 246.29 bis 248.21 ms.

### 0.1.43 auf einem Mac, ergänzt am 2026-12-26

Einzelne Läufe des veröffentlichten 0.1.43 auf einem Mac mit Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), aufgenommen vom Agenten „Rusterpret Debugger“ bei der Abnahme des Tags,
nicht mit `measure.py` und nicht auf einer Maschine, die als ruhig bekannt ist: Die ersten beiden
Installationen liefen eine Zeit lang nebeneinander (`research/2026-12-26-0.1.43/mac-v0.1.43/`).

| Was | Sekunden |
| --- | ---: |
| Installer des Tags, in einen leeren Ort | 18.62 |
| `cargo install rusterpret@0.1.43 --locked` | 18.62 |
| die eine Zeile der README | 18.14 |
| Update von 0.1.42 mit `cargo install --locked` | 17.63 |
| erster Start mit einem leeren Cache-Ordner, bis die Adresse ausgegeben ist | 8.702 |
| derselbe Start, bis die erste Antwort vollständig ist | 8.864 |

## 0.1.42

Gemessen am 2026-12-26 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain,
von 15:39 bis 17:18, auf einer ruhigen Maschine: Die tägliche Prüfung des Systems hatte eine Stunde
zuvor geendet, alle 37 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 120 s,
und andere Prozesse nutzten während eines Laufs 0.01 bis 0.05 Prozessoren. Der Druck von Ein- und
Ausgabe, den der Kernel meldet, alle 30 s gelesen, lag im Median bei 0.1 Prozent der letzten 10 s,
beim p95 bei 43.4 Prozent und höchstens bei 76.0 Prozent. Es ist die erste vollständige Messung mit
beiden Programmen so, wie ein Nutzer sie installiert: Jede Phase von `measure.py` lief mit 0.1.41
von crates.io (2,712,784 Bytes) und 0.1.42 aus seinem paketierten Crate, außerhalb des Checkouts
installiert (2,713,392 Bytes). Was sich auf dem Weg einer Anfrage geändert hat: nichts; das
Programm unterscheidet sich von 0.1.41 in einem Feld von `about` und darin, was es unter macOS tut
(`research/2026-12-26-0.1.42/measurement/`).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-25 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit `codegen-units = 1`, installiert aus dem paketierten Crate von `55c3be90`, 2,713,392 Bytes |
| Verglichen mit | `rusterpret` 0.1.41, wie von crates.io installiert, 2,712,784 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 37 Wartezeiten auf eine Last unter 0.9 erreichten sie; andere Prozesse nutzten während eines Laufs 0.01 bis 0.05 Prozessoren; kein Lauf wurde wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

### Anfragen in 0.1.42

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.41 Median | 0.1.41 p95 | 0.1.42 Median | 0.1.42 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.063 bis 7.211 | 8.012 bis 11.171 | 7.008 bis 7.579 | 10.160 bis 10.706 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.958 bis 43.299 | 58.220 bis 61.837 | 34.421 bis 36.118 | 46.112 bis 49.371 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.147 bis 0.197 | 0.177 bis 0.257 | 0.147 bis 0.211 | 0.180 bis 0.277 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.119 bis 6.278 | 7.072 bis 9.016 | 6.165 bis 6.304 | 8.214 bis 8.867 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.862 bis 7.965 | 10.226 bis 11.810 | 7.748 bis 7.936 | 8.565 bis 10.705 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.369 bis 10.468 | 12.930 bis 14.543 | 10.408 bis 10.444 | 11.381 bis 14.196 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.498 bis 35.687 | 45.312 bis 47.789 | 35.496 bis 35.578 | 44.973 bis 47.931 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.590 bis 24.927 | 32.646 bis 34.094 | 24.713 bis 24.769 | 33.436 bis 34.465 |
| Anfrage fib(27), interpretiert | 30 | 31.123 bis 31.776 | 32.700 bis 32.940 | 32.400 bis 32.751 | 33.493 bis 34.334 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 477.383 bis 493.654 | 493.527 bis 506.611 | 485.802 bis 496.059 | 504.489 bis 508.129 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 77.609 bis 89.265 | 79.053 bis 101.091 | 77.990 bis 144.610 | 79.044 bis 223.396 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.427 bis 0.447 | 0.541 bis 0.766 | 0.410 bis 0.440 | 0.729 bis 0.786 |

- **fib(27) liegt mit 0.1.42 höher, und keine Zeile des Interpreters hat sich geändert:** 32.400
  bis 32.751 ms neben 31.123 bis 31.776 ms, etwa 3 Prozent. Noch einmal betrachtet mit den
  installierten Programmen im Wechsel, 15 Runden, der Median der Runden, zweimal: 31.563 ms mit
  0.1.40, 31.887 ms mit 0.1.41 und 32.679 ms mit 0.1.42, und im zweiten Durchgang 31.451, 31.773
  und 32.122 ms; der Build des Checkouts von 0.1.42 brauchte in diesem Durchgang 32.120 ms, so viel
  wie der installierte. Der Interpreter wurde also mit jeder der beiden Versionen, deren Änderungen
  anderswo liegen, 1 bis 2.5 Prozent langsamer. Eine Einheit machte den Build in jedem Ordner
  gleich, wie die beiden Builds von 0.1.42 zeigen; sie hielt die Geschwindigkeit des Interpreters
  nicht von Code getrennt, der anderswo hinzukam, was 0.1.40 gesagt hatte. Die Ursache wurde nicht
  gesucht (M16 der Bestandsaufnahme).
- **Die vom Schrittlimit gestoppte Anfrage überlappt,** 485.802 bis 496.059 ms neben 477.383 bis
  493.654 ms, und in den Runden im Wechsel dauerte sie 478.736, 476.336 und 481.956 ms, dann
  474.455, 477.209 und 485.617 ms: Sie neigt sich in dieselbe Richtung, um weniger.
- **Die erste Anfrage eines frischen Prozesses liegt niedriger,** 34.421 bis 36.118 ms neben 36.958
  bis 43.299 ms; nicht als Gewinn gewertet. Die zehn anderen Zeilen überlappen.
- **Von den elf Beispielprogrammen liegen zwei niedriger und eines höher:** `doubled.rs` mit 0.148
  bis 0.162 ms neben 0.167 bis 0.199 ms, `abstractions.rs` mit 0.375 bis 0.386 ms neben 0.414 bis
  0.433 ms und `details.rs` mit 0.836 bis 0.857 ms neben 0.805 bis 0.813 ms.
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.57 bis 14.86 s mit 0.1.42 und 14.73
  bis 14.83 s mit 0.1.41, je drei Starts im Wechsel.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.3 bis 35.7 ms
  mit einem Client und 35.4 bis 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 98.6 bis 100.9 ms, während jeder Prozessor beschäftigt ist.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 133.2 MiB mit 0.1.42
  und 133.1 MiB mit 0.1.41.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.42 und 20,000 mit 0.1.41: Nach 100,000 halten die vier Analyseprozesse von 0.1.42 94.0, 75.4,
  68.0 und 93.5 MiB anonymen Speicher, mit dem Server 358.6 MiB; nach 20,000 halten die von 0.1.41
  72.3, 73.8, 73.4 und 72.4 MiB, mit dem Server 317.5 MiB (M1 der Bestandsaufnahme).
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 20.7 bis 21.0 ms; beide Prozesse einer Sitzung halten 148.3 bis 148.4 MiB nach 200
  Speichervorgängen.

### Eine Seite eines Projekts in 0.1.42

- **Ein Projekt, dessen Pakete die Prüfungen der Seite teilen, drei Läufe:** Der erste Start
  bereitet die Abhängigkeiten in 436 bis 458 ms vor, spätere Starts in 126 bis 127 ms; die Anfrage
  nach einer Änderung der Seite dauert im Median 6.78 bis 6.93 ms, nach einer Änderung von
  `Cargo.toml` 132.0 bis 133.3 ms.
- **Ein Projekt, in dem ein Paket andere Überlaufprüfungen hat, drei Läufe:** Der erste Start
  dauert 703.50 bis 735.94 ms, bis die Adresse ausgegeben ist, spätere Starts im Median 245.98 bis
  249.25 ms, die Anfrage nach einer Änderung von `Cargo.toml` 245.05 bis 247.57 ms.

### 0.1.42 auf einem Mac, ergänzt am 2026-12-26

Einzelne Läufe des veröffentlichten 0.1.42 auf einem Mac mit Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), aufgenommen vom Agenten „Rusterpret Debugger“ bei der Abnahme des Tags,
nicht mit `measure.py` und nicht auf einer Maschine, die als ruhig bekannt ist: Einige der
Installationen überlappten mit dem Build eines Tests (`research/2026-12-26-0.1.42/mac-v0.1.42/`).

| Was | Sekunden |
| --- | ---: |
| Installer des Tags, in einen leeren Ort | 17.080 |
| `cargo install rusterpret@0.1.42 --locked` | 17.056 |
| die eine Zeile der README | 18.650 |
| Update von 0.1.41 mit `cargo install --locked` | 15.540 |
| erster Start mit einem leeren Cache-Ordner, bis die Adresse ausgegeben ist | 7.455 |
| derselbe Start, bis die erste Antwort vollständig ist | 7.594 |

Der erste Start von 0.1.41 mit einem leeren Cache-Ordner dauerte dort 7.484 s, bis die Adresse
ausgegeben war, ebenfalls ein einzelner Start.

## 0.1.41

**Nicht auf einer ruhigen Maschine und nicht die vollständige Messung des Release.** Die tägliche
Prüfung des Systems (`aide`) belastete die Platte von 04:24 am 2026-12-26 bis in den Nachmittag:
Keine der 12 Wartezeiten auf eine Last unter 0.9 erreichte sie, und der Druck von Ein- und Ausgabe,
den der Kernel meldet, alle 30 s gelesen, lag im Median bei 67.6 Prozent der letzten 10 s, beim p95
bei 91.5 Prozent und höchstens bei 94.5 Prozent. 0.1.41 korrigiert einen Fehler der Sicherheit, und
der Koordinator entschied, dass es nicht auf eine ruhige Platte wartet. Was hier steht, sind die
Phasen `benchmarks`, `crates` und `instances` von `measure.py`, von 12:07 bis 12:40; andere Prozesse
nutzten während eines Laufs 0.02 bis 0.08 Prozessoren. Die vollständige Messung folgt auf einer
ruhigen Platte und wird unten ergänzt.

Es ist die erste Messung mit beiden Programmen so, wie ein Nutzer sie installiert: 0.1.40 von
crates.io (2,705,784 Bytes) und 0.1.41 aus seinem paketierten Crate, außerhalb des Checkouts
installiert (2,712,704 Bytes); das Protokoll nennt beide mit den ersten Ziffern ihrer Hashes und
sagt „built alike“ (`research/2026-12-26-0.1.41/measurement-under-pressure/`). Was sich auf dem Weg
einer Anfrage geändert hat: Das Schließen der Standardbibliothek läuft, nachdem eine Seite an einem
Limit gestoppt wurde; der Rest sind Ablehnungen vor einer Vorbereitung und eine Option, die aus ist.

### Anfragen in 0.1.41

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden, unter dem oben genannten Druck.

| Messung | Messwerte | 0.1.40 Median | 0.1.40 p95 | 0.1.41 Median | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.917 bis 6.997 | 7.660 bis 11.367 | 6.957 bis 7.094 | 7.827 bis 10.442 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.049 bis 37.556 | 48.926 bis 50.612 | 35.254 bis 35.891 | 37.749 bis 59.295 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.147 bis 0.198 | 0.181 bis 0.223 | 0.169 bis 0.182 | 0.221 bis 0.246 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.229 bis 6.305 | 8.925 bis 9.374 | 6.146 bis 6.223 | 7.192 bis 9.218 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.851 bis 8.020 | 8.775 bis 10.376 | 7.905 bis 8.104 | 8.935 bis 11.254 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.390 bis 10.648 | 13.710 bis 14.866 | 10.472 bis 10.543 | 12.977 bis 15.384 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.588 bis 35.919 | 46.752 bis 48.629 | 35.513 bis 35.815 | 47.568 bis 49.943 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.710 bis 25.016 | 32.897 bis 81.562 | 24.758 bis 24.919 | 34.300 bis 34.659 |
| Anfrage fib(27), interpretiert | 30 | 31.258 bis 31.627 | 32.412 bis 33.679 | 31.302 bis 31.817 | 33.108 bis 34.488 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 482.519 bis 491.702 | 494.629 bis 534.813 | 472.963 bis 491.730 | 492.743 bis 500.573 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 167.165 bis 211.928 | 199.733 bis 268.426 | 133.283 bis 233.704 | 156.012 bis 437.192 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.402 bis 0.441 | 0.762 bis 0.806 | 0.413 bis 0.446 | 0.545 bis 0.771 |

- **Die Mediane von zehn Zeilen überlappen mit denen von 0.1.40, zwei liegen niedriger und keine
  höher:** die erste Anfrage eines frischen Prozesses, 35.254 bis 35.891 ms neben 36.049 bis 37.556
  ms, und die Anfrage nach einer Änderung von 7 Zeilen, 6.146 bis 6.223 ms neben 6.229 bis 6.305 ms.
  Unter diesem Druck wird keine der beiden als Gewinn gewertet.
- **Das Formular, das einen Vorgang speichert, zeigt die Platte:** 133 bis 234 ms mit 0.1.41 und 167
  bis 212 ms mit 0.1.40, wo beide auf einer ruhigen Platte 78 ms brauchen. Es wartet auf `sync_all`.
- **Von den elf Beispielprogrammen liegt eines höher,** `collections.rs` mit 1.036 bis 1.080 ms
  neben 1.021 bis 1.028 ms, mit denselben Schritten; nicht untersucht.

### Eine Seite eines Projekts in 0.1.41

- **Ein Projekt, dessen Pakete die Prüfungen der Seite teilen, drei Läufe:** Spätere Starts dauern
  im Median 132.70 bis 133.91 ms, die Anfrage nach einer Änderung der Seite 6.76 bis 6.94 ms, nach
  einer Änderung von `Cargo.toml` 132.18 bis 137.93 ms; der erste Start dauerte 673 bis 1,485 ms,
  bis die Adresse ausgegeben war, auf der belasteten Platte.
- **Ein Projekt, in dem ein Paket andere Überlaufprüfungen hat, drei Läufe:** Spätere Starts dauern
  im Median 246.08 bis 250.55 ms, die Anfrage nach einer Änderung von `Cargo.toml` 244.83 bis 246.76
  ms: wie mit 0.1.39 und 0.1.40.
- **Die Grenze des Speichers einer Analyse** (`--analysis-memory 4096`): Der Start des Servers bis
  zur ersten Antwort einer Seite dauerte im Median 41.47 ms mit ihr und 40.23 ms ohne sie, 20 Starts
  im Wechsel auf dem Build des Checkouts, während das Review seine Suite auf der Maschine ausführte
  (eine Last von 5 bis 6). Auf einer ruhigen Maschine in der vollständigen Messung unten wiederholt
  (`research/2026-12-26-0.1.41/analysis-memory/`).

### Die vollständige Messung von 0.1.41, ergänzt am 2026-12-26

Gemessen von 17:32 bis 19:15 auf der ruhigen Maschine, nach der Messung von 0.1.42. Jede Phase von
`measure.py` lief mit beiden Programmen, wie von crates.io installiert, 0.1.40 mit 2,705,784 Bytes
und 0.1.41 mit 2,712,784 Bytes; das Protokoll sagt „built alike“
(`research/2026-12-26-0.1.41/measurement-full/`). 34 von 37 Wartezeiten auf eine Last unter 0.9
erreichten sie. Die drei, bei denen das nicht gelang, folgten jeweils auf eine Phase der Messung
selbst, die jeden Prozessor beschäftigt hatte: Der zweite und der dritte Lauf von `endurance`
begannen bei einer Last von 1.16 und 1.81, der erste Lauf von `interface` nach dem langen Lauf bei
2.02. Andere Prozesse nutzten während eines Laufs 0.02 bis 0.13 Prozessoren. Der Druck von Ein- und
Ausgabe, den der Kernel meldet, alle 30 s über den ganzen Lauf gelesen, lag im Median bei 0.2
Prozent der letzten 10 s, beim p95 bei 53.6 Prozent und höchstens bei 70.2 Prozent. Der niedrigste
und der höchste Median und p95 von drei Läufen im Wechsel, in Millisekunden; diese Zahlen ersetzen
für einen Vergleich die obigen, die unter Druck aufgenommen wurden.

| Messung | Messwerte | 0.1.40 Median | 0.1.40 p95 | 0.1.41 Median | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.969 bis 7.285 | 7.711 bis 11.144 | 6.867 bis 7.103 | 7.636 bis 9.402 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.399 bis 38.035 | 53.353 bis 61.046 | 35.968 bis 37.815 | 52.196 bis 53.458 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.148 bis 0.159 | 0.183 bis 0.224 | 0.171 bis 0.209 | 0.225 bis 0.250 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.208 bis 6.281 | 7.045 bis 9.018 | 6.250 bis 6.358 | 8.758 bis 9.268 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.816 bis 8.042 | 8.941 bis 11.622 | 7.932 bis 8.034 | 8.963 bis 11.137 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.401 bis 10.522 | 14.464 bis 16.102 | 10.415 bis 10.555 | 11.620 bis 15.281 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.716 bis 36.236 | 45.387 bis 49.581 | 35.406 bis 36.746 | 44.068 bis 50.033 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.640 bis 24.861 | 33.356 bis 33.851 | 24.686 bis 24.908 | 33.240 bis 33.709 |
| Anfrage fib(27), interpretiert | 30 | 31.234 bis 31.744 | 32.498 bis 33.248 | 31.099 bis 31.846 | 32.641 bis 34.058 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 471.059 bis 482.168 | 487.590 bis 499.204 | 483.371 bis 489.046 | 491.090 bis 502.126 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 78.121 bis 89.461 | 78.983 bis 101.140 | 78.106 bis 211.394 | 79.029 bis 245.138 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.415 bis 0.440 | 0.681 bis 0.772 | 0.425 bis 0.448 | 0.700 bis 0.766 |

- **Die Mediane von zehn Zeilen überlappen mit denen von 0.1.40, zwei liegen höher.** Die vom
  Schrittlimit gestoppte Anfrage dauert 483.371 bis 489.046 ms neben 471.059 bis 482.168 ms, etwa
  1.5 Prozent mehr; fib(27) überlappt. Die Runden im Wechsel von 0.1.42 zeigen den Interpreter von
  0.1.41 etwa 1 Prozent langsamer als den von 0.1.40 (M16 der Bestandsaufnahme), und diese Zeile
  neigt sich in dieselbe Richtung.
- **Die Anfrage auf eine wiederverwendete Version zeigt keinen Unterschied der Programme:** Sie
  liegt hier mit 0.1.41 höher, 0.171 bis 0.209 ms neben 0.148 bis 0.159 ms, und dasselbe Programm
  von 7 Zeilen, in der Tabelle der Beispiele derselben Läufe gefragt, liegt umgekehrt, 0.148 bis
  0.172 ms mit 0.1.41 neben 0.172 bis 0.198 ms. In der Messung von 0.1.42 brauchte dasselbe
  installierte 0.1.41 0.147 bis 0.197 ms. Die Zeile bewegt sich von Lauf zu Lauf zwischen zwei
  Stufen (M5 der Bestandsaufnahme).
- **Das Formular, das einen Vorgang speichert, zeigt die Platte in einem Lauf jedes Programms:**
  ein Median von 211.394 ms im zweiten Lauf von 0.1.41 und von 89.461 ms im dritten von 0.1.40, wo
  die anderen Läufe 78.1 ms brauchen. Es wartet auf `sync_all`.
- **Von den elf Beispielprogrammen liegen drei außerhalb:** `collections.rs` und `math.rs` mit
  0.1.41 niedriger, 1.030 bis 1.037 ms neben 1.043 bis 1.075 ms und 3.234 bis 3.246 ms neben 3.279
  bis 3.300 ms, und `integers.rs` höher, 8.624 bis 9.245 ms neben 8.499 bis 8.542 ms, jeweils mit
  denselben Schritten (M5 der Bestandsaufnahme).
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.70 bis 14.81 s mit 0.1.41 und 14.30
  bis 14.92 s mit 0.1.40, je drei Starts im Wechsel.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.3 bis 35.7 ms
  mit einem Client und 35.6 bis 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 99.1 bis 101.7 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines
  Clients hält der Analyseprozess 61.9 bis 63.9 MiB anonymen Speicher.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 134.9 MiB mit 0.1.41
  und 132.3 MiB mit 0.1.40.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.41 und 20,000 mit 0.1.40: Nach 20,000 halten die Analyseprozesse 321.1 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.40 331.9 MiB hält, und 364.1 MiB nach 100,000 (M1 der Bestandsaufnahme).
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 21.8 bis 21.9 ms; beide Prozesse einer Sitzung halten 148.3 bis 163.3 MiB nach 200
  Speichervorgängen.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 398
  bis 431 ms vor, spätere Starts dauern 123 bis 125 ms; die Anfrage nach einer Änderung der Seite
  dauert im Median 6.80 bis 6.91 ms, nach einer Änderung von `Cargo.toml` 132.6 bis 133.6 ms. Mit
  einem Paket mit anderen Überlaufprüfungen dauern spätere Starts 246.32 bis 255.71 ms und die
  Anfrage nach einer Änderung von `Cargo.toml` 244.51 bis 246.90 ms.
- **Die Grenze des Speichers einer Analyse auf einer ruhigen Maschine** (`--analysis-memory 4096`):
  Der Start des Servers bis zur ersten Antwort einer Seite dauerte im Median 42.69 ms mit ihr und
  41.42 ms ohne sie, 20 Starts im Wechsel mit dem installierten 0.1.42, dessen Weg unter Linux der
  von 0.1.41 ist (`research/2026-12-26-0.1.41/analysis-memory/price-quiet.txt`). Etwa 1.3 ms je
  Start eines Servers, wie unter Last.

## 0.1.40

**Nach der Veröffentlichung berichtigt:** Die Zahlen dieses Abschnitts vergleichen Builds von
Checkouts. Die installierten Programme, danach in 15 Runden im Wechsel gefragt, brauchten 32.185 ms
(0.1.38), 31.485 ms (0.1.39) und 31.758 ms (0.1.40) für fib(27): Mit 16 Einheiten landet jeder Build
irgendwo innerhalb von etwa 2.5 Prozent, und der unten genannte Verlust war einer des Builds des
Checkouts von 0.1.39, nicht des Programms, das Nutzer installiert haben (Changelog, „Veröffentlichung
von 0.1.40“).

Gemessen am 2026-12-25 und 2026-12-26 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben
Toolchain wie 0.1.39, auf einer ruhigen Maschine. Was sich geändert hat: keine Zeile des Programms;
sein Release-Build ist eine Einheit (`codegen-units = 1`), wo er in 16 geteilt wurde. Zum ersten Mal
sind die beiden Programme einer Messung auf dieselbe Weise gebaut: Jede Phase von `measure.py` lief
auf dem Release-Build von `c674ffa8`, dessen Programm das des Tags ist, gegen den Release-Build des
Checkouts von 0.1.38 (`e5876431`), von 21:04 bis 22:38: Alle 37 Wartezeiten auf eine Last unter 0.9
erreichten sie, die längste nach 115 s, und andere Prozesse nutzten während eines Laufs 0.01 bis 0.04
Prozessoren, jetzt in jeder Phase gezählt (siehe den Changelog). Der Druck von Ein- und Ausgabe, den
der Kernel meldet, alle 30 s gelesen, lag im Median bei 0.1 Prozent der letzten 10 s, beim p95 bei
38.9 Prozent und höchstens bei 71.9 Prozent. Dasselbe gegen den Release-Build von 0.1.39
(`4dfd9470`, 3,081,352 Bytes) lief von 00:25 bis 02:05: Alle 38 Wartezeiten erreichten die Last, die
längste nach 185 s; ein Lauf der Phase `reread` wurde wiederholt, weil andere Prozesse während
seiner 1.41 Prozessoren genutzt hatten, und andere Prozesse nutzten während der behaltenen Läufe
0.02 bis 0.04 Prozessoren; der Druck lag im Median bei 0.1 Prozent, beim p95 bei 40.7 Prozent und
höchstens bei 68.9 Prozent (`research/2026-12-25-0.1.40/`).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-25 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit `codegen-units = 1`, Binärdatei von 2,705,688 Bytes, der Build des Commits `c674ffa8` |
| Verglichen mit | den Release-Builds der Checkouts von 0.1.38 (`e5876431`, 3,036,104 Bytes) und von 0.1.39 (`4dfd9470`, 3,081,352 Bytes), Vorgaben von cargo |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 37 und alle 38 Wartezeiten auf eine Last unter 0.9 erreichten sie; andere Prozesse nutzten während der behaltenen Läufe 0.01 bis 0.04 Prozessoren; in der zweiten Messung wurde ein Lauf von `reread` wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

### Anfragen in 0.1.40

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.38 Median | 0.1.38 p95 | 0.1.40 Median | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.955 bis 7.089 | 7.686 bis 11.188 | 7.049 bis 7.577 | 8.001 bis 9.904 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.181 bis 43.890 | 51.057 bis 61.108 | 35.597 bis 44.195 | 50.947 bis 55.521 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.160 bis 0.184 | 0.209 bis 0.239 | 0.190 bis 0.197 | 0.227 bis 0.234 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.171 bis 6.234 | 6.761 bis 9.340 | 6.080 bis 6.322 | 7.052 bis 9.504 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.810 bis 8.056 | 9.233 bis 10.997 | 7.909 bis 7.914 | 8.829 bis 19.594 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.374 bis 10.582 | 11.533 bis 12.017 | 10.464 bis 10.625 | 11.568 bis 13.794 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.543 bis 36.896 | 45.275 bis 50.656 | 35.370 bis 35.937 | 43.212 bis 48.640 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.566 bis 25.006 | 32.645 bis 34.363 | 24.746 bis 24.852 | 26.301 bis 34.802 |
| Anfrage fib(27), interpretiert | 30 | 31.138 bis 32.143 | 32.538 bis 42.855 | 31.251 bis 31.602 | 32.593 bis 32.647 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 476.649 bis 487.668 | 489.447 bis 519.144 | 476.515 bis 482.145 | 484.635 bis 494.499 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 78.093 bis 78.177 | 78.975 bis 89.184 | 78.085 bis 78.101 | 79.206 bis 89.947 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.408 bis 0.438 | 0.640 bis 0.777 | 0.415 bis 0.436 | 0.659 bis 0.716 |

- **Die Mediane von elf Zeilen überlappen mit denen von 0.1.38,** darunter fib(27), 31.251 bis
  31.602 ms neben 31.138 bis 32.143 ms, und die vom Schrittlimit gestoppte Anfrage, 476.515 bis
  482.145 ms neben 476.649 bis 487.668 ms: die beiden Zeilen, in denen 0.1.39 um 3.9 und 2.5 Prozent
  höher lag, Build gegen Build.
- **Eine Zeile liegt höher: die Anfrage auf eine wiederverwendete Version von 7 Zeilen,** 0.190 bis
  0.197 ms neben 0.160 bis 0.184 ms. Von den elf Beispielprogrammen liegen zwei höher, `shapes.rs`
  mit 0.372 bis 0.396 ms neben 0.346 bis 0.369 ms und `integers.rs` mit 8.563 bis 8.638 ms neben
  8.331 bis 8.476 ms, dazu die aus dem Speicher gelesene Liste, 0.392 bis 0.404 ms neben 0.373 bis
  0.390 ms. Untersucht mit 15 Runden im Wechsel je Programm, die drei Builds in jeder Runde
  nacheinander, der Median der Runden: die Seite von 7 Zeilen 0.345 ms mit 0.1.38, 0.344 ms mit
  0.1.39 und 0.345 ms mit 0.1.40; `shapes.rs` 0.538, 0.539 und 0.540 ms; `math.rs` 3.406, 3.372 und
  3.400 ms; `integers.rs` 8.723, 8.772 und 8.857 ms. Drei der vier sind also gleich, und
  `integers.rs` ist als eine Einheit gebaut 1.5 Prozent langsamer als 0.1.38 und 1.0 Prozent
  langsamer als 0.1.39, innerhalb der Streuung seiner Runden (8.648 bis 9.116, 8.678 bis 8.925 und
  8.735 bis 9.475 ms). Eine Einheit gibt fib(27) und dem Schrittlimit die Geschwindigkeit von 0.1.38
  zurück und macht nicht jedes Programm schneller (`interpreter-speed/rounds-7-pages.txt`).

Gegen den Release-Build von 0.1.39:

| Messung | Messwerte | 0.1.39 Median | 0.1.39 p95 | 0.1.40 Median | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.019 bis 7.049 | 7.827 bis 7.840 | 7.042 bis 7.219 | 7.967 bis 8.006 |
| Erste Anfrage eines frischen Prozesses | 20 | 37.140 bis 39.416 | 47.076 bis 59.883 | 36.040 bis 46.635 | 49.816 bis 59.186 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.163 bis 0.183 | 0.215 bis 0.227 | 0.159 bis 0.207 | 0.209 bis 0.262 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.153 bis 6.313 | 7.138 bis 8.637 | 6.229 bis 6.333 | 6.976 bis 8.897 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.936 bis 8.083 | 9.190 bis 11.022 | 7.912 bis 8.060 | 9.032 bis 11.495 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.352 bis 10.613 | 11.123 bis 15.514 | 10.316 bis 10.501 | 11.000 bis 11.784 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.883 bis 36.007 | 47.265 bis 49.326 | 35.720 bis 35.817 | 43.931 bis 49.109 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.629 bis 24.805 | 33.080 bis 33.883 | 24.552 bis 24.939 | 32.611 bis 34.918 |
| Anfrage fib(27), interpretiert | 30 | 31.692 bis 32.241 | 32.830 bis 36.758 | 31.089 bis 31.117 | 32.559 bis 32.773 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 486.391 bis 491.181 | 493.962 bis 506.474 | 472.841 bis 477.433 | 484.453 bis 490.227 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.156 bis 78.110 | 78.979 bis 79.062 | 77.784 bis 78.124 | 78.990 bis 79.306 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.415 bis 0.457 | 0.743 bis 0.777 | 0.419 bis 0.443 | 0.524 bis 0.791 |

- **Drei Zeilen liegen mit 0.1.40 niedriger und keine höher:** fib(27), 31.089 bis 31.117 ms neben
  31.692 bis 32.241 ms, die vom Schrittlimit gestoppte Anfrage, 472.841 bis 477.433 ms neben 486.391
  bis 491.181 ms, und die Anfrage nach einer Änderung von 196 Zeilen, 35.720 bis 35.817 ms neben
  35.883 bis 36.007 ms. Das ist der Verlust von 0.1.39, zurückgegeben.
- **Von den elf Beispielprogrammen liegen zwei höher als mit 0.1.39:** `system.rs`, dessen Schritte
  sich von Lauf zu Lauf unterscheiden, mit 0.495 bis 0.519 ms neben 0.480 bis 0.487 ms, und `math.rs`
  mit 3.232 bis 3.250 ms neben 3.115 bis 3.219 ms; gegen 0.1.38 überlappte `math.rs`, und in den 15
  Runden im Wechsel dauerte es 3.400 ms neben 3.372 ms von 0.1.39, 0.8 Prozent mehr.
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.49 bis 14.79 s mit 0.1.40 und 14.69
  bis 14.85 s mit 0.1.38, je drei Starts im Wechsel; in der zweiten Messung 14.49 bis 14.79 s
  neben 14.64 bis 14.83 s mit 0.1.39.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.3 bis 35.6 ms
  mit einem Client und 35.5 bis 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 97.9 bis 101.7 ms, während jeder Prozessor beschäftigt ist.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 135.1 MiB mit 0.1.40
  und 135.7 MiB mit 0.1.38.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.40 und 20,000 mit 0.1.38: Nach 100,000 halten die vier Analyseprozesse von 0.1.40 75.0, 73.4,
  73.5 und 93.2 MiB anonymen Speicher, mit dem Server 343.5 MiB; nach 20,000 halten die von 0.1.38 92.9,
  73.9, 73.0 und 93.1 MiB, mit dem Server 361.0 MiB. In der zweiten Messung halten die von 0.1.40 nach
  100,000 92.4, 93.4, 92.2 und 87.0 MiB, mit dem Server 393.4 MiB, und die von 0.1.39 nach 20,000 72.7,
  65.3, 57.0 und 86.9 MiB: dasselbe Programm, 50 MiB auseinander zwischen zwei Läufen (M1 der
  Bestandsaufnahme: Die Stufen von etwa 19 MiB kommen in jedem Lauf zu einem anderen Zeitpunkt).
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 20.8 bis 21.1 ms und in der zweiten Messung 21.5 bis 21.7 ms; beide Prozesse einer
  Sitzung halten 147.6 bis 162.6 MiB nach 200 Speichervorgängen.

### Eine Seite eines Projekts in 0.1.40

- **Ein Projekt, dessen Pakete die Prüfungen der Seite teilen, drei Läufe:** Der erste Start
  bereitet die Abhängigkeiten in 425 bis 429 ms vor, spätere Starts in 125 bis 128 ms; die Anfrage
  nach einer Änderung der Seite dauert im Median 6.86 bis 6.96 ms, nach einer Änderung von
  `Cargo.toml` 131.8 bis 132.2 ms.
- **Ein Projekt, in dem ein Paket andere Überlaufprüfungen hat, drei Läufe:** Der erste Start
  dauert 707.99 bis 805.61 ms, bis die Adresse ausgegeben ist, spätere Starts im Median 243.77 bis
  249.33 ms, die Anfrage nach einer Änderung der Seite 6.82 bis 6.97 ms, nach einer Änderung von
  `Cargo.toml` 245.94 bis 246.79 ms: wie mit 0.1.39.

### Der Build und die Installation in 0.1.40

- **Der Build des Programms** dauert 23.5 s bei leerem Target-Verzeichnis, wo der Build von 0.1.39
  16.9 s dauerte, je ein Lauf auf der ruhigen Maschine.
- **Eine Installation** mit `cargo install --locked --path` in ein leeres Verzeichnis, mit leerem
  Target-Verzeichnis, je dreimal im Wechsel: 24.2 bis 24.4 s mit 0.1.40 und 17.1 bis 17.5 s mit
  0.1.39, 7 s oder 41 Prozent mehr. Das Crate, wie es paketiert ist, installiert sich außerhalb des
  Checkouts in 24.5 s, und sein erster Start mit einem leeren Cache-Ordner gibt die Adresse nach
  14.9 s aus (`research/2026-12-25-0.1.40/installation.txt`). Der einzeilige Installer lädt das Crate
  vor demselben Build herunter; seine Zeit mit 0.1.40 steht im Changelog, unter der Veröffentlichung.
- **Am 2026-12-26 ergänzt, auf einem Mac** (M5 Max, `aarch64-apple-darwin`, am Netzteil, mit anderer
  Arbeit auf der Maschine und ohne ruhigen Lauf zum Vergleich; `research/2026-12-25-0.1.40/mac-published/`):
  `cargo install --locked`, je vier gepaarte Installationen, bei warmen Downloads, dauerte im Median
  11.326 s mit 0.1.39 und 15.477 s mit 0.1.40, 4.157 s oder 36.7 Prozent mehr. fib(27), je 120
  Anfragen an die beiden installierten Programme, dauerte im Median 21.637 ms mit 0.1.39 und
  20.668 ms mit 0.1.40, beim p95 22.945 und 21.909 ms: 4.1 Prozent weniger mit einer Einheit.

## 0.1.39

Gemessen am 2026-12-25 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.38, auf einer ruhigen Maschine, direkt nach `testctl.py full`: Alle 12 Wartezeiten auf eine Last
unter 0.9 erreichten sie, die längste nach 35 s, und andere Prozesse nutzten während eines Laufs 0.03
bis 0.45 Prozessoren. Der Druck von Ein- und Ausgabe, den der Kernel meldet, alle 30 s gelesen, lag
im Median bei 0.9 Prozent der letzten 10 s und höchstens bei 55.6 Prozent, in Momenten, in denen ein
Lauf die Bibliothek las, die er aus dem Seitencache entfernt hatte. Was sich auf dem Weg einer
Anfrage geändert hat: nichts für ein Projekt, dessen Pakete die Überlaufprüfungen der Seite teilen;
bei einem, dessen Pakete sich unterscheiden, wird cargo einmal je Vorbereitung der Abhängigkeiten
nach der Identität gefragt, die es jedem Crate in einem Build gibt, und startet dafür keinen
Compiler. Die Phasen `benchmarks`, `crates` und `instances` von `measure.py` liefen gegen 0.1.38, wie
von crates.io installiert, von 15:50 bis 16:07, auf dem Release-Build von `4dfd9470`, dessen Programm
das des Tags ist. Die Phasen `crates` und `instances` messen allein das neue Programm, deshalb liefen
sie von 16:10 bis 16:11 noch einmal auf dem Release-Build von `e5876431`, dem Programm von 0.1.38
(`research/2026-12-25-0.1.39/measurement/`, dort `older-0.1.38-build/`).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-25 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 3,081,352 Bytes, der Build des Commits `4dfd9470` |
| Verglichen mit | `rusterpret` 0.1.38, wie es von crates.io installiert wird, 3,036,296 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 12 Wartezeiten auf eine Last unter 0.9 erreichten sie; andere Prozesse nutzten während eines Laufs 0.03 bis 0.45 Prozessoren; kein Lauf wurde wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

### Anfragen in 0.1.39

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.38 Median | 0.1.38 p95 | 0.1.39 Median | 0.1.39 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.127 bis 7.586 | 7.726 bis 10.107 | 7.029 bis 7.614 | 7.871 bis 10.873 |
| Erste Anfrage eines frischen Prozesses | 20 | 37.561 bis 38.710 | 40.800 bis 60.001 | 37.694 bis 39.608 | 51.813 bis 62.215 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.160 bis 0.163 | 0.194 bis 0.223 | 0.149 bis 0.181 | 0.177 bis 0.230 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.284 bis 6.349 | 7.318 bis 8.985 | 6.179 bis 6.246 | 8.392 bis 9.215 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.790 bis 8.033 | 8.583 bis 9.089 | 7.934 bis 7.973 | 9.000 bis 10.945 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.397 bis 10.475 | 11.384 bis 14.649 | 10.381 bis 10.471 | 11.826 bis 15.251 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.289 bis 35.610 | 43.203 bis 47.128 | 35.655 bis 36.062 | 45.438 bis 48.703 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.771 bis 24.943 | 33.921 bis 34.040 | 24.786 bis 24.819 | 33.597 bis 34.239 |
| Anfrage fib(27), interpretiert | 30 | 31.762 bis 31.955 | 32.996 bis 33.581 | 31.993 bis 32.148 | 32.905 bis 38.998 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 479.142 bis 485.841 | 489.443 bis 500.221 | 481.632 bis 494.895 | 500.155 bis 523.376 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 77.749 bis 78.125 | 78.873 bis 78.996 | 67.697 bis 78.084 | 78.898 bis 79.050 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.425 bis 0.438 | 0.739 bis 0.778 | 0.421 bis 0.436 | 0.754 bis 0.770 |

- **Die Mediane von neun Zeilen überlappen mit denen von 0.1.38, einer liegt mit 0.1.39 niedriger
  und zwei liegen höher.** Niedriger: die Anfrage nach einer Änderung von 7 Zeilen, 6.179 bis 6.246 ms
  neben 6.284 bis 6.349 ms. Höher: die Anfrage nach einer Änderung von 196 Zeilen, 35.655 bis
  36.062 ms neben 35.289 bis 35.610 ms, und fib(27), 31.993 bis 32.148 ms neben 31.762 bis
  31.955 ms, 0.04 bis 0.77 ms und 0.04 bis 0.39 ms mehr, etwa 1 und 0.7 Prozent. Keinem davon wurde
  nachgegangen, und die Ursache ist offen (M13 der Bestandsaufnahme). Nur für die Größe, nicht als
  Erklärung, da beide Programme im selben Fenster liefen: Der Build von 0.1.38 brauchte in diesen
  beiden Zeilen am Morgen 35.376 bis 35.884 ms und 30.232 bis 31.088 ms. Natives fib(27) im Prozess
  des Tests überlappt, 0.535 bis 0.547 ms in den Läufen von 0.1.39 neben 0.523 bis 0.556 ms in denen
  von 0.1.38.
- **Wiederholt von 18:08 bis 18:22, die Phase `benchmarks` allein,** alle 6 Wartezeiten erreichten
  sie, andere Prozesse nutzten 0.03 bis 0.04 Prozessoren (`repeated/` im Ordner der Messung): Die
  Anfrage nach einer Änderung von 196 Zeilen überlappt, 35.483 bis 35.874 ms neben 35.446 bis
  35.643 ms, und fib(27) überlappt um 0.05 ms, 31.783 bis 32.417 ms neben 31.140 bis 31.830 ms. Zwei
  Zeilen, die in der ersten Messung überlappten, liegen in dieser höher: die vom Schrittlimit
  gestoppte Anfrage, 486.584 bis 486.645 ms neben 472.075 bis 484.745 ms, und der Prozessstart,
  7.282 bis 7.464 ms neben 6.969 bis 7.071 ms. In beiden Messungen neigen die zwei Anfragen, die nur
  interpretieren, mit 0.1.39 nach oben, um höchstens 1 Prozent; ob das am Programm liegt, ist offen
  und wird in der nächsten Version eingegrenzt (M13).
- **Berichtigt am 2026-12-26, nach der Veröffentlichung von 0.1.40:** Was folgt, gilt für die beiden
  Builds der Checkouts. Wie von crates.io installiert, brauchte 0.1.39 für fib(27) 31.485 ms und 0.1.38
  32.185 ms, der Median von 15 Runden im Wechsel: Das installierte 0.1.39 war nicht langsamer (Changelog
  von 0.1.40, „Veröffentlichung“).
- **Ergänzt am 2026-12-26, die Ursache:** Mit beiden Programmen auf dieselbe Weise gebaut, als
  Release-Builds ihrer Checkouts, brauchte 0.1.39 für fib(27) 31.998 ms, wo 0.1.38 31.279 ms
  brauchte, der Median von 15 Runden im Wechsel, und am Schrittlimit 482.641 ms neben 475.868 ms.
  Keine Zeile des Interpreters unterscheidet sich zwischen den beiden; der neue Code der Vorbereitung
  hatte verschoben, wie der Compiler das Programm in die 16 Einheiten eines Release-Builds teilt. Als
  eine Einheit gebaut brauchten 0.1.39 und 0.1.38 31.374 und 31.336 ms. 0.1.40 wird als eine Einheit gebaut
  (siehe dort). Die Zahlen der Tabelle oben vergleichen den Build des Checkouts von 0.1.39 mit 0.1.38,
  wie installiert, zwei Builds, die sich unterscheiden, weshalb sie weniger zeigten
  (`research/2026-12-25-0.1.40/interpreter-speed/`).
- **Von den elf Beispielprogrammen liegen zwei niedriger und keines höher,** mit denselben
  Schritten: `abstractions.rs`, 0.377 bis 0.381 ms neben 0.383 bis 0.392 ms, und `math.rs`, 3.196
  bis 3.244 ms neben 3.259 bis 3.310 ms.
- **Die Binärdatei ist 45,056 Bytes größer** als die des installierten 0.1.38.

### Eine Seite eines Projekts in 0.1.39

Je drei Läufe, in Millisekunden; ein Start wird gemessen, bis die Adresse ausgegeben ist, der
niedrigste und der höchste Wert der drei Läufe. „0.1.38“ ist der Release-Build von `e5876431`, drei
Minuten nach 0.1.39 mit demselben `measure.py` gemessen.

| Messung | Messwerte | 0.1.38 | 0.1.39 |
| --- | ---: | ---: | ---: |
| Pakete teilen die Prüfungen der Seite (`crates`): erster Start | 1 | 405.16 bis 1,675.66 | 421.49 bis 450.17 |
| Spätere Starts, Median | 4 | 131.63 bis 133.90 | 132.63 bis 134.36 |
| Eine unveränderte Anfrage, Median | 2,000 | 0.42 bis 0.44 | 0.42 bis 0.51 |
| Anfrage nach einer Änderung der Seite, Median | 200 | 6.83 bis 6.99 | 6.77 bis 6.92 |
| Anfrage nach einer Änderung von `Cargo.toml`, Median | 20 | 131.50 bis 132.50 | 131.34 bis 132.71 |
| Ein Paket mit anderen Überlaufprüfungen (`instances`): erster Start | 1 | 587.78 bis 602.33 | 701.35 bis 723.14 |
| Spätere Starts, Median | 4 | 129.74 bis 131.28 | 244.17 bis 245.90 |
| Eine unveränderte Anfrage, Median | 2,000 | 0.43 bis 0.44 | 0.42 bis 0.55 |
| Anfrage nach einer Änderung der Seite, Median | 200 | 6.86 bis 6.92 | 6.75 bis 6.96 |
| Anfrage nach einer Änderung von `Cargo.toml`, Median | 20 | 130.24 bis 131.21 | 243.12 bis 244.29 |

- **Ein Projekt, dessen Pakete die Prüfungen der Seite teilen, zahlt nichts** für die Wahl des
  Exporteurs: Jede Zeile überlappt. Der erste der drei ersten Starts von 0.1.38 dauerte 1,675.66 ms,
  die anderen beiden 405.16 und 429.34 ms; dem wurde nicht nachgegangen.
- **Ein Projekt, in dem ein Paket andere Überlaufprüfungen hat, zahlt etwa 113 ms je Vorbereitung
  der Abhängigkeiten** für den Aufruf, der cargo nach den Identitäten fragt: Spätere Starts dauern
  244.17 bis 245.90 ms neben 129.74 bis 131.28 ms, die Anfrage nach einer Änderung von `Cargo.toml`
  243.12 bis 244.29 ms neben 130.24 bis 131.21 ms, der erste Start 701.35 bis 723.14 ms neben 587.78
  bis 602.33 ms. Eine Anfrage nach einer Änderung der Seite und eine unveränderte Anfrage zahlen
  nichts. Das ist die Zahl, nach der M12 der Bestandsaufnahme fragte: Das Programm ist
  `examples/crates` mit `[profile.dev.package.strsim] overflow-checks = false`, eine Abhängigkeit;
  ein Projekt mit mehr Paketen wurde nicht gemessen.
- **Die beiden Programme leisten in der zweiten Hälfte der Tabelle nicht dieselbe Arbeit:** 0.1.38
  wählte den Exporteur einer geteilten Instanz anders als 0.1.39 und beantwortete eine solche Instanz
  von Start zu Start unterschiedlich. Der Unterschied ist der Preis des Aufrufs, kein Verlust an
  Geschwindigkeit bei derselben Arbeit.

## 0.1.38

Gemessen am 2026-12-25 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.37, auf einer ruhigen Maschine: Ein Neustart um 05:31 hatte die tägliche Prüfung des Systems
beendet, alle 9 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 30 s, und
andere Prozesse nutzten während eines Laufs 0.03 bis 0.45 Prozessoren. Der Druck von Ein- und
Ausgabe, den der Kernel meldet, alle 30 s gelesen, lag im Median bei 2.1 Prozent der letzten 10 s
und höchstens bei 42.2 Prozent, in Momenten, in denen ein Lauf die Bibliothek las, die er aus dem
Seitencache entfernt hatte. Was sich auf dem Weg einer Anfrage geändert hat: nichts für ein Projekt,
dessen Pakete die Überlaufprüfungen der Seite teilen; bei einem, dessen Pakete sich unterscheiden,
wird der Compiler nach den Instanzen gefragt, die jedes Crate exportiert. Die Phasen `benchmarks`
und `crates` von `measure.py` liefen gegen 0.1.37, wie von crates.io installiert, von 08:40 bis
08:54, auf dem Release-Build von `e5876431`, dessen Programm das des Tags ist
(`research/2026-12-24-0.1.38/measurement/`).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-25 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 3,036,104 Bytes, der Build des Commits `e5876431` |
| Verglichen mit | `rusterpret` 0.1.37, wie es von crates.io installiert wird, 2,952,240 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 9 Wartezeiten auf eine Last unter 0.9 erreichten sie; andere Prozesse nutzten während eines Laufs 0.03 bis 0.45 Prozessoren; kein Lauf wurde wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

### Anfragen in 0.1.38

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.37 Median | 0.1.37 p95 | 0.1.38 Median | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.752 bis 7.336 | 10.373 bis 11.021 | 7.122 bis 7.142 | 7.766 bis 9.073 |
| Erste Anfrage eines frischen Prozesses | 20 | 35.607 bis 37.700 | 46.288 bis 51.981 | 37.050 bis 49.078 | 58.654 bis 59.400 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.146 bis 0.169 | 0.182 bis 0.230 | 0.161 bis 0.189 | 0.203 bis 0.241 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.129 bis 6.334 | 7.866 bis 20.316 | 6.134 bis 6.300 | 8.635 bis 9.441 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.880 bis 7.996 | 8.789 bis 11.268 | 7.867 bis 7.975 | 9.022 bis 11.609 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.423 bis 10.568 | 11.734 bis 25.377 | 10.391 bis 10.432 | 11.078 bis 14.910 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.474 bis 35.578 | 45.376 bis 46.983 | 35.376 bis 35.884 | 44.233 bis 49.116 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.765 bis 24.943 | 33.476 bis 34.668 | 24.664 bis 24.818 | 31.752 bis 33.239 |
| Anfrage fib(27), interpretiert | 30 | 31.199 bis 31.603 | 32.820 bis 37.698 | 30.232 bis 31.088 | 31.599 bis 32.729 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 468.910 bis 487.772 | 494.761 bis 498.330 | 475.254 bis 480.590 | 482.513 bis 487.034 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.107 bis 67.132 | 78.274 bis 78.911 | 67.122 bis 67.154 | 78.471 bis 78.576 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.398 bis 0.442 | 0.758 bis 0.809 | 0.438 bis 0.441 | 0.759 bis 0.795 |

- **Die Mediane von elf Zeilen überlappen mit denen von 0.1.37, und eine liegt mit 0.1.38
  niedriger:** fib(27), 30.232 bis 31.088 ms neben 31.199 bis 31.603 ms. Natives fib(27) im Prozess
  des Tests, der keinen Code von Rusterpret ausführt, liegt in denselben Läufen höher, 0.662 bis
  0.669 ms neben 0.633 bis 0.649 ms, deshalb ist das kein Gewinn von 0.1.38 (M5 der
  Bestandsaufnahme). Keine Zeile liegt höher.
- **Von den elf Beispielprogrammen liegt keines außerhalb,** mit denselben Schritten.
- **Die Binärdatei ist 83,864 Bytes größer** als die von 0.1.37; die Analyse der Instanzen, die
  jedes Crate exportiert, ist neuer Code, eine andere Ursache wird nicht behauptet.

### Eine Seite eines Projekts in 0.1.38

- **Die Phase `crates`, drei Läufe des neuen Programms,** ein Projekt, dessen Pakete die
  Einstellungen der Seite teilen: Der erste Start bereitet die Abhängigkeiten in 383 bis 611 ms vor,
  spätere Starts in 121 bis 124 ms; die Anfrage nach einer Änderung der Seite dauert 6.92 bis 6.95
  ms im Median, nach einer Änderung von `Cargo.toml` 127.8 bis 128.7 ms, wo 0.1.37 132.1 bis 133.2
  ms am Abend des 2026-12-24 brauchte; eine unveränderte Anfrage 0.44 bis 0.54 ms.
- **Ein Projekt, dessen Pakete andere Überlaufprüfungen haben,** wurde nicht gemessen: Ein solches
  Projekt wurde bis 0.1.37 mit 501 abgelehnt, es gibt also nichts zum Vergleichen, und sein Preis,
  der Compiler, in einem eigenen Build-Ordner nach den Instanzen gefragt, die jedes Crate
  exportiert, ist offen (M12 der Bestandsaufnahme).

### Die vollständige Messung von 0.1.38, ergänzt am 2026-12-25

Gemessen von 16:30 bis 18:06 auf der ruhigen Maschine. Jede Phase von `measure.py` lief gegen
0.1.37, wie von crates.io installiert, auf dem Release-Build von `e5876431`, dessen Programm das des
Tags ist, einer Binärdatei von 3,036,104 Bytes (`research/2026-12-24-0.1.38/measurement-full/`).
Alle 34 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 135 s. Andere Prozesse
nutzten während eines Laufs der Phasen bis `long` und von `crates` 0.03 bis 0.46 Prozessoren. In
den drei Läufen von `interface` und von `playground` zählte `measure.py` 0.95 bis 1.02 Prozessoren
als von anderen genutzt; beide Phasen wurden von 18:23 bis 18:27 erneut ausgeführt, mit derselben
Zählung, 0.96 bis 1.01, während die Liste der Prozesse keine andere Arbeit zeigte, sodass die
Zählung eine der Messung ist und nicht eines anderen Programms. Warum sie so zählt, wurde nicht
untersucht (`repeated/`). Der Druck von Ein- und Ausgabe, den der Kernel meldet, alle 30 s über den
ganzen Lauf gelesen, lag im Median bei 0.1 Prozent der letzten 10 s, beim p95 bei 43.5 Prozent und
höchstens bei 77.5 Prozent, in Momenten, in denen ein Lauf die Bibliothek las, die er aus dem
Seitencache entfernt hatte. Der niedrigste und der höchste Median und p95 von drei Läufen im
Wechsel, in Millisekunden; diese Zahlen stehen neben den obigen, die ebenfalls auf einer ruhigen
Maschine aufgenommen wurden.

| Messung | Messwerte | 0.1.37 Median | 0.1.37 p95 | 0.1.38 Median | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.329 bis 7.532 | 7.885 bis 11.029 | 7.033 bis 7.534 | 8.212 bis 10.548 |
| Erste Anfrage eines frischen Prozesses | 20 | 37.635 bis 37.808 | 50.510 bis 56.503 | 37.178 bis 44.109 | 51.383 bis 60.904 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.176 bis 0.187 | 0.232 bis 0.245 | 0.170 bis 0.198 | 0.220 bis 0.254 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.171 bis 6.256 | 7.843 bis 9.345 | 6.227 bis 6.358 | 9.396 bis 9.657 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.803 bis 7.954 | 9.885 bis 11.166 | 7.964 bis 7.976 | 11.416 bis 11.576 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.446 bis 10.585 | 11.508 bis 14.637 | 10.412 bis 10.612 | 11.478 bis 14.798 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.674 bis 35.928 | 45.602 bis 47.815 | 35.700 bis 35.996 | 46.077 bis 48.457 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.748 bis 25.040 | 33.849 bis 34.213 | 24.873 bis 25.100 | 32.985 bis 35.054 |
| Anfrage fib(27), interpretiert | 30 | 30.852 bis 33.396 | 32.373 bis 38.930 | 31.188 bis 31.475 | 32.391 bis 33.357 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 479.547 bis 510.676 | 488.802 bis 532.450 | 478.779 bis 479.909 | 486.494 bis 495.580 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 77.940 bis 78.142 | 78.890 bis 79.084 | 78.014 bis 78.185 | 78.903 bis 79.126 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.433 bis 0.439 | 0.756 bis 0.781 | 0.408 bis 0.435 | 0.616 bis 0.754 |

- **Die Mediane von elf Zeilen überlappen mit denen von 0.1.37.** Die Anfrage nach einer Änderung
  von 59 Zeilen liegt mit 0.1.38 höher, 7.964 bis 7.976 ms neben 7.803 bis 7.954 ms; in der Messung
  am Morgen überlappten beide, 7.867 bis 7.975 ms neben 7.880 bis 7.996 ms, sodass beide zusammen
  keinen Unterschied der Programme zeigen. fib(27), das am Morgen mit 0.1.38 niedriger lag,
  überlappt hier.
- **Von den elf Beispielprogrammen liegen zwei außerhalb,** beide mit 0.1.38 höher:
  `abstractions.rs` mit 0.380 bis 0.384 ms neben 0.373 bis 0.379 ms, mit denselben Schritten, und
  `system.rs` mit 0.488 bis 0.524 ms neben 0.476 bis 0.485 ms, dessen Schritte von Lauf zu Lauf
  abweichen. Am Morgen lag keines außerhalb (M5 der Bestandsaufnahme).
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.12 bis 14.63 s mit 0.1.38 und 14.37
  bis 14.56 s mit 0.1.37, je drei Starts im Wechsel.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.3 bis 35.5 ms
  mit einem Client und 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine, und 98.4
  bis 101.7 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines Clients
  hält der Analyseprozess 62.6 bis 63.6 MiB anonymen Speicher.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 131.3 MiB mit 0.1.38
  und 130.7 MiB mit 0.1.37.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.38 und 20,000 mit 0.1.37: Nach 20,000 halten die Analyseprozesse 345.5 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.37 303.8 MiB hält, und 358.4 MiB nach 100,000, wo 0.1.37 am 2026-12-24 383.2 MiB hielt. Der
  anonyme Speicher eines Analyseprozesses bewegt sich in Stufen von etwa 19 MiB, die meisten
  Ablesungen nahe 53, 73 und 92 MiB und einzelne zwischen zwei Stufen: Nach 20,000 standen die vier von 0.1.37 bei 73.2, 72.8, 59.8 und 72.4 MiB und die vier von
  0.1.38 bei 72.8, 83.2, 73.9 und 92.1 MiB, einer davon ab der ersten Ablesung bei 91.8 MiB; nach
  100,000 standen die von 0.1.38 bei 73.2, 92.5, 74.1 und 92.5 MiB. Je ein Lauf zeigt nicht, ob
  0.1.38 eine Stufe früher erreicht: Mit 0.1.37 standen am 2026-12-24 nach 100,000 drei von vier auf
  der höchsten Stufe (M1 der Bestandsaufnahme).
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 20.8 bis 20.9 ms, wo 0.1.37 am 2026-12-24 22.0 bis 22.2 ms brauchte; beide Prozesse
  einer Sitzung halten 147.6 bis 163.1 MiB nach 200 Speichervorgängen. Erneut ausgeführt: 20.8 bis
  20.9 ms und 148.0 bis 162.3 MiB.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 422
  bis 450 ms vor, spätere Starts in 124 bis 125 ms, wo 0.1.37 123 bis 124 ms brauchte; die Anfrage
  nach einer Änderung der Seite dauert im Median 6.87 bis 6.93 ms, nach einer Änderung von
  `Cargo.toml` 131.0 bis 132.1 ms, wo 0.1.37 132.1 bis 133.2 ms brauchte.

## 0.1.37

Gemessen am 2026-12-24 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.36. Was sich auf dem Weg einer Anfrage geändert hat: Eine Anfrage nach einer Änderung des
Manifests oder einer Konfiguration von cargo fragt `cargo config get --show-origin` einmal mehr und
schreibt den Schnappschuss; eine Anfrage nach einer Änderung einer Seite tut das nicht. **Diese
Messung lief nicht auf einer ruhigen Maschine, und sie ist nicht die vollständige Messung der
Version.** Die tägliche Prüfung des Systems über seine Dateien (`aide`) lief und belastete die
Platte (der Druck von Ein- und Ausgabe, den der Kernel meldet, lag zum Schluss bei 58 bis 65
Prozent), und keine der 9 Wartezeiten auf eine Last unter 0.9 erreichte sie. Die Phasen `benchmarks`
und `crates` von `measure.py` liefen gegen 0.1.36, wie von crates.io installiert, von 05:54 bis
06:22, auf dem Release-Build von `3760904c`, dessen Programm das des Tags ist
(`research/2026-12-24-0.1.37/measurement/`). Die beiden Programme liefen im Wechsel, sodass die
Platte auf beiden gleich lastete: **Die Mediane lassen sich vergleichen, die p95 und die höchsten
Werte nicht.** Während des ersten Laufs des älteren Programms liefen einige Minuten lang die Tests
eines anderen Zweigs auf derselben Maschine; andere Prozesse nutzten in diesem Lauf 0.16
Prozessoren. Die vollständige Messung, am selben Abend ohne `aide` aufgenommen, ist der letzte Teil
dieses Abschnitts.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,951,976 Bytes, der Build des Commits `3760904c` |
| Verglichen mit | `rusterpret` 0.1.36, wie es von crates.io installiert wird, 2,875,848 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | keine der 9 Wartezeiten auf eine Last unter 0.9 erreichte sie, die Last lag bei 1.29 bis 1.87, als ein Lauf begann; andere Prozesse nutzten während eines Laufs 0.05 bis 0.23 Prozessoren; kein Lauf wurde wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

### Anfragen in 0.1.37

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.36 Median | 0.1.36 p95 | 0.1.37 Median | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.554 bis 7.817 | 8.394 bis 10.052 | 7.212 bis 7.435 | 7.981 bis 11.035 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.120 bis 45.146 | 48.248 bis 60.048 | 36.451 bis 44.995 | 49.482 bis 60.851 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.168 bis 0.199 | 0.199 bis 0.243 | 0.149 bis 0.164 | 0.183 bis 0.228 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.181 bis 6.259 | 8.504 bis 9.287 | 6.177 bis 6.280 | 8.741 bis 9.406 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.812 bis 7.928 | 8.576 bis 10.919 | 7.821 bis 8.056 | 8.799 bis 9.943 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.492 bis 10.553 | 14.803 bis 16.040 | 10.336 bis 10.534 | 13.489 bis 15.456 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.599 bis 36.169 | 44.948 bis 55.345 | 35.384 bis 36.098 | 47.123 bis 49.515 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.602 bis 24.823 | 33.863 bis 35.314 | 24.665 bis 24.767 | 32.685 bis 35.317 |
| Anfrage fib(27), interpretiert | 30 | 31.471 bis 31.710 | 32.802 bis 34.769 | 30.843 bis 31.467 | 32.255 bis 32.595 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 481.791 bis 488.226 | 491.775 bis 496.542 | 471.717 bis 484.402 | 485.967 bis 491.291 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 122.540 bis 177.658 | 144.855 bis 268.522 | 122.607 bis 166.506 | 135.039 bis 211.573 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.409 bis 0.427 | 0.689 bis 0.718 | 0.409 bis 0.440 | 0.681 bis 0.803 |

- **Die Mediane von neun Zeilen überlappen mit denen von 0.1.36, und drei liegen mit 0.1.37
  niedriger:** der Prozessstart, 7.212 bis 7.435 ms neben 7.554 bis 7.817 ms, die Anfrage auf eine
  wiederverwendete Version, 0.149 bis 0.164 ms neben 0.168 bis 0.199 ms, und fib(27), 30.843 bis
  31.467 ms neben 31.471 bis 31.710 ms. Keine Zeile liegt höher. Anfragen, die nur interpretieren,
  verschieben sich zwischen Builds um einige Prozent (M5 der Bestandsaufnahme), deshalb ist das kein
  Gewinn von 0.1.37.
- **Die Platte zeigt sich in beiden Programmen gleich:** Das Formular, das einen Vorgang speichert,
  braucht 122.540 bis 177.658 ms und 122.607 bis 166.506 ms im Median, wo es auf der ruhigen
  Maschine 77 bis 78 ms brauchte.
- **Von den elf Beispielprogrammen liegen zwei außerhalb,** mit denselben Schritten:
  `abstractions.rs` liegt mit 0.1.37 höher, 0.381 bis 0.409 ms neben 0.375 bis 0.379 ms, und
  `math.rs` niedriger, 3.103 bis 3.183 ms neben 3.192 bis 3.224 ms. Natives fib(27) im Prozess des
  Tests, der keinen Code von Rusterpret ausführt, liegt ebenfalls höher, 0.547 bis 0.552 ms neben
  0.521 bis 0.545 ms.
- **Die Binärdatei ist 76,128 Bytes größer** als die von 0.1.36; eine Ursache wird nicht behauptet.

### Eine Seite eines Projekts in 0.1.37

- **Die Phase `crates`, drei Läufe des neuen Programms:** Die Anfrage nach einer Änderung von
  `Cargo.toml` dauert 134.74 bis 135.34 ms im Median, wo 0.1.36 auf der ruhigen Maschine 120.4 bis
  121.7 ms brauchte; das ist der Preis des Schnappschusses, ein Aufruf von cargo mehr. Spätere
  Starts bereiten die Abhängigkeiten in 129 bis 200 ms vor (in zwei Läufen 129 ms, in einem 200 ms),
  die Anfrage nach einer Änderung der Seite dauert 6.85 bis 7.04 ms, eine unveränderte Anfrage 0.42
  bis 0.50 ms.
- **Unterwegs, vor jedem Release,** fand die Messung, dass der erste Bau des Schnappschusses bei
  jeder Änderung von `Cargo.toml` den Analyseprozess neu startete, 170 ms statt 120 ms; Ursache und
  Korrektur stehen unter 0.1.37 im Changelog und in
  `research/2026-12-24-snapshot/pwd-and-the-analysis.md`.

### Die vollständige Messung von 0.1.37, ergänzt am 2026-12-24

Gemessen im Fenster am Abend, von 20:55 bis 22:43, nachdem die tägliche Prüfung des Systems die
Platte vom Morgen bis in den Abend belastet hatte. Jede Phase von `measure.py` lief gegen 0.1.36,
wie von crates.io installiert, auf dem Release-Build von `3760904c`, dessen Programm das des Tags
ist, einer Binärdatei von 2,951,976 Bytes (`research/2026-12-24-0.1.37/measurement-full/`). 32 der
35 Wartezeiten auf eine Last unter 0.9 erreichten sie; die drei, die sie nicht erreichten, lagen vor
dem zweiten und dritten Lauf von `endurance` (Last 1.26 und 3.46) und vor dem ersten Lauf von
`interface` (Last 2.15), und andere Prozesse nutzten während eines Laufs 0.02 bis 0.40 Prozessoren.
Der Druck von Ein- und Ausgabe, den der Kernel meldet, alle 30 s über den ganzen Lauf gelesen, lag
im Median bei 2.8 Prozent der letzten 10 s, beim p95 bei 65 Prozent und höchstens bei 81.6 Prozent;
am höchsten war er fünf Minuten lang nach dem ersten Lauf von `endurance`, während der zweite
wartete. Der erste Durchgang endete um 21:14 in der Phase `written`: Der Analyseprozess eines
Servers von 0.1.37, der gerade mit KILL beendet worden war, schrieb seinen Grundstock in den
Cache-Ordner, der gerade entfernt wurde. Die drei Läufe des Benchmarks aus diesem Durchgang wurden
behalten und die anderen Phasen erneut ausgeführt; die Ursache ist ein Befund für 0.1.38 (siehe den
Changelog). Der niedrigste und der höchste Median und p95 von drei Läufen im Wechsel, in
Millisekunden; diese Zahlen ersetzen die obigen, die unter der Last auf der Platte aufgenommen
wurden.

| Messung | Messwerte | 0.1.36 Median | 0.1.36 p95 | 0.1.37 Median | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.928 bis 7.174 | 8.019 bis 10.885 | 7.410 bis 7.529 | 10.661 bis 11.400 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.594 bis 38.299 | 47.690 bis 56.919 | 37.163 bis 48.687 | 54.498 bis 60.175 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.149 bis 0.192 | 0.188 bis 0.244 | 0.148 bis 0.179 | 0.193 bis 0.249 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.118 bis 6.216 | 6.807 bis 9.192 | 6.174 bis 6.353 | 6.711 bis 10.064 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.803 bis 7.942 | 8.471 bis 9.156 | 7.713 bis 7.969 | 8.237 bis 22.775 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.449 bis 10.528 | 11.339 bis 14.120 | 10.244 bis 10.587 | 14.156 bis 26.989 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.471 bis 35.738 | 45.541 bis 48.441 | 35.253 bis 35.651 | 46.940 bis 48.627 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.593 bis 24.770 | 33.307 bis 33.936 | 24.492 bis 24.638 | 33.110 bis 34.033 |
| Anfrage fib(27), interpretiert | 30 | 36.626 bis 37.695 | 37.548 bis 38.658 | 31.155 bis 31.647 | 32.896 bis 40.685 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 568.137 bis 580.722 | 574.692 bis 590.688 | 476.503 bis 484.981 | 486.623 bis 504.963 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.886 bis 78.123 | 78.884 bis 80.250 | 67.864 bis 78.121 | 78.920 bis 79.050 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.413 bis 0.436 | 0.747 bis 0.765 | 0.406 bis 0.438 | 0.678 bis 0.768 |

- **Die Mediane von neun Zeilen überlappen mit denen von 0.1.36.** Der Prozessstart liegt mit 0.1.37
  höher, 7.410 bis 7.529 ms neben 6.928 bis 7.174 ms; in der Messung am Morgen lag er niedriger,
  7.212 bis 7.435 ms neben 7.554 bis 7.817 ms, sodass beide zusammen keinen Unterschied der
  Programme zeigen.
- **fib(27) und die vom Schrittlimit gestoppte Anfrage liegen mit 0.1.37 niedriger,** 31.155 bis
  31.647 ms neben 36.626 bis 37.695 ms und 476.503 bis 484.981 ms neben 568.137 bis 580.722 ms. Das
  ist kein Gewinn von 0.1.37: Dasselbe installierte 0.1.36 brauchte am Morgen 31.471 bis 31.710 ms
  und 481.791 bis 488.226 ms, und sein Build des Tags 31.609 bis 32.701 ms und 477.603 bis 489.563
  ms am 2026-12-23. An diesem Abend waren alle drei Läufe des installierten 0.1.36 bei den Anfragen
  langsamer, die nur interpretieren; eine Ursache wird nicht behauptet.
- **Von den elf Beispielprogrammen liegen zwei außerhalb,** beide mit 0.1.37 niedriger und mit
  denselben Schritten: `doubled.rs` mit 0.148 bis 0.149 ms neben 0.160 bis 0.195 ms und `numbers.rs`
  mit 0.442 bis 0.449 ms neben 0.452 bis 0.490 ms (M5 der Bestandsaufnahme).
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.59 bis 15.02 s mit 0.1.37 und 14.31
  bis 15.22 s mit 0.1.36, je drei Starts im Wechsel.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.0 bis 35.5 ms
  mit einem Client und 35.6 bis 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 97.8 bis 99.9 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines
  Clients hält der Analyseprozess 62.6 bis 81.8 MiB anonymen Speicher; in einem der drei Läufe sind
  es etwa 20 MiB mehr als in den anderen (M1 der Bestandsaufnahme).
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 127.8 MiB mit 0.1.37
  und 131.7 MiB mit 0.1.36.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.37 und 20,000 mit 0.1.36: Nach 20,000 halten die Analyseprozesse 304.6 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.36 315.5 MiB hält, und 383.2 MiB nach 100,000, wo 0.1.36 339.5 MiB hielt, am 2026-12-23. In
  diesem Lauf hielten drei der vier Analyseprozesse von 0.1.37 am Ende etwa 20 MiB mehr als der
  vierte, der Sprung aus M1 der Bestandsaufnahme.
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 22.0 bis 22.2 ms, wo 0.1.36 20.9 bis 21.1 ms brauchte, am 2026-12-23; beide Prozesse
  einer Sitzung halten 148.1 bis 163.5 MiB nach 200 Speichervorgängen.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 386
  bis 430 ms vor, spätere Starts in 123 bis 124 ms, wo 0.1.36 111 bis 117 ms brauchte; die Anfrage
  nach einer Änderung der Seite dauert im Median 6.73 bis 6.97 ms, nach einer Änderung von
  `Cargo.toml` 132.1 bis 133.2 ms, wo 0.1.36 120.4 bis 121.7 ms brauchte: der Preis des
  Schnappschusses, wie am Morgen.

## 0.1.36

Gemessen am 2026-12-23 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.35. Was sich auf dem Weg einer Anfrage geändert hat: Nichts soll sich ändern; die Aufrufe von
cargo tragen mehr Überstimmungen und die geprüften Flags, die Regel der verborgenen Namen liest eine
Tabelle, und die Überlaufprüfungen der Standardbibliothek folgen der Seite. **Diese Messung lief
nicht auf einer ruhigen Maschine, und sie ist nicht die vollständige Messung der Version.** Die
tägliche Prüfung des Systems über seine Dateien (`aide`) lief seit 03:34 und belastete die Platte:
Der Druck von Ein- und Ausgabe, den der Kernel meldet (`/proc/pressure/io`), lag bei 33 bis 50
Prozent und zum Schluss bei 90 Prozent, und keine der 16 Wartezeiten auf eine Last unter 0.9
erreichte sie. Die Phasen `benchmarks`, `starts` und `crates` von `measure.py` liefen gegen 0.1.35,
wie von crates.io installiert, von 12:36 bis 13:15, auf dem Build von `bbd8773e`, dessen Programm
das des Tags ist (`research/2026-12-23-0.1.36/measurement/`). Die beiden Programme liefen im
Wechsel, sodass die Platte auf beiden gleich lastete: **Die Mediane lassen sich vergleichen, die p95
und die höchsten Werte nicht.** Die vollständige Messung, am selben Abend ohne `aide` aufgenommen,
ist der letzte Teil dieses Abschnitts.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,875,832 Bytes, der Build des Commits `bbd8773e` |
| Verglichen mit | `rusterpret` 0.1.35, wie es von crates.io installiert wird, 2,796,608 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | keine der 16 Wartezeiten auf eine Last unter 0.9 erreichte sie, die Last lag bei 1.55 bis 6.95, als ein Lauf begann; andere Prozesse nutzten während eines Laufs des Benchmarks 0.13 bis 0.90 Prozessoren und während eines von `crates` 0.70 bis 2.27; kein Lauf wurde wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

### Anfragen in 0.1.36

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.35 Median | 0.1.35 p95 | 0.1.36 Median | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.202 bis 7.444 | 7.980 bis 8.381 | 7.043 bis 7.573 | 8.112 bis 10.036 |
| Erste Anfrage eines frischen Prozesses | 20 | 37.002 bis 39.542 | 48.318 bis 52.061 | 35.817 bis 38.213 | 51.747 bis 61.092 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.147 bis 0.209 | 0.180 bis 0.253 | 0.148 bis 0.165 | 0.187 bis 0.226 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.282 bis 6.339 | 8.214 bis 9.060 | 6.003 bis 6.363 | 8.175 bis 10.012 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.941 bis 7.974 | 8.961 bis 11.712 | 7.938 bis 8.062 | 9.030 bis 34.231 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.484 bis 10.710 | 13.714 bis 14.785 | 9.962 bis 10.636 | 11.056 bis 44.530 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.897 bis 37.926 | 48.367 bis 116.833 | 35.075 bis 36.395 | 46.690 bis 51.749 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.704 bis 25.029 | 32.938 bis 34.573 | 24.229 bis 24.825 | 32.785 bis 34.680 |
| Anfrage fib(27), interpretiert | 30 | 31.690 bis 32.252 | 32.831 bis 34.761 | 31.920 bis 32.178 | 33.454 bis 34.775 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 485.179 bis 491.650 | 499.208 bis 503.501 | 490.350 bis 496.424 | 499.143 bis 505.397 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 144.611 bis 189.219 | 167.538 bis 884.718 | 144.717 bis 189.014 | 166.969 bis 244.713 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.426 bis 0.434 | 0.497 bis 0.565 | 0.425 bis 0.441 | 0.599 bis 0.748 |

- **Die Mediane jeder Zeile überlappen mit denen von 0.1.35.** Keine Zeile liegt mit 0.1.36 höher.
- **Die Platte zeigt sich in beiden Programmen gleich:** Das Formular, das einen Vorgang speichert,
  braucht 144.611 bis 189.219 ms und 144.717 bis 189.014 ms im Median, wo 0.1.34 und 0.1.33 auf der
  ruhigen Maschine 78 ms brauchten, und der p95 mehrerer Zeilen streut über ein Vielfaches ihres
  Medians.
- **Die elf Beispielprogramme** gehen mit beiden Programmen dieselben Schritte. Die Mediane von acht
  überlappen, und drei liegen mit 0.1.36 niedriger: `integers.rs` mit 8.508 bis 8.560 ms neben 8.611
  bis 8.937 ms, `collections.rs` mit 1.024 bis 1.029 ms neben 1.033 bis 1.075 ms und `details.rs`
  mit 0.809 bis 0.810 ms neben 0.824 bis 0.864 ms. Anfragen, die nur interpretieren, verschieben
  sich zwischen Builds um einige Prozent (M5 der Bestandsaufnahme), deshalb ist das kein Gewinn von
  0.1.36.
- **Der erste Start mit einem leeren Cache-Ordner** dauerte 15.12 bis 17.80 s mit 0.1.35 und 15.12
  bis 17.83 s mit 0.1.36, je drei Starts im Wechsel, 104,914,179 Bytes im Cache-Ordner.

### Eine Seite eines Projekts in 0.1.36

- **Die Phase `crates`, ein Lauf von dreien:** Die Anfrage nach einer Änderung der Seite dauert 7.15
  ms im Median, nach einer Änderung von `Cargo.toml` 120.20 ms; spätere Starts bereiten die
  Abhängigkeiten in 115 ms vor, eine unveränderte Anfrage dauert 0.48 ms. Andere Prozesse nutzten
  während dieses Laufs 0.83 Prozessoren. Die beiden anderen Läufe waren stärker gestört, mit 0.70
  und 2.27 Prozessoren, die andere nutzten, und späteren Starts von 336 ms und 1.5 s im Median, und
  werden nicht angeführt; alle drei liegen im Ordner der Messung.

### Die vollständige Messung von 0.1.36, ergänzt am 2026-12-23

Gemessen im Fenster am Abend, von 20:15 bis 21:56, auf der ruhigen Maschine: Die tägliche Prüfung
des Systems hatte um 16:54 geendet, alle 34 Wartezeiten auf eine Last unter 0.9 erreichten sie, die
längste nach 195 s, und andere Prozesse nutzten während eines Laufs 0.02 bis 0.06 Prozessoren. Jede
Phase von `measure.py` lief gegen 0.1.35, wie von crates.io installiert, auf dem Release-Build des
Tags `5621704`, einer Binärdatei von 2,875,832 Bytes
(`research/2026-12-23-0.1.36/measurement-full/`). Der niedrigste und der höchste Median und p95
von drei Läufen im Wechsel, in Millisekunden; diese Zahlen ersetzen die obigen, die unter der Last
auf der Platte aufgenommen wurden.

| Messung | Messwerte | 0.1.35 Median | 0.1.35 p95 | 0.1.36 Median | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.044 bis 7.331 | 8.138 bis 10.242 | 7.227 bis 7.709 | 7.833 bis 10.245 |
| Erste Anfrage eines frischen Prozesses | 20 | 37.063 bis 39.879 | 52.815 bis 61.550 | 37.534 bis 44.512 | 56.206 bis 60.976 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.170 bis 0.207 | 0.219 bis 0.274 | 0.165 bis 0.188 | 0.213 bis 0.244 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.289 bis 6.325 | 8.481 bis 9.364 | 6.114 bis 6.263 | 7.144 bis 9.476 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.975 bis 8.097 | 10.086 bis 11.552 | 7.920 bis 7.980 | 11.005 bis 11.623 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.448 bis 10.558 | 14.825 bis 15.614 | 10.408 bis 10.542 | 11.649 bis 15.565 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.400 bis 36.327 | 45.798 bis 51.973 | 35.667 bis 35.874 | 47.533 bis 48.794 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.829 bis 24.898 | 33.083 bis 33.597 | 24.790 bis 25.018 | 35.377 bis 37.553 |
| Anfrage fib(27), interpretiert | 30 | 31.476 bis 31.882 | 32.949 bis 40.521 | 31.609 bis 32.701 | 34.136 bis 39.423 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 487.992 bis 492.727 | 492.865 bis 509.213 | 477.603 bis 489.563 | 494.104 bis 510.528 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 68.292 bis 78.022 | 78.928 bis 107.185 | 77.415 bis 78.188 | 78.960 bis 111.942 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.428 bis 0.440 | 0.766 bis 0.799 | 0.418 bis 0.441 | 0.760 bis 0.765 |

- **Die Mediane jeder Zeile überlappen mit denen von 0.1.35 bis auf einen,** der mit 0.1.36
  niedriger liegt: die Anfrage nach einer Änderung von 7 Zeilen, 6.114 bis 6.263 ms neben 6.289 bis
  6.325 ms. Das Formular, das einen Vorgang speichert, ist mit 77.415 bis 78.188 ms wieder zurück.
- **Von den elf Beispielprogrammen liegen zwei außerhalb,** mit denselben Schritten:
  `collections.rs` liegt mit 0.1.36 höher, 1.062 bis 1.080 ms neben 1.034 bis 1.040 ms, und
  `waiting.rs` niedriger, 0.226 bis 0.236 ms neben 0.240 bis 0.275 ms. Anfragen, die nur
  interpretieren, verschieben sich zwischen Builds um einige Prozent (M5 der Bestandsaufnahme).
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.87 bis 14.91 s mit 0.1.36 und 14.87
  bis 15.00 s mit 0.1.35, je drei Starts im Wechsel.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.2 bis 35.4 ms
  mit einem Client und 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine, und 97.6
  bis 100.9 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines Clients
  hält der Analyseprozess 62.3 bis 63.5 MiB anonymen Speicher.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 133.9 MiB mit 0.1.36
  und 134.2 MiB mit 0.1.35.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.36 und 20,000 mit 0.1.35: Nach 20,000 halten die Analyseprozesse 317.7 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.35 319.3 MiB hält, und 339.5 MiB nach 100,000.
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 20.9 bis 21.1 ms; beide Prozesse einer Sitzung halten 147.4 bis 147.9 MiB nach 200
  Speichervorgängen.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 406
  bis 422 ms vor, spätere Starts in 111 bis 117 ms; die Anfrage nach einer Änderung der Seite dauert
  im Median 6.84 bis 6.91 ms, nach einer Änderung von `Cargo.toml` 120.4 bis 121.7 ms.

## 0.1.35

Gemessen am 2026-12-23 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.34. Was sich geändert hat: der Befehl `cache`, eine Sperre `in-use`, die jeder Server- und
Analyseprozess hält, eine Zeile über die Bibliotheken anderer Versionen nach der Adresse und eine
zweite Analyse, wenn die Bibliothek fehlt. **Das ist nicht die vollständige Messung der Version.**
Die tägliche Prüfung des Systems über seine Dateien (`aide`) lief ab 03:33 stundenlang mit Last auf
der Platte, deshalb liefen die Phasen von `measure.py` nicht auf dem Code des Tags. Was hier steht,
wie der Koordinator entschieden hat:

- die Phase `benchmarks` und `crates` von `measure.py` gegen 0.1.34, wie von crates.io installiert,
  von 02:57 bis 03:23, vor `aide`, auf dem Build von `6dbfb71`; der Weg einer Anfrage hat sich
  seitdem nicht geändert, der Start schon (`research/2026-12-23-0.1.35/measurement-6dbfb71/`);
- der Start, im Wechsel mit 0.1.34 auf dem Code des Tags gemessen, je 60 Starts, während `aide` lief
  (`research/2026-12-23-0.1.35/start/`).

Die vollständige Messung, am Abend desselben Tages aufgenommen, ist der letzte Teil dieses
Abschnitts.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo; Binärdatei von 2,795,872 Bytes auf dem Code des Tags |
| Verglichen mit | `rusterpret` 0.1.34, wie es von crates.io installiert wird, 2,718,136 Bytes |
| Last | in der Phase `benchmarks` erreichten alle 17 Wartezeiten auf eine Last unter 0.9 sie, andere Prozesse nutzten während eines Laufs 0.10 bis 0.12 Prozessoren; die Starts im Wechsel liefen bei einer Last von 2.3 bis 2.4, während `aide` lief, für beide Programme gleich |

### Anfragen in 0.1.35

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, auf `6dbfb71`; der
niedrigste und der höchste Median und p95 der drei Läufe, in Millisekunden. Die Zeile des Starts ist
hier ausgelassen, siehe unten.

| Messung | Messwerte | 0.1.34 Median | 0.1.34 p95 | 0.1.35 Median | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage eines frischen Prozesses | 20 | 35.317 bis 36.434 | 37.439 bis 53.234 | 35.808 bis 36.207 | 43.733 bis 50.666 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.167 bis 0.169 | 0.204 bis 0.241 | 0.148 bis 0.188 | 0.167 bis 0.224 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.183 bis 6.185 | 8.484 bis 9.045 | 6.153 bis 6.192 | 6.838 bis 8.687 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.787 bis 7.900 | 10.408 bis 10.742 | 7.806 bis 7.922 | 8.264 bis 10.991 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.413 bis 10.612 | 11.019 bis 14.625 | 10.596 bis 10.651 | 11.016 bis 14.749 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.316 bis 35.776 | 44.566 bis 49.141 | 35.805 bis 37.762 | 49.237 bis 50.450 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.507 bis 24.934 | 33.022 bis 34.286 | 24.543 bis 24.754 | 32.877 bis 34.390 |
| Anfrage fib(27), interpretiert | 30 | 31.895 bis 32.140 | 33.120 bis 33.788 | 31.094 bis 31.774 | 32.634 bis 42.595 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 469.032 bis 486.033 | 495.650 bis 502.575 | 477.896 bis 485.999 | 486.603 bis 497.005 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 77.869 bis 78.055 | 78.989 bis 79.093 | 77.629 bis 78.074 | 78.998 bis 79.034 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.436 bis 0.456 | 0.759 bis 0.778 | 0.407 bis 0.432 | 0.587 bis 0.766 |

- **Die Mediane überlappen mit 0.1.34 in jeder Zeile bis auf drei.** Höher mit 0.1.35 ist die
  Anfrage nach einer Änderung des Programms von 196 Zeilen: 35.805 bis 37.762 ms neben 35.316 bis
  35.776 ms, der niedrigste Median 0.03 ms über dem höchsten von 0.1.34, und ihr p95 mit 49.237 bis
  50.450 neben 44.566 bis 49.141 ms. Niedriger liegen fib(27), interpretiert, 31.094 bis 31.774
  neben 31.895 bis 32.140 ms, und das Formular für einen Vorgang, der schon gespeichert ist, 0.407
  bis 0.432 neben 0.436 bis 0.456 ms. Auf diesen Wegen hat sich nichts geändert; die Zeilen werden
  hier nicht weiter eingegrenzt.
- **Die elf Beispielprogramme** gehen dieselben Schritte, und jeder Median überlappt.
- **Die Phase `crates`:** Die Anfrage nach einer Änderung der Seite dauert 6.86 bis 6.97 ms im
  Median, nach einer Änderung von `Cargo.toml` 115.5 bis 116.9 ms, eine unveränderte Anfrage 0.43
  bis 0.51 ms.

### Der Start in 0.1.35

Die Zeit vom Start des Prozesses, bis die Adresse ausgegeben ist, 60 Starts jedes Programms im
Wechsel auf derselben Seite, in Millisekunden, auf dem Code des Tags:

| Cache-Ordner | 0.1.34 Median / p95 / niedrigster | 0.1.35 Median / p95 / niedrigster |
| --- | --- | --- |
| benutzt: diese Version und 0.1.34 mit den Abhängigkeiten vieler Projekte | 7.59 / 8.30 / 6.23 | 7.61 / 8.39 / 6.48 |
| ein Ordner einer anderen Version | 7.63 / 8.27 / 6.41 | 7.61 / 8.17 / 6.76 |
| jede Version allein | 7.49 / 8.22 / 6.87 | 7.51 / 8.25 / 6.87 |

- **Der Start ist so schnell wie mit 0.1.34.** Mit der Zeile über andere Versionen vor der Adresse
  war er es nicht: 8.68 / 9.20 / 7.77 ms im benutzten Cache-Ordner und 8.04 / 8.59 / 7.23 ms allein,
  und mit den ganzen Ordnern anderer Versionen zusammengezählt 1,002 bis 1,005 ms in der Phase
  `benchmarks`. Der Port ist in jedem Fall gleich früh offen, 7.54 bis 7.64 ms im Median.

### Die vollständige Messung von 0.1.35, ergänzt am 2026-12-23

Gemessen im Fenster am Abend des 2026-12-23, von 21:57 bis 23:52, auf der ruhigen Maschine, nach
der Messung von 0.1.36: Alle 36 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste
nach 110 s, und andere Prozesse nutzten während eines Laufs 0.02 bis 0.45 Prozessoren; ein Lauf von
`endurance` wurde deshalb wiederholt. Jede Phase von `measure.py` lief gegen 0.1.34, wie von
crates.io installiert, auf dem Release-Build des Codes des Tags, einer Binärdatei von 2,795,872
Bytes (`research/2026-12-23-0.1.35/measurement-full/`). Der erste Durchgang endete in der Phase
`older_written`, als der Analyseprozess von 0.1.34 einen Ordner in den Cache-Ordner legte, der
gerade entfernt wurde, was 0.1.35 nicht mehr tut; seine drei Läufe des Benchmarks und von
`written` wurden behalten und die übrigen Phasen erneut ausgeführt. Der niedrigste und der höchste
Median und p95 von drei Läufen im Wechsel, in Millisekunden.

| Messung | Messwerte | 0.1.34 Median | 0.1.34 p95 | 0.1.35 Median | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.057 bis 7.277 | 8.249 bis 10.807 | 7.061 bis 7.172 | 8.096 bis 10.197 |
| Erste Anfrage eines frischen Prozesses | 20 | 35.558 bis 36.049 | 47.246 bis 48.381 | 35.965 bis 43.713 | 49.696 bis 58.220 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.150 bis 0.198 | 0.196 bis 0.233 | 0.168 bis 0.200 | 0.224 bis 0.246 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.205 bis 6.266 | 8.824 bis 9.521 | 6.145 bis 6.283 | 6.682 bis 8.773 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.791 bis 7.998 | 9.936 bis 11.646 | 7.785 bis 7.955 | 8.665 bis 10.726 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.299 bis 10.606 | 11.571 bis 15.582 | 10.260 bis 10.438 | 10.986 bis 12.047 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.338 bis 35.862 | 43.377 bis 48.786 | 35.520 bis 35.708 | 45.043 bis 48.296 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.635 bis 24.770 | 33.181 bis 33.791 | 24.739 bis 24.909 | 33.610 bis 33.969 |
| Anfrage fib(27), interpretiert | 30 | 31.370 bis 32.299 | 32.837 bis 39.577 | 30.454 bis 31.091 | 31.465 bis 32.505 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 485.772 bis 490.188 | 491.559 bis 503.514 | 466.326 bis 474.515 | 478.916 bis 482.372 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.625 bis 78.070 | 78.890 bis 78.958 | 67.818 bis 78.058 | 78.942 bis 79.025 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.408 bis 0.440 | 0.557 bis 0.765 | 0.399 bis 0.436 | 0.713 bis 0.771 |

- **Die Mediane jeder Zeile überlappen mit denen von 0.1.34 bis auf zwei,** beide mit 0.1.35
  niedriger: fib(27) mit 30.454 bis 31.091 ms neben 31.370 bis 32.299 ms und die Anfrage, vom
  Schrittlimit gestoppt, mit 466.326 bis 474.515 ms neben 485.772 bis 490.188 ms. Die Anfrage nach
  einer Änderung von 196 Zeilen, die in der Messung vor dem Tag höher lag, überlappt: 35.520 bis
  35.708 ms neben 35.338 bis 35.862 ms.
- **Von den elf Beispielprogrammen liegen zwei außerhalb,** beide mit 0.1.35 niedriger und mit
  denselben Schritten: `numbers.rs` mit 0.441 bis 0.449 ms neben 0.451 bis 0.459 ms und
  `collections.rs` mit 0.998 bis 1.006 ms neben 1.030 bis 1.064 ms (M5 der Bestandsaufnahme).
- **Der erste Start mit einem leeren Cache-Ordner** dauert 14.58 bis 14.95 s mit 0.1.35 und 14.50
  bis 14.74 s mit 0.1.34, je drei Starts im Wechsel.
- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.3 bis 35.6 ms
  mit einem Client und 35.6 bis 35.7 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 98.0 bis 101.3 ms, während jeder Prozessor beschäftigt ist.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 136.0 MiB mit 0.1.35
  und 134.3 MiB mit 0.1.34.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.35 und 20,000 mit 0.1.34: Nach 20,000 halten die Analyseprozesse 327.5 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.34 317.1 MiB hält, und 361.8 MiB nach 100,000. In diesem Lauf hielten zwei der vier
  Analyseprozesse von 0.1.35 etwa 20 MiB mehr als die anderen; im Lauf von 0.1.36 tat das einer,
  nach 88,000 Vorbereitungen (M1 der Bestandsaufnahme).
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 20.8 bis 21.0 ms.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 411
  bis 451 ms vor, spätere Starts in 109 bis 110 ms; die Anfrage nach einer Änderung der Seite dauert
  im Median 6.80 bis 6.96 ms, nach einer Änderung von `Cargo.toml` 116.2 bis 117.0 ms.

## 0.1.34

Gemessen am 2026-12-22 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.33. Was sich geändert hat: Hinter der Schnittstelle bildet die Sitzung einer Seite
`/<placeholder>` auf `<placeholder>` ab, und ein Argument, das kein UTF-8 ist, wird beim Start
abgelehnt; keines von beiden läuft ohne die Schnittstelle auf dem Weg einer Anfrage. Die Phasen
`benchmarks` und `crates` von `measure.py` liefen gegen 0.1.33, wie von crates.io installiert, von
23:02 bis 23:19, auf dem Build von `5571a8c`, dessen Programm das des Kandidaten ist. Zwei Programme
lagen außerhalb; drei Programme und dann sechs, alle gleich gebaut, wurden danach im Wechsel
verglichen (`research/2026-12-22-0.1.34/three-arms/`).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,717,992 Bytes, der Build des Commits `5571a8c` |
| Verglichen mit | `rusterpret` 0.1.33, wie es von crates.io installiert wird, 2,713,144 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 9 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 75 s; andere Prozesse nutzten während eines Laufs des Benchmarks 0.10 bis 0.12 Prozessoren und während eines von `crates` 0.01 bis 0.03, und kein Lauf wurde wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

### Anfragen in 0.1.34

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.33 Median | 0.1.33 p95 | 0.1.34 Median | 0.1.34 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.964 bis 7.032 | 8.269 bis 10.328 | 6.989 bis 7.089 | 8.249 bis 10.111 |
| Erste Anfrage eines frischen Prozesses | 20 | 34.948 bis 36.442 | 51.165 bis 52.440 | 35.162 bis 36.531 | 48.529 bis 52.470 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.167 bis 0.184 | 0.219 bis 0.227 | 0.147 bis 0.167 | 0.189 bis 0.225 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.205 bis 6.310 | 7.075 bis 7.913 | 6.196 bis 6.218 | 6.802 bis 9.026 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.885 bis 8.011 | 8.862 bis 10.640 | 7.870 bis 8.004 | 10.676 bis 11.305 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.411 bis 10.445 | 11.435 bis 15.476 | 10.329 bis 10.463 | 11.123 bis 15.016 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.219 bis 35.470 | 44.595 bis 46.087 | 35.244 bis 35.757 | 40.631 bis 48.344 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.460 bis 24.876 | 33.341 bis 35.091 | 24.607 bis 24.947 | 28.556 bis 34.323 |
| Anfrage fib(27), interpretiert | 30 | 30.618 bis 30.803 | 31.885 bis 34.906 | 30.758 bis 32.084 | 32.114 bis 36.194 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 470.065 bis 480.351 | 485.464 bis 506.744 | 475.533 bis 499.927 | 481.583 bis 511.830 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 77.321 bis 78.069 | 78.875 bis 79.026 | 77.950 bis 78.060 | 78.940 bis 79.205 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.410 bis 0.438 | 0.511 bis 0.771 | 0.417 bis 0.429 | 0.743 bis 0.761 |

- **Die Mediane jeder Zeile überlappen mit denen von 0.1.33,** und die Anfrage auf eine
  wiederverwendete Version ist mit 0.1.34 niedriger bis auf den Wert, den sie teilen: 0.147 bis
  0.167 ms neben 0.167 bis 0.184 ms. Ein p95 liegt außerhalb: die Anfrage nach einer Änderung von 59
  Zeilen, 10.676 bis 11.305 ms neben 8.862 bis 10.640 ms, bei gleichem Median.
- **Von den elf Beispielprogrammen liegen zwei außerhalb,** beide mit 0.1.34 höher: `collections.rs`
  mit 1.043 bis 1.052 ms neben 0.997 bis 1.027 ms und `integers.rs` mit 8.544 bis 9.272 ms neben
  8.425 bis 8.452 ms im Median. Die Schritte sind dieselben.
- **Das folgt dem Build, nicht dem Code.** Sechs gleich gebaute Programme, 300 unveränderte Anfragen
  je Seite und Programm, sechs Runden im Wechsel bei einer Last unter 0.9: `integers.rs` braucht
  8.429 bis 8.863 ms mit 0.1.33 wie installiert, 8.325 bis 9.113 ms mit 0.1.33 aus seinem Tag
  gebaut, 8.532 bis 9.122 ms mit dem Code von 0.1.33 und nur der Nummer 0.1.34, 8.620 bis 9.124 ms
  mit 0.1.34 ohne die Änderung der Argumente, 8.337 bis 8.437 ms mit 0.1.34 ohne die Änderung hinter
  der Schnittstelle und 8.515 bis 8.666 ms mit 0.1.34. Der Code von 0.1.33 unter einer anderen
  Nummer liegt dort, wo 0.1.34 liegt, und 0.1.34 ohne seine Änderung hinter der Schnittstelle liegt
  dort, wo 0.1.33 aus seinem Tag gebaut beginnt. Das ist der offene Punkt M5 der Bestandsaufnahme:
  Anfragen, die nur interpretieren, verschieben sich zwischen Builds um einige Prozent.

### Eine Seite eines Projekts in 0.1.34

- **Die Phase `crates`, drei Läufe:** Die Anfrage nach einer Änderung der Seite dauert 6.89 bis 6.99
  ms im Median, nach einer Änderung von `Cargo.toml` 115.8 bis 117.8 ms; spätere Starts bereiten die
  Abhängigkeiten in 109 bis 119 ms vor, eine unveränderte Anfrage dauert 0.43 bis 0.49 ms.

## 0.1.33

Gemessen am 2026-12-22 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.32. Was sich geändert hat: Eine Seite, die die Datei eines Ziels ihres Pakets ist, wird unter
dem Namen kompiliert, den cargo diesem Ziel gibt. Die Phasen `benchmarks` und `crates` von
`measure.py` liefen gegen 0.1.32, wie von crates.io installiert, von 20:36 bis 20:53, auf dem
Programm, das veröffentlicht wird; die anderen Phasen liefen nicht, weil sich nichts geändert hat,
was sie messen. Davor wurden die Kosten des Namens auf einer Seite eines Projekts im Wechsel mit
0.1.32 gemessen (`research/2026-12-22-0.1.33/cost/`).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,712,920 Bytes, der Build des Commits `8c51c10`, das Programm, das veröffentlicht wird |
| Verglichen mit | `rusterpret` 0.1.32, wie es von crates.io installiert wird, 2,694,128 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 9 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 130 s; andere Prozesse nutzten während eines behaltenen Laufs 0.03 bis 0.05 Prozessoren, und kein Lauf wurde wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

### Anfragen in 0.1.33

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden. Diese Seiten sind einzelne Dateien und behalten den Namen `rusterpret_source`.

| Messung | Messwerte | 0.1.32 Median | 0.1.32 p95 | 0.1.33 Median | 0.1.33 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.936 bis 7.001 | 8.088 bis 11.212 | 6.957 bis 7.705 | 7.672 bis 10.816 |
| Erste Anfrage eines frischen Prozesses | 20 | 34.807 bis 37.783 | 48.995 bis 51.218 | 35.024 bis 36.822 | 48.317 bis 53.183 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.164 bis 0.206 | 0.228 bis 0.246 | 0.161 bis 0.203 | 0.224 bis 0.234 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.194 bis 6.257 | 7.999 bis 9.430 | 6.160 bis 6.319 | 8.585 bis 8.933 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.915 bis 8.064 | 9.574 bis 11.746 | 7.949 bis 8.044 | 9.071 bis 11.170 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.455 bis 10.575 | 11.397 bis 14.329 | 10.461 bis 10.616 | 12.310 bis 15.621 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.547 bis 35.754 | 44.571 bis 47.546 | 35.334 bis 35.797 | 44.283 bis 45.227 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.892 bis 25.008 | 34.189 bis 35.367 | 24.890 bis 25.070 | 33.218 bis 34.461 |
| Anfrage fib(27), interpretiert | 30 | 31.060 bis 33.169 | 32.533 bis 34.644 | 31.532 bis 31.918 | 32.353 bis 33.194 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 476.036 bis 501.862 | 489.463 bis 511.486 | 482.320 bis 490.384 | 489.696 bis 495.885 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.744 bis 78.030 | 78.995 bis 79.045 | 67.700 bis 77.731 | 79.007 bis 79.081 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.412 bis 0.434 | 0.701 bis 0.762 | 0.404 bis 0.436 | 0.568 bis 0.766 |

- **Jede Zeile überlappt mit 0.1.32.** Die elf Beispielprogramme brauchen bei beiden dieselbe Zahl
  von Schritten, außer `system.rs`, dessen Zahl bei beiden von Lauf zu Lauf schwankt.

### Eine Seite eines Projekts mit eigenem Namen in 0.1.33

- **Die Phase `crates`, drei Läufe,** ein Projekt mit `strsim`, dessen Seite seine Bibliothek ist
  und seit dieser Version den Namen `crate_page` hat: Die Anfrage nach einer Änderung der Seite
  dauert 6.92 bis 7.01 ms im Median, nach einer Änderung von `Cargo.toml` 116.3 bis 117.7 ms;
  spätere Starts bereiten die Abhängigkeiten in 109 ms vor.
- **Die Kosten des Namens,** eine Seite eines Projekts mit generischen Typen der Bibliothek, drei
  Programme im Wechsel, sechs Runden, die Ordner der Seiten rotierten zwischen ihnen: 0.1.32, wie
  installiert, 0.1.32, auf dieser Maschine aus seinem Tag gebaut, und 0.1.33. Die Anfrage nach einer
  Änderung dauert 24.812 bis 25.510 ms, 24.660 bis 25.827 ms und 24.645 bis 26.068 ms im Median, die
  überlappen. Die erste Anfrage nach einem Start dauert 59.189 bis 61.587 ms, 58.173 bis 61.699 ms
  und 62.751 bis 63.607 ms: 2 bis 4 ms mehr, einmal, weil 104 statt 61 Funktionen der Bibliothek
  übersetzt werden. Zwei frühere Läufe mit einem eigenen Ordner für jedes Programm ergaben für die
  Änderung mit 0.1.33 erst 1.5 ms weniger und dann 1.2 ms mehr; das folgte dem Ordner.

## 0.1.32

Gemessen am 2026-12-22 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.31. Was sich geändert hat: wie ein Start und eine Anfrage auf die Vorbereitung der
Standardbibliothek warten; eine Anfrage an einen Server, dessen Bibliothek vorbereitet ist, führt
denselben Code aus, bis auf einen weiteren Blick auf den Zustand der Bibliothek. Die Phasen
`benchmarks`, `starts` und `pause` von `measure.py` liefen gegen 0.1.31, wie von crates.io
installiert, von 16:54 bis 17:17, auf dem Programm, das veröffentlicht wird; die anderen Phasen
liefen nicht, weil sich nichts geändert hat, was sie messen. Danach wurden ein Kaltstart und die
erste Anfrage im Wechsel mit 0.1.31 gemessen, und die erste Anfrage nach einem Start ohne die
Bibliothek (`research/2026-12-22-0.1.32/`).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,694,152 Bytes, der Build des Commits `d2a08c3`, das Programm, das veröffentlicht wird |
| Verglichen mit | `rusterpret` 0.1.31, wie es von crates.io installiert wird, 2,684,312 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 14 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 75 s; andere Prozesse nutzten während eines behaltenen Laufs 0.11 bis 0.19 Prozessoren (ein Lauf, der 1.44 sah, wurde wiederholt) |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Ein erster Lauf dieser Phasen ab 16:14 wurde verworfen: Die Prüfung hat während dieses Laufs auf der
Maschine gebaut und getestet.

### Anfragen in 0.1.32

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.31 Median | 0.1.31 p95 | 0.1.32 Median | 0.1.32 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.066 bis 7.523 | 7.541 bis 10.254 | 6.933 bis 7.046 | 7.868 bis 8.059 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.085 bis 48.341 | 50.483 bis 59.702 | 34.479 bis 40.201 | 44.145 bis 51.458 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.169 bis 0.205 | 0.237 bis 0.257 | 0.189 bis 0.207 | 0.244 bis 0.255 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.154 bis 6.252 | 8.403 bis 9.638 | 6.192 bis 6.276 | 8.466 bis 9.327 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.829 bis 7.954 | 8.736 bis 10.011 | 7.840 bis 7.943 | 8.701 bis 9.038 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.299 bis 10.555 | 10.888 bis 13.461 | 10.506 bis 10.663 | 11.499 bis 12.322 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.271 bis 35.917 | 46.475 bis 49.359 | 35.940 bis 36.650 | 48.490 bis 49.994 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.822 bis 25.034 | 33.782 bis 35.144 | 24.504 bis 24.817 | 28.492 bis 35.079 |
| Anfrage fib(27), interpretiert | 30 | 30.900 bis 31.813 | 32.257 bis 33.051 | 30.687 bis 30.931 | 31.791 bis 41.035 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 473.261 bis 490.688 | 485.665 bis 500.624 | 470.691 bis 481.656 | 487.708 bis 491.964 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.111 bis 77.522 | 79.033 bis 100.813 | 67.188 bis 68.250 | 78.952 bis 112.097 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.428 bis 0.444 | 0.730 bis 0.769 | 0.414 bis 0.437 | 0.500 bis 0.765 |

- **Jede Zeile überlappt oder liegt mit 0.1.32 tiefer, bis auf eine:** Die Anfrage nach einer
  Änderung von 196 Zeilen lag 0.02 bis 1.38 ms höher, 35.940 bis 36.650 ms neben 35.271 bis 35.917
  ms. Noch einmal angesehen, drei Programme im Wechsel allein auf dieser Zeile, fünf Runden zu je
  300 Änderungen, die Reihenfolge in jeder Runde gewechselt
  (`research/2026-12-22-0.1.32/three-arms/`): 0.1.31, wie installiert, 0.1.31, auf dieser Maschine
  aus seinem Tag gebaut, und 0.1.32 ergaben Mediane von 32.860 bis 34.925 ms, 32.684 bis 34.450 ms
  und 32.552 bis 34.239 ms. Sie überlappen; es ist die Streuung zwischen den Läufen.
- Die elf Beispielprogramme brauchen bei beiden dieselbe Zahl von Schritten, außer `system.rs`,
  dessen Zahl bei beiden von Lauf zu Lauf schwankt.

### Starts in 0.1.32

- **Der erste Start mit einem leeren Cache-Ordner,** mit der Vorbereitung der Standardbibliothek,
  dauerte 14.58 bis 14.95 s mit 0.1.32 und 14.32 bis 14.81 s mit 0.1.31 in der Phase `starts`, und
  14.736 bis 14.785 s neben 14.923 bis 15.054 s, als er danach im Wechsel gemessen wurde
  (`research/2026-12-22-0.1.32/cold/`). Die erste Anfrage danach dauerte 116.9 bis 124.4 ms mit
  0.1.32 und 117.2 bis 121.1 ms mit 0.1.31. Der Start vor der Adresse ist in beiden derselbe Code.
- **Eine Anfrage, die die Bibliothek nach einem Start ohne sie vorbereitet,** neu in 0.1.32: Ein
  Start, der die Sperre länger als `--cargo-limit 30` von einem anderen Prozess gehalten findet,
  bindet seinen Port nach 30.011 bis 30.049 s; sobald die Sperre zurückgegeben ist, startet die
  erste Anfrage die Vorbereitung im Hintergrund und bekommt ihre Antwort nach 14.807 bis 15.124 s,
  der Zeit einer Vorbereitung, und die nächste Anfrage nach 0.454 bis 0.505 ms. Drei einzelne Läufe.
- **Die Pause vor der ersten Anfrage** ist wie mit 0.1.31: 34.6 ms im Median ohne Pause und 25.2 bis
  25.5 ms nach 0.2 bis 1 Sekunde, neben 35.4 und 25.3 bis 26.0 ms.

## 0.1.31

Gemessen am 2026-12-22 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.30. Was sich geändert hat: Hinter der Schnittstelle wird kein Text einer Antwort mehr durchsucht
und ersetzt; keine Zeile des Interpreters und der Vorbereitung einer Seite hat sich geändert. Jede
Phase von `measure.py` lief, gegen 0.1.30, wie von crates.io installiert, von 12:44 bis 14:27;
`install` lief nicht, weil sich weder der Installer noch die Toolchain geändert hat.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,684,368 Bytes, der Build des Commits `bdb1562`, das Programm, das veröffentlicht wird |
| Verglichen mit | `rusterpret` 0.1.30, wie es von crates.io installiert wird, 2,686,800 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 35 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 130 s; andere Prozesse nutzten während eines behaltenen Laufs 0.07 bis 0.20 Prozessoren (drei Läufe wurden wiederholt) |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Die Phasen liefen auf einem eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie
liefen, hat der Entwickler nichts gebaut und nichts getestet. Die Rohausgabe und der Bericht liegen
in `research/2026-12-22-0.1.31/measurement/`.

### Anfragen in 0.1.31

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.30 Median | 0.1.30 p95 | 0.1.31 Median | 0.1.31 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.764 bis 7.097 | 8.405 bis 10.537 | 7.118 bis 7.405 | 8.010 bis 11.079 |
| Erste Anfrage eines frischen Prozesses | 20 | 34.671 bis 37.335 | 41.169 bis 58.245 | 36.426 bis 42.127 | 50.427 bis 51.618 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.159 bis 0.197 | 0.189 bis 0.230 | 0.171 bis 0.207 | 0.219 bis 0.233 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.205 bis 6.283 | 8.456 bis 8.964 | 6.181 bis 6.295 | 8.761 bis 25.585 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.824 bis 8.057 | 11.215 bis 11.939 | 7.892 bis 7.958 | 9.014 bis 11.991 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.434 bis 10.583 | 14.819 bis 27.453 | 10.399 bis 10.595 | 12.804 bis 16.100 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.550 bis 36.546 | 45.105 bis 52.464 | 35.360 bis 36.137 | 46.021 bis 48.693 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.625 bis 24.824 | 33.432 bis 34.222 | 24.790 bis 25.086 | 32.784 bis 35.233 |
| Anfrage fib(27), interpretiert | 30 | 30.593 bis 31.087 | 32.379 bis 43.819 | 31.341 bis 31.717 | 32.417 bis 42.063 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 472.433 bis 474.635 | 478.384 bis 492.987 | 478.006 bis 485.586 | 490.520 bis 492.748 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.078 bis 67.362 | 78.308 bis 97.760 | 67.060 bis 67.549 | 78.810 bis 111.586 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.417 bis 0.432 | 0.489 bis 0.763 | 0.390 bis 0.425 | 0.511 bis 0.749 |

- **Die Anfrage nach einer Änderung ist so schnell wie mit 0.1.30:** Die Spannen der drei Läufe
  überlappen in allen fünf Zeilen einer Änderung. Die elf Beispielprogramme brauchen bei beiden
  dieselbe Zahl von Schritten, außer `system.rs`, dessen Zahl bei beiden von Lauf zu Lauf schwankt.
- **Drei Zeilen liegen mit 0.1.31 höher und außerhalb der Spannen:** der Start des Prozesses um 0.02
  bis 0.64 ms, fib(27) um 0.25 bis 1.12 ms und die vom Schrittlimit gestoppte Anfrage um 3 bis 13
  ms. 0.1.31 ändert keine Zeile, die ein Start oder der Interpreter ausführt. Noch einmal angesehen,
  drei Programme im Wechsel, sechs Runden, die Reihenfolge in jeder Runde gewechselt
  (`research/2026-12-22-0.1.31/three-arms/`): 0.1.30, wie installiert, 0.1.30, auf dieser Maschine
  aus seinem Tag gebaut, und 0.1.31. Die Mediane des Starts liegen bei 6.620 bis 7.258 ms, 6.619 bis
  7.281 ms und 6.636 bis 7.315 ms, die von fib(27) bei 30.578 bis 31.560 ms, 31.327 bis 32.088 ms
  und 31.139 bis 31.921 ms. Alle überlappen, und für fib(27) liegt 0.1.31 zwischen den beiden Builds
  von 0.1.30: Der Unterschied folgt dem Build des Programms, wie in den Messungen von 0.1.28 und
  0.1.29, nicht dem Code. Eine vom Schrittlimit gestoppte Anfrage, danach auf dieselbe Weise mit
  einer eigenen Seite ausgeführt, ergab Mediane von 423.000 bis 439.708 ms, 423.369 bis 437.587 ms
  und 429.373 bis 437.976 ms, die ebenfalls überlappen.
- In jedem Lauf beider Programme dauerte eine erste Anfrage eines frischen Prozesses etwa eine
  Sekunde (1,156 bis 1,200 ms mit 0.1.31), wie in den Versionen davor.
- Die neu geschriebene Bibliothek dauerte mit 0.1.31 14.21 bis 14.91 s und mit 0.1.30 14.58 bis
  14.77 s.

### Hinter der Schnittstelle, und eine richtige Vermutung neben einer falschen in 0.1.31

- **`interface`, drei Läufe:** Ein Schreiben und ein Lauf von 8 Zeilen über die HTTP-API dauern im
  Median 6.520 bis 6.575 ms, von 196 Zeilen 34.398 bis 34.538 ms (0.1.30 in seiner eigenen Messung:
  6.436 bis 6.657 ms und 33.322 bis 34.619 ms); eine unveränderte Seite von 8 Zeilen 0.416 bis 0.423
  ms. Die Suche jeder Antwort nach Pfaden ist weg und zeigt sich in keiner dieser Zahlen.
- **Die Zeit einer richtigen Vermutung neben einer falschen** (P9 der Bestandsaufnahme, noch nie
  gemessen; `research/2026-12-22-0.1.31/timing/`): über `evaluate` hinter der Schnittstelle, eine
  Seite mit dem vermuteten Pfad in einem `compile_error!` und eine Seite, die eine Datei damit
  nennt, für den Cache-Ordner, das Cargo-Home und die Toolchain, je 1,000 Paare im Wechsel auf einer
  ruhigen Maschine. Die Mediane liegen bei 4.689 bis 5.092 ms, und der Median der richtigen
  Vermutung unterscheidet sich von dem der falschen um -0.021 bis +0.013 ms, dreimal unter 0.005 ms,
  ohne Richtung: Fünf von sechs Differenzen sagen, die richtige Vermutung sei schneller, eine sagt
  langsamer. Ein erster Lauf von 300 Paaren unter Last ergab -0.024 bis +0.059 ms. Es zeigt sich
  kein Unterschied, den ein Programm in einigen tausend Anfragen lesen könnte; ein kleinerer ist
  damit nicht ausgeschlossen.

### Dauerlast, der Playground und ein Projekt mit einem Crate in 0.1.31

- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.2 bis 35.5 ms
  mit einem Client und 35.6 bis 35.8 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 97.9 bis 100.8 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines
  Clients hält der Analyseprozess 62.2 bis 63.5 MiB anonymen Speicher.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher, der Analyseprozess 134.6 MiB mit 0.1.31
  und 137.2 MiB mit 0.1.30.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.31 und 20,000 mit 0.1.30: Nach 20,000 halten die Analyseprozesse 311.3 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.30 337.6 MiB hält, und 343.5 MiB nach 100,000. Was die Prozesse seit 0.1.27 mehr halten,
  ist unverändert und nicht erklärt (M1 der Bestandsaufnahme).
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 21.7 bis 22.2 ms; beide Prozesse einer Sitzung halten nach der ersten Vorschau 130.5 bis
  130.6 MiB.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 381
  bis 417 ms vor, spätere Starts in 106 bis 110 ms; die Anfrage nach einer Änderung der Seite dauert
  im Median 6.85 bis 6.94 ms, nach einer Änderung von `Cargo.toml` 116.2 bis 116.6 ms.

## 0.1.30

Gemessen am 2026-12-22 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.29. Was sich geändert hat: Der Ort einer Nutzlast, die innerhalb eines Crates geworfen wird,
wird aus der Bibliothek gelesen, was dem Grundstock zwei Funktionen der Bibliothek hinzufügt, und
ein Item in `.ctors` oder `.dtors` wird abgelehnt. Jede Phase von `measure.py` lief, gegen 0.1.29,
wie von crates.io installiert, von 02:44 bis 04:26; `install` lief nicht, weil sich weder der
Installer noch die Toolchain geändert hat.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,687,080 Bytes, der Build des Commits `9a0ad0c`; das veröffentlichte Programm unterscheidet sich davon im Ort einer Nutzlast, die geworfen wird, wo der Aufrufer verfolgt wird, den keine gemessene Anfrage nimmt, und in einem Satz der Beschreibung des Ausgabeschemas, 2,686,760 Bytes |
| Verglichen mit | `rusterpret` 0.1.29, wie es von crates.io installiert wird, 2,682,048 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 35 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 145 s; andere Prozesse nutzten während eines behaltenen Laufs 0.02 bis 0.08 Prozessoren (ein Lauf, der 0.65 sah, wurde wiederholt) |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Die Phasen liefen auf einem eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie
liefen, hat der Entwickler nichts gebaut und nichts getestet. Die Rohausgabe und der Bericht liegen
in `research/2026-12-22-0.1.30/measurement/`.

### Anfragen in 0.1.30

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.29 Median | 0.1.29 p95 | 0.1.30 Median | 0.1.30 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.287 bis 7.571 | 8.120 bis 11.395 | 6.973 bis 7.587 | 8.173 bis 10.882 |
| Erste Anfrage eines frischen Prozesses | 20 | 35.516 bis 42.543 | 51.285 bis 57.866 | 35.068 bis 42.250 | 48.937 bis 50.911 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.145 bis 0.171 | 0.181 bis 0.227 | 0.147 bis 0.171 | 0.190 bis 0.220 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.187 bis 6.284 | 7.074 bis 8.829 | 6.151 bis 6.162 | 6.625 bis 8.792 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.944 bis 8.043 | 11.206 bis 11.706 | 7.881 bis 8.014 | 9.072 bis 11.433 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.332 bis 10.527 | 11.733 bis 13.676 | 10.407 bis 10.495 | 11.343 bis 14.744 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.294 bis 35.997 | 43.898 bis 48.903 | 35.295 bis 36.017 | 45.284 bis 48.325 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.789 bis 24.997 | 32.481 bis 33.119 | 24.587 bis 24.785 | 32.456 bis 33.759 |
| Anfrage fib(27), interpretiert | 30 | 31.585 bis 32.115 | 33.054 bis 33.608 | 31.843 bis 33.747 | 32.679 bis 51.376 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 479.079 bis 494.404 | 493.574 bis 500.550 | 487.900 bis 493.148 | 491.964 bis 499.315 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.075 bis 67.392 | 78.366 bis 104.258 | 67.038 bis 67.184 | 78.059 bis 78.598 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.409 bis 0.450 | 0.645 bis 0.749 | 0.410 bis 0.441 | 0.584 bis 0.784 |

- **Keine Anfrage ist langsamer als mit 0.1.29:** Die Spannen der drei Läufe überlappen in jeder
  Zeile außer zweien, der Anfrage nach einer Änderung von 7 Zeilen und an einem Modul, wo 0.1.30
  0.03 und 0.004 ms tiefer liegt. Die elf Beispielprogramme brauchen bei beiden dieselbe Zahl von
  Schritten, außer `system.rs`, dessen Zahl bei beiden von Lauf zu Lauf schwankt.
- In jedem Lauf beider Programme dauerte eine erste Anfrage eines frischen Prozesses etwa eine
  Sekunde (1,163 bis 1,204 ms mit 0.1.30), wie in den Versionen davor.
- Die neu geschriebene Bibliothek dauerte mit 0.1.30 14.64 bis 14.90 s und mit 0.1.29 14.47 bis
  14.79 s.

### Die Anfragen auf dem endgültigen Code von 0.1.30

Die Messung oben lief auf `9a0ad0c`, vor der Korrektur von F8, die zwei Stellen des Interpreters
geändert hat, die nur nach einem Panic laufen; ihre absoluten Zahlen bleiben die der Tabelle oben.
Die Phase `benchmarks` lief noch zweimal auf dem endgültigen Code (`2415a1f`, das Programm von
`dba962d`), im Wechsel mit 0.1.29, wie installiert, je drei Läufe
(`research/2026-12-22-0.1.30/measurement-final/`, `measurement-quiet/`):

- **Unter Last auf der Platte,** 08:26 bis 08:48, während die tägliche Prüfung des Systems (`aide`)
  die Platte las: Der Druck auf sie lag bei 30 bis 92 Prozent für mindestens einen Prozess (Median
  65), keine der sechs Wartezeiten auf eine Last unter 0.9 erreichte sie (1.00 bis 1.67), und andere
  Prozesse nutzten 0.08 bis 0.10 Prozessoren. Ihre Zeiten sind keine Zahlen für diese Tabelle. Die
  elf Beispielprogramme brauchen dieselbe Zahl von Schritten wie mit 0.1.29; dreizehn von vierzehn
  Zeilen überlappen oder liegen mit 0.1.30 tiefer, und die Anfrage nach einer Änderung von 59 Zeilen
  lag höher, 7.988 bis 8.028 ms im Median neben 7.826 bis 7.927 ms.
- **Auf einer ruhigen Maschine,** 10:22 bis 10:37, erreichten alle sechs Wartezeiten ihre Schwelle:
  Dieselbe Zeile lag 0.003 ms auseinander, 7.933 bis 8.051 ms neben 7.866 bis 7.930 ms; jede andere
  Zeile überlappt oder liegt mit 0.1.30 tiefer (fib(27) 31.375 bis 31.422 ms neben 32.068 bis 32.426
  ms). Im ersten ruhigen Lauf, auf `9a0ad0c`, lag diese Zeile umgekehrt, 7.881 bis 8.014 ms neben
  7.944 bis 8.043 ms.
- **Drei Programme im Wechsel nur auf dieser Zeile,** 10:38 bis 10:40: 0.1.29, wie installiert, der
  Build von `9a0ad0c` und der von `dba962d`, fünf Runden von je 300 Änderungen, die Reihenfolge in
  jeder Runde gewechselt, eine Seite als eine einzige Datei ausgeliefert, bei einer Last von 1.94
  bis 2.10, die größtenteils der Lauf selbst ist (`research/2026-12-22-0.1.30/three-arms/`). Die
  Mediane der Runden liegen bei 6.823 bis 6.945 ms, 6.856 bis 6.894 ms und 6.845 bis 6.968 ms und
  überlappen. Die Anfrage nach einer Änderung von 59 Zeilen ist so schnell wie mit 0.1.29; was die
  Läufe davor zeigten, ist die Streuung zwischen den Läufen, etwa 0.1 ms.

### Dauerlast, die Schnittstelle, der Playground und ein Projekt mit einem Crate in 0.1.30

- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.3 bis 35.7 ms
  mit einem Client und 35.6 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine, und
  97.9 bis 102.0 ms, während jeder Prozessor beschäftigt ist. Nach 5,001 Vorbereitungen eines
  Clients hält der Analyseprozess 62.3 bis 63.6 MiB anonymen Speicher.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende mit beiden Programmen 43.5 MiB anonymen Speicher. Der Analyseprozess hält in diesem Lauf
  140.5 MiB mit 0.1.30 und 170.9 MiB mit 0.1.29, wo 0.1.29 in seiner eigenen Messung 134.8 MiB
  hielt: Diese Zahl schwankt zwischen Läufen desselben Programms um mehr, als sich die beiden
  Programme unterscheiden.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.30 und 20,000 mit 0.1.29: Nach 20,000 halten die Analyseprozesse 339.5 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.29 308.3 MiB hält, und 361.6 MiB nach 100,000 (0.1.29 in seiner eigenen Messung: 335.9
  und 379.1 MiB). Zwei der vier Prozesse stehen bei etwa 93 MiB und zwei bei 74 MiB; was die
  Prozesse seit 0.1.27 mehr halten, ist unverändert und nicht erklärt (M1 der Bestandsaufnahme).
- **`interface`, drei Läufe:** Ein Schreiben und ein Lauf von 8 Zeilen über die HTTP-API dauern im
  Median 6.436 bis 6.657 ms, von 196 Zeilen 33.322 bis 34.619 ms; eine unveränderte Seite von 8
  Zeilen 0.422 bis 0.423 ms.
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 22.0 bis 22.3 ms; beide Prozesse einer Sitzung halten nach der ersten Vorschau 130.7
  bis 130.8 MiB.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 376
  bis 423 ms vor, spätere Starts in 107 bis 110 ms; die Anfrage nach einer Änderung der Seite dauert
  im Median 6.83 bis 6.88 ms, nach einer Änderung von `Cargo.toml` 115.3 bis 116.7 ms.

### Eine Hash-Tabelle wie im nativen Programm, gemessen und nicht übernommen

Die Standardbibliothek wird mit `--cfg miri` vorbereitet, unter dem `hashbrown` seine generische
Gruppe von 8 Bytes nimmt. Eine Variante, die `hashbrown` ohne diese Markierung vorbereitet
(`research/2026-12-22-0.1.30/hashbrown/`), ergibt die Tabelle des nativen Programms: Eine Menge von
1 bis 7 Elementen hat wie nativ eine Kapazität von 14, wo sie jetzt 7 hat, und eine Map mit einem
festen Hasher wird auch ab 100 Einträgen in der nativen Reihenfolge durchlaufen. Die Seite der
Variante, die eine `HashMap` und ein `HashSet` füllt, dauerte mit x = 1,000 17.9 ms mit der
Variante und 12.3 bis 12.6 ms ohne, 42 bis 45 Prozent mehr, weil die SSE2-Gruppe als
interpretierte Vektoroperationen läuft. Nicht übernommen: Rust verspricht keinen der beiden Werte.

## 0.1.29

Gemessen am 2026-12-21 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.28. Was sich geändert hat: Hinter der Schnittstelle verwendet die Analyse eine zweite
vorbereitete Bibliothek, deren Dateien die Toolchain beim Platzhalter nennen, und der Lader führt
diesen Platzhalter zu den Quellen der Bibliothek; ohne die Schnittstelle hat sich nichts geändert.
Jede Phase von `measure.py` lief, gegen 0.1.28, wie von crates.io installiert, von 18:56 bis 20:41;
`install` lief nicht, weil sich weder der Installer noch die Toolchain geändert hat. Davor wurden
die Kosten der zweiten Bibliothek und die Anfrage nach einem Speichern hinter der Schnittstelle im
Wechsel gemessen (`research/2026-12-21-0.1.29/arms/`).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,679,920 Bytes, der Build des Commits `388afb0` |
| Verglichen mit | `rusterpret` 0.1.28, wie es von crates.io installiert wird, 2,674,992 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 35 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 120 s; andere Prozesse nutzten während eines behaltenen Laufs 0.02 bis 0.13 Prozessoren (ein Lauf, der 0.87 sah, wurde wiederholt) |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Die Phasen liefen auf einem eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie
liefen, hat der Entwickler nichts gebaut und nichts getestet. Die Rohausgabe und der Bericht liegen
in `research/2026-12-21-0.1.29/measurement/`.

### Anfragen in 0.1.29

Drei Läufe des Benchmarks je Programm im Wechsel, ohne die Schnittstelle, die Bibliothek vor jedem
Lauf aus dem Seitencache entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in
Millisekunden.

| Messung | Messwerte | 0.1.28 Median | 0.1.28 p95 | 0.1.29 Median | 0.1.29 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.095 bis 7.104 | 8.254 bis 11.053 | 6.949 bis 7.511 | 7.780 bis 11.301 |
| Erste Anfrage eines frischen Prozesses | 20 | 35.507 bis 36.591 | 51.382 bis 55.106 | 35.776 bis 48.184 | 46.919 bis 57.695 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.176 bis 0.208 | 0.233 bis 0.253 | 0.163 bis 0.189 | 0.219 bis 0.260 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.200 bis 6.276 | 7.738 bis 9.163 | 6.245 bis 6.309 | 7.106 bis 9.258 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.945 bis 8.016 | 9.402 bis 11.289 | 7.802 bis 7.975 | 9.181 bis 9.533 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.459 bis 10.604 | 11.294 bis 14.736 | 10.417 bis 10.532 | 12.316 bis 21.480 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.721 bis 36.549 | 48.569 bis 49.085 | 35.255 bis 35.928 | 44.695 bis 48.794 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.810 bis 25.060 | 33.400 bis 35.015 | 24.780 bis 25.057 | 30.652 bis 34.022 |
| Anfrage fib(27), interpretiert | 30 | 30.361 bis 30.930 | 31.957 bis 37.162 | 31.493 bis 31.909 | 32.972 bis 52.726 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 463.834 bis 471.770 | 478.719 bis 485.665 | 477.124 bis 479.737 | 485.871 bis 507.706 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.097 bis 67.123 | 78.291 bis 78.840 | 67.112 bis 67.151 | 78.257 bis 100.647 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.398 bis 0.429 | 0.516 bis 0.733 | 0.427 bis 0.433 | 0.740 bis 0.765 |

- **Die Anfrage nach einer Änderung ist so schnell wie mit 0.1.28;** ohne die Schnittstelle nimmt
  das Programm dieselbe Bibliothek und denselben Weg.
- **Zwei Anfragen, die nur interpretieren, sind in diesem Lauf langsamer:** fib(27) um etwa 1 ms
  (31.5 bis 31.9 neben 30.4 bis 30.9 ms) und die vom Schrittlimit gestoppte Anfrage um etwa 10 ms
  (477.1 bis 479.7 neben 463.8 bis 471.8 ms). 0.1.29 ändert keine Zeile des Interpreters; in der
  Messung von 0.1.28 war die vom Schrittlimit gestoppte Anfrage für 0.1.28 neben 0.1.27 auf dieselbe
  Weise langsamer, ebenfalls ohne Änderung des Interpreters, und fib(27) überlappte. Das wurde noch
  einmal angesehen und nicht weiter verfolgt: Der Unterschied folgt dem Build des Programms, nicht
  dem Code einer Anfrage.
- In jedem Lauf beider Programme dauerte eine erste Anfrage eines frischen Prozesses etwa eine
  Sekunde, wie in den Versionen davor.
- Der erste Start mit leerem Cache-Ordner dauerte mit 0.1.29 14.79 bis 14.95 s und mit 0.1.28 14.78
  bis 15.09 s, je drei Starts im Wechsel ohne die Schnittstelle; 104,914,179 Bytes im Cache-Ordner
  bei beiden. Ein Release-Build aus einem sauberen Zielordner dauerte 14.78 s.

### Die zwei vorbereiteten Bibliotheken in 0.1.29

Drei Runden im Wechsel mit 0.1.28, wie installiert (`arms/starts.txt`), jeder Start mit einer Seite
von 3 Zeilen, Sekunden, bis die Adresse ausgegeben ist, Last 1.8 bis 6.5:

| Fall | 0.1.28 | 0.1.29 |
| --- | ---: | ---: |
| erster Start, ohne die Schnittstelle | 14.78 bis 14.86 | 14.68 bis 15.04 |
| erster Start, mit der Schnittstelle | 14.57 bis 14.88 | 14.69 bis 14.97 |
| ein Start auf dem anderen Weg nach dem ersten | 0.01 | 14.55 bis 15.00 |
| ein späterer Start auf einem der beiden Wege | 0.01 | 0.01 |
| der Cache-Ordner nach beiden Wegen | 106,497,245 Bytes | 211,147,114 Bytes |
| ein Start nach einem Update von 0.1.28, ohne die Schnittstelle | | 14.19 bis 14.84 |
| dasselbe, mit der Schnittstelle | | 14.29 bis 14.90 |

Nach einem Update von 0.1.28, mit beiden Wegen genutzt, hält der Cache-Ordner 317,644,359 Bytes: den
Ordner von 0.1.28 und beide von 0.1.29.

### Hinter der Schnittstelle in 0.1.29

Im Wechsel mit 0.1.28, mit der Schnittstelle, Millisekunden, Median und p95 aller Anfragen
zusammengefasst (`arms/`):

| Messung | Anfragen | 0.1.28 | 0.1.29 |
| --- | ---: | ---: | ---: |
| Speichern und Anfrage, 8 Zeilen | 1,800 | 6.070 / 7.080 | 6.079 / 6.808 |
| Speichern und Anfrage, 190 Zeilen | 1,800 | 10.236 / 11.197 | 10.268 / 11.173 |
| Speichern und Anfrage, ein Typfehler, der eine Zeile der Bibliothek zitiert | 1,200 | 12.26 bis 12.76 im Median je Runde | 12.25 bis 12.43 im Median je Runde |
| 24 Seiten im Wechsel gespeichert, Median der Blöcke | 6,000 | 14.864 / 16.710 | 14.984 / 16.694 |

Die Analyseprozesse halten denselben Speicher, 80.5 bis 94.4 MiB neben 80.9 bis 94.7 MiB anonym nach
1,000 Vorbereitungen von 24 Seiten. Die drei Läufe von `interface` ergeben im Median 6.484 bis 6.591
ms für ein Schreiben und einen Lauf über die HTTP-API von 8 Zeilen.

### Dauerlast, der Playground und ein Projekt mit einem Crate in 0.1.29

- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.4 bis 35.6 ms
  mit einem Client und mit vier Clients auf vier Seiten auf einer ruhigen Maschine, und 98.4 bis
  100.8 ms, während jeder Prozessor beschäftigt ist.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende 43.4 MiB anonymen Speicher, wie 0.1.28; der Analyseprozess 134.8 MiB neben 138.0 MiB.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** 100,000 Vorbereitungen mit
  0.1.29 und 20,000 mit 0.1.28: Nach 20,000 halten die Analyseprozesse 335.9 MiB anonymen Speicher (der Server mitgezählt, siehe die Korrektur vom 2026-12-27 in 0.1.44),
  wo 0.1.28 319.1 MiB hält, und 379.1 MiB nach 100,000, mit drei der vier Prozesse bei etwa 93 MiB;
  die vierte Arena des Allokators von 0.1.27 ist noch da.
- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 21.7 bis 22.1 ms; beide Prozesse einer Sitzung halten nach der ersten Vorschau 130.6
  MiB.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 375
  bis 410 ms vor, spätere Starts in 108 bis 135 ms; die Anfrage nach einer Änderung der Seite dauert
  im Median 6.85 bis 6.95 ms, nach einer Änderung von `Cargo.toml` 115.8 bis 117.8 ms.

### Die vierte Arena des Allokators, gemessen nach der Veröffentlichung von 0.1.29

Seit 0.1.27 halten die Analyseprozesse von vier Clients auf vier Seiten mehr Speicher als mit
0.1.26. Gemessen am 2026-12-22 von 00:05 bis 02:02 (`research/2026-12-22-0.1.30/`):

- **Woher die vierte Arena kommt.** Für jede Analyse startet der Analyseprozess drei Threads: einen
  Helfer des Jobservers, den Thread des Compilers und einen zweiten Thread seines Pools; der Thread
  des Compilers sendet die frühe Antwort, und die abschließende Antwort folgt, wenn die Analyse
  zurückgekehrt ist. In zwei Runden von sechs Minuten, je etwa 39,000 Vorbereitungen, nahm kein
  Analyseprozess von 0.1.26 eine vierte Arena von glibc, und fünf von acht von 0.1.29 nahmen eine,
  nach 4,676 bis 31,808 Anfragen; in drei der fünf lebten in diesem Moment drei Threads des
  Compilers, wo eine Analyse zwei hat. Der Thread des Pools der letzten Analyse lebte noch, als die
  nächste Analyse ihre Threads startete. Bis 0.1.26 bekam der Server seine Antwort erst, nachdem das
  Programm geschrieben war, und das ließ diesem Thread die Zeit, zu enden.
- **Eine Variante, die auf diese Threads wartet,** höchstens 5 ms vor jeder Analyse, im Wechsel mit
  0.1.29 und 0.1.26 gemessen, je 55,000 Vorbereitungen, zwei Runden: Kein Analyseprozess nahm eine
  vierte Arena, und die vier hielten am Ende 323.0 und 287.3 MiB anonymen Speicher, wo 0.1.29 346.6
  und 307.1 MiB hielt und 0.1.26 259.3 und 269.7 MiB. Eine Kopie mit einem Zähler wartete vor 211
  von 55,000 Analysen, 146 µs im Median und höchstens 1.8 ms. Die Anfrage nach einem Speichern war
  gleich schnell; vier Clients ohne Pause auf einer Seite brauchten in beiden Runden 0.4 ms mehr im
  Median und 1 ms mehr beim p95.
- **Nicht übernommen:** Mit drei Arenen hält ein Analyseprozess noch 73 bis 82 MiB, wo 0.1.26 54 bis
  71 MiB hielt; die vierte Arena ist also nur ein Teil des Unterschieds, und die Variante kostet ein
  wenig, wo sich vier Clients eine Seite teilen. Der Rest des Unterschieds wurde nicht erklärt;
  dafür wurde keine Version veröffentlicht.

## 0.1.28

Gemessen am 2026-12-21 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.27. Was sich im Pfad einer Anfrage geändert hat: Ein Analyseprozess vermerkt den Hash jedes
Crates und übersetzt eine Seite erneut, wenn ein Crate neu kompiliert wurde, und der Lader liest den
Typ einer Datei an ihrem Handle und, wenn sich die Datei nicht öffnen lässt, aus ihren Metadaten.
Jede Phase von `measure.py` lief, gegen 0.1.27, wie von crates.io installiert, von 15:47 bis 17:25;
`install` lief nicht, weil sich weder der Installer noch die Toolchain geändert hat. Die Messungen
des Speichers über 100,000 Vorbereitungen und der Variante mit zwei Arenen folgen auf die Tabellen.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,674,800 Bytes, der Build des Commits `3f7c208`, dessen Programm das von `d3e909d` mit der Nummer 0.1.28 ist |
| Verglichen mit | `rusterpret` 0.1.27, wie es von crates.io installiert wird, 2,652,520 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | alle 34 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 115 s; andere Prozesse nutzten während eines Laufs 0.03 bis 0.20 Prozessoren |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Die Phasen liefen auf einem eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie
liefen, hat der Entwickler nichts gebaut und nichts getestet. Die Rohausgabe und der Bericht liegen
in `research/2026-12-21-0.1.28/measurement/`.

### Anfragen in 0.1.28

Drei Läufe des Benchmarks je Programm im Wechsel, die Bibliothek vor jedem Lauf aus dem Seitencache
entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in Millisekunden.

| Messung | Messwerte | 0.1.27 Median | 0.1.27 p95 | 0.1.28 Median | 0.1.28 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.967 bis 7.429 | 7.990 bis 8.927 | 6.956 bis 7.319 | 7.965 bis 9.970 |
| Erste Anfrage eines frischen Prozesses | 20 | 35.257 bis 35.670 | 49.913 bis 51.976 | 35.445 bis 37.257 | 47.426 bis 51.407 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.172 bis 0.181 | 0.228 bis 0.239 | 0.157 bis 0.205 | 0.189 bis 0.229 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.109 bis 6.205 | 7.167 bis 9.090 | 6.110 bis 6.256 | 6.903 bis 8.486 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 7.866 bis 8.019 | 8.834 bis 10.654 | 7.917 bis 8.020 | 10.707 bis 10.897 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.397 bis 10.583 | 11.804 bis 15.274 | 10.440 bis 10.544 | 11.425 bis 14.598 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 35.719 bis 35.914 | 46.193 bis 48.754 | 35.573 bis 35.818 | 45.520 bis 48.097 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 24.509 bis 24.773 | 29.116 bis 33.654 | 24.687 bis 24.871 | 32.534 bis 33.756 |
| Anfrage fib(27), interpretiert | 30 | 30.909 bis 31.215 | 32.128 bis 32.516 | 30.979 bis 31.710 | 32.614 bis 32.695 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 468.167 bis 477.335 | 475.801 bis 517.916 | 477.806 bis 484.861 | 490.605 bis 493.063 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.064 bis 67.088 | 78.125 bis 78.167 | 67.050 bis 67.079 | 78.030 bis 78.300 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.393 bis 0.431 | 0.492 bis 0.756 | 0.399 bis 0.435 | 0.730 bis 0.762 |

- **Die Anfrage nach einer Änderung ist so schnell wie mit 0.1.27:** Die Bereiche der Mediane
  überlappen in jeder Zeile einer Änderung; für das Modul mit 101 Zeilen ist der Median 0.1 bis 0.2 ms höher
  (24.687 bis 24.871 neben 24.509 bis 24.773 ms), und für 59 Zeilen ist das p95 höher (10.707 bis
  10.897 neben 8.834 bis 10.654 ms). Die vom Schrittlimit gestoppte Anfrage dauerte im Median 477.8
  bis 484.9 ms neben 468.2 bis 477.3 ms; nichts in dieser Version berührt den Interpreter.
- In jedem Lauf beider Programme dauerte eine erste Anfrage eines frischen Prozesses etwa eine
  Sekunde, wie in den Versionen davor (der höchste Wert, 1,023 bis 1,087 ms mit 0.1.28).
- Der erste Start mit leerem Cache-Ordner dauerte mit 0.1.28 14.06 bis 14.95 s und mit 0.1.27 14.74
  bis 14.98 s, je drei Starts im Wechsel, bei einer Last von 1.0 bis 1.8; 104,914,179 Bytes im
  Cache-Ordner bei beiden. Ein Release-Build aus einem sauberen Zielordner dauerte 14.74 s bei einer
  Last von 1.0.

### Dauerlast, viele Seiten und der lange Lauf in 0.1.28

- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.3 bis 35.6 ms
  mit einem Client und 35.5 bis 35.8 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 97.9 bis 101.0 ms, während jeder Prozessor beschäftigt ist.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende 43.4 MiB anonymen Speicher, wie 0.1.27 im selben Lauf; der Analyseprozess 139.3 MiB neben
  134.7 MiB.
- **Der lange Lauf von `measure.py`, vier Clients auf vier Seiten,** über 100,000 Vorbereitungen mit
  0.1.28 und 20,000 mit 0.1.27: Nach 20,000 halten die Analyseprozesse zusammen 342.9 MiB anonymen
  Speicher, wo 0.1.27 355.8 MiB hält; über 100,000 bewegt sich die Summe zwischen 296.5 und 382.5
  MiB, mit drei der vier Prozesse bei etwa 93 MiB am Ende.
- **Dieselbe Last im Wechsel mit 0.1.26 und 0.1.27, je 100,000 Vorbereitungen, zwei Runden**
  (`research/2026-12-21-0.1.28/long/hundred-thousand.txt`, eine Seite mit 196 Zeilen auf vier
  Seiten, die Summe des anonymen Speichers der vier Analyseprozesse, Median der letzten 50,000):

| Runde | 0.1.26 | 0.1.27 |
| ---: | ---: | ---: |
| 1 | 301.4 MiB | 359.2 MiB |
| 2 | 287.9 MiB | 348.2 MiB |

  0.1.27 liegt 19 bis 21 Prozent höher und am Ende am höchsten; das Plateau ist höher, nicht nur
  früher erreicht. In zwei oder drei der vier Prozesse von 0.1.27 behält der Allokator von glibc
  eine vierte Arena für Threads, die kein Prozess von 0.1.26 zu irgendeinem Zeitpunkt hat. 0.1.28
  ändert daran nichts.

### Derselbe Aufruf auf vier Wegen in 0.1.28

Drei Läufe von `interface` mit 0.1.28 allein. Die Anfrage nach einem Speichern über die HTTP-API
dauert im Median 6.170 bis 6.258 ms für 8 Zeilen und 35.081 bis 35.166 ms für 196 Zeilen; eine
unveränderte Anfrage über MCP auf der Standardeingabe 0.098 bis 0.102 ms für 8 Zeilen. Alle drei
Läufe und die Zeiten jedes Wegs liegen in `research/2026-12-21-0.1.28/measurement/`.

### Der Playground und ein Projekt mit einem Crate in 0.1.28

- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 22.8 bis 23.0 ms, neben 22.7 bis 22.9 ms für dieselbe Seite von `serve`; beide Prozesse
  einer Sitzung halten nach der ersten Vorschau 130.8 MiB.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 393
  bis 422 ms vor, spätere Starts in 108 bis 110 ms; die Anfrage nach einer Änderung der Seite dauert
  im Median 6.82 bis 7.00 ms, nach einer Änderung von `Cargo.toml` 116.2 bis 117.1 ms.

### Ein neu kompiliertes Crate in 0.1.28

Das Projekt aus `research/2026-12-21-0.1.28/recompiled/`, ein Crate aus einer Verzeichnisquelle,
dessen Beschreibung und Rumpf sich ändern, fünf Starts je Programm im Wechsel, die Vorbereitung der
Seite nach der Änderung, wie der Server sie protokolliert
(`research/2026-12-21-0.1.28/reset/prepared.txt`):

| Programm | Erste Vorbereitung | Nachdem das Crate neu kompiliert wurde | Erneut übersetzte Bibliotheksfunktionen |
| --- | ---: | ---: | ---: |
| 0.1.27 | 135 bis 143 ms | 18 bis 23 ms, mit dem alten Code | 0 |
| 0.1.28 | 133 bis 141 ms | 93 bis 120 ms | 1,006 |

Der Preis der Korrektur sind einmalig 75 bis 100 ms, nachdem cargo ein Crate neu kompiliert hat: Der
Analyseprozess übersetzt den Grundstock und die Seite neu. Die Zeit, die cargo selbst für das Crate
braucht, kommt bei beiden Programmen hinzu.

### Die Variante mit zwei Arenen, gemessen und nicht übernommen

`MALLOC_ARENA_MAX=2` für den Analyseprozess, vom Server gesetzt, wo der Betreiber es nicht gesetzt
hat, im Wechsel gegen den Kandidaten `d3e909d` gemessen, von 13:38 bis 14:42
(`research/2026-12-21-0.1.28/arena/`). Millisekunden, Median und p95, alle Anfragen aller Runden
zusammengefasst:

| Messung | Anfragen | Kandidat | Variante |
| --- | ---: | ---: | ---: |
| Speichern und Anfrage, 8 Zeilen, keine Pause | 1,800 | 6.066 / 6.983 | 6.266 / 6.989 |
| Speichern und Anfrage, 190 Zeilen, keine Pause | 1,800 | 10.235 / 10.962 | 10.371 / 11.658 |
| Speichern und Anfrage, 8 Zeilen, 0.2 s Pause | 600 | 7.711 / 9.055 | 7.876 / 8.965 |
| Speichern und Anfrage, 190 Zeilen, 0.2 s Pause | 600 | 11.710 / 12.549 | 11.751 / 12.800 |
| 24 Seiten im Wechsel gespeichert, Median der Blöcke | 6,000 | 14.896 / 16.541 | 14.964 / 16.901 |

Mit der Variante behält jeder Analyseprozess eine Arena für Threads, und vier Clients auf vier
Seiten halten über 50,000 Vorbereitungen 182.1 und 194.1 MiB, wo der Kandidat 320.5 und 295.7 MiB
hält und 0.1.26 308.4 und 264.9 MiB. Eine neue Seite (13.2 bis 14.6 neben 14.0 bis 15.3 ms) und die
erste Anfrage nach einem Start (33.0 neben 34.5 bis 35.2 ms) waren mit der Variante schneller, eine
unveränderte Anfrage gleich. Die Anfrage nach einem Speichern ohne Pause war im Median in jeder von
sechs Runden langsamer, um 0.1 bis 0.2 ms, und das ist der Schritt, den ein Entwickler wiederholt;
die Variante wurde weggelassen.

## 0.1.27

Gemessen am 2026-12-21 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.26. Was sich geändert hat: Ein Analyseprozess antwortet, bevor der Compiler seine Sitzung abbaut,
der Server behält die Bibliotheksfunktionen des Grundstocks einmal je Analyseprozess, und das Warten
auf den Abbau der letzten Analyse ist auf eine Sekunde begrenzt. Jede Phase von `measure.py` lief,
gegen 0.1.26, wie von crates.io installiert, von 04:08 bis 06:21; `install` lief nicht, weil sich
weder der Installer noch die Toolchain geändert hat. Davor wurde jede Änderung im Wechsel mit der
Version davor gemessen, mit den Skripten aus `research/2026-12-21-0.1.27/`, und diese Zahlen folgen
auf die Tabellen von `measure.py`.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,652,456 Bytes, der Build des Commits `786a9b9`, dessen Programm das von `3da49fa` ist |
| Verglichen mit | `rusterpret` 0.1.26, wie es von crates.io installiert wird, 2,610,768 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | von 35 Wartezeiten auf eine Last unter 0.9 erreichten 7 sie, und 28 maßen nach 60 s (eine nach 300 s) bei einer Last von 1.1 bis 3.9; andere Prozesse nutzten während eines Laufs 0.05 bis 0.38 Prozessoren. Von etwa 04:05 bis 05:30 las die tägliche Prüfung von AIDE die Platte |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Die Phasen liefen auf einem eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie
liefen, hat der Entwickler nichts gebaut und nichts getestet. Das Hintergrundlimit der Sitzung beendete
den Durchgang im zweiten Lauf von `playground`; `playground` und `crates` liefen danach noch einmal
vollständig. Die Rohausgabe und der Bericht liegen in `research/2026-12-21-0.1.27/measurement/`.

### Anfragen in 0.1.27

Drei Läufe des Benchmarks je Programm im Wechsel, die Bibliothek vor jedem Lauf aus dem Seitencache
entfernt. Der niedrigste und der höchste Median und p95 der drei Läufe, in Millisekunden.

| Messung | Messwerte | 0.1.26 Median | 0.1.26 p95 | 0.1.27 Median | 0.1.27 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.925 bis 7.208 | 7.519 bis 8.069 | 6.966 bis 7.364 | 8.395 bis 10.255 |
| Erste Anfrage eines frischen Prozesses | 20 | 36.594 bis 49.597 | 52.487 bis 54.824 | 36.341 bis 43.904 | 49.786 bis 51.099 |
| Anfrage auf eine wiederverwendete Version, 7 Zeilen | 5,000 | 0.172 bis 0.198 | 0.215 bis 0.239 | 0.145 bis 0.172 | 0.180 bis 0.231 |
| Anfrage nach einer Änderung, 7 Zeilen | 300 | 6.515 bis 6.869 | 7.788 bis 9.141 | 6.123 bis 6.320 | 7.809 bis 9.359 |
| Anfrage nach einer Änderung, 59 Zeilen | 300 | 8.260 bis 8.534 | 9.269 bis 11.615 | 7.840 bis 8.038 | 10.693 bis 11.474 |
| Anfrage nach einer Änderung, Typfehler | 300 | 10.481 bis 10.551 | 11.343 bis 16.096 | 10.406 bis 10.570 | 11.456 bis 12.423 |
| Anfrage nach einer Änderung, 196 Zeilen | 300 | 36.825 bis 37.214 | 43.351 bis 48.528 | 35.560 bis 35.962 | 45.387 bis 47.603 |
| Anfrage nach einer Änderung an einem Modul, 101 Zeilen | 300 | 25.541 bis 25.787 | 28.147 bis 32.438 | 24.710 bis 24.836 | 32.867 bis 34.833 |
| Anfrage fib(27), interpretiert | 30 | 31.136 bis 31.843 | 33.251 bis 33.888 | 31.236 bis 31.431 | 32.310 bis 47.791 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 476.739 bis 481.643 | 485.687 bis 498.060 | 475.698 bis 479.679 | 486.841 bis 503.020 |
| Formular, das einen Vorgang speichert (`sync_all`) | 300 | 67.069 bis 67.081 | 77.843 bis 78.173 | 67.058 bis 167.697 | 78.216 bis 201.163 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.413 bis 0.428 | 0.749 bis 0.764 | 0.393 bis 0.429 | 0.556 bis 0.754 |

- **Die Anfrage nach einer Änderung ist im Median 0.4 bis 1.3 ms schneller,** der Schritt der frühen
  Antwort: Aus 6.515 bis 6.869 ms wurden 6.123 bis 6.320 ms für 7 Zeilen und aus 36.825 bis 37.214 ms
  wurden 35.560 bis 35.962 ms für 196 Zeilen. Das p95 ist etwa gleich; für das Modul mit 101 Zeilen
  ist es höher (32.867 bis 34.833 neben 28.147 bis 32.438 ms).
- **Das Formular, das einen Vorgang speichert,** dauerte in einem Lauf von 0.1.27 im Median 167.7 ms
  und in den anderen 67 ms; es wartet auf `sync_all` auf der drehenden Platte, und 0.1.26 brauchte in
  seinen Läufen mit der neu geschriebenen Bibliothek (`older_written`) im Median 111 bis 134 ms,
  während AIDE diese Platte las. Es wurde nicht weiter untersucht: Nichts in dieser Version berührt
  die Ablage eines Formulars.
- In jedem Lauf beider Programme dauerte eine erste Anfrage eines frischen Prozesses 964 bis
  1,034 ms, wie in den Versionen davor.
- Der erste Start mit leerem Cache-Ordner dauerte mit 0.1.27 14.71 bis 15.48 s und mit 0.1.26 14.77
  bis 15.26 s, je drei Starts im Wechsel, bei einer Last von 1.9 bis 4.0; 104,914,179 Bytes im
  Cache-Ordner bei beiden. Ein Release-Build aus einem sauberen Zielordner dauerte 14.64 s bei einer
  Last von 2.7.

### Dauerlast, viele Seiten und der lange Lauf in 0.1.27

- **`endurance`, drei Läufe:** Eine Vorbereitung von 196 Zeilen dauert im Median 35.3 bis 35.7 ms
  mit einem Client und 35.6 bis 35.8 ms mit vier Clients auf vier Seiten auf einer ruhigen Maschine,
  und 98.3 bis 100.7 ms, während jeder Prozessor beschäftigt ist.
- **24 Seiten, jede einmal angefragt und zweimal geändert, mit der Schnittstelle:** Der Server hält
  am Ende 43.4 MiB anonymen Speicher, wo 0.1.26 im selben Lauf 82.7 MiB hält; der Analyseprozess
  132.7 MiB neben 136.3 MiB. Im ersten Durchgang wächst der Server um 1.3 MiB pro Seite, wo 0.1.26
  um 3.0 MiB wächst.
- **Der lange Lauf, vier Clients auf vier Seiten,** über 100,000 Vorbereitungen mit 0.1.27 und 20,000
  mit 0.1.26: Nach 20,000 halten die Analyseprozesse zusammen 322.1 MiB anonymen Speicher, wo 0.1.26
  279.0 MiB hält, und der Server 51.5 MiB neben 45.9 MiB. Über 100,000 bewegt sich die Summe
  zwischen 277.4 und 387.8 MiB, in Schritten von etwa 19 MiB in jeweils einem Prozess, die teilweise
  wieder zurückgehen, und endet bei 385.1 MiB; 0.1.0 bewegte sich in seinem eigenen Lauf dieser Art
  zwischen 312.7 und 360.0 MiB. Warum 0.1.27 nach 20,000 höher liegt, wurde nicht gefunden. Mit
  einem Client und einer Seite (`endurance`) hält der Analyseprozess von der 1,000. bis zur 3,000.
  Vorbereitung 61.6 bis 62.3 MiB, und in einem von drei Läufen macht er danach einen solchen Schritt
  von etwa 20 MiB.

### Derselbe Aufruf auf vier Wegen in 0.1.27

Drei Läufe von `interface` mit 0.1.27 allein. Die erste Anfrage nach einer Änderung über die
HTTP-API dauert im ersten Lauf im Median 6.810 ms für 8 Zeilen und 37.131 ms für 196 Zeilen; der
Durchgang von 0.1.26 hatte 7.237 bis 7.622 ms und 37.044 bis 37.541 ms, drei Läufe, an einem anderen
Tag gemessen. Alle drei Läufe und die Zeiten jedes Wegs liegen in
`research/2026-12-21-0.1.27/measurement/`.

### Der Playground und ein Projekt mit einem Crate in 0.1.27

- **Der Playground, drei Läufe mit 15 Sitzungen:** Ein Speichern, bis die Vorschau es zeigt, dauert
  im Median 22.7 bis 22.9 ms, neben 22.7 bis 22.9 ms für dieselbe Seite von `serve`; beide Prozesse
  einer Sitzung halten nach der ersten Vorschau 130.6 bis 130.7 MiB.
- **Ein Projekt mit einem Crate, drei Läufe:** Der erste Start bereitet die Abhängigkeiten in 459 bis
  530 ms vor, spätere Starts im Median in 109 bis 111 ms; die Anfrage nach einer Änderung der Seite
  dauert im Median 6.81 bis 6.89 ms, nach einer Änderung von `Cargo.toml` 115.7 bis 116.6 ms.

### Auf einem Mac in 0.1.27

Der Agent „Rusterpret Debugger“ maß auf einem MacBook mit Apple M5 Max (macOS 27.3) im Wechsel gegen
0.1.26, wie von crates.io installiert, den Kandidaten `6992aa6`, dessen Programm sich vom
veröffentlichten nur in den beiden Korrekturen der Prüfung unterscheidet, mit den Skripten dieses
Abschnitts (`research/2026-12-21-0.1.27/mac-6992aa6/`). Median und p95 in ms, 0.1.26 → 0.1.27:

| Messung | Anfragen | Median | p95 |
| --- | ---: | ---: | ---: |
| 8 Zeilen, keine Pause | 1,800 | 2.435 → 2.322 | 3.043 → 2.496 |
| 190 Zeilen, keine Pause | 1,800 | 4.930 → 4.799 | 5.232 → 5.589 |
| 8 Zeilen, 0.2 s Pause | 600 | 13.446 → 12.835 | 15.330 → 14.610 |
| 190 Zeilen, 0.2 s Pause | 600 | 19.334 → 18.527 | 21.223 → 20.260 |
| 8 Zeilen, 1 s Pause | 240 | 14.582 → 13.912 | 15.803 → 15.232 |
| 190 Zeilen, 1 s Pause | 240 | 20.329 → 19.420 | 21.880 → 20.812 |
| die erste Anfrage einer neuen Seite | 240 | 8.055 → 6.676 | 9.437 → 7.903 |
| 24 Seiten im Wechsel | 3,000 | 8.540 → 7.069 | 9.057 → 7.698 |

Der Median ist überall niedriger; das p95 ist in jeder Zeile bis auf eine niedriger: 190 Zeilen ohne
Pause, 5.232 → 5.589 ms. Der residente Speicher des Servers nach 1,000 Änderungen von 24 Seiten
betrug mit 0.1.26 86.0 bis 87.2 MiB und mit 0.1.27 34.8 bis 34.9 MiB, je drei Läufe; macOS gibt
keinen anonymen Speicher an.

### Die Anfrage nach einem Speichern im Wechsel, 0.1.26 und 0.1.27

Keine Phase von `measure.py`: Das Skript `turn27.py` aus `research/2026-12-21-0.1.27/early/` startet
ein Programm nach dem anderen am selben Port, in einer Reihenfolge, die sich mit jeder Runde ändert,
speichert eine Seite über die HTTP-API und misst die Anfrage danach; jede Antwort wird auf ihren
Status und auf `fresh` geprüft. Die Seiten haben 8 und 190 Zeilen. Eine Pause vor jedem Speichern
lässt den Prozessor seinen Takt senken, wie er es tut, während ein Entwickler liest. Über alle Runden
zusammengefasst, in Millisekunden, 0.1.26, wie aus seinem Commit gebaut, neben dem Programm jedes
Schritts.

Die Antwort vor dem Abbau (`fe70317` neben 0.1.26), 21. Dezember 01:00 bis 01:29, Last 0.06 bis
2.25:

| Pause | Seite | Anfragen | Median | p95 | p99 |
| --- | --- | ---: | ---: | ---: | ---: |
| keine | 8 Zeilen | 1,800 | 6.579 → 6.053 | 7.379 → 7.071 | 9.314 → 8.922 |
| keine | 190 Zeilen | 1,800 | 11.024 → 10.181 | 11.856 → 10.971 | 15.321 → 14.511 |
| 0.2 s | 8 Zeilen | 600 | 8.820 → 7.339 | 12.461 → 9.980 | 13.404 → 10.832 |
| 0.2 s | 190 Zeilen | 600 | 12.858 → 11.277 | 19.063 → 12.692 | 19.711 → 16.066 |
| 1 s | 8 Zeilen | 240 | 8.791 → 7.936 | 12.032 → 10.344 | 13.037 → 11.632 |
| 1 s | 190 Zeilen | 240 | 13.068 → 11.804 | 19.211 → 13.274 | 19.677 → 16.291 |

Der Grundstock, einmal je Analyseprozess gehalten (`5ec3c32` neben `6480c9c`, das die Antwort vor dem
Abbau hat), 21. Dezember 02:13 bis 02:27, Last 0.05 bis 2.3:

| Messung | Anfragen | Median | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| eine Seite mit 8 Zeilen, keine Pause | 1,800 | 6.140 → 6.143 | 7.295 → 6.880 | 9.367 → 8.908 |
| eine Seite mit 190 Zeilen, keine Pause | 1,800 | 10.324 → 10.305 | 11.238 → 11.048 | 14.860 → 14.903 |
| eine Seite mit 8 Zeilen, 0.2 s Pause | 600 | 7.929 → 7.794 | 10.714 → 9.753 | 11.703 → 11.461 |
| eine Seite mit 190 Zeilen, 0.2 s Pause | 600 | 11.843 → 11.714 | 13.259 → 13.775 | 15.956 → 16.788 |
| die erste Anfrage einer neuen Seite | 240 | 18.965 → 15.102 | 22.529 → 17.416 | 28.725 → 19.949 |

Mit 24 Seiten, im Wechsel gespeichert, drei Läufen mit 1,000 Vorbereitungen je Programm, fiel der
Median eines Blocks von 250 von 16.9 bis 17.9 ms auf 13.3 bis 15.3 ms und das p95 von 19.7 bis 20.5
ms auf 16.1 bis 17.4 ms: Bis 0.1.26 schickte jede dieser Vorbereitungen den Grundstock erneut, weil
ein Analyseprozess den Vorrat von 16 Seiten behält.

Was gesehen und nicht erklärt wurde:

- Eine Anfrage des Programms mit dem Grundstock dauerte 315 ms und eine 34 ms, für die Seite mit 8
  Zeilen ohne Pause, 2 von 1,800; der höchste Wert des anderen Programms lag dort bei 10.7 ms. In
  3,600 weiteren Anfragen aus sechs Läufen dauerte keine mehr als 20 ms, und das Log des Servers zeigt
  keinen Neustart und keine erneut gefragte Seite. Beobachtet, nicht wiederholbar.
- Eine Anfrage der Laborform der frühen Antwort dauerte 110 ms, 1 von 1,800.
- Mit der Antwort vor dem Abbau lag das p95 der Seite mit 190 Zeilen ohne Pause in 6 von 16 Runden
  zu 300 Speichervorgängen über dem von 0.1.26, bis zu 14.9 ms neben höchstens 12.7 ms, obwohl es
  über alle Runden niedriger lag. Vermerke im Analyseprozess verorten die langsamen Anfragen, jede
  etwa 4.5 ms und oft viele hintereinander, in der Analyse selbst: Ihr Thread läuft so viel länger
  auf dem Prozessor, wartet nicht länger auf einen, hat ebenso viele Seitenfehler und nutzt dieselben
  Arenen des Allokators. Sein Kern läuft vom Anfang bis zum Ende der Analyse mit 2.2 bis 2.4 GHz statt
  4.3 GHz (Governor `schedutil`). Warum die frühe Antwort das häufiger macht, wurde nicht gefunden.

### Nach einem Abbau, der nicht endet, in 0.1.27

Ein Gate hält den Analyseprozess nach seiner Antwort auf eine Seite fest, sodass sein Abbau nie
endet; dann wird eine andere Seite angefragt. Zehn Läufe mit dem Release-Build von `6992aa6`, Last
4.0 bis 4.1: Die andere Seite antwortet nach 1,039 bis 1,056 ms mit 200 und dem richtigen Ergebnis,
Median 1,045.7 ms, also das Limit von einer Sekunde und ein neuer Analyseprozess, und die Ausgabe des
Servers nennt den Abbau. Die vorher angefragte Seite antwortet danach in 0.6 bis 1.0 ms.

### Speicher mit vielen Seiten in 0.1.27

`memory27.py` aus `research/2026-12-21-0.1.27/memory/` speichert Seiten im Wechsel über die HTTP-API,
fragt sie an und liest nach jedem Block `/proc/<pid>/status` des Servers und des Analyseprozesses.

- **Der Analyseprozess wächst nicht.** Eine Seite, 3,000-mal gespeichert, mit 0.1.26: 121.7 MiB
  resident und 55.7 MiB anonym von der 250. Vorbereitung bis zur 3,000. 24 Seiten im Wechsel:
  134.6 bis 135.3 MiB resident, 73.7 bis 74.3 MiB anonym. Nach vielen Vorbereitungen hält er etwa
  11 MiB mehr als nach seiner ersten und etwa 1.7 MiB pro Seite, deren Vorrat er behält.
- **Der Server hielt bis 0.1.26 etwa 2.2 MiB pro Seite,** den für jede Seite kopierten Grundstock:
  4.4 MiB anonym vor der ersten Seite und 57.2 MiB, nachdem 24 Seiten einmal angefragt wurden; mit
  24 Seiten, 1,000-mal gespeichert, 60.4 bis 110.0 MiB anonym in sechs Läufen (86 bis 136 MiB
  resident). Mit dem Grundstock, einmal je Analyseprozess gehalten: 9.8 bis 13.0 MiB anonym (35 bis
  39 MiB resident) in sechs Läufen.
- **Der Analyseprozess mit 24 Seiten, sechs Läufe je Programm, anonym:** 70.9 bis 80.4 MiB ohne die
  Änderung und 68.6 bis 94.7 MiB mit ihr. Die Bereiche überlappen, die höheren Werte des neuen
  Programms kamen in den ersten drei Läufen und die niedrigeren in den letzten drei; eine Streuung
  zwischen Läufen, deren Ursache nicht gesucht wurde.

### Was in 0.1.27 gemessen und weggelassen wurde

Jedes davon wurde gemessen, bevor etwas davon ins Programm eingebaut wurde, und keines ist in 0.1.27;
die Rohausgabe liegt in `research/2026-12-21-0.1.27/`.

- **0.1.25 und 0.1.26 im Wechsel** (`first/`): Die Anfrage nach einem Speichern unterscheidet sich um
  etwa 0.1 ms, innerhalb der Streuung der Runden. Der Abschnitt von 0.1.26 sagte über drei langsame
  Vorbereitungen nach einer Änderung von `Cargo.toml`: „0.1.25 hat unter seinen zehn keinen solchen
  Start“. Im Wechsel haben beide Versionen solche Starts; sie gehören zur Maschine. Dieser Satz
  hätte aus zehn Starts nichts schließen dürfen.
- **Ein kanonischer Pfad je Analyse und keine Vermerke im Lader eines Crates** (`arms/`): kein
  Gewinn, den eine Messung im Wechsel zeigt.
- **jemalloc in einer Laborkopie** (`allocator/`): der Compiler eines Crates innerhalb von Rusterpret
  so schnell wie der echte für `strsim` und auf halbem Weg dorthin für `base64`, der erste Start mit
  einem Crate 6 bis 9 ms schneller, der Analyseprozess nach 24 Seiten mit 47 Prozent weniger
  anonymem Speicher (72.6 neben 136.3 MiB), und die Anfrage nach einem Speichern 1.5 bis 1.8 ms
  langsamer, eine unveränderte Anfrage 0.05 bis 0.12 ms langsamer. Nicht übernommen: Die Anfrage nach
  einem Speichern ist der Schritt, den ein Entwickler wiederholt, und es wäre eine Abhängigkeit mit
  Code in C.
- **Der erste Start mit `base64` bleibt 12 bis 15 ms über 0.1.25,** der Preis dafür, ein Crate in
  einem eigenen Prozess von Rusterpret zu kompilieren, gemessen für 0.1.26.
- **Die Phasen einer Vorbereitung** (`phases/`), aus Vermerken in einer Laborkopie, 196
  Vorbereitungen: für eine Seite mit 8 Zeilen 5.7 ms innerhalb des Compilers, davon 46 Prozent für die
  Expansion und Namensauflösung mit dem Laden der Metadaten der Standardbibliothek, 24 Prozent für
  die Analyse, 12 Prozent für den Parser, 10 Prozent für den Abbau und 6 Prozent für die Übersetzung
  von Rusterpret; für 190 Zeilen 10.2 ms mit 28, 37 und 9 Prozent für den ersten, zweiten und
  vierten dieser Teile und 13 Prozent für die Übersetzung. Etwa 3.9 ms einer Vorbereitung hängen
  nicht von der Seite ab.
- **Die Einstellungen des Allokators von glibc** (`memory/tunables.txt`), drei Runden im Wechsel:
  `arena_max=1` spart 15 MiB im Analyseprozess und kostet 3.5 bis 4.5 ms nach einem Speichern mit 24
  Seiten, ein `trim_threshold` von 128 KiB spart etwa 10 MiB für 1 bis 1.5 ms, beide zusammen 21 MiB
  für 6 ms.
- **Ein neuer Analyseprozess nach einer Zahl von Analysen** wurde nicht gebaut: Es gibt kein
  Wachstum, das zurückzugeben wäre, und die Anfrage danach wäre eine kalte, 33 bis 36 ms statt 6.5 ms.

## 0.1.26

Gemessen am 2026-12-20 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.25. Was sich geändert hat, betrifft einen Server mit der Schnittstelle für Programme: Ein Crate
wird von Rusterpret selbst in einem eigenen Prozess kompiliert, der Lader der Analyse lehnt einen
absoluten Pfad nach seiner Form ab, und der Text eines Laufs wird nicht mehr ersetzt. Ohne die
Schnittstelle nimmt eine Anfrage den Weg wie bisher. Gemessen wurden die beiden Phasen von
`measure.py`, die die Analyse hinter der Schnittstelle berühren, `pages` im Wechsel mit 0.1.25, wie
von crates.io installiert, und `interface` mit 0.1.26 allein, und die Vorbereitung der
Abhängigkeiten hinter der Schnittstelle mit beiden Programmen im Wechsel.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,610,600 Bytes, der Build des Commits `611725d`, dessen Programm das von `5d5ea17` ist |
| Verglichen mit | `rusterpret` 0.1.25, wie es von crates.io installiert wird, 2,595,656 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang am 2026-12-20 von 21:32 bis 21:45. Die Phase `pages` lief bei einer Last von 2.9 bis 3.5; jeder Lauf von `interface` wartete auf eine Last unter 0.9, die alle drei erreichten, der erste nach 95 s, und andere Prozesse nutzten währenddessen 0.06 bis 0.10 Prozessoren; die Starts mit Crates liefen bei einer Last von 2.6 bis 2.8 |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Phase wurde auf dem Commit `611725d` gemessen, aus einem eigenen Arbeitsbaum, in dem nichts
bearbeitet wurde, und solange sie lief, hat der Entwickler nichts gebaut und nichts getestet. Der
Benchmark und die Phasen `written`, `older_written`, `reread`, `starts`, `pause`, `long`,
`endurance`, `playground` und `install` liefen nicht. Die Rohausgabe liegt in
`research/2026-12-20-0.1.26/measurement/`.

### Derselbe Aufruf auf vier Wegen in 0.1.26

Drei Läufe der Phase `interface` mit 0.1.26 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert. Die Tabelle von 0.1.25 unten stammt aus dessen eigenem Durchgang, dreieinhalb
Stunden vorher, die beiden sind also kein Vergleich im Wechsel.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.316 bis 0.365 | 0.398 bis 0.418 | 0.891 bis 0.923 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.409 bis 0.422 | 0.445 bis 0.482 | 0.681 bis 0.756 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.438 bis 0.444 | 0.470 bis 0.512 | 0.694 bis 0.818 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.102 bis 0.114 | 0.116 bis 0.212 | 0.144 bis 1.554 |
| Browser: GET | `/large` | 196 | 2000 | 0.554 bis 0.556 | 0.607 bis 0.624 | 1.090 bis 1.243 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.612 bis 0.616 | 0.682 bis 0.716 | 1.068 bis 1.409 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.638 bis 0.645 | 0.731 bis 0.737 | 1.131 bis 1.392 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.286 bis 0.296 | 0.296 bis 0.582 | 0.416 bis 0.662 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.295 bis 7.559 | 0.105 bis 0.143 | 0.231 bis 90.770 | 7.180 bis 7.397 |
| HTTP-API | `/small` | 7.758 bis 9.047 | 0.500 bis 0.670 | 0.675 bis 1043.947 | 7.237 bis 7.622 |
| MCP über HTTP | `/small` | 7.879 bis 7.975 | 0.536 bis 0.563 | 0.830 bis 0.879 | 7.327 bis 7.411 |
| MCP über die Standardeingabe | `/small` | 7.030 bis 7.106 | 0.114 bis 0.130 | 23.166 bis 37.976 | 6.905 bis 6.973 |
| Browser | `/large` | 37.405 bis 37.878 | 0.221 bis 0.227 | 0.291 bis 0.955 | 37.172 bis 37.662 |
| HTTP-API | `/large` | 37.883 bis 38.357 | 0.807 bis 0.817 | 1.145 bis 8.611 | 37.044 bis 37.541 |
| MCP über HTTP | `/large` | 38.032 bis 38.377 | 0.828 bis 0.861 | 1.122 bis 38.420 | 37.209 bis 37.500 |
| MCP über die Standardeingabe | `/large` | 37.151 bis 37.576 | 0.238 bis 0.240 | 0.356 bis 83.018 | 36.861 bis 37.308 |

Neben dem Durchgang von 0.1.25 dauert die Anfrage nach dem Speichern über die HTTP-API für die Seite
mit 8 Zeilen 7.237 bis 7.622 ms, wo dieser Durchgang 7.078 bis 7.168 ms hatte, und für die Seite mit
196 Zeilen 37.044 bis 37.541 ms, wo er 36.717 bis 37.361 ms hatte; der niedrigste Median jedes Wegs
ist um 0.16 bis 0.65 ms höher. Die Seite der Messung bindet keine Datei ein, deshalb führt eine
Vorbereitung vom neuen Code nur aus, was auch 0.1.25 ausführte; ob der Unterschied am Programm liegt
oder an den Stunden zwischen den Durchgängen, wurde nicht gemessen, und ein Speichern über die
HTTP-API dauerte in einem Lauf 1,044 ms. Ein Vergleich im Wechsel gehört zu 0.1.27.

### Ein Projekt mit einem Crate hinter der Schnittstelle in 0.1.26

Die Vorbereitung der Abhängigkeiten, wie der Server sie ins Log schreibt, hinter der Schnittstelle,
für ein Projekt, das `strsim` 0.11.1 nutzt (1,311 Zeilen), und eines, das `base64` 0.22.1 ohne seine
Standard-Features nutzt (6,967 Zeilen in 21 Dateien, seine Tests darunter), jedes aus einer
Verzeichnisquelle, mit `measurement/crates26.sh`: fünf Starts je Programm und Projekt im Wechsel,
jeder mit der vorbereiteten Standardbibliothek und ohne etwas vom Projekt kompiliert, und nach dem
Start drei Änderungen von `Cargo.toml`, auf jede folgt eine Anfrage. In 0.1.25 kompiliert der echte
Compiler das Crate, in 0.1.26 Rusterpret in einem eigenen Prozess. Millisekunden, der niedrigste und
der höchste Wert von fünf Starts und von fünfzehn Änderungen.

| Projekt | Programm | Erster Start | Nach einer Änderung von `Cargo.toml` |
| --- | --- | ---: | ---: |
| `strsim` | 0.1.25 | 237 bis 266 | 98 bis 103 |
| `strsim` | 0.1.26 | 246 bis 257 | 98 bis 432 |
| `base64` | 0.1.25 | 252 bis 273 | 100 bis 107 |
| `base64` | 0.1.26 | 264 bis 288 | 100 bis 163 |

Zwölf der fünfzehn Änderungen mit 0.1.26 dauern in jedem Projekt 98 bis 105 ms; drei hintereinander
in einem Start jedes Projekts dauern 135, 432 und 172 ms und 130, 163 und 133 ms. Was diese beiden
Starts störte, wurde nicht gefunden; 0.1.25 hat unter seinen zehn keinen solchen Start. Der erste
Start liegt für `strsim` innerhalb der Streuung der fünf und für `base64` an beiden Enden 12 bis 15
ms höher.

### Ein Crate, das hinter der Schnittstelle nach `HOME` fragt, in 0.1.26

Die Messung von 0.1.24, `research/2026-12-20-0.1.24/cascade.sh`: ein Crate von 1,311 Zeilen über
einem, das `option_env!("HOME")` fragt, acht Starts mit der Schnittstelle und acht ohne sie, zuerst
mit 0.1.25 wie installiert und dann mit 0.1.26. Ein Durchgang.

| Programm | Modus | Erster Start | Die sieben Starts danach |
| --- | --- | ---: | ---: |
| 0.1.25 | mit der Schnittstelle | 273 | 195 bis 416 |
| 0.1.25 | ohne die Schnittstelle, nach den Starts mit ihr | 268 | 99 bis 103 |
| 0.1.26 | mit der Schnittstelle | 277 | 99 bis 114 |
| 0.1.26 | ohne die Schnittstelle, nach den Starts mit ihr | 270 | 101 bis 102 |

Mit 0.1.26 wird hinter der Schnittstelle nach dem ersten Start nichts neu kompiliert.

### Speicher mit 24 Seiten in 0.1.26

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version, mit der
Schnittstelle. 0.1.25 hatte in diesem Durchgang gerade seine Standardbibliothek vorbereitet, die
Bibliothek von 0.1.26 war vorher vorbereitet, deshalb beginnt der Analyseprozess von 0.1.25 höher.

| Gemessen nach | 0.1.25, Server | 0.1.26, Server | 0.1.25, Analyseprozess | 0.1.26, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 51.2 MiB | 27.2 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.4 MiB | 76.4 MiB | 115.4 MiB | 127.0 MiB |
| der ersten Änderung jeder Seite | 82.5 MiB | 82.5 MiB | 133.4 MiB | 133.0 MiB |
| der zweiten Änderung jeder Seite | 82.7 MiB | 82.7 MiB | 137.4 MiB | 133.8 MiB |

## 0.1.25

Gemessen am 2026-12-20 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.24. Was sich geändert hat, betrifft allein einen Server mit der Schnittstelle für Programme: Der
Lader der Analyse beantwortet eine abgelehnte Datei mit einem Quelltext, der Analyseprozess arbeitet
in einem leeren Ordner des Caches, den er vor jeder Vorbereitung prüft, und der Ort einer Diagnose
wird aus ihrem Namen gebildet. Ohne die Schnittstelle nimmt eine Anfrage den Weg wie bisher. Deshalb
liefen nur die beiden Phasen von `measure.py`, die die Analyse hinter der Schnittstelle berühren:
`pages`, im Wechsel mit 0.1.24, wie von crates.io installiert, und `interface`, mit 0.1.25 allein,
wie bei 0.1.24.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,595,336 Bytes, der Build des Commits `55f4e1f`, dessen Programm das von `60769f1` ist |
| Verglichen mit | `rusterpret` 0.1.24, wie es von crates.io installiert wird, 2,592,232 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang von `measure.py` am 2026-12-20 von 18:05 bis 18:14. Die Phase `pages` wartet auf nichts und lief bei einer Last von 5.8 bis 6.4, während andere Agenten auf der Maschine bauten; jeder Lauf von `interface` wartete auf eine Last unter 0.9, die alle drei erreichten, der erste nach 260 s, und andere Prozesse nutzten währenddessen 0.11 bis 0.17 Prozessoren |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Phase wurde mit `measure.py` des Repositorys auf dem Commit `55f4e1f` gemessen, aus einem
eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie lief, hat der Entwickler nichts
gebaut und nichts getestet. Der Benchmark und die Phasen `written`, `older_written`, `reread`,
`starts`, `pause`, `long`, `endurance`, `playground` und `install` liefen nicht: Keine von ihnen
erreicht den geänderten Code außer über die Analyse hinter der Schnittstelle, die `interface` misst.
Die Rohausgabe liegt in `research/2026-12-20-0.1.25/measurement/`.

### Derselbe Aufruf auf vier Wegen in 0.1.25

Drei Läufe der Phase `interface` mit 0.1.25 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert. Die Tabelle von 0.1.24 unten stammt aus dessen eigenem Durchgang, drei Stunden
vorher, die beiden sind also kein Vergleich im Wechsel.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.319 bis 0.366 | 0.369 bis 0.405 | 0.694 bis 0.875 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.383 bis 0.421 | 0.414 bis 0.477 | 0.690 bis 0.738 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.437 bis 0.446 | 0.470 bis 0.530 | 0.684 bis 0.872 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.115 bis 0.119 | 0.193 bis 0.207 | 0.253 bis 0.268 |
| Browser: GET | `/large` | 196 | 2000 | 0.559 bis 0.570 | 0.602 bis 0.637 | 1.093 bis 1.217 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.616 bis 0.620 | 0.706 bis 0.725 | 1.155 bis 1.366 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.641 bis 0.646 | 0.730 bis 0.752 | 1.161 bis 1.300 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.290 bis 0.301 | 0.562 bis 0.651 | 0.647 bis 0.740 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.090 bis 7.340 | 0.097 bis 0.141 | 72.076 bis 241.385 | 6.983 bis 7.194 |
| HTTP-API | `/small` | 7.563 bis 7.711 | 0.477 bis 0.543 | 0.701 bis 120.320 | 7.078 bis 7.168 |
| MCP über HTTP | `/small` | 7.711 bis 7.767 | 0.532 bis 0.574 | 83.293 bis 141.677 | 7.147 bis 7.196 |
| MCP über die Standardeingabe | `/small` | 6.832 bis 6.929 | 0.116 bis 0.129 | 0.274 bis 20.120 | 6.697 bis 6.778 |
| Browser | `/large` | 37.003 bis 38.072 | 0.224 bis 0.227 | 0.288 bis 0.923 | 36.791 bis 37.858 |
| HTTP-API | `/large` | 37.564 bis 38.215 | 0.810 bis 0.821 | 1.090 bis 1.105 | 36.717 bis 37.361 |
| MCP über HTTP | `/large` | 37.390 bis 37.953 | 0.852 bis 0.861 | 1.154 bis 288.413 | 36.555 bis 37.157 |
| MCP über die Standardeingabe | `/large` | 36.499 bis 36.660 | 0.236 bis 0.262 | 0.375 bis 0.895 | 36.230 bis 36.432 |

Neben dem Durchgang von 0.1.24 dauert die Anfrage nach dem Speichern der Seite mit 8 Zeilen über die
HTTP-API 7.078 bis 7.168 ms, wo dieser Durchgang 7.005 bis 7.103 ms hatte, und der Seite mit 196
Zeilen 36.717 bis 37.361 ms, wo er 36.090 bis 36.628 ms hatte; über die Standardeingabe 36.230 bis
36.432 ms, wo er 37.389 bis 39.914 ms hatte. Die neue Arbeit einer Vorbereitung ist ein Wechsel des
Ordners und ein Blick in einen leeren Ordner. Ob die Unterschiede daher kommen oder von den Stunden
zwischen den Durchgängen, wurde nicht gemessen; ein Vergleich im Wechsel gehört zu 0.1.27.

### Speicher mit 24 Seiten in 0.1.25

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version, mit der
Schnittstelle. 0.1.24 hatte in diesem Durchgang gerade seine Standardbibliothek vorbereitet, die
Bibliothek von 0.1.25 war vorher vorbereitet, deshalb beginnt der Analyseprozess von 0.1.24 höher.

| Gemessen nach | 0.1.24, Server | 0.1.25, Server | 0.1.24, Analyseprozess | 0.1.25, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 51.0 MiB | 27.2 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.4 MiB | 76.4 MiB | 126.2 MiB | 125.1 MiB |
| der ersten Änderung jeder Seite | 82.5 MiB | 82.5 MiB | 130.6 MiB | 130.2 MiB |
| der zweiten Änderung jeder Seite | 82.7 MiB | 82.7 MiB | 134.4 MiB | 136.3 MiB |

## 0.1.24

Gemessen am 2026-12-20 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.23. Was sich geändert hat, betrifft einen Server mit der Schnittstelle für Programme: Dort
schreibt die Analyse einen Platzhalter für einen Ort außerhalb des bedienten Ordners, ein Crate wird
mit anderen Argumenten und einer geleerten Umgebung in einen eigenen Ordner von cargo kompiliert,
und der Text einer Diagnose geht durch die Ersetzung der Pfade. Ohne die Schnittstelle nimmt eine
Anfrage den Weg wie bisher. 0.1.24 wird mit 0.1.23 verglichen, wie von crates.io installiert, im
Wechsel im Benchmark und in den Phasen `pause` und `pages`, in denen `measure.py` beide Programme
ausführt, und beim Start eines Projekts, dessen Crate neu kompiliert wird, mit `cascade.sh`.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,592,016 Bytes, der Build des Commits `d25421b` |
| Verglichen mit | `rusterpret` 0.1.23, wie es von crates.io installiert wird, 2,528,664 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang von `measure.py` am 2026-12-20 von 13:56 bis 14:49, mit einer Schwelle von 2.0 statt 0.9, weil ein Prozess eines anderen Nutzers die ganze Zeit einen Prozessor belegte. Alle 30 Wartezeiten erreichten die Schwelle, die längste nach 100 Sekunden |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Phase wurde mit `measure.py` des Repositorys auf dem Commit `d25421b` gemessen, aus einem
eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie lief, hat der Entwickler nichts
gebaut und nichts getestet; die Commits danach ändern nur Dokumente und Aufzeichnungen. Jede Tabelle
nennt den niedrigsten und den höchsten Wert aus drei Läufen, in Millisekunden, sofern eine Spalte
nichts anderes sagt, außer der Tabelle der einmaligen Einrichtung, mit einem Wert je Lauf, der
Tabelle der Phase `pause`, mit 15 Starts je Zeile, und der mit 24 Seiten, mit einem Lauf je Version.
Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks aus dem Seitencache entfernt.
Die Phasen `written`, `older_written`, `reread`, `starts`, `long` und `endurance` liefen nicht. Ein
erster Durchgang wurde vor seinem ersten Lauf gestoppt: Das neue Programm trug noch die Nummer
0.1.23 und hätte sich den Cache-Ordner des älteren geteilt. Die Rohausgabe liegt in
`research/2026-12-20-0.1.24/measurement/`.

### Anfragen in 0.1.24

Der Benchmark aus `tests/acceptance.rs`, drei Läufe gegen 0.1.23 und drei gegen 0.1.24, im Wechsel.
Der Prozess eines anderen Nutzers hielt während des ganzen Durchgangs einen Prozessor beschäftigt,
für beide Programme gleich. Der Benchmark bedient ohne die Schnittstelle. Wo die beiden Programme
über die Streuung ihrer Läufe hinaus auseinanderliegen, nennt der Changelog von 0.1.24 die Zeile.

| Messung | Messwerte pro Lauf | 0.1.23 Median | 0.1.23 p95 | 0.1.24 Median | 0.1.24 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.067 bis 7.558 | 9.100 bis 10.398 | 6.924 bis 7.322 | 7.508 bis 10.134 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 36.240 bis 37.085 | 47.019 bis 47.647 | 37.057 bis 37.984 | 49.461 bis 54.439 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.164 bis 0.203 | 0.219 bis 0.248 | 0.153 bis 0.203 | 0.199 bis 0.227 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.550 bis 6.671 | 7.469 bis 9.024 | 6.484 bis 6.771 | 7.266 bis 9.486 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.297 bis 8.370 | 9.342 bis 11.745 | 8.238 bis 8.431 | 9.280 bis 11.298 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.459 bis 10.558 | 11.444 bis 15.438 | 10.365 bis 10.398 | 10.948 bis 14.947 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.644 bis 38.472 | 47.430 bis 50.482 | 37.075 bis 39.309 | 47.396 bis 49.829 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.547 bis 25.725 | 27.482 bis 34.886 | 25.556 bis 25.616 | 30.211 bis 34.776 |
| Anfrage `fib(27)`, interpretiert | 30 | 31.796 bis 32.547 | 33.456 bis 44.873 | 31.268 bis 31.491 | 32.176 bis 32.566 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.559 bis 0.620 | 0.572 bis 0.653 | 0.586 bis 0.615 | 0.595 bis 0.624 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 490.649 bis 497.616 | 501.025 bis 504.651 | 483.336 bis 484.534 | 489.046 bis 494.029 |

| Messung | Messwerte pro Lauf | 0.1.23 Median | 0.1.23 p95 | 0.1.24 Median | 0.1.24 p95 | 0.1.24 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 66.987 bis 67.096 | 68.051 bis 89.322 | 66.954 bis 67.092 | 67.544 bis 77.927 | 89.441 bis 111.697 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.390 bis 0.422 | 0.484 bis 0.646 | 0.402 bis 0.417 | 0.492 bis 0.751 | 0.928 bis 1.023 |
| Liste, aus der Ablage gelesen | 300 | 0.366 bis 0.391 | 0.390 bis 0.668 | 0.365 bis 0.389 | 0.419 bis 0.459 | 0.680 bis 1.781 |

Die erste Anfrage nach einer Pause, 15 Starts je Zeile.

| Pause vor der ersten Anfrage | 0.1.23 Median | 0.1.23 niedrigster und höchster Wert | 0.1.24 Median | 0.1.24 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 36.3 | 35.0 bis 863.1 | 36.3 | 35.0 bis 53.2 |
| 0.2 Sekunden | 27.4 | 25.6 bis 40.4 | 27.2 | 25.8 bis 43.3 |
| 0.5 Sekunden | 27.2 | 25.5 bis 39.7 | 27.2 | 25.9 bis 30.1 |
| 1.0 Sekunden | 27.4 | 26.1 bis 42.1 | 27.8 | 26.6 bis 42.1 |

### Gewöhnliche Seiten in 0.1.24

Die Seiten der Tests, je 2,000-mal angefragt.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.23 | Schritte pro Anfrage, 0.1.24 | 0.1.23 Median | 0.1.24 Median | 0.1.24 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.144 bis 0.178 | 0.157 bis 0.178 | 0.187 bis 0.229 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.210 bis 0.224 | 0.215 bis 0.246 | 0.324 bis 0.341 | 0.34 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9957 | 9957 | 0.322 bis 0.370 | 0.311 bis 0.352 | 0.378 bis 0.539 | 0.59 bis 0.60 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.384 bis 0.417 | 0.365 bis 0.378 | 0.630 bis 0.637 | 1.38 bis 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 bis 0.380 | 0.372 bis 0.405 | 0.476 bis 0.639 | 1.68 bis 1.73 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.446 bis 0.458 | 0.437 bis 0.452 | 0.763 bis 0.775 | 1.91 bis 1.98 |
| `system.rs` | 101 | 39664 bis 39887 | 39771 bis 39911 | 0.479 bis 0.491 | 0.472 bis 0.518 | 0.515 bis 0.838 | 1.31 bis 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 bis 0.839 | 0.788 bis 0.817 | 0.861 bis 0.947 | 4.75 bis 4.78 |
| `collections.rs` | 127 | 130905 | 130905 | 1.024 bis 1.040 | 0.987 bis 1.007 | 1.052 bis 1.141 | 5.52 bis 5.95 |
| `math.rs` | 189 | 392548 | 392548 | 3.221 bis 3.346 | 3.117 bis 3.214 | 3.253 bis 4.340 | 26.78 bis 27.07 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.646 bis 8.713 | 8.373 bis 8.431 | 9.610 bis 9.755 | 83.35 bis 91.26 |

### Derselbe Aufruf auf vier Wegen in 0.1.24

Drei Läufe der Phase `interface` mit 0.1.24 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.309 bis 0.362 | 0.378 bis 0.403 | 0.660 bis 0.805 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.383 bis 0.411 | 0.415 bis 0.437 | 0.583 bis 0.737 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.404 bis 0.432 | 0.434 bis 0.462 | 0.742 bis 1.054 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.101 bis 0.116 | 0.109 bis 0.123 | 0.156 bis 0.247 |
| Browser: GET | `/large` | 196 | 2000 | 0.556 bis 0.629 | 0.584 bis 0.667 | 1.083 bis 1.141 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.608 bis 0.630 | 0.649 bis 0.689 | 1.030 bis 1.682 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.560 bis 0.634 | 0.621 bis 0.708 | 1.110 bis 1.284 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.286 bis 0.295 | 0.306 bis 0.556 | 0.371 bis 0.705 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.035 bis 7.218 | 0.089 bis 0.134 | 0.213 bis 24.511 | 6.919 bis 7.082 |
| HTTP-API | `/small` | 7.455 bis 7.606 | 0.443 bis 0.508 | 0.662 bis 53.714 | 7.005 bis 7.103 |
| MCP über HTTP | `/small` | 7.435 bis 7.744 | 0.480 bis 0.547 | 0.662 bis 0.902 | 6.968 bis 7.168 |
| MCP über die Standardeingabe | `/small` | 6.774 bis 6.889 | 0.118 bis 0.134 | 18.439 bis 23.521 | 6.641 bis 6.768 |
| Browser | `/large` | 36.349 bis 37.457 | 0.165 bis 0.184 | 0.311 bis 0.549 | 36.154 bis 37.225 |
| HTTP-API | `/large` | 36.696 bis 37.407 | 0.658 bis 0.807 | 0.945 bis 1.023 | 36.090 bis 36.628 |
| MCP über HTTP | `/large` | 36.735 bis 37.781 | 0.692 bis 0.842 | 1.014 bis 1.058 | 36.057 bis 36.963 |
| MCP über die Standardeingabe | `/large` | 37.645 bis 40.130 | 0.229 bis 0.236 | 0.351 bis 0.462 | 37.389 bis 39.914 |

### Der Playground in 0.1.24

Drei Läufe der Phase `playground`, mit 15 Sitzungen.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 8.217 bis 8.752 | 8.934 bis 9.221 | 9.016 bis 9.825 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 73.202 bis 73.706 | 75.519 bis 81.256 | 76.858 bis 91.931 |
| Eine unveränderte Vorschau | 2000 | 0.411 bis 0.510 | 0.484 bis 0.527 | 0.939 bis 1.077 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 23.811 bis 25.771 | 26.663 bis 32.535 | 35.236 bis 36.987 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.590 bis 11.265 | 11.335 bis 11.821 | 11.577 bis 16.007 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 71.781 bis 74.179 | 79.472 bis 87.807 | 84.153 bis 89.834 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.362 bis 0.382 | 0.448 bis 0.534 | 0.923 bis 1.088 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.471 bis 23.605 | 26.340 bis 27.828 | 34.660 bis 36.387 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.8 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 97.2 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 129.9 bis 130.0 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 144.2 bis 145.3 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 29.5 MiB |

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.24

Das Projekt des ersten Crates, `strsim` 0.11.1 aus einer Verzeichnisquelle: die Phase `crates` des
Durchgangs, mit 0.1.24 allein und ohne die Schnittstelle. Dieselbe Tabelle von 0.1.23 wurde in deren
eigenem Durchgang gemessen und steht in deren Abschnitt; im Wechsel liefen die beiden nicht.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 373.10 bis 407.51 | 373.10 bis 407.51 | 373.10 bis 407.51 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 363.00 bis 398.00 | 363.00 bis 398.00 | 363.00 bis 398.00 |
| Die späteren Starts auf demselben Projekt | 4 | 117.86 bis 128.58 | 125.05 bis 128.71 | 125.05 bis 128.71 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 108.00 bis 112.00 | 110.00 bis 113.00 | 110.00 bis 113.00 |
| Eine unveränderte Anfrage | 2000 | 0.40 bis 0.46 | 0.57 bis 0.60 | 39.10 bis 40.19 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 7.46 bis 7.65 | 8.34 bis 10.16 | 11.77 bis 38.61 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 115.34 bis 117.09 | 121.67 bis 131.93 | 124.60 bis 157.60 |

### Eine frische Installation unter Linux in 0.1.24

Eine frische Installation des Checkouts auf `d25421b`, drei Läufe: rustup, die Toolchain, `cargo
install`, der erste Start und dann die Anfragen zweier Seiten.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.6 s | 0.6 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 23.4 s | 18.4 s | 23.8 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 14.3 s | 14.2 s | 14.2 s |
| Größe des installierten Befehls | 2,596,632 Bytes | 2,596,536 Bytes | 2,596,584 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 18.55 s | 14.84 s | 18.34 s |
| Davon die Vorbereitung der Standardbibliothek | 18.53 s | 14.83 s | 18.33 s |
| Größe des Cache-Ordners danach | 105,976,707 Bytes | 105,976,770 Bytes | 105,976,871 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 113.22 ms | 124.06 ms | 125.68 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 31.19 bis 31.87 | 32.75 bis 40.54 | 50.11 bis 52.09 | 52.00 bis 56.88 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.289 bis 0.294 | 0.357 bis 0.360 | 0.449 bis 0.504 | 0.506 bis 0.641 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.042 bis 6.154 | 7.038 bis 7.698 | 22.502 bis 22.710 | 23.299 bis 24.002 |
| Das Speichern selbst | 200 | 0.076 bis 0.078 | 5.201 bis 15.590 | 0.077 bis 0.081 | 0.157 bis 0.246 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.168 bis 6.256 | 11.935 bis 22.185 | 22.623 bis 22.827 | 23.405 bis 24.278 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 93.2 bis 93.3 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 160.6 bis 162.4 MiB |  |

### Speicher mit 24 Seiten in 0.1.24

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version.

| Gemessen nach | 0.1.23, Server | 0.1.24, Server | 0.1.23, Analyseprozess | 0.1.24, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 27.1 MiB | 27.0 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.4 MiB | 76.4 MiB | 123.4 MiB | 126.2 MiB |
| der ersten Änderung jeder Seite | 82.5 MiB | 82.5 MiB | 133.8 MiB | 132.7 MiB |
| der zweiten Änderung jeder Seite | 82.8 MiB | 82.7 MiB | 138.2 MiB | 135.4 MiB |

### Ein Crate, das hinter der Schnittstelle neu kompiliert wird, in 0.1.24

Eine Seite, die ein Crate von 1,311 Zeilen nutzt, die Quelle von `strsim` 0.11.1 mit einer Funktion
mehr, das von einem Crate von drei Zeilen abhängt, das `option_env!("HOME")` fragt, beide in einer
Verzeichnisquelle unterhalb des Cargo-Home, mit `research/2026-12-20-0.1.24/cascade.sh`: acht Starts
des Servers mit der Schnittstelle und danach acht ohne sie, jeder mit der vorbereiteten
Standardbibliothek, zuerst mit 0.1.23 wie installiert und dann mit 0.1.24. Die Zeit ist die, die der
Server für die Vorbereitung der Abhängigkeiten ausgibt, in Millisekunden. Der erste Start eines
Programms kompiliert die beiden Crates. Danach kompiliert 0.1.24 mit der Schnittstelle beide bei
jedem Start neu: Der Compiler eines Crates bekommt `HOME` nicht mehr, cargo hat es und hält das
Crate für veraltet, und das Crate darüber mit ihm. Ohne die Schnittstelle, und mit 0.1.23 in beiden
Modi, wird nichts neu kompiliert. 0.1.23 hat einen Ordner von cargo für beide Modi, sodass sein
erster Start ohne die Schnittstelle nichts kompiliert; 0.1.24 hat einen je Modus und kompiliert die
Crates dort noch einmal. Ein Durchgang, nachdem der Durchgang von `measure.py` geendet hatte;
`cascade.txt` und `cascade-0.1.23.txt` enthalten jeden Start.

| Programm | Modus | Erster Start | Die sieben Starts danach |
| --- | --- | ---: | ---: |
| 0.1.23 | mit der Schnittstelle | 268 | 99 bis 103 |
| 0.1.23 | ohne die Schnittstelle, nach den Starts mit ihr | 101 | 100 bis 103 |
| 0.1.24 | mit der Schnittstelle | 267 | 197 bis 213 |
| 0.1.24 | ohne die Schnittstelle, nach den Starts mit ihr | 279 | 100 bis 108 |

## 0.1.23

Gemessen am 2026-12-19 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.22. Was sich geändert hat, betrifft eine Anfrage, die scheitert: Jede Funktion einer Seite und
einer lokalen Bibliothek trägt den Ort jedes ihrer Befehle, jeder Aufruf merkt sich, wo er gemacht
wurde, und eine scheiternde Anfrage baut das Glied `error` mit ihrer Aufrufkette. Eine Anfrage, die
antwortet, nimmt den Weg wie bisher, mit einem Speichervorgang mehr je Aufruf. 0.1.23 wird mit
0.1.22 verglichen, wie von crates.io installiert, im Wechsel im Benchmark und in den Phasen `pause`
und `pages`, in denen `measure.py` beide Programme ausführt, und im Wechsel auf Seiten, die bei
jeder Anfrage scheitern, mit `errors.py`.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,528,600 Bytes, der Build des Commits `873a999` |
| Verglichen mit | `rusterpret` 0.1.22, wie es von crates.io installiert wird, 2,471,544 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang von `measure.py` am 2026-12-19 von 14:25 bis 15:19, mit einer Schwelle von 2.0 statt 0.9, weil ein Prozess eines anderen Nutzers die ganze Zeit einen Prozessor belegte. Alle 30 Wartezeiten erreichten die Schwelle, die längste nach 125 Sekunden |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Phase wurde mit `measure.py` des Repositorys auf dem Commit `873a999` gemessen, aus einem
eigenen Arbeitsbaum, in dem nichts bearbeitet wurde, und solange sie lief, hat der Entwickler nichts
gebaut und nichts getestet; die Commits danach ändern nur Dokumente. Jede Tabelle nennt den
niedrigsten und den höchsten Wert aus drei Läufen, in Millisekunden, sofern eine Spalte nichts
anderes sagt, außer der Tabelle der einmaligen Einrichtung, mit einem Wert je Lauf, der Tabelle der
Phase `pause`, mit 15 Starts je Zeile, und der mit 24 Seiten, mit einem Lauf je Version. Die
vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks aus dem Seitencache entfernt. Die
Phasen `written`, `older_written`, `reread`, `starts`, `long` und `endurance` liefen nicht. Ein
erster Durchgang, auf `a07c2e6` begonnen, wurde abgebrochen und verworfen, weil der Entwickler baute
und Tests laufen ließ, während er maß. Zwei Durchgänge auf `c2b8dc0` zeigten, dass die erste Anfrage
nach einer Änderung einer Seite 2.6 ms länger dauerte als mit 0.1.22; die Ursache wurde in `873a999`
behoben (`research/2026-12-19-0.1.23/regression/`), und dieser Durchgang lief danach. Die Rohausgabe
liegt in `research/2026-12-19-0.1.23/measurement/`.

### Anfragen in 0.1.23

Der Benchmark aus `tests/acceptance.rs`, drei Läufe gegen 0.1.22 und drei gegen 0.1.23, im Wechsel.
Der Prozess eines anderen Nutzers hielt während des ganzen Durchgangs einen Prozessor beschäftigt,
für beide Programme gleich. Wo die beiden Programme über die Streuung ihrer Läufe hinaus
auseinanderliegen, nennt der Changelog von 0.1.23 die Zeile. Eine Zeile zeigt zwei Lagen, die nicht
dem Programm folgen: Eine unveränderte Anfrage der 7-zeiligen Seite dauerte in diesem Durchgang
0.145 bis 0.147 ms mit 0.1.22 und 0.158 bis 0.193 ms mit 0.1.23, und im Durchgang davor 0.190 bis
0.196 ms mit 0.1.22 und 0.153 bis 0.184 ms mit dem Build von `c2b8dc0`, dessen Weg einer Anfrage
derselbe Code ist. Von den zwölf Läufen liegen fünf bei 0.145 bis 0.158 ms und sieben bei 0.168 bis
0.196 ms, drei und vier von jedem Programm. Die Ursache wurde nicht bestimmt.

| Messung | Messwerte pro Lauf | 0.1.22 Median | 0.1.22 p95 | 0.1.23 Median | 0.1.23 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 7.175 bis 7.690 | 10.560 bis 11.276 | 6.810 bis 7.408 | 7.296 bis 8.456 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 37.014 bis 37.836 | 50.316 bis 53.452 | 35.768 bis 37.626 | 50.954 bis 51.810 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.145 bis 0.147 | 0.169 bis 0.191 | 0.158 bis 0.193 | 0.224 bis 0.240 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.443 bis 6.688 | 7.274 bis 8.781 | 6.520 bis 6.650 | 7.609 bis 9.921 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.123 bis 8.329 | 9.396 bis 11.698 | 8.164 bis 8.415 | 9.431 bis 10.041 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.235 bis 10.362 | 11.800 bis 14.935 | 10.303 bis 10.418 | 11.618 bis 15.177 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 37.486 bis 39.033 | 47.536 bis 49.130 | 36.375 bis 36.724 | 42.316 bis 46.191 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.403 bis 25.825 | 28.685 bis 34.692 | 25.561 bis 25.768 | 29.618 bis 37.383 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.129 bis 34.294 | 34.379 bis 35.507 | 31.855 bis 32.231 | 32.933 bis 45.046 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.535 bis 0.559 | 0.544 bis 0.566 | 0.542 bis 0.552 | 0.549 bis 0.560 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 517.060 bis 524.407 | 524.324 bis 530.158 | 488.835 bis 491.382 | 500.124 bis 516.479 |

| Messung | Messwerte pro Lauf | 0.1.22 Median | 0.1.22 p95 | 0.1.23 Median | 0.1.23 p95 | 0.1.23 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 66.998 bis 67.074 | 67.500 bis 68.194 | 67.044 bis 67.140 | 68.288 bis 101.954 | 78.652 bis 200.877 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.401 bis 0.417 | 0.486 bis 0.704 | 0.389 bis 0.418 | 0.496 bis 0.695 | 0.954 bis 1.320 |
| Liste, aus der Ablage gelesen | 300 | 0.375 bis 0.382 | 0.411 bis 0.672 | 0.361 bis 0.386 | 0.425 bis 0.673 | 0.684 bis 0.764 |

Die erste Anfrage nach einer Pause, 15 Starts je Zeile.

| Pause vor der ersten Anfrage | 0.1.22 Median | 0.1.22 niedrigster und höchster Wert | 0.1.23 Median | 0.1.23 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 36.7 | 35.6 bis 898.1 | 37.1 | 35.2 bis 60.6 |
| 0.2 Sekunden | 31.4 | 25.8 bis 43.7 | 27.5 | 25.8 bis 42.0 |
| 0.5 Sekunden | 27.9 | 26.0 bis 41.3 | 27.5 | 26.0 bis 42.4 |
| 1.0 Sekunden | 28.3 | 26.2 bis 42.3 | 27.5 | 26.4 bis 43.4 |

### Gewöhnliche Seiten in 0.1.23

Die Seiten der Tests, je 2,000-mal angefragt.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.22 | Schritte pro Anfrage, 0.1.23 | 0.1.22 Median | 0.1.23 Median | 0.1.23 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.176 bis 0.196 | 0.146 bis 0.197 | 0.176 bis 0.257 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.214 bis 0.253 | 0.240 bis 0.258 | 0.289 bis 0.336 | 0.33 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9957 | 9957 | 0.329 bis 0.340 | 0.335 bis 0.355 | 0.359 bis 0.564 | 0.51 bis 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 bis 0.382 | 0.369 bis 0.403 | 0.478 bis 0.633 | 1.29 bis 1.34 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.365 bis 0.415 | 0.354 bis 0.417 | 0.534 bis 0.627 | 1.63 bis 1.68 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.458 bis 0.493 | 0.437 bis 0.441 | 0.529 bis 0.763 | 1.86 bis 1.93 |
| `system.rs` | 101 | 39664 bis 39887 | 39664 bis 39834 | 0.487 bis 0.526 | 0.474 bis 0.562 | 0.595 bis 0.840 | 1.30 bis 1.37 |
| `details.rs` | 212 | 83337 | 83337 | 0.819 bis 0.859 | 0.795 bis 0.840 | 0.820 bis 0.939 | 4.56 bis 4.67 |
| `collections.rs` | 127 | 130905 | 130905 | 1.054 bis 1.101 | 1.012 bis 1.026 | 1.063 bis 1.201 | 5.34 bis 5.53 |
| `math.rs` | 189 | 392548 | 392548 | 3.374 bis 3.404 | 3.115 bis 3.198 | 3.231 bis 3.842 | 25.87 bis 26.17 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.911 bis 9.426 | 8.305 bis 8.394 | 9.399 bis 9.557 | 82.91 bis 88.84 |

### Derselbe Aufruf auf vier Wegen in 0.1.23

Drei Läufe der Phase `interface` mit 0.1.23 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.363 bis 0.400 | 0.389 bis 0.504 | 0.668 bis 0.869 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.375 bis 0.414 | 0.438 bis 0.448 | 0.617 bis 0.951 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.390 bis 0.435 | 0.449 bis 0.492 | 0.598 bis 0.656 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.116 bis 0.119 | 0.124 bis 0.214 | 0.193 bis 0.279 |
| Browser: GET | `/large` | 196 | 2000 | 0.554 bis 0.619 | 0.589 bis 0.899 | 1.014 bis 1.219 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.569 bis 0.609 | 0.660 bis 0.684 | 1.039 bis 1.122 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.631 bis 0.638 | 0.701 bis 0.781 | 1.212 bis 1.378 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.285 bis 0.302 | 0.541 bis 0.548 | 0.635 bis 0.654 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.124 bis 7.288 | 0.121 bis 0.136 | 0.218 bis 37.779 | 6.992 bis 7.149 |
| HTTP-API | `/small` | 7.449 bis 7.639 | 0.393 bis 0.530 | 0.825 bis 63.214 | 7.043 bis 7.117 |
| MCP über HTTP | `/small` | 7.535 bis 7.765 | 0.407 bis 0.556 | 0.710 bis 64.288 | 7.089 bis 7.216 |
| MCP über die Standardeingabe | `/small` | 6.825 bis 6.987 | 0.117 bis 0.137 | 18.174 bis 35.742 | 6.686 bis 6.841 |
| Browser | `/large` | 36.882 bis 37.354 | 0.187 bis 0.212 | 0.430 bis 0.443 | 36.685 bis 37.137 |
| HTTP-API | `/large` | 37.236 bis 37.497 | 0.759 bis 0.792 | 1.021 bis 1.063 | 36.424 bis 36.673 |
| MCP über HTTP | `/large` | 37.096 bis 37.680 | 0.816 bis 0.828 | 1.013 bis 189.366 | 36.294 bis 36.918 |
| MCP über die Standardeingabe | `/large` | 40.460 bis 40.955 | 0.237 bis 0.313 | 0.384 bis 4.601 | 40.213 bis 40.735 |

### Der Playground in 0.1.23

Drei Läufe der Phase `playground`, mit 15 Sitzungen.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 8.142 bis 8.603 | 8.879 bis 9.275 | 9.168 bis 10.337 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 72.127 bis 72.607 | 75.405 bis 76.410 | 76.373 bis 89.161 |
| Eine unveränderte Vorschau | 2000 | 0.511 bis 0.590 | 0.530 bis 0.773 | 1.083 bis 1.243 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 24.302 bis 24.485 | 27.815 bis 33.815 | 35.303 bis 43.314 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.815 bis 11.189 | 11.826 bis 11.966 | 11.979 bis 12.518 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 70.851 bis 72.585 | 72.543 bis 85.809 | 72.552 bis 86.312 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.374 bis 0.389 | 0.448 bis 0.462 | 0.863 bis 1.019 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.314 bis 23.693 | 26.668 bis 30.857 | 32.359 bis 35.304 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.8 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 97.1 bis 97.2 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 129.9 bis 130.0 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 144.9 bis 145.1 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 29.5 bis 29.6 MiB |

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.23

Das Projekt des ersten Crates, `strsim` 0.11.1 aus einer Verzeichnisquelle: die Phase `crates` des
Durchgangs, mit 0.1.23 allein. Dieselbe Tabelle von 0.1.22 wurde in deren eigenem Durchgang gemessen
und steht weiter oben; im Wechsel liefen die beiden diesmal nicht.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 391.69 bis 448.32 | 391.69 bis 448.32 | 391.69 bis 448.32 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 383.00 bis 439.00 | 383.00 bis 439.00 | 383.00 bis 439.00 |
| Die späteren Starts auf demselben Projekt | 4 | 114.85 bis 125.31 | 116.30 bis 127.26 | 116.30 bis 127.26 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 106.00 bis 108.00 | 107.00 bis 108.00 | 107.00 bis 108.00 |
| Eine unveränderte Anfrage | 2000 | 0.39 bis 0.41 | 0.49 bis 0.53 | 39.04 bis 39.46 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 7.46 bis 7.59 | 7.94 bis 8.52 | 10.57 bis 35.36 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 114.94 bis 115.69 | 117.57 bis 122.29 | 122.44 bis 139.87 |

### Eine frische Installation unter Linux in 0.1.23

Eine frische Installation des Checkouts auf `873a999`, drei Läufe: rustup, die Toolchain, `cargo
install`, der erste Start und dann die Anfragen zweier Seiten.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.7 s | 0.8 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 22.1 s | 20.4 s | 23.6 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 14.4 s | 14.1 s | 14.5 s |
| Größe des installierten Befehls | 2,532,928 Bytes | 2,532,880 Bytes | 2,533,016 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 18.16 s | 14.84 s | 19.23 s |
| Davon die Vorbereitung der Standardbibliothek | 18.15 s | 14.82 s | 19.21 s |
| Größe des Cache-Ordners danach | 105,969,160 Bytes | 105,969,209 Bytes | 105,969,259 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 127.20 ms | 122.24 ms | 116.16 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 31.12 bis 31.28 | 33.71 bis 40.67 | 51.00 bis 51.79 | 58.67 bis 61.65 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.290 bis 0.297 | 0.359 bis 0.393 | 0.373 bis 0.495 | 0.499 bis 0.549 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 5.990 bis 6.253 | 6.658 bis 7.301 | 22.735 bis 23.389 | 24.411 bis 31.303 |
| Das Speichern selbst | 200 | 0.075 bis 0.086 | 0.135 bis 3.618 | 0.144 bis 0.153 | 0.198 bis 0.245 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.101 bis 6.343 | 6.964 bis 11.959 | 22.895 bis 23.504 | 24.500 bis 31.429 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 6 ms | 9 bis 10 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 93.2 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 161.0 bis 161.7 MiB |  |

### Speicher mit 24 Seiten in 0.1.23

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version.

| Gemessen nach | 0.1.22, Server | 0.1.23, Server | 0.1.22, Analyseprozess | 0.1.23, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.4 MiB | 119.6 MiB | 126.1 MiB |
| der ersten Änderung jeder Seite | 82.1 MiB | 82.5 MiB | 133.5 MiB | 134.9 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.8 MiB | 134.1 MiB | 135.0 MiB |

### Eine Anfrage, die scheitert, in 0.1.23

Seiten, die bei jeder Anfrage scheitern, neben einer, die antwortet, jede über den Weg des Browsers
und über die HTTP-API angefragt, 0.1.22 wie installiert und 0.1.23 im Wechsel, drei Durchgänge mit
`research/2026-12-19-0.1.23/errors.py`: 2,000 Aufrufe einer Seite je Durchgang, 200 der letzten.
`fine` antwortet. `short` läuft in einer Funktion über, die `run` aufruft. `chained` läuft unter 100
verschachtelten Aufrufen über. `deep` ruft sich selbst auf, bis zur Grenze von 1,000 Aufrufen. Die
Tabelle nennt den niedrigsten und den höchsten Wert der drei Durchgänge; die Bytes sind die der
ganzen Antwort, die über die HTTP-API in 0.1.23 das Glied `error` enthält.

Diese drei Durchgänge liefen, während ein anderer Agent auf der Maschine baute, bei einer Lastzahl
von 10.5 bis 12.9; sie liefen einmal und sind keine Messung einer ruhigen Maschine.

| Seite | Weg | Status | Bytes, 0.1.22 | Bytes, 0.1.23 | 0.1.22 Median | 0.1.23 Median | 0.1.23 p95 | Anfragen pro Sekunde, 0.1.22 | Anfragen pro Sekunde, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Browser: GET | 200 | 1 | 1 | 0.293 bis 0.343 | 0.340 bis 0.342 | 0.358 bis 0.360 | 2282 bis 3251 | 2666 bis 2862 |
| `fine` | HTTP-API: run | 200 | 314 | 314 | 0.302 bis 0.364 | 0.304 bis 0.363 | 0.371 bis 0.378 | 2686 bis 3172 | 2682 bis 3066 |
| `short` | Browser: GET | 500 | 93 | 93 | 0.354 bis 0.409 | 0.349 bis 0.420 | 0.437 bis 0.525 | 2397 bis 2717 | 2340 bis 2630 |
| `short` | HTTP-API: run | 500 | 496 | 873 | 0.372 bis 0.431 | 0.444 bis 0.501 | 0.459 bis 0.563 | 2262 bis 2452 | 1617 bis 2249 |
| `chained` | Browser: GET | 500 | 94 | 94 | 0.409 bis 0.486 | 0.390 bis 0.503 | 0.468 bis 0.565 | 1912 bis 2393 | 1555 bis 2401 |
| `chained` | HTTP-API: run | 500 | 501 | 2697 | 0.434 bis 0.503 | 0.435 bis 0.552 | 0.502 bis 0.612 | 1583 bis 2321 | 1432 bis 2182 |
| `deep` | Browser: GET | 500 | 70 | 70 | 0.319 bis 0.379 | 0.325 bis 0.371 | 0.344 bis 0.528 | 2588 bis 3041 | 2471 bis 2982 |
| `deep` | HTTP-API: run | 500 | 388 | 2468 | 0.334 bis 0.397 | 0.358 bis 0.461 | 0.370 bis 0.501 | 2003 bis 2471 | 2154 bis 2730 |

Die drei Durchgänge wurden am selben Tag nach der Veröffentlichung wiederholt, mit 0.1.22 wie
installiert und dem Release-Build von 0.1.23 aus dem Checkout, während nichts anderes aus diesem
Projekt lief und ein Prozess eines anderen Nutzers einen Kern belegte, bei einer Lastzahl von 1.9
bis 2.3 (`research/2026-12-19-0.1.23/measurement/errors-quiet.tsv`). Das ist die Messung dieses
Abschnitts; die Tabelle darüber bleibt stehen, wie sie gelaufen ist.

| Seite | Weg | Status | Bytes, 0.1.22 | Bytes, 0.1.23 | 0.1.22 Median | 0.1.23 Median | 0.1.23 p95 | Anfragen pro Sekunde, 0.1.22 | Anfragen pro Sekunde, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Browser: GET | 200 | 1 | 1 | 0.290 bis 0.344 | 0.344 bis 0.345 | 0.361 bis 0.363 | 2836 bis 3317 | 2823 bis 2831 |
| `fine` | HTTP-API: run | 200 | 314 | 314 | 0.304 bis 0.366 | 0.366 bis 0.367 | 0.377 bis 0.393 | 2671 bis 3095 | 2638 bis 2667 |
| `short` | Browser: GET | 500 | 93 | 93 | 0.410 bis 0.442 | 0.417 bis 0.422 | 0.437 bis 0.444 | 2196 bis 2392 | 2326 bis 2335 |
| `short` | HTTP-API: run | 500 | 496 | 873 | 0.432 bis 0.439 | 0.446 bis 0.447 | 0.458 bis 0.468 | 2228 bis 2273 | 2185 bis 2195 |
| `chained` | Browser: GET | 500 | 94 | 94 | 0.409 bis 0.425 | 0.444 bis 0.452 | 0.468 bis 0.485 | 2315 bis 2491 | 2173 bis 2268 |
| `chained` | HTTP-API: run | 500 | 501 | 2697 | 0.382 bis 0.448 | 0.422 bis 0.491 | 0.500 bis 0.509 | 2184 bis 2445 | 2046 bis 2223 |
| `deep` | Browser: GET | 500 | 70 | 70 | 0.318 bis 0.389 | 0.330 bis 0.413 | 0.362 bis 0.430 | 2546 bis 3079 | 2375 bis 2928 |
| `deep` | HTTP-API: run | 500 | 388 | 2468 | 0.334 bis 0.408 | 0.364 bis 0.454 | 0.397 bis 0.580 | 2390 bis 2920 | 2164 bis 2653 |

## 0.1.22

Gemessen am 2026-12-19 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.21. Was sich geändert hat, betrifft die Vorbereitung der Abhängigkeiten eines Projekts und das,
was davon beobachtet wird: Ein Workspace darf Mitglieder haben, das Manifest jedes Mitglieds wird an
seinen Bytes beobachtet und die Ordner, die ein Muster auflistet, an den Namen darin, und das
Manifest einer lokalen Bibliothek wird beobachtet, ohne einem Link zu folgen. Der Weg einer Anfrage
zu einer Seite hat sich nicht geändert. 0.1.22 wird mit 0.1.21 verglichen, wie es von crates.io
installiert wird, im Wechsel im Benchmark und in den Phasen `pause` und `pages`, in denen
`measure.py` beide Programme laufen lässt, noch einmal im Wechsel in der Phase `crates`, mit
`side.py`, und im Wechsel auf einem Projekt aus fünf lokalen Bibliotheken, als Pfadabhängigkeiten
und als Mitglieder eines Workspace, mit `members.py`.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,471,544 Bytes, der Build des Commits `8886800` |
| Verglichen mit | `rusterpret` 0.1.21, wie es von crates.io installiert wird, 2,407,208 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang von `measure.py` am 2026-12-19 von 08:06 bis 09:00, mit einer Schwelle von 2.0 statt 0.9, weil ein Prozess eines anderen Nutzers die ganze Zeit einen Prozessor belegte. Alle 30 Wartezeiten erreichten die Schwelle, die längste nach 115 Sekunden |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Phase wurde mit `measure.py` des Repositorys auf dem Commit `8886800` gemessen, aus einem
eigenen Arbeitsbaum, in dem nichts bearbeitet wurde; die Commits danach ändern nur Tests und
Dokumente. Jede Tabelle nennt den niedrigsten und den höchsten Wert aus drei Läufen, in
Millisekunden, sofern eine Spalte nichts anderes sagt, außer der Tabelle der einmaligen Einrichtung,
mit einem Wert je Lauf, der Tabelle der Phase `pause`, mit 15 Starts je Zeile, der mit 24 Seiten,
mit einem Lauf je Version, und den Tabellen des Workspace, mit dem Median und dem 95. Perzentil aus
20 Runden. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks aus dem Seitencache
entfernt. Die Phasen `written`, `older_written`, `reread`, `starts`, `long` und `endurance` liefen
nicht. Zwei frühere Durchgänge werden nicht verwendet: einer, der auf einem Stand vor der letzten
Korrektur des ersten Kandidaten begonnen wurde, und einer, der auf `2dc276b` begonnen und nach zehn
Minuten beendet wurde, als die Funde der Prüfung eintrafen. Die Rohausgabe liegt in
`research/2026-12-17-0.1.22/measurement/`.

### Anfragen in 0.1.22

Der Benchmark aus `tests/acceptance.rs`, drei Läufe gegen 0.1.21 und drei gegen 0.1.22, im Wechsel.
Der Prozess eines anderen Nutzers belegte während des ganzen Durchgangs einen Prozessor, für beide
Programme gleich. Jede Zeile der beiden Tabellen überlappt mit dem, was das andere Programm zeigte.
Unter den Seiten der Tests unten liegen zwei außerhalb: `system.rs` brauchte 0.520 bis 0.535 ms mit
0.1.22 neben 0.498 bis 0.506 ms, und `doubled.rs` 0.146 bis 0.159 ms neben 0.161 bis 0.194 ms. Woher
das kommt, wurde nicht untersucht.

| Messung | Messwerte pro Lauf | 0.1.21 Median | 0.1.21 p95 | 0.1.22 Median | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.853 bis 7.197 | 9.887 bis 9.999 | 6.871 bis 7.383 | 8.037 bis 11.062 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 35.894 bis 38.257 | 51.556 bis 54.234 | 36.406 bis 37.157 | 37.418 bis 52.146 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.158 bis 0.199 | 0.213 bis 0.246 | 0.161 bis 0.192 | 0.225 bis 0.254 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.571 bis 6.807 | 7.519 bis 10.350 | 6.437 bis 6.799 | 9.474 bis 10.310 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.152 bis 8.496 | 9.181 bis 10.976 | 8.359 bis 8.445 | 9.642 bis 12.253 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.354 bis 10.465 | 11.361 bis 16.127 | 10.419 bis 10.498 | 15.622 bis 17.307 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.751 bis 40.403 | 47.171 bis 49.568 | 36.289 bis 37.036 | 43.308 bis 49.161 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.446 bis 25.784 | 32.803 bis 33.330 | 25.424 bis 25.640 | 27.121 bis 36.657 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.666 bis 33.742 | 34.721 bis 42.092 | 33.457 bis 34.684 | 35.042 bis 51.382 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.591 bis 0.621 | 0.600 bis 0.628 | 0.598 bis 0.612 | 0.603 bis 0.622 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 518.002 bis 525.340 | 529.269 bis 546.284 | 524.937 bis 528.720 | 528.977 bis 549.008 |

| Messung | Messwerte pro Lauf | 0.1.21 Median | 0.1.21 p95 | 0.1.22 Median | 0.1.22 p95 | 0.1.22 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 57.044 bis 66.915 | 67.049 bis 78.260 | 56.255 bis 66.617 | 67.256 bis 67.349 | 78.352 bis 89.813 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.422 bis 0.425 | 0.502 bis 0.717 | 0.394 bis 0.431 | 0.502 bis 0.738 | 0.939 bis 1.390 |
| Liste, aus der Ablage gelesen | 300 | 0.383 bis 0.424 | 0.435 bis 0.679 | 0.381 bis 0.433 | 0.408 bis 0.774 | 0.428 bis 0.825 |

Die erste Anfrage nach einer Pause, 15 Starts je Zeile.

| Pause vor der ersten Anfrage | 0.1.21 Median | 0.1.21 niedrigster und höchster Wert | 0.1.22 Median | 0.1.22 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 37.1 | 35.3 bis 977.4 | 36.8 | 35.3 bis 52.6 |
| 0.2 Sekunden | 27.0 | 25.8 bis 40.2 | 27.0 | 24.8 bis 44.2 |
| 0.5 Sekunden | 27.5 | 26.0 bis 39.7 | 27.3 | 25.9 bis 37.3 |
| 1.0 Sekunden | 26.8 | 25.4 bis 43.3 | 27.7 | 26.1 bis 43.2 |

### Gewöhnliche Seiten in 0.1.22

Die Seiten der Tests, je 2,000-mal angefragt.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.21 | Schritte pro Anfrage, 0.1.22 | 0.1.21 Median | 0.1.22 Median | 0.1.22 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.161 bis 0.194 | 0.146 bis 0.159 | 0.161 bis 0.225 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.213 bis 0.232 | 0.222 bis 0.259 | 0.319 bis 0.336 | 0.33 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9957 | 9957 | 0.318 bis 0.353 | 0.325 bis 0.361 | 0.561 bis 0.583 | 0.49 bis 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.386 bis 0.423 | 0.380 bis 0.463 | 0.646 bis 0.683 | 1.31 bis 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.370 bis 0.458 | 0.373 bis 0.380 | 0.621 bis 0.643 | 1.67 bis 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.459 bis 0.535 | 0.459 bis 0.504 | 0.558 bis 0.816 | 1.87 bis 1.90 |
| `system.rs` | 101 | 39664 bis 39976 | 39692 bis 39949 | 0.498 bis 0.506 | 0.520 bis 0.535 | 0.569 bis 0.606 | 1.31 bis 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.840 bis 0.853 | 0.828 bis 0.880 | 0.922 bis 1.014 | 4.56 bis 4.58 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 bis 1.116 | 1.060 bis 1.107 | 1.157 bis 1.222 | 5.38 bis 5.52 |
| `math.rs` | 189 | 392548 | 392548 | 3.390 bis 3.423 | 3.407 bis 3.439 | 3.540 bis 3.678 | 24.59 bis 25.73 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 bis 9.133 | 9.041 bis 9.131 | 10.201 bis 10.674 | 82.62 bis 84.52 |

### Derselbe Aufruf auf vier Wegen in 0.1.22

Drei Läufe der Phase `interface` mit 0.1.22 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.309 bis 0.402 | 0.374 bis 0.472 | 0.624 bis 0.865 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.383 bis 0.438 | 0.433 bis 0.492 | 0.684 bis 0.868 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.391 bis 0.434 | 0.439 bis 0.470 | 0.665 bis 0.698 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.115 bis 0.124 | 0.123 bis 0.208 | 0.145 bis 0.259 |
| Browser: GET | `/large` | 196 | 2000 | 0.567 bis 0.645 | 0.606 bis 0.717 | 1.032 bis 1.230 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.621 bis 0.623 | 0.684 bis 0.704 | 1.363 bis 1.437 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.643 bis 0.645 | 0.685 bis 0.731 | 1.105 bis 1.442 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.303 bis 0.315 | 0.562 bis 0.612 | 0.674 bis 0.726 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.058 bis 7.358 | 0.093 bis 0.137 | 0.219 bis 19.331 | 6.946 bis 7.222 |
| HTTP-API | `/small` | 7.208 bis 7.703 | 0.390 bis 0.527 | 0.713 bis 27.342 | 6.761 bis 7.180 |
| MCP über HTTP | `/small` | 7.294 bis 7.827 | 0.420 bis 0.555 | 0.765 bis 24.108 | 6.836 bis 7.276 |
| MCP über die Standardeingabe | `/small` | 6.877 bis 6.943 | 0.113 bis 0.141 | 0.216 bis 21.485 | 6.731 bis 6.808 |
| Browser | `/large` | 37.109 bis 40.163 | 0.169 bis 0.218 | 0.274 bis 13.112 | 36.902 bis 40.003 |
| HTTP-API | `/large` | 37.730 bis 37.792 | 0.794 bis 0.807 | 1.017 bis 1.067 | 36.926 bis 36.991 |
| MCP über HTTP | `/large` | 37.642 bis 37.695 | 0.825 bis 0.844 | 1.107 bis 1.123 | 36.803 bis 36.854 |
| MCP über die Standardeingabe | `/large` | 39.999 bis 40.883 | 0.233 bis 0.248 | 0.367 bis 0.393 | 39.752 bis 40.604 |

### Der Playground in 0.1.22

Drei Läufe der Phase `playground`, mit 15 Sitzungen.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 7.824 bis 8.561 | 8.735 bis 9.169 | 9.367 bis 12.329 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 72.120 bis 73.890 | 74.956 bis 80.525 | 76.139 bis 87.619 |
| Eine unveränderte Vorschau | 2000 | 0.501 bis 0.562 | 0.536 bis 0.783 | 0.974 bis 1.185 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 23.928 bis 24.410 | 27.844 bis 32.735 | 35.027 bis 35.133 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.745 bis 11.183 | 11.599 bis 11.682 | 11.796 bis 12.248 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 71.916 bis 72.219 | 73.809 bis 80.713 | 73.928 bis 83.649 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.381 bis 0.439 | 0.478 bis 0.536 | 0.908 bis 1.012 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.426 bis 23.804 | 30.145 bis 33.936 | 34.796 bis 91.545 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.7 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.9 bis 97.0 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 129.6 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 144.4 bis 144.7 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 29.5 MiB |

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.22

Das Projekt des ersten Crates, `strsim` 0.11.1 aus einer Verzeichnisquelle. Beide Programme im
Wechsel auf demselben Projekt mit `side.py`, je drei Läufe auf `8886800`. Ein späterer Start braucht
118.69 bis 130.03 ms mit 0.1.22 neben 115.96 bis 125.19 ms mit 0.1.21, die erste Anfrage nach einer
Änderung von `Cargo.toml` 115.19 bis 116.92 ms neben 115.45 bis 116.24 ms, eine unveränderte Anfrage
0.42 bis 0.52 ms neben 0.42 bis 0.50 ms und die erste Anfrage nach einer Änderung der Seite 7.39 bis
7.54 ms neben 7.49 bis 7.63 ms. Der erste Start wurde nicht verglichen: In den Läufen von `side.py`
waren die Ordner von 0.1.21 schon benutzt. Die Tabelle unten ist die Phase `crates` des Durchgangs,
mit 0.1.22 allein.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 353.85 bis 412.83 | 353.85 bis 412.83 | 353.85 bis 412.83 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 344.00 bis 403.00 | 344.00 bis 403.00 | 344.00 bis 403.00 |
| Die späteren Starts auf demselben Projekt | 4 | 117.32 bis 124.30 | 124.83 bis 126.77 | 124.83 bis 126.77 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 107.00 bis 109.00 | 108.00 bis 118.00 | 108.00 bis 118.00 |
| Eine unveränderte Anfrage | 2000 | 0.41 bis 0.42 | 0.49 bis 0.59 | 39.83 bis 57.33 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 7.37 bis 7.63 | 8.17 bis 8.65 | 11.73 bis 30.60 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 115.23 bis 115.81 | 117.92 bis 131.86 | 118.14 bis 133.34 |

### Eine frische Installation unter Linux in 0.1.22

Eine frische Installation des Checkouts auf `8886800`, drei Läufe: rustup, die Toolchain,
`cargo install`, der erste Start und danach die Anfragen zweier Seiten.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.6 s | 0.6 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 39.5 s | 19.2 s | 21.6 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 13.8 s | 13.8 s | 13.9 s |
| Größe des installierten Befehls | 2,476,080 Bytes | 2,476,256 Bytes | 2,476,160 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 15.55 s | 15.65 s | 15.15 s |
| Davon die Vorbereitung der Standardbibliothek | 15.54 s | 15.63 s | 15.14 s |
| Größe des Cache-Ordners danach | 105,983,891 Bytes | 105,983,721 Bytes | 105,983,641 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 117.09 ms | 115.24 ms | 113.51 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 31.09 bis 31.79 | 32.67 bis 40.33 | 49.10 bis 51.26 | 51.79 bis 54.98 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.278 bis 0.292 | 0.355 bis 0.391 | 0.448 bis 0.506 | 0.562 bis 0.634 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.029 bis 6.226 | 6.769 bis 7.853 | 22.700 bis 23.007 | 23.750 bis 26.983 |
| Das Speichern selbst | 200 | 0.081 bis 0.082 | 0.147 bis 27.415 | 0.138 bis 0.159 | 0.210 bis 0.258 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.133 bis 6.350 | 6.902 bis 33.974 | 22.842 bis 23.190 | 24.210 bis 27.245 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 93.0 bis 93.1 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 160.8 bis 161.1 MiB |  |

### Speicher mit 24 Seiten in 0.1.22

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version.

| Gemessen nach | 0.1.21, Server | 0.1.22, Server | 0.1.21, Analyseprozess | 0.1.22, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 27.2 MiB | 27.2 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 117.9 MiB | 126.5 MiB |
| der ersten Änderung jeder Seite | 82.1 MiB | 82.1 MiB | 132.6 MiB | 130.6 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 133.8 MiB | 133.8 MiB |

### Ein Workspace mit Mitgliedern in 0.1.22

Eine Seite und fünf lokale Bibliotheken in einer Kette, jede nutzt die nächste, mit
`research/2026-12-17-0.1.22/members.py`: vier Server im Wechsel über 20 Runden, die Reihenfolge in
jeder Runde umgekehrt. Jede Runde startet den Server mit der vorbereiteten Standardbibliothek, fragt
einmal, fragt 50 weitere Male, ändert das Blatt der Kette und fragt wieder; jede Antwort wird
geprüft. Die erste Tabelle hat die Bibliotheken als Pfadabhängigkeiten ohne `[workspace]`, mit
0.1.21 und mit 0.1.22. Eine unveränderte Anfrage braucht 0.02 ms länger mit 0.1.22: Für das Manifest
jeder lokalen Bibliothek fragt der Server jetzt, ob es ein Link ist, bevor er es liest. Die zweite
Tabelle ist 0.1.22 allein: dieselben fünf Bibliotheken als Mitglieder genannt und dann mit 200
weiteren Ordnern mit je einem Paket unter `m/`, aufgenommen über das Muster `m/*`. In ihrer letzten
Zeile kommt ein Mitglied an, in der ersten Form in `members` und in der zweiten als neuer Ordner
unter dem Muster. Mit 205 Mitgliedern braucht eine unveränderte Anfrage 5.02 ms, wo sie mit fünf
0.72 ms braucht: Vor jeder Anfrage liest der Server das Manifest jedes Mitglieds und die Namen im
Ordner des Musters, etwa 0.02 ms je Mitglied, sodass eine Änderung gesehen wird, was auch immer ihre
Zeit und ihre Länge sagen. Das ist der Preis der Entscheidung, der Zeit einer Datei nicht zu
vertrauen, und ihn zahlt jede Anfrage eines solchen Projekts.

| Messung | 0.1.21 Median | 0.1.21 p95 | 0.1.22 Median | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: |
| Ein Start mit der vorbereiteten Standardbibliothek, bis die Adresse ausgegeben ist | 313.30 | 678.10 | 312.62 | 320.45 |
| Die erste Anfrage danach | 73.88 | 86.70 | 76.87 | 96.45 |
| Eine unveränderte Anfrage (Median aus 50 je Runde) | 0.61 | 0.65 | 0.63 | 0.67 |
| Die erste Anfrage nach einer Änderung im Blatt | 41.87 | 46.12 | 43.21 | 46.17 |

| Messung | fünf Mitglieder, Median | fünf Mitglieder, p95 | 205 Mitglieder über ein Muster, Median | 205 Mitglieder über ein Muster, p95 |
| --- | ---: | ---: | ---: | ---: |
| Ein Start mit der vorbereiteten Standardbibliothek, bis die Adresse ausgegeben ist | 262.75 | 270.60 | 627.76 | 644.21 |
| Die erste Anfrage danach | 75.02 | 89.94 | 80.41 | 92.30 |
| Eine unveränderte Anfrage (Median aus 50 je Runde) | 0.72 | 0.78 | 5.02 | 5.10 |
| Die erste Anfrage nach einer Änderung im Blatt | 45.39 | 51.06 | 51.99 | 66.47 |
| Die erste Anfrage, nachdem ein Mitglied angekommen ist | 387.24 | 422.26 | 932.80 | 979.90 |


## 0.1.21

Gemessen am 2026-12-17 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain wie
0.1.20. Was sich geändert hat, betrifft die Vorbereitung der Abhängigkeiten eines Projekts: Die
Kopie des Projekts, auf der cargo arbeitet, enthält die Manifeste der Bibliotheken, die nicht gebaut
werden, und ein Lockfile, das ein lokales Paket nennt, das cargos Plan nicht enthält, wird cargo ein
weiteres Mal vorgelegt. Der Weg einer Anfrage hat sich nicht geändert. 0.1.21 wird mit 0.1.20
verglichen, wie es von crates.io installiert wird, im Wechsel im Benchmark und in den Phasen `pause`
und `pages`, in denen `measure.py` beide Programme laufen lässt, noch einmal im Wechsel in der Phase
`crates`, mit `side.py`, und im Wechsel auf einem Projekt aus fünf lokalen Bibliotheken, mit
`five.py`.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,406,480 Bytes, der Build des Commits `1b94b9c` |
| Verglichen mit | `rusterpret` 0.1.20, wie es von crates.io installiert wird, 2,395,712 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang von `measure.py` am 2026-12-17 von 14:38 bis 15:34, mit einer Schwelle von 2.0 statt 0.9, weil ein Prozess eines anderen Nutzers die ganze Zeit einen Prozessor belegte. Alle 30 Wartezeiten erreichten die Schwelle, die längste nach 235 Sekunden |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Phase wurde mit `measure.py` des Repositorys auf dem Commit `1b94b9c` gemessen, aus einem
eigenen Arbeitsbaum, in dem nichts bearbeitet wurde; die Commits danach ändern Tests, Dokumente und
eine Prüfung für eine nicht gebaute Bibliothek, die nur bei eingeschalteter Schnittstelle läuft und
die die gemessenen Projekte nicht erreichen. Jede Tabelle nennt den niedrigsten und den höchsten
Wert aus drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes sagt, außer der Tabelle
der einmaligen Einrichtung, mit einem Wert je Lauf, der Tabelle der Phase `pause`, mit 15 Starts je
Zeile, der mit 24 Seiten, mit einem Lauf je Version, und den Tabellen der fünf Bibliotheken, mit dem
Median und dem 95. Perzentil aus 20 Runden. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des
Benchmarks aus dem Seitencache entfernt. Die Phasen `written`, `older_written`, `reread`, `starts`,
`long` und `endurance` liefen nicht. Ein früherer Durchgang auf `057cfb3` und ein auf `52dc7f1`
begonnener werden nicht verwendet: Der erste maß eine Form der Prüfung des Lockfiles, die danach
geändert wurde, und das Programm nannte sich in beiden 0.1.20. Die Rohausgabe liegt in
`research/2026-12-17-0.1.21/measurement/`.

### Anfragen in 0.1.21

Der Benchmark aus `tests/acceptance.rs`, drei Läufe gegen 0.1.20 und drei gegen 0.1.21, im Wechsel.
Der Prozess eines anderen Nutzers belegte während des ganzen Durchgangs einen Prozessor, für beide
Programme gleich. Zwei Zeilen liegen außerhalb dessen, was das andere Programm zeigte: die Anfrage,
die das Schrittlimit beendet, 525.09 bis 529.08 ms mit 0.1.21 neben 519.88 bis 522.57 ms, etwa ein
Prozent, und einer der drei Läufe der ersten Anfrage eines frischen Prozesses, 47.60 ms neben 36.53
bis 37.70 ms, während die anderen beiden 36.21 und 36.72 ms ergaben. Noch einmal mit vier Programmen
im Wechsel gemessen, ist ein Build von 0.1.20 im Checkout so langsam wie 0.1.21, und nur das
Programm, das `cargo install` baut, ist schneller: dieselbe Quelle, ein anderes Programm. Welche
Eigenschaft dieses Builds es ist, wurde nicht bestimmt. Jede andere Zeile überlappt.

| Messung | Messwerte pro Lauf | 0.1.20 Median | 0.1.20 p95 | 0.1.21 Median | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.895 bis 7.087 | 8.344 bis 10.989 | 7.012 bis 7.298 | 7.596 bis 8.448 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 36.534 bis 37.697 | 51.165 bis 56.859 | 36.210 bis 47.597 | 52.267 bis 61.938 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.162 bis 0.189 | 0.221 bis 0.236 | 0.172 bis 0.193 | 0.195 bis 0.245 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.635 bis 6.717 | 7.405 bis 9.011 | 6.477 bis 6.667 | 7.076 bis 8.016 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.287 bis 8.437 | 9.081 bis 11.460 | 8.204 bis 8.379 | 8.698 bis 9.336 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.434 bis 10.555 | 15.129 bis 15.850 | 10.437 bis 10.521 | 11.236 bis 15.896 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.139 bis 40.515 | 42.525 bis 49.423 | 36.715 bis 37.000 | 46.216 bis 49.979 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.604 bis 25.667 | 28.984 bis 33.986 | 25.496 bis 25.677 | 31.748 bis 34.962 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.572 bis 33.750 | 34.759 bis 35.193 | 33.711 bis 34.032 | 34.769 bis 35.234 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.644 bis 0.686 | 0.652 bis 0.694 | 0.659 bis 0.673 | 0.667 bis 0.679 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 519.882 bis 522.571 | 525.387 bis 531.588 | 525.086 bis 529.079 | 532.792 bis 538.764 |

| Messung | Messwerte pro Lauf | 0.1.20 Median | 0.1.20 p95 | 0.1.21 Median | 0.1.21 p95 | 0.1.21 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 66.654 bis 67.048 | 67.400 bis 67.469 | 66.963 bis 67.052 | 67.260 bis 67.575 | 68.775 bis 85.237 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.392 bis 0.409 | 0.515 bis 0.709 | 0.390 bis 0.435 | 0.694 bis 0.717 | 0.932 bis 1.132 |
| Liste, aus der Ablage gelesen | 300 | 0.383 bis 0.391 | 0.669 bis 0.683 | 0.390 bis 0.437 | 0.678 bis 0.705 | 0.725 bis 0.794 |

Die erste Anfrage nach einer Pause, 15 Starts je Zeile.

| Pause vor der ersten Anfrage | 0.1.20 Median | 0.1.20 niedrigster und höchster Wert | 0.1.21 Median | 0.1.21 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 35.7 | 35.1 bis 1089.6 | 37.7 | 35.4 bis 56.8 |
| 0.2 Sekunden | 26.6 | 25.7 bis 40.4 | 27.0 | 25.9 bis 43.5 |
| 0.5 Sekunden | 27.1 | 25.4 bis 40.4 | 27.3 | 26.1 bis 40.4 |
| 1.0 Sekunden | 27.7 | 26.1 bis 41.0 | 27.0 | 26.0 bis 37.3 |

### Gewöhnliche Seiten in 0.1.21

Die Seiten der Tests, je 2,000-mal angefragt.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.20 | Schritte pro Anfrage, 0.1.21 | 0.1.20 Median | 0.1.21 Median | 0.1.21 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.147 bis 0.176 | 0.147 bis 0.172 | 0.208 bis 0.221 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 bis 0.226 | 0.236 bis 0.254 | 0.300 bis 0.343 | 0.33 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9957 | 9957 | 0.316 bis 0.374 | 0.332 bis 0.353 | 0.411 bis 0.581 | 0.52 bis 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.377 bis 0.389 | 0.391 bis 0.432 | 0.475 bis 0.653 | 1.37 bis 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 bis 0.383 | 0.378 bis 0.425 | 0.490 bis 0.644 | 1.65 bis 1.69 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 bis 0.463 | 0.449 bis 0.480 | 0.519 bis 0.809 | 1.94 bis 1.97 |
| `system.rs` | 101 | 39824 bis 39901 | 39755 bis 39915 | 0.497 bis 0.531 | 0.499 bis 0.503 | 0.562 bis 0.875 | 1.33 bis 1.36 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 bis 0.842 | 0.845 bis 0.858 | 0.911 bis 0.980 | 4.71 bis 4.77 |
| `collections.rs` | 127 | 130905 | 130905 | 1.045 bis 1.100 | 1.075 bis 1.133 | 1.115 bis 1.212 | 5.49 bis 5.64 |
| `math.rs` | 189 | 392548 | 392548 | 3.281 bis 3.412 | 3.439 bis 3.497 | 3.554 bis 4.435 | 26.40 bis 27.10 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.937 bis 9.375 | 9.100 bis 9.211 | 10.414 bis 10.669 | 86.05 bis 87.35 |

### Derselbe Aufruf auf vier Wegen in 0.1.21

Drei Läufe der Phase `interface` mit 0.1.21 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.312 bis 0.392 | 0.375 bis 0.452 | 0.603 bis 0.804 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.370 bis 0.412 | 0.408 bis 0.460 | 0.572 bis 0.939 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.394 bis 0.437 | 0.446 bis 0.487 | 0.625 bis 1.013 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.101 bis 0.115 | 0.109 bis 0.123 | 0.142 bis 0.605 |
| Browser: GET | `/large` | 196 | 2000 | 0.573 bis 0.634 | 0.613 bis 0.674 | 1.023 bis 1.132 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.619 bis 0.684 | 0.706 bis 0.912 | 1.143 bis 1.449 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.645 bis 0.649 | 0.697 bis 0.723 | 1.202 bis 1.368 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.302 bis 0.316 | 0.570 bis 0.687 | 0.693 bis 0.800 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.237 bis 7.273 | 0.123 bis 0.133 | 0.235 bis 2.292 | 7.106 bis 7.143 |
| HTTP-API | `/small` | 7.401 bis 7.632 | 0.382 bis 0.512 | 0.705 bis 75.808 | 6.893 bis 7.130 |
| MCP über HTTP | `/small` | 7.356 bis 7.758 | 0.405 bis 0.543 | 0.598 bis 0.795 | 6.949 bis 7.198 |
| MCP über die Standardeingabe | `/small` | 6.720 bis 6.945 | 0.123 bis 0.158 | 5.354 bis 20.347 | 6.574 bis 6.786 |
| Browser | `/large` | 36.709 bis 37.914 | 0.185 bis 0.218 | 0.300 bis 0.517 | 36.575 bis 37.674 |
| HTTP-API | `/large` | 37.050 bis 37.529 | 0.744 bis 0.817 | 1.024 bis 1.060 | 36.310 bis 36.714 |
| MCP über HTTP | `/large` | 37.022 bis 37.529 | 0.799 bis 0.850 | 1.106 bis 1.134 | 36.185 bis 36.643 |
| MCP über die Standardeingabe | `/large` | 38.033 bis 41.075 | 0.232 bis 0.238 | 0.408 bis 0.491 | 37.813 bis 40.840 |

### Der Playground in 0.1.21

Drei Läufe der Phase `playground`, mit 15 Sitzungen.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 8.385 bis 8.601 | 8.898 bis 8.989 | 8.996 bis 11.163 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 71.702 bis 72.650 | 73.097 bis 82.297 | 73.230 bis 85.603 |
| Eine unveränderte Vorschau | 2000 | 0.509 bis 0.540 | 0.538 bis 0.703 | 0.983 bis 1.167 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 24.021 bis 24.283 | 27.346 bis 33.071 | 36.305 bis 37.401 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.760 bis 11.129 | 11.313 bis 12.233 | 11.637 bis 12.383 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 72.202 bis 73.132 | 83.564 bis 89.548 | 86.590 bis 90.358 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.364 bis 0.438 | 0.461 bis 0.513 | 0.894 bis 0.946 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.257 bis 23.578 | 26.620 bis 29.721 | 34.987 bis 36.276 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.6 bis 32.7 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.9 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 129.5 bis 129.6 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 144.5 bis 144.7 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 29.5 MiB |

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.21

Das Projekt des ersten Crates, `strsim` 0.11.1 aus einer Verzeichnisquelle. Beide Programme im
Wechsel auf demselben Projekt mit `side.py`, je drei Läufe auf `1b94b9c`. Ein späterer Start braucht
mit 0.1.21 117.75 bis 127.34 ms neben 115.45 bis 124.78 ms mit 0.1.20, der erste Start 372.03 ms
neben 384.66 ms, die Mediane aus 10 Starts im Wechsel mit `first.py`, jeder mit einem Cache-Ordner
und einem Cargo-Home, die nichts vom Projekt enthalten (in den Läufen von `side.py` waren die Ordner
von 0.1.20 schon benutzt, sein erster Start ist dort nicht vergleichbar), die erste Anfrage nach
einer Änderung von `Cargo.toml` 115.17 bis 115.94 ms neben 114.77 bis 115.42 ms, eine unveränderte
Anfrage 0.42 bis 0.44 ms neben 0.43 bis 0.58 ms und die erste Anfrage nach einer Änderung der Seite
7.33 bis 7.53 ms neben 7.41 bis 7.67 ms. Die Tabelle unten ist die Phase `crates` des Durchgangs,
mit 0.1.21 allein.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 391.26 bis 411.86 | 391.26 bis 411.86 | 391.26 bis 411.86 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 382.00 bis 403.00 | 382.00 bis 403.00 | 382.00 bis 403.00 |
| Die späteren Starts auf demselben Projekt | 4 | 115.42 bis 125.31 | 123.43 bis 130.52 | 123.43 bis 130.52 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 106.00 bis 109.00 | 107.00 bis 111.00 | 107.00 bis 111.00 |
| Eine unveränderte Anfrage | 2000 | 0.40 bis 0.42 | 0.49 bis 0.54 | 38.36 bis 40.10 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 7.32 bis 7.54 | 8.19 bis 8.76 | 11.58 bis 27.19 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 115.02 bis 115.33 | 117.08 bis 119.64 | 117.58 bis 135.89 |

### Eine frische Installation unter Linux in 0.1.21

Eine frische Installation des Checkouts auf `1b94b9c`, drei Läufe: rustup, die Toolchain,
`cargo install`, der erste Start und danach die Anfragen zweier Seiten.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.9 s | 0.6 s | 0.6 s |
| Die Toolchain, heruntergeladen und installiert | 43.0 s | 19.6 s | 19.3 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 13.3 s | 13.3 s | 13.5 s |
| Größe des installierten Befehls | 2,410,840 Bytes | 2,410,824 Bytes | 2,410,904 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.79 s | 14.55 s | 15.97 s |
| Davon die Vorbereitung der Standardbibliothek | 14.77 s | 14.53 s | 15.95 s |
| Größe des Cache-Ordners danach | 105,980,121 Bytes | 105,979,839 Bytes | 105,979,937 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 115.24 ms | 114.18 ms | 121.45 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.69 bis 31.08 | 31.79 bis 33.77 | 48.70 bis 49.99 | 54.58 bis 57.53 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.286 bis 0.290 | 0.354 bis 0.393 | 0.389 bis 0.506 | 0.509 bis 0.576 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.124 bis 6.350 | 6.920 bis 8.835 | 22.472 bis 22.824 | 24.160 bis 31.382 |
| Das Speichern selbst | 200 | 0.086 bis 0.164 | 0.145 bis 488.640 | 0.081 bis 0.149 | 0.229 bis 0.251 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.269 bis 6.557 | 7.126 bis 498.553 | 22.658 bis 22.947 | 24.418 bis 31.544 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 93.1 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 152.1 bis 162.2 MiB |  |

### Speicher mit 24 Seiten in 0.1.21

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version.

| Gemessen nach | 0.1.20, Server | 0.1.21, Server | 0.1.20, Analyseprozess | 0.1.21, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 27.2 MiB | 26.9 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 121.2 MiB | 125.8 MiB |
| der ersten Änderung jeder Seite | 82.1 MiB | 82.1 MiB | 124.3 MiB | 131.4 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 124.8 MiB | 133.8 MiB |

### Ein Projekt aus fünf lokalen Bibliotheken in 0.1.21

Eine Seite und fünf lokale Bibliotheken in einer Kette, jede nutzt die nächste, mit
`research/2026-12-17-0.1.21/measurement/five.py`: beide Programme im Wechsel über 20 Runden, die
Reihenfolge in jeder Runde umgekehrt. Jede Runde startet den Server mit der vorbereiteten
Standardbibliothek, fragt einmal, fragt 50 weitere Male, ändert das Blatt der Kette und fragt
wieder; jede Antwort wird geprüft. In der zweiten Tabelle nennt die Seite zusätzlich ein Crate aus
einer Verzeichnisquelle unter `cfg(windows)`, sodass das Lockfile ein Paket nennt, das dieses Ziel
nicht braucht. Eine frühere Form von 0.1.21 fragte cargo für ein solches Lockfile ein weiteres Mal
und startete dort in 344.11 ms neben 317.11 ms mit 0.1.20, die Mediane aus 20 Runden mit einem Build
dieser Form neben beiden; die veröffentlichte Form fragt nur bei einem lokalen Paket. Drei
Durchgänge der ersten Tabelle ergaben für die erste Anfrage nach einer Änderung im Blatt einen
Median von 41.88 bis 45.29 ms mit 0.1.21 und von 42.03 bis 45.05 ms mit 0.1.20; die Tabelle ist der
erste Durchgang.

| Messung | 0.1.20 Median | 0.1.20 p95 | 0.1.21 Median | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Ein Start mit der vorbereiteten Standardbibliothek, bis die Adresse ausgegeben ist | 310.08 | 318.08 | 310.19 | 316.73 |
| Die erste Anfrage danach | 73.09 | 83.85 | 73.75 | 90.87 |
| Eine unveränderte Anfrage (Median aus 50 je Runde) | 0.61 | 0.62 | 0.61 | 0.62 |
| Die erste Anfrage nach einer Änderung im Blatt | 42.14 | 45.60 | 45.29 | 49.35 |

| Messung | 0.1.20 Median | 0.1.20 p95 | 0.1.21 Median | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Ein Start mit der vorbereiteten Standardbibliothek, bis die Adresse ausgegeben ist | 317.98 | 322.16 | 316.98 | 347.46 |
| Die erste Anfrage danach | 72.96 | 88.95 | 73.10 | 88.05 |
| Eine unveränderte Anfrage (Median aus 50 je Runde) | 0.62 | 0.63 | 0.62 | 0.69 |
| Die erste Anfrage nach einer Änderung im Blatt | 42.55 | 46.49 | 42.32 | 45.89 |


### Fünf lokale Bibliotheken auf einem Mac in 0.1.21

Gemessen vom Agenten „Rusterpret Debugger“ auf einem MacBook mit Apple M5 Max und macOS 27.3, im
Akkubetrieb, mit einer für macOS angepassten Kopie von `five.py`: der Build des Commits `0b3970f`
neben einem Build von 0.1.20, 20 Paare im Wechsel, Median und 95. Perzentil in Millisekunden. Der
Start ist die Zeit von vor dem Start des Programms bis zur vollständigen ersten Antwort. Eine zweite
Reihe mit einem Projekt, das vorher nicht vorbereitet war, ergab für den Start 1076.69 und 1086.47
ms neben 1078.42 und 1103.29 ms. Der Auszug des Archivs liegt in
`research/2026-12-17-0.1.21/mac-0b3970f/`.

| Messung | 0.1.20 Median | 0.1.20 p95 | 0.1.21 Median | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Ein Start, bis zur vollständigen ersten Antwort | 1068.33 | 1123.30 | 1068.28 | 1072.62 |
| Eine unveränderte Anfrage | 0.38 | 0.40 | 0.38 | 0.38 |
| Die erste Anfrage nach einer Änderung im Blatt | 20.71 | 21.80 | 20.21 | 21.40 |

## 0.1.20

Gemessen am 2026-12-17 auf dem unter 0.0.3 beschriebenen Linux-Rechner, mit derselben Toolchain wie
0.1.19. Was sich geändert hat: cargos Aufrufe des Compilers gehen als `RUSTC_WRAPPER` durch
Rusterpret, jeder solche Aufruf startet also zuerst Rusterpret, und die Einstellungen einer Seite
und einer lokalen Bibliothek kommen aus den aufgezeichneten Aufrufen. Das betrifft die Vorbereitung
der Abhängigkeiten eines Projekts, bei einem Start und nach einer Änderung von `Cargo.toml` oder
einer Konfiguration; der Weg einer Anfrage hat sich nicht geändert. Der erste Start mit leerem
Cache, der die Standardbibliothek vorbereitet, dauerte 15.11 s mit 0.1.20 und 14.83 s mit 0.1.19
(mit dem ersten Kandidaten `30814c8`), je ein Start. 0.1.20 wird mit 0.1.19 verglichen, wie es von
crates.io installiert wird, im Wechsel im Benchmark und in den Phasen `pause` und `pages`, in denen
`measure.py` beide Programme ausführt, und noch einmal im Wechsel in der Phase `crates`, mit
`side.py`.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,395,616 Bytes, der Build des Commits `c094e85` |
| Verglichen mit | `rusterpret` 0.1.19, wie es von crates.io installiert wird, 2,291,880 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | drei Durchgänge von `measure.py` am 2026-12-17, mit einer Schwelle von 2.0 statt 0.9, weil ein Prozess eines anderen Benutzers die ganze Zeit einen Prozessor hielt: der Benchmark und die Phasen `pause` und `pages` von 07:25 bis 08:08, die Phasen `interface`, `playground` und `install` von 08:31 bis 08:40 und die Phase `crates` um 07:13, bei einer Last von 1.7 bis 3.7 in den Zeilen ihrer Protokolle. Alle 30 Wartezeiten erreichten die Schwelle, die längste nach 90 Sekunden; jeder Lauf des Benchmarks wurde wegen dieses Prozesses zweimal wiederholt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Phase wurde mit `measure.py` des Repositorys auf dem Commit `c094e85` gemessen, aus einem
eigenen Worktree, in dem nichts geändert wurde; die Commits danach ändern nur Tests und Dokumente.
Ein erster Durchgang auf früheren Commits und ein erster Lauf der Phasen `interface`, `playground`
und `install` auf diesem trafen auf die Last anderer und werden nicht verwendet. Jede Tabelle nennt
den niedrigsten und den höchsten Wert aus drei Läufen, in Millisekunden, sofern eine Spalte nichts
anderes sagt, außer der Tabelle der einmaligen Einrichtung, mit einem Wert je Lauf, der Tabelle der
Phase `pause`, mit 15 Starts je Zeile, und der mit 24 Seiten, mit einem Lauf je Version. Die
vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks aus dem Seitencache entfernt. Die
Phasen `written`, `older_written`, `reread`, `starts`, `long` und `endurance` liefen nicht. Die
Rohausgabe liegt in `research/2026-12-17-0.1.20/measurement/`.

### Anfragen in 0.1.20

Der Benchmark aus `tests/acceptance.rs`, drei Läufe gegen 0.1.19 und drei gegen 0.1.20, im Wechsel.
Der Prozess eines anderen Benutzers hielt während des ganzen Durchgangs einen Prozessor belegt,
jeder behaltene Lauf traf also auf 1.04 bis 1.05 Prozessoren anderer Prozesse, beide Programme
gleich. Keine Zeile von Rusterpret weicht stärker ab, als die Läufe eines Programms untereinander
abweichen.

| Messung | Messwerte pro Lauf | 0.1.19 Median | 0.1.19 p95 | 0.1.20 Median | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.930 bis 7.422 | 7.985 bis 11.009 | 6.980 bis 7.720 | 8.245 bis 10.755 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 36.390 bis 47.601 | 50.385 bis 52.014 | 35.791 bis 36.774 | 47.182 bis 50.703 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.168 bis 0.204 | 0.224 bis 0.245 | 0.155 bis 0.207 | 0.191 bis 0.251 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.545 bis 6.655 | 7.309 bis 8.349 | 6.501 bis 6.733 | 7.884 bis 8.613 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.193 bis 8.686 | 9.242 bis 11.676 | 8.095 bis 8.359 | 8.988 bis 11.241 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.354 bis 10.584 | 11.058 bis 14.306 | 10.244 bis 10.501 | 11.103 bis 14.767 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.400 bis 37.454 | 46.918 bis 48.926 | 36.580 bis 39.982 | 43.848 bis 49.651 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.410 bis 25.759 | 28.537 bis 33.909 | 25.044 bis 25.692 | 26.933 bis 34.186 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.634 bis 33.802 | 34.749 bis 34.949 | 33.984 bis 35.082 | 35.895 bis 52.312 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.527 bis 0.543 | 0.533 bis 0.552 | 0.523 bis 0.551 | 0.530 bis 0.559 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 522.339 bis 526.102 | 529.974 bis 547.475 | 520.735 bis 529.485 | 534.211 bis 543.047 |

| Messung | Messwerte pro Lauf | 0.1.19 Median | 0.1.19 p95 | 0.1.20 Median | 0.1.20 p95 | 0.1.20 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 55.991 bis 56.029 | 67.176 bis 67.713 | 55.968 bis 56.034 | 67.119 bis 78.172 | 100.340 bis 155.921 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.393 bis 0.410 | 0.528 bis 0.715 | 0.395 bis 0.426 | 0.553 bis 0.702 | 0.845 bis 1.140 |
| Liste, aus der Ablage gelesen | 300 | 0.375 bis 0.392 | 0.422 bis 0.693 | 0.369 bis 0.418 | 0.410 bis 0.681 | 0.698 bis 0.824 |

Die erste Anfrage nach einer Pause, 15 Starts je Zeile.

| Pause vor der ersten Anfrage | 0.1.19 Median | 0.1.19 niedrigster und höchster Wert | 0.1.20 Median | 0.1.20 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 35.4 | 34.9 bis 882.6 | 37.1 | 34.7 bis 49.3 |
| 0.2 Sekunden | 26.6 | 25.7 bis 41.7 | 26.9 | 25.6 bis 39.1 |
| 0.5 Sekunden | 26.8 | 26.1 bis 41.6 | 26.5 | 25.8 bis 41.1 |
| 1.0 Sekunden | 27.7 | 26.8 bis 42.5 | 27.4 | 25.3 bis 39.9 |

### Gewöhnliche Seiten in 0.1.20

Die Seiten der Tests, je 2,000-mal angefragt.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.19 | Schritte pro Anfrage, 0.1.20 | 0.1.19 Median | 0.1.20 Median | 0.1.20 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.164 bis 0.189 | 0.144 bis 0.148 | 0.162 bis 0.169 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.216 bis 0.231 | 0.218 bis 0.260 | 0.263 bis 0.359 | 0.34 bis 0.36 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9957 | 9957 | 0.339 bis 0.347 | 0.331 bis 0.369 | 0.555 bis 0.587 | 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.391 bis 0.423 | 0.378 bis 0.394 | 0.637 bis 0.668 | 1.32 bis 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.379 bis 0.387 | 0.378 bis 0.417 | 0.638 bis 0.652 | 1.64 bis 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 bis 0.490 | 0.459 bis 0.495 | 0.574 bis 0.753 | 1.93 bis 2.00 |
| `system.rs` | 101 | 39664 bis 39818 | 39692 bis 39923 | 0.491 bis 0.525 | 0.498 bis 0.527 | 0.617 bis 0.861 | 1.32 bis 1.33 |
| `details.rs` | 212 | 83337 | 83337 | 0.839 bis 0.861 | 0.826 bis 0.859 | 0.957 bis 0.975 | 4.74 bis 4.81 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 bis 1.093 | 1.070 bis 1.074 | 1.145 bis 1.229 | 5.58 bis 5.66 |
| `math.rs` | 189 | 392548 | 392548 | 3.371 bis 3.466 | 3.360 bis 3.489 | 3.534 bis 4.677 | 24.96 bis 26.57 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.130 bis 9.568 | 9.058 bis 9.163 | 10.139 bis 10.328 | 82.38 bis 89.10 |

### Derselbe Aufruf auf vier Wegen in 0.1.20

Drei Läufe der Phase `interface` mit 0.1.20 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.298 bis 0.451 | 0.366 bis 0.502 | 0.727 bis 0.774 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.385 bis 0.414 | 0.414 bis 0.491 | 0.719 bis 0.942 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.425 bis 0.437 | 0.458 bis 0.495 | 0.610 bis 0.799 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.103 bis 0.122 | 0.110 bis 0.135 | 0.186 bis 0.255 |
| Browser: GET | `/large` | 196 | 2000 | 0.569 bis 0.582 | 0.601 bis 0.687 | 1.127 bis 1.347 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.613 bis 0.623 | 0.655 bis 0.696 | 1.095 bis 1.212 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.647 bis 0.686 | 0.722 bis 0.955 | 1.158 bis 1.686 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.312 bis 0.314 | 0.485 bis 0.612 | 0.626 bis 0.751 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.102 bis 7.340 | 0.084 bis 0.132 | 0.221 bis 451.392 | 7.004 bis 7.207 |
| HTTP-API | `/small` | 7.629 bis 7.788 | 0.484 bis 0.524 | 35.377 bis 61.011 | 7.130 bis 7.258 |
| MCP über HTTP | `/small` | 7.741 bis 7.784 | 0.528 bis 0.539 | 0.719 bis 76.673 | 7.206 bis 7.262 |
| MCP über die Standardeingabe | `/small` | 6.908 bis 6.969 | 0.125 bis 0.130 | 30.747 bis 141.930 | 6.782 bis 6.825 |
| Browser | `/large` | 37.307 bis 39.044 | 0.208 bis 0.219 | 0.311 bis 23.811 | 37.149 bis 38.481 |
| HTTP-API | `/large` | 37.412 bis 37.650 | 0.771 bis 0.813 | 1.045 bis 28.071 | 36.618 bis 36.899 |
| MCP über HTTP | `/large` | 37.200 bis 37.856 | 0.840 bis 0.855 | 1.095 bis 2.084 | 36.327 bis 36.963 |
| MCP über die Standardeingabe | `/large` | 40.295 bis 40.709 | 0.234 bis 0.245 | 0.371 bis 291.039 | 40.051 bis 40.443 |

### Der Playground in 0.1.20

Drei Läufe der Phase `playground`, mit 15 Sitzungen.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 8.260 bis 8.646 | 9.009 bis 12.295 | 9.028 bis 12.365 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 71.882 bis 74.174 | 75.795 bis 85.431 | 80.739 bis 88.089 |
| Eine unveränderte Vorschau | 2000 | 0.518 bis 0.602 | 0.552 bis 0.669 | 1.137 bis 1.253 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 24.240 bis 24.338 | 27.221 bis 34.111 | 35.615 bis 69.782 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 11.144 bis 11.819 | 11.890 bis 12.260 | 12.079 bis 14.380 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 71.913 bis 75.623 | 78.341 bis 86.653 | 82.187 bis 88.411 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.369 bis 0.451 | 0.456 bis 0.550 | 0.952 bis 1.081 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.312 bis 23.500 | 26.137 bis 30.507 | 36.527 bis 37.965 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.6 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.6 bis 96.8 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 129.2 bis 129.4 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 143.8 bis 144.7 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 29.5 MiB |

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.20

Das Projekt der ersten Crate, `strsim` 0.11.1 aus einer Verzeichnisquelle. Beide Programme im
Wechsel auf demselben Projekt mit `side.py`, je drei Läufe auf `c094e85`, ab 07:11, neben 1.03 bis
1.09 Prozessoren anderer Prozesse. Mit 0.1.20 braucht die Vorbereitung der Abhängigkeiten etwa ein
Drittel der Zeit: ein späterer Start 114.61 bis 118.42 ms neben 310.23 bis 314.66 ms mit 0.1.19, der
erste Start 357.90 bis 375.04 ms neben 473.41 bis 513.20 ms, die erste Anfrage nach einer Änderung
von `Cargo.toml` 112.55 bis 114.14 ms neben 298.09 bis 299.41 ms. Eine unveränderte Anfrage, 0.41
bis 0.50 ms neben 0.42 bis 0.44 ms, und die erste Anfrage nach einer Änderung der Seite, 6.83 bis
7.22 ms neben 7.26 bis 7.34 ms, haben sich nicht geändert. Die Ursache: Seit 0.1.15 setzte
Rusterpret `RUSTC_WORKSPACE_WRAPPER` für jeden Aufruf von cargo auf einen leeren Wert, was cargos
Zwischenspeicher der Auskünfte des Compilers abschaltet, sodass cargo den Compiler für eine
Vorbereitung rund 27-mal startete. 0.1.20 leert die Variable nur dort, wo eine Konfiguration oder
die Umgebung einen solchen Wrapper nennt. Vor dieser Korrektur machte der Wrapper von 0.1.20
dieselbe Vorbereitung rund 190 ms langsamer als 0.1.19, 490.43 bis 523.66 ms bei einem späteren
Start auf `4ba1b91`, weil jeder dieser Aufrufe zuerst Rusterpret startete, das die Bibliothek des
Compilers lädt: `rustc -vV` brauchte direkt 9.3 ms und durch den Wrapper 16.3 ms, Mediane aus 30
Läufen, und ein leeres Programm, das gegen diese Bibliothek gelinkt ist, 7.3 ms neben 0.7 ms. Die
Tabelle enthält die drei Läufe der Phase `crates` von `measure.py` mit 0.1.20 allein, gleich danach
gemessen.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 369.94 bis 438.22 | 369.94 bis 438.22 | 369.94 bis 438.22 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 361.00 bis 429.00 | 361.00 bis 429.00 | 361.00 bis 429.00 |
| Die späteren Starts auf demselben Projekt | 4 | 115.48 bis 128.99 | 118.71 bis 144.19 | 118.71 bis 144.19 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 104.00 bis 120.00 | 107.00 bis 125.00 | 107.00 bis 125.00 |
| Eine unveränderte Anfrage | 2000 | 0.40 bis 0.49 | 0.50 bis 0.59 | 37.35 bis 46.53 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 6.89 bis 7.15 | 7.61 bis 8.11 | 10.18 bis 26.56 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 114.29 bis 115.06 | 117.45 bis 138.30 | 121.91 bis 138.87 |

### Eine frische Installation unter Linux in 0.1.20

Eine frische Installation des Checkouts auf `4ba1b91`, drei Läufe: rustup, die Toolchain,
`cargo install`, der erste Start und danach die Anfragen zweier Seiten.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.8 s | 0.8 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 19.5 s | 18.7 s | 18.7 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 13.2 s | 13.1 s | 13.2 s |
| Größe des installierten Befehls | 2,400,296 Bytes | 2,400,088 Bytes | 2,400,416 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.63 s | 15.01 s | 14.94 s |
| Davon die Vorbereitung der Standardbibliothek | 14.61 s | 14.99 s | 14.92 s |
| Größe des Cache-Ordners danach | 105,983,520 Bytes | 105,983,679 Bytes | 105,983,514 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 116.77 ms | 116.51 ms | 126.35 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 31.14 bis 32.25 | 40.19 bis 43.90 | 50.57 bis 51.58 | 57.80 bis 67.18 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.287 bis 0.290 | 0.354 bis 0.379 | 0.381 bis 0.490 | 0.444 bis 0.573 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.151 bis 6.597 | 7.365 bis 9.213 | 22.550 bis 23.074 | 24.277 bis 31.350 |
| Das Speichern selbst | 200 | 0.087 bis 0.189 | 104.222 bis 265.237 | 0.087 bis 0.161 | 0.198 bis 0.260 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.287 bis 6.894 | 112.140 bis 274.115 | 22.670 bis 23.264 | 24.466 bis 35.036 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 93.0 bis 93.1 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 161.0 bis 162.1 MiB |  |

### Speicher mit 24 Seiten in 0.1.20

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version.

| Gemessen nach | 0.1.19, Server | 0.1.20, Server | 0.1.19, Analyseprozess | 0.1.20, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.8 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 120.4 MiB | 125.9 MiB |
| der ersten Änderung jeder Seite | 82.1 MiB | 82.1 MiB | 131.9 MiB | 134.9 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 131.9 MiB | 134.9 MiB |

### Das Projekt auf einem Mac in 0.1.20

Der Agent „Rusterpret Debugger“ maß dasselbe Projekt auf einem Mac: ein MacBook Pro mit Apple M5
Max, macOS 27.3 auf arm64, Release-Builds, im Akkubetrieb bei 16 bis 20 Prozent, 20 Läufe je Zeile
mit beiden Programmen im Wechsel, die Zeit bis zur Antwort in Millisekunden. Bevor cargos
Zwischenspeicher wieder eingeschaltet war, war der Kandidat `ac2c7d2` dort bei einem späteren Start
360 bis 370 ms langsamer als 0.1.19, 869 ms neben 495 ms ohne das Projekt im Cache und 814 ms neben
455 ms mit ihm. Die Tabelle zeigt den Stand `a379021`; ein Auszug der Rohausgabe liegt in
`research/2026-12-17-0.1.20/mac-a379021/`.

| Messung | 0.1.19 Median | 0.1.19 p95 | 0.1.20 Median | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: |
| Ein späterer Start, das Projekt noch nicht im Cache | 493.85 | 507.17 | 330.24 | 354.58 |
| Ein späterer Start, das Projekt im Cache | 452.88 | 470.04 | 152.63 | 154.05 |
| Die erste Anfrage nach einer Änderung von `Cargo.toml` | 294.58 | 297.82 | 113.68 | 119.10 |
| Der erste Start mit leerem Cache, die Standardbibliothek eingeschlossen | 8193.15 | 8257.50 | 8033.04 | 8112.96 |

## 0.1.19

Gemessen am 2026-12-16 auf dem unter 0.0.3 beschriebenen Linux-Rechner, mit derselben Toolchain wie
0.1.18. Was sich auf dem Weg einer Anfrage geändert hat: Für jede beobachtete Datei von cargo fragt
der Server einmal, was an ihrer Stelle steht, ein Ordner, ein Link oder eine Datei, und liest eine
Datei nur bis 16 MiB. Was sich daneben geändert hat: Die Standardbibliothek bereitet ein cargo
hinter dem Wächter vor, mit geleerter Umgebung, nachdem seine Konfiguration und sein Plan gelesen
wurden, und `Cargo.lock` wird dort geschrieben, wo `cargo run` es schreibt. Der erste Start mit
leerem Cache, der die Standardbibliothek vorbereitet, dauerte mit 0.1.19 15.34 s und 15.18 s und mit
0.1.18 15.09 s und 14.94 s, je ein Start am Anfang der beiden Durchgänge. 0.1.19 wird mit 0.1.18
verglichen, wie es von crates.io installiert wird, im Wechsel im Benchmark und in den Phasen `pause`
und `pages`, in denen `measure.py` beide Programme ausführt.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,271,728 Bytes für den Commit `266200d`, von 2,287,280 Bytes für `64273bf` und von 2,291,920 Bytes für `e40c674` |
| Verglichen mit | `rusterpret` 0.1.18, wie es von crates.io installiert wird, 2,211,616 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | zwei Durchgänge von `measure.py` am 2026-12-16, mit einer Schwelle von 2.0 statt 0.9, weil ein Prozess eines anderen Benutzers die ganze Zeit einen Prozessor hielt: von 21:31 bis 22:18 auf `266200d`, bei einer Last von 1.7 bis 5.2 in den Zeilen des Protokolls, und von 22:43 bis 22:51 auf `64273bf` für die Phasen `crates` und `install`, bei 1.3 bis 6.6; und ein dritter am 2026-12-17 von 00:24 bis 00:26 auf `e40c674` für die Phase `crates`, bei 2.0 bis 3.1. Alle 36 Wartezeiten erreichten die Schwelle, die längste nach 105 Sekunden |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Der Benchmark und die Phasen `pause`, `pages`, `interface` und `playground` wurden mit `measure.py`
des Repositorys auf dem Commit `266200d` gemessen, aus einem eigenen Worktree, in dem nichts
geändert wurde. Die Commits danach ändern nur den Weg von cargo, deshalb wurde die Phase `install`
auf `64273bf` gemessen und die Phase `crates` noch einmal auf `e40c674`, dessen Code der endgültige
ist; die vorbereitete Standardbibliothek ist auf beiden dieselbe, an ihrem Hash geprüft. Jede
Tabelle nennt den niedrigsten und den höchsten Wert aus drei Läufen, in Millisekunden, sofern eine
Spalte nichts anderes sagt, außer der Tabelle der einmaligen Einrichtung, mit einem Wert je Lauf,
der Tabelle der Phase `pause`, mit 15 Starts je Zeile, und der mit 24 Seiten, mit einem Lauf je
Version. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks aus dem Seitencache
entfernt. Die Phasen `written`, `older_written`, `reread`, `starts`, `long` und `endurance` wurden
nicht ausgeführt. Die Rohausgabe liegt in `research/2026-12-16-0.1.19/measurement/`. Eine
Konfiguration von cargo mit 400 MiB wurde getrennt gemessen, siehe Changelog.

### Anfragen in 0.1.19

Der Benchmark aus `tests/acceptance.rs`, drei Läufe gegen 0.1.18 und drei gegen 0.1.19, im Wechsel.
Der Prozess eines anderen Benutzers hielt während des ganzen Durchgangs einen Prozessor beschäftigt,
sodass jeder behaltene Lauf auf 1.03 bis 1.05 Prozessoren anderer Prozesse traf, bei beiden
Programmen gleich. Keine Zeile von Rusterpret weicht um mehr ab, als die Läufe eines Programms
untereinander abweichen, außer dem Formular für einen schon abgelegten Vorgang, in 0.1.19 um 0.02 ms
niedriger. Die Zeile des nativen Rust liegt um 0.02 ms höher; sie führt keinen Code von Rusterpret
aus.

| Messung | Messwerte pro Lauf | 0.1.18 Median | 0.1.18 p95 | 0.1.19 Median | 0.1.19 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.868 bis 7.553 | 7.698 bis 10.727 | 6.836 bis 7.154 | 9.835 bis 11.049 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 35.929 bis 37.304 | 50.232 bis 51.398 | 36.201 bis 44.118 | 47.360 bis 51.601 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.162 bis 0.174 | 0.187 bis 0.241 | 0.145 bis 0.172 | 0.173 bis 0.236 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.623 bis 6.699 | 7.449 bis 8.515 | 6.571 bis 6.719 | 7.415 bis 8.530 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.053 bis 8.445 | 8.973 bis 10.890 | 8.200 bis 8.316 | 8.881 bis 9.620 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.262 bis 10.313 | 11.068 bis 14.730 | 10.246 bis 10.512 | 11.418 bis 14.889 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.729 bis 39.308 | 46.619 bis 50.404 | 36.356 bis 38.986 | 45.457 bis 48.193 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.626 bis 25.791 | 35.181 bis 35.337 | 25.379 bis 25.781 | 27.090 bis 35.673 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.873 bis 35.039 | 36.236 bis 58.966 | 33.807 bis 34.144 | 35.342 bis 38.500 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.607 bis 0.627 | 0.615 bis 0.636 | 0.630 bis 0.641 | 0.638 bis 0.650 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 526.208 bis 547.323 | 529.410 bis 551.441 | 521.360 bis 529.651 | 538.103 bis 542.007 |

| Messung | Messwerte pro Lauf | 0.1.18 Median | 0.1.18 p95 | 0.1.19 Median | 0.1.19 p95 | 0.1.19 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 55.917 bis 56.012 | 57.214 bis 89.390 | 55.902 bis 55.982 | 66.971 bis 78.118 | 89.446 bis 111.512 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.407 bis 0.430 | 0.497 bis 0.550 | 0.392 bis 0.402 | 0.518 bis 0.715 | 0.917 bis 0.989 |
| Liste, aus der Ablage gelesen | 300 | 0.372 bis 0.388 | 0.402 bis 0.437 | 0.371 bis 0.384 | 0.413 bis 0.472 | 0.684 bis 0.702 |

Die erste Anfrage nach einer Pause, 15 Starts je Zeile.

| Pause vor der ersten Anfrage | 0.1.18 Median | 0.1.18 niedrigster und höchster Wert | 0.1.19 Median | 0.1.19 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 36.4 | 35.0 bis 828.7 | 36.3 | 35.2 bis 47.0 |
| 0.2 Sekunden | 27.8 | 26.6 bis 41.6 | 27.5 | 25.5 bis 41.4 |
| 0.5 Sekunden | 27.1 | 25.5 bis 40.9 | 27.3 | 26.5 bis 43.1 |
| 1.0 Sekunden | 27.2 | 26.3 bis 41.4 | 27.8 | 26.6 bis 41.3 |

### Gewöhnliche Seiten in 0.1.19

Die Seiten der Tests, je 2,000-mal angefragt.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.18 | Schritte pro Anfrage, 0.1.19 | 0.1.18 Median | 0.1.19 Median | 0.1.19 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.146 bis 0.183 | 0.161 bis 0.197 | 0.187 bis 0.242 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 bis 0.262 | 0.215 bis 0.227 | 0.263 bis 0.329 | 0.34 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9957 | 9957 | 0.320 bis 0.353 | 0.314 bis 0.336 | 0.410 bis 0.566 | 0.52 bis 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.378 bis 0.385 | 0.384 bis 0.387 | 0.456 bis 0.668 | 1.37 bis 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 bis 0.423 | 0.373 bis 0.377 | 0.629 bis 0.642 | 1.66 bis 1.74 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 bis 0.513 | 0.468 bis 0.482 | 0.545 bis 0.811 | 1.95 bis 1.99 |
| `system.rs` | 101 | 39775 bis 39887 | 39692 bis 39925 | 0.491 bis 0.496 | 0.495 bis 0.525 | 0.543 bis 0.884 | 1.30 bis 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.849 bis 0.906 | 0.856 bis 0.906 | 0.950 bis 1.006 | 4.73 bis 4.83 |
| `collections.rs` | 127 | 130905 | 130905 | 1.069 bis 1.114 | 1.072 bis 1.116 | 1.194 bis 1.258 | 5.48 bis 5.56 |
| `math.rs` | 189 | 392548 | 392548 | 3.456 bis 3.540 | 3.434 bis 3.482 | 3.563 bis 4.521 | 26.71 bis 28.26 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.061 bis 9.215 | 9.181 bis 9.220 | 10.215 bis 10.682 | 83.03 bis 88.62 |

### Derselbe Aufruf auf vier Wegen in 0.1.19

Drei Läufe der Phase `interface` mit 0.1.19 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.306 bis 0.364 | 0.391 bis 0.422 | 0.757 bis 0.814 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.382 bis 0.411 | 0.437 bis 0.483 | 0.597 bis 0.709 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.390 bis 0.433 | 0.423 bis 0.468 | 0.590 bis 0.925 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.102 bis 0.117 | 0.109 bis 0.196 | 0.169 bis 0.275 |
| Browser: GET | `/large` | 196 | 2000 | 0.566 bis 0.568 | 0.596 bis 0.606 | 1.208 bis 1.316 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.620 bis 0.625 | 0.695 bis 0.700 | 1.200 bis 1.265 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.644 bis 0.649 | 0.703 bis 0.740 | 1.119 bis 1.355 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.311 bis 0.313 | 0.537 bis 0.609 | 0.644 bis 0.721 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.045 bis 7.291 | 0.096 bis 0.135 | 0.248 bis 38.358 | 6.938 bis 7.144 |
| HTTP-API | `/small` | 7.048 bis 7.649 | 0.382 bis 0.518 | 0.635 bis 27.899 | 6.629 bis 7.155 |
| MCP über HTTP | `/small` | 7.277 bis 7.704 | 0.426 bis 0.541 | 0.828 bis 21.422 | 6.822 bis 7.157 |
| MCP über die Standardeingabe | `/small` | 6.740 bis 6.954 | 0.119 bis 0.126 | 0.241 bis 1.838 | 6.608 bis 6.822 |
| Browser | `/large` | 37.144 bis 37.455 | 0.163 bis 0.212 | 0.292 bis 16.293 | 36.941 bis 37.177 |
| HTTP-API | `/large` | 37.133 bis 37.244 | 0.777 bis 0.794 | 1.033 bis 1.067 | 36.338 bis 36.471 |
| MCP über HTTP | `/large` | 37.178 bis 37.321 | 0.822 bis 0.838 | 1.012 bis 1.074 | 36.320 bis 36.483 |
| MCP über die Standardeingabe | `/large` | 37.459 bis 40.386 | 0.225 bis 0.237 | 0.357 bis 3.641 | 37.085 bis 40.156 |

### Der Playground in 0.1.19

Drei Läufe der Phase `playground`, mit 15 Sitzungen.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 8.020 bis 8.367 | 8.796 bis 10.389 | 8.916 bis 10.750 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 71.052 bis 71.851 | 73.829 bis 85.278 | 75.114 bis 86.258 |
| Eine unveränderte Vorschau | 2000 | 0.457 bis 0.557 | 0.623 bis 0.782 | 1.026 bis 1.236 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 23.868 bis 24.162 | 26.551 bis 32.457 | 34.931 bis 37.042 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.681 bis 11.402 | 11.477 bis 13.871 | 12.237 bis 16.918 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 71.285 bis 73.785 | 85.226 bis 87.815 | 87.681 bis 89.737 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.370 bis 0.435 | 0.463 bis 0.553 | 0.889 bis 1.015 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.261 bis 24.236 | 26.120 bis 34.193 | 33.854 bis 36.207 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.6 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.9 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 129.5 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 144.2 bis 144.7 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 29.5 MiB |

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.19

Das Projekt der ersten Crate, `strsim` 0.11.1 aus einer Verzeichnisquelle: drei Läufe der Phase
`crates` auf `e40c674`, mit 0.1.19 allein, jeder Lauf neben 1.02 bis 1.04 Prozessoren anderer
Prozesse. Die Mediane liegen dort, wo der Abschnitt von 0.1.18 sie hat: ein späterer Start 295.76
bis 308.68 ms neben 301.00 bis 308.59 ms, die erste Anfrage nach einer Änderung von `Cargo.toml`
296.80 bis 298.35 ms neben 293.55 bis 298.41 ms, eine unveränderte Anfrage 0.39 bis 0.49 ms neben
0.39 bis 0.51 ms. Die beiden Programme liefen auf diesem Projekt nicht im Wechsel.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 479.56 bis 509.10 | 479.56 bis 509.10 | 479.56 bis 509.10 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 470.00 bis 501.00 | 470.00 bis 501.00 | 470.00 bis 501.00 |
| Die späteren Starts auf demselben Projekt | 4 | 295.76 bis 308.68 | 297.48 bis 309.51 | 297.48 bis 309.51 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 288.00 bis 294.00 | 290.00 bis 299.00 | 290.00 bis 299.00 |
| Eine unveränderte Anfrage | 2000 | 0.39 bis 0.49 | 0.51 bis 0.58 | 36.54 bis 37.66 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 7.30 bis 7.55 | 7.81 bis 8.63 | 11.49 bis 86.53 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 296.80 bis 298.35 | 304.48 bis 305.36 | 305.76 bis 311.33 |

### Eine frische Installation unter Linux in 0.1.19

Eine frische Installation des Checkouts auf `64273bf`, drei Läufe: rustup, die Toolchain,
`cargo install`, der erste Start und danach die Anfragen zweier Seiten.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.8 s | 0.7 s | 0.6 s |
| Die Toolchain, heruntergeladen und installiert | 18.3 s | 19.1 s | 18.1 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 12.7 s | 12.5 s | 12.8 s |
| Größe des installierten Befehls | 2,291,792 Bytes | 2,291,712 Bytes | 2,291,616 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.74 s | 15.07 s | 15.05 s |
| Davon die Vorbereitung der Standardbibliothek | 14.72 s | 15.05 s | 15.04 s |
| Größe des Cache-Ordners danach | 105,983,658 Bytes | 105,983,699 Bytes | 105,983,698 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 114.99 ms | 112.50 ms | 118.53 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.60 bis 31.72 | 31.88 bis 40.21 | 48.78 bis 49.67 | 51.28 bis 56.60 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.290 | 0.353 bis 0.366 | 0.376 bis 0.508 | 0.533 bis 0.572 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.248 bis 6.309 | 8.571 bis 9.345 | 22.722 bis 22.868 | 24.054 bis 29.580 |
| Das Speichern selbst | 200 | 0.139 bis 0.157 | 42.975 bis 150.714 | 0.152 bis 0.192 | 0.172 bis 0.263 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.435 bis 6.490 | 49.783 bis 160.434 | 22.881 bis 23.083 | 24.216 bis 32.448 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.9 bis 93.1 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 152.8 bis 163.3 MiB |  |

### Speicher mit 24 Seiten in 0.1.19

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version.

| Gemessen nach | 0.1.18, Server | 0.1.19, Server | 0.1.18, Analyseprozess | 0.1.19, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 27.0 MiB | 27.1 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 119.3 MiB | 121.5 MiB |
| der ersten Änderung jeder Seite | 82.1 MiB | 82.1 MiB | 133.7 MiB | 132.9 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 135.7 MiB | 134.8 MiB |

## 0.1.18

Gemessen am 2026-12-16 auf dem unter 0.0.3 beschriebenen Linux-Rechner, mit derselben Toolchain wie
0.1.17. Was sich auf dem Weg einer Anfrage geändert hat: Vor jedem Aufruf von cargo sieht der Server
nach den Dateien, die cargo liest, vom ausgelieferten Ordner bis zur Wurzel, und eine `Cargo.toml`
über dem ausgelieferten Ordner und `Cargo.lock` stehen in der Marke eines Projekts, was bei jeder
Anfrage an ein Projekt einige Aufrufe von `stat` kostet; jeden Aufruf von cargo startet ein Wächter,
eine Shell; und die Einstellungen einer Konfiguration kommen aus einem Aufruf `cargo config get`, wo
0.1.17 einen oder zwei machte. 0.1.18 wird mit 0.1.17 verglichen, wie es von crates.io installiert
wird, im Wechsel im Benchmark und in den Phasen `pause` und `pages`, in denen `measure.py` beide
Programme ausführt, und noch einmal im Wechsel in der Phase `crates`, mit `side.py`.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-10 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Vorgaben von cargo, Binärdatei von 2,211,920 Bytes, der Build des gemessenen Commits `4f539ea` |
| Verglichen mit | `rusterpret` 0.1.17, wie es von crates.io installiert wird, 2,146,520 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang von `measure.py` am 2026-12-16 von 17:58 bis 18:47, bei einer Last von 1.9 bis 3.0 in den Zeilen seines Logs, mit einer Schwelle von 2.0 statt 0.9: Der Prozess eines anderen Benutzers hielt während des ganzen Durchgangs einen Prozessor. Alle 30 Wartezeiten erreichten die Schwelle, die längste nach 30 s; jeder Lauf des Benchmarks wurde wegen dieses Prozesses zweimal wiederholt, und die behaltenen Läufe trafen auf 1.03 bis 1.04 Prozessoren anderer Prozesse. Die Läufe beider Programme im Wechsel in der Phase `crates` folgten ab 19:05 |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` des Repositorys auf dem Commit `4f539ea` gemessen,
aus einem eigenen Worktree, in dem nichts geändert wurde; von den Commits danach ändert einer Code,
`058c277`, den der Teil über ein Projekt beschreibt. Jede Tabelle nennt den niedrigsten und den
höchsten Wert aus drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes sagt, außer der
Tabelle der einmaligen Einrichtung mit einem Wert je Lauf, der Tabelle der Phase `pause` mit 15
Starts je Zeile und der mit 24 Seiten mit einem Lauf je Version. Die vorbereiteten Bibliotheken
wurden vor jedem Lauf des Benchmarks aus dem Seitencache entfernt. Die Phasen `written`,
`older_written`, `reread`, `starts`, `long` und `endurance` wurden nicht ausgeführt, und die lokale
Bibliothek von 0.1.17 wurde nicht erneut gemessen. Die Rohausgabe liegt in
`research/2026-12-16-0.1.18/measurement/`. Ein erster Durchgang in der Nacht davor lief teils auf
Code, der im selben Checkout gerade umgeschrieben wurde, und wird nicht verwendet; der Changelog
sagt, was er gelehrt hat.

### Anfragen in 0.1.18

Der Benchmark aus `tests/acceptance.rs`, drei Läufe gegen 0.1.17 und drei gegen 0.1.18, im Wechsel.
Der Prozess eines anderen Benutzers hielt während des ganzen Durchgangs einen Prozessor beschäftigt,
sodass jeder Lauf auf 1.03 bis 1.04 Prozessoren anderer Prozesse traf, beide Programme
gleichermaßen. Keine Zeile unterscheidet sich um mehr, als die Läufe eines Programms untereinander
abweichen, außer dem Formular für einen schon gespeicherten Fall, in allen drei Läufen 0.03 ms
höher; nach der Ursache wurde nicht gesucht.

| Messung | Messwerte pro Lauf | 0.1.17 Median | 0.1.17 p95 | 0.1.18 Median | 0.1.18 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.859 bis 7.319 | 7.756 bis 10.048 | 6.977 bis 7.391 | 9.929 bis 10.335 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 36.309 bis 36.555 | 50.040 bis 55.198 | 35.360 bis 36.956 | 50.124 bis 51.753 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.158 bis 0.189 | 0.223 bis 0.243 | 0.159 bis 0.187 | 0.186 bis 0.232 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.492 bis 6.697 | 8.897 bis 9.081 | 6.393 bis 6.574 | 7.461 bis 7.741 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.121 bis 8.346 | 8.925 bis 9.358 | 8.179 bis 8.222 | 9.210 bis 9.642 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.279 bis 10.340 | 11.061 bis 15.410 | 10.233 bis 10.402 | 13.178 bis 15.788 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.049 bis 37.330 | 44.071 bis 50.190 | 36.579 bis 37.181 | 45.463 bis 48.805 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.077 bis 25.823 | 27.177 bis 34.847 | 25.171 bis 25.700 | 27.168 bis 34.926 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.427 bis 33.624 | 34.812 bis 40.551 | 34.271 bis 34.769 | 35.487 bis 47.169 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.584 bis 0.632 | 0.593 bis 0.638 | 0.580 bis 0.596 | 0.584 bis 0.602 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 519.788 bis 526.373 | 522.226 bis 552.320 | 524.723 bis 529.324 | 535.003 bis 550.894 |

| Messung | Messwerte pro Lauf | 0.1.17 Median | 0.1.17 p95 | 0.1.18 Median | 0.1.18 p95 | 0.1.18 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 55.925 bis 55.942 | 66.986 bis 67.151 | 55.928 bis 55.942 | 66.985 bis 67.036 | 89.211 bis 100.402 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.390 bis 0.411 | 0.477 bis 0.700 | 0.425 bis 0.432 | 0.556 bis 0.755 | 0.942 bis 1.050 |
| Liste, aus der Ablage gelesen | 300 | 0.375 bis 0.409 | 0.432 bis 0.674 | 0.368 bis 0.376 | 0.393 bis 0.420 | 0.458 bis 0.700 |

Die erste Anfrage nach einer Pause, 15 Starts je Zeile.

| Pause vor der ersten Anfrage | 0.1.17 Median | 0.1.17 niedrigster und höchster Wert | 0.1.18 Median | 0.1.18 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 36.5 | 34.8 bis 945.7 | 37.3 | 35.1 bis 50.9 |
| 0.2 Sekunden | 28.6 | 26.1 bis 43.1 | 26.8 | 25.4 bis 41.0 |
| 0.5 Sekunden | 27.2 | 25.2 bis 42.6 | 26.7 | 25.8 bis 39.7 |
| 1.0 Sekunden | 27.9 | 25.9 bis 44.5 | 27.1 | 25.1 bis 41.5 |

### Gewöhnliche Seiten in 0.1.18

Die Seiten der Tests, je 2,000-mal angefragt.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.17 | Schritte pro Anfrage, 0.1.18 | 0.1.17 Median | 0.1.18 Median | 0.1.18 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.168 bis 0.194 | 0.165 bis 0.170 | 0.187 bis 0.227 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.225 bis 0.264 | 0.224 bis 0.226 | 0.245 bis 0.331 | 0.33 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9957 | 9957 | 0.313 bis 0.375 | 0.332 bis 0.338 | 0.569 bis 0.588 | 0.50 bis 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 bis 0.427 | 0.414 bis 0.423 | 0.434 bis 0.643 | 1.34 bis 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 bis 0.412 | 0.383 bis 0.418 | 0.636 bis 0.656 | 1.70 bis 1.80 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.465 bis 0.489 | 0.468 bis 0.469 | 0.600 bis 0.817 | 1.85 bis 1.88 |
| `system.rs` | 101 | 39664 bis 39901 | 39745 bis 39930 | 0.502 bis 0.539 | 0.493 bis 0.525 | 0.546 bis 0.869 | 1.31 bis 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 bis 0.870 | 0.849 bis 0.859 | 0.925 bis 0.978 | 4.63 bis 4.74 |
| `collections.rs` | 127 | 130905 | 130905 | 1.055 bis 1.095 | 1.062 bis 1.067 | 1.169 bis 1.216 | 5.44 bis 5.50 |
| `math.rs` | 189 | 392548 | 392548 | 3.364 bis 3.449 | 3.415 bis 3.443 | 4.304 bis 4.553 | 24.09 bis 25.23 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 bis 9.071 | 9.026 bis 9.070 | 10.148 bis 10.301 | 81.60 bis 85.81 |

### Derselbe Aufruf auf vier Wegen in 0.1.18

Drei Läufe der Phase `interface` mit 0.1.18 allein: dieselbe Seite auf jedem Weg 2,000-mal angefragt
und 200-mal geändert.

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.303 bis 0.316 | 0.379 bis 0.400 | 0.657 bis 0.794 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.375 bis 0.419 | 0.409 bis 0.457 | 0.580 bis 0.845 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.399 bis 0.439 | 0.456 bis 0.499 | 0.596 bis 0.681 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.100 bis 0.115 | 0.110 bis 0.212 | 0.171 bis 0.294 |
| Browser: GET | `/large` | 196 | 2000 | 0.571 bis 0.621 | 0.603 bis 0.972 | 1.100 bis 1.307 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.623 bis 0.717 | 0.687 bis 0.848 | 1.276 bis 2.103 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.649 bis 0.740 | 0.721 bis 0.811 | 1.147 bis 1.371 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.306 bis 0.315 | 0.566 bis 0.689 | 0.697 bis 0.783 |

Die erste Anfrage nach einer Änderung, das Speichern und die Anfrage getrennt.

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.023 bis 7.158 | 0.125 bis 0.135 | 0.226 bis 5.683 | 6.889 bis 7.027 |
| HTTP-API | `/small` | 7.393 bis 7.621 | 0.385 bis 0.515 | 0.721 bis 22.671 | 7.002 bis 7.090 |
| MCP über HTTP | `/small` | 7.462 bis 7.726 | 0.406 bis 0.543 | 0.685 bis 0.776 | 7.050 bis 7.178 |
| MCP über die Standardeingabe | `/small` | 6.749 bis 6.842 | 0.113 bis 0.128 | 0.281 bis 25.414 | 6.613 bis 6.699 |
| Browser | `/large` | 36.852 bis 37.663 | 0.166 bis 0.203 | 0.272 bis 0.326 | 36.629 bis 37.409 |
| HTTP-API | `/large` | 36.205 bis 37.287 | 0.656 bis 0.813 | 0.934 bis 1.076 | 35.556 bis 36.494 |
| MCP über HTTP | `/large` | 36.357 bis 36.925 | 0.732 bis 0.830 | 0.996 bis 1.201 | 35.612 bis 36.088 |
| MCP über die Standardeingabe | `/large` | 38.173 bis 39.302 | 0.242 bis 0.250 | 0.379 bis 0.397 | 37.951 bis 39.052 |

### Der Playground in 0.1.18

Drei Läufe der Phase `playground`, mit 15 Sitzungen.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 8.195 bis 8.590 | 8.771 bis 9.144 | 9.364 bis 11.359 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 71.324 bis 72.946 | 76.786 bis 86.262 | 81.731 bis 86.664 |
| Eine unveränderte Vorschau | 2000 | 0.435 bis 0.573 | 0.530 bis 0.770 | 0.928 bis 1.263 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 23.837 bis 23.898 | 26.762 bis 27.780 | 35.158 bis 37.870 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.431 bis 11.495 | 11.672 bis 12.274 | 11.881 bis 12.275 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 70.395 bis 70.966 | 72.977 bis 86.074 | 76.161 bis 87.042 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.369 bis 0.370 | 0.455 bis 0.465 | 0.871 bis 0.980 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 22.833 bis 23.171 | 25.507 bis 26.494 | 33.282 bis 34.220 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.5 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.7 bis 96.8 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 129.3 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 144.1 bis 144.6 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 29.4 MiB |

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.18

Das Projekt der ersten Crate, `strsim` 0.11.1 aus einer Verzeichnisquelle. Zuerst die drei Läufe der
Phase `crates` auf `4f539ea`. Dann beide Programme im Wechsel auf demselben Projekt, je drei Läufe,
um 19:00, während kein anderer Thread des Entwicklers baute und die Läufe auf 1.05 bis 1.23
Prozessoren anderer Prozesse trafen. Ein späterer Start und eine Änderung von `Cargo.toml` dauern 10
bis 20 ms länger als in 0.1.17: ein Aufruf von cargo mehr, der die Pfadabhängigkeiten nennt, bevor
etwas aufgelöst wird, und eine Shell um jeden Aufruf. Eine unveränderte Anfrage an das Projekt
brauchte 0.45 bis 0.51 ms neben 0.38 ms: Für jede beobachtete Datei, die fehlt, fragte der Server
das System zweimal.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 468.00 bis 497.83 | 468.00 bis 497.83 | 468.00 bis 497.83 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 459.00 bis 488.00 | 459.00 bis 488.00 | 459.00 bis 488.00 |
| Die späteren Starts auf demselben Projekt | 4 | 301.00 bis 308.59 | 307.02 bis 316.80 | 307.02 bis 316.80 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 288.00 bis 296.00 | 292.00 bis 308.00 | 292.00 bis 308.00 |
| Eine unveränderte Anfrage | 2000 | 0.39 bis 0.51 | 0.50 bis 0.59 | 37.76 bis 38.96 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 7.38 bis 7.79 | 8.06 bis 8.54 | 11.28 bis 29.69 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 293.55 bis 298.41 | 301.37 bis 309.17 | 301.89 bis 311.02 |

| Messung, Median | 0.1.17 | `4f539ea` |
| --- | ---: | ---: |
| Der erste Start auf dem Projekt | 396.05 bis 799.81 | 459.86 bis 531.92 |
| Die späteren Starts auf demselben Projekt | 282.92 bis 297.65 | 299.97 bis 310.38 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 276.00 bis 279.00 | 288.00 bis 291.00 |
| Eine unveränderte Anfrage | 0.38 | 0.45 bis 0.51 |
| Speichern und `GET` nach einer Änderung der Seite | 7.58 bis 7.86 | 7.39 bis 7.69 |
| Speichern und `GET` nach einer Änderung von `Cargo.toml` | 282.17 bis 286.47 | 298.83 bis 301.51 |

Der Commit `058c277` fragt deshalb einmal je beobachteter Datei und ändert sonst nichts. Er wurde
nur unter fremder Last gemessen: Die drei Programme im Wechsel von 19:05 bis 19:26 trafen auf den
Build eines anderen Agenten, mit 1.05 bis 4.64 Prozessoren anderer Prozesse in einem Lauf, und die
Zeilen eines Programms streuen stärker, als die Programme sich unterscheiden. Die Tabelle ist eine
Beobachtung, kein Vergleich, und sie wurde nicht auf einer ruhigen Maschine wiederholt.

| Messung, Median | 0.1.17 | `4f539ea` | `058c277` |
| --- | ---: | ---: | ---: |
| Der erste Start auf dem Projekt | 452.45 bis 558.24 | 465.36 bis 511.70 | 463.11 bis 549.16 |
| Die späteren Starts auf demselben Projekt | 273.27 bis 298.05 | 289.42 bis 312.34 | 306.61 bis 326.68 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 259.00 bis 281.00 | 281.00 bis 295.00 | 289.00 bis 304.00 |
| Eine unveränderte Anfrage | 0.39 bis 0.49 | 0.43 bis 0.55 | 0.39 bis 0.42 |
| Speichern und `GET` nach einer Änderung der Seite | 7.00 bis 28.91 | 7.02 bis 7.81 | 6.80 bis 7.11 |
| Speichern und `GET` nach einer Änderung von `Cargo.toml` | 281.37 bis 285.09 | 300.36 bis 314.35 | 294.35 bis 301.28 |

### Eine frische Installation unter Linux in 0.1.18

Eine frische Installation des Checkouts auf `4f539ea`, drei Läufe: rustup, die Toolchain,
`cargo install`, der erste Start und danach die Anfragen zweier Seiten.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.8 s | 0.8 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 47.1 s | 20.9 s | 19.5 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 12.3 s | 12.4 s | 12.3 s |
| Größe des installierten Befehls | 2,216,576 Bytes | 2,216,432 Bytes | 2,216,568 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.97 s | 14.51 s | 14.77 s |
| Davon die Vorbereitung der Standardbibliothek | 14.96 s | 14.50 s | 14.77 s |
| Größe des Cache-Ordners danach | 105,760,261 Bytes | 105,760,423 Bytes | 105,759,893 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 124.52 ms | 122.24 ms | 115.63 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.76 bis 31.18 | 33.79 bis 37.78 | 49.52 bis 50.13 | 51.57 bis 58.81 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.290 bis 0.295 | 0.354 bis 0.375 | 0.445 bis 0.505 | 0.471 bis 0.532 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.221 bis 6.398 | 6.979 bis 8.564 | 22.573 bis 22.820 | 23.380 bis 31.524 |
| Das Speichern selbst | 200 | 0.085 bis 0.153 | 0.146 bis 183.817 | 0.079 bis 0.162 | 0.169 bis 45.421 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.313 bis 6.564 | 7.165 bis 191.452 | 22.761 bis 23.003 | 23.499 bis 68.160 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.9 bis 93.0 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 160.1 bis 162.2 MiB |  |

### Speicher mit 24 Seiten in 0.1.18

Ein Ordner mit 24 Seiten, jede einmal angefragt und zweimal geändert, ein Lauf je Version.

| Gemessen nach | 0.1.17, Server | 0.1.18, Server | 0.1.17, Analyseprozess | 0.1.18, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 127.7 MiB | 117.9 MiB |
| der ersten Änderung jeder Seite | 82.0 MiB | 82.1 MiB | 133.9 MiB | 123.7 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 136.4 MiB | 135.0 MiB |

## 0.1.17

Gemessen am 2026-12-05 und am 2026-12-06 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie 0.1.16, dem Neustart vom 2026-12-05 um
05:31. Was sich auf dem Weg einer Anfrage geändert hat: Ein Projekt darf seine eigenen Bibliotheken
mit einem `path` nennen, und der Analyseprozess übersetzt sie selbst; jede Vorbereitung prüft die
Seite und jede Crate außerhalb der Toolchain, deren Prüfung der Analyseprozess noch nicht hält, auf
das, was der Interpreter nicht so ausführen würde wie das native Programm: eine Funktion, die der
Loader ausführt, Assembler, einen festen Symbolnamen, eine native Bibliothek und einen globalen
Allokator in irgendeiner Crate; und ein Server ohne die Schnittstelle fragt cargo bei jeder
Vorbereitung der Abhängigkeiten nach der Tabelle `env` seiner Konfiguration. 0.1.17 wird mit 0.1.16
wie von crates.io installiert verglichen: abwechselnd im Benchmark und in den Phasen `starts`,
`pause` und `pages`, wo `measure.py` beide Programme laufen lässt, noch einmal abwechselnd in den
Phasen `interface` und `crates`, mit `side.py` neben der Rohausgabe, und mit dem Abschnitt von
0.1.16 für `playground` und `install`. 0.1.16 liefert kein Projekt mit einer lokalen Bibliothek aus,
deshalb wird dieser Teil mit `e8ab26d` verglichen, demselben Code vor den oben genannten Prüfungen.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-05 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Voreinstellungen von cargo, Binärdatei mit 2,141,872 Bytes, der Build des Commits `14eee82`, der gemessen wurde; der endgültige Code ergibt 2,146,264 Bytes |
| Verglichen mit | `rusterpret` 0.1.16 wie von crates.io installiert, 1,945,224 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang von `measure.py` am 2026-12-05 von 21:27 bis 22:11, bei einer Last von 0.12 bis 1.96 in den Zeilen seines Logs; alle 25 Wartezeiten auf eine Last unter 0.9 erreichten sie, die längste nach 55 s, und die behaltenen Läufe trafen auf 0.02 bis 0.04 Prozessoren anderer Prozesse. Die Phasen `interface` und `crates` mit beiden Programmen abwechselnd von 22:46 bis 23:11, bei einer Last von 0.00 bis 1.31. Am 2026-12-06 die Phase `crates` neben einem Build ohne einen Aufruf von 03:42 bis 03:43 und mit drei Programmen abwechselnd von 04:21 bis 04:22, bei einer Last von 0.26 bis 0.90, und die Phase `install` noch einmal von 03:43 bis 03:54 und von 04:12 bis 04:16; während des Durchgangs von 03:43 baute ein anderes Projekt der Maschine, mit einer Last von bis zu 7.46 |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository auf dem Commit `14eee82`
gemessen, sofern ein Teil kein anderes Programm nennt. Danach änderte der Commit `1ab95cf`, wie die
Befehlszeile gelesen wird, einmal beim Start des Programms; dafür wurde keine Phase wiederholt, und
der letzte Durchgang der Phase `install` baut den endgültigen Code. Jede Tabelle nennt den
niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden, sofern eine Spalte nichts
anderes angibt, außer der Tabelle der einmaligen Einrichtung mit einem Wert pro Lauf, der Tabelle
der Phase `pause` mit 15 Starts pro Zeile, der mit 24 Seiten mit einem Lauf pro Version und den
Tabellen der lokalen Bibliothek, die sagen, was sie enthalten. Die vorbereiteten Bibliotheken wurden
vor jedem Lauf des Benchmarks aus dem Page Cache verdrängt. Die Phasen `written`, `older_written`,
`reread`, `long` und `endurance` liefen nicht, wie bei 0.1.16. Die Rohausgabe liegt in
`research/2026-12-05-0.1.17/measurement/` und, für die lokale Bibliothek, in
`research/2026-12-05-local-library/results/`.

Im Durchgang und in den Läufen vom 2026-12-05 danach lag der Ordner der Ergebnisse im Checkout,
gegen die Regel von `CONTRIBUTING.md`. Für die Phase `install` änderte das, was installiert wurde,
wie ihr Teil sagt, und die Phase lief noch einmal außerhalb des Checkouts; ebenso die Phase
`crates`, deren Projekt in diesem Ordner liegt, mit Zeiten, die mit den Läufen darin übereinstimmen.
`measure.py` hält jetzt an, wenn sein Ordner der Ergebnisse im Checkout liegt.

### Anfragen in 0.1.17

Der Benchmark von `tests/acceptance.rs`, drei Läufe gegen 0.1.16 und drei gegen 0.1.17, abwechselnd,
jeder mit 0.03 bis 0.04 Prozessoren anderer Prozesse.

| Messung | Messwerte pro Lauf | 0.1.16 Median | 0.1.16 p95 | 0.1.17 Median | 0.1.17 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.596 bis 6.736 | 7.836 bis 10.871 | 6.647 bis 7.210 | 8.263 bis 10.576 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.930 bis 37.199 | 48.677 bis 53.470 | 35.930 bis 36.800 | 49.664 bis 57.332 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.168 bis 0.184 | 0.230 bis 0.243 | 0.144 bis 0.185 | 0.171 bis 0.260 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.382 bis 6.529 | 7.248 bis 9.520 | 6.503 bis 6.554 | 7.808 bis 9.151 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 7.995 bis 8.093 | 9.306 bis 11.208 | 8.069 bis 8.233 | 8.752 bis 11.625 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.359 bis 10.563 | 11.218 bis 16.102 | 10.289 bis 10.349 | 11.035 bis 13.611 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.172 bis 36.893 | 44.627 bis 45.658 | 36.411 bis 36.576 | 41.340 bis 43.993 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.137 bis 25.620 | 27.136 bis 33.628 | 25.338 bis 25.633 | 26.739 bis 27.289 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.472 bis 33.694 | 35.061 bis 39.476 | 33.521 bis 34.711 | 34.757 bis 35.933 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.570 bis 0.593 | 0.580 bis 0.600 | 0.594 bis 0.602 | 0.600 bis 0.610 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 514.370 bis 520.456 | 522.161 bis 529.299 | 514.971 bis 517.280 | 525.097 bis 530.594 |

- **Jede Zeile bis auf zwei überlappte im Median den Bereich von 0.1.16.** Die Antwort mit einer
  Diagnose lag knapp darunter, 10.289 bis 10.349 ms gegen 10.359 bis 10.563 ms, und das native
  `fib(27)`, in beiden derselbe Code des Testprozesses, knapp darüber, 0.594 bis 0.602 ms gegen
  0.570 bis 0.593 ms.
- **Eine Anfrage nach einer Änderung lag am oberen Ende des Bereichs:** 6.503 bis 6.554 ms gegen
  6.382 bis 6.529 ms für das Programm mit 7 Zeilen und 8.069 bis 8.233 ms gegen 7.995 bis 8.093 ms
  für das Programm mit 59 Zeilen. Jede Vorbereitung prüft die Seite jetzt auf das, was außerhalb des
  Interpreters laufen würde; die Phase `interface` unten stellt dafür beide Programme nebeneinander.

| Messung | Messwerte pro Lauf | 0.1.16 Median | 0.1.16 p95 | 0.1.17 Median | 0.1.17 p95 | 0.1.17 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 67.062 bis 67.137 | 77.629 bis 78.374 | 67.027 bis 67.123 | 69.020 bis 78.322 | 79.093 bis 112.814 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.400 bis 0.429 | 0.540 bis 0.747 | 0.418 bis 0.432 | 0.728 bis 0.769 | 1.033 bis 1.343 |
| Liste, aus der Ablage gelesen | 300 | 0.374 bis 0.408 | 0.411 bis 0.461 | 0.381 bis 0.417 | 0.412 bis 0.470 | 0.473 bis 0.733 |

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.16 Median | 0.1.16 niedrigster und höchster Wert | 0.1.17 Median | 0.1.17 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 35.3 | 33.7 bis 955.6 | 35.3 | 34.1 bis 42.7 |
| 0.2 Sekunden | 26.7 | 25.5 bis 39.5 | 26.6 | 24.1 bis 39.1 |
| 0.5 Sekunden | 26.8 | 25.6 bis 29.2 | 27.0 | 25.6 bis 40.3 |
| 1.0 Sekunden | 27.6 | 25.8 bis 40.3 | 26.8 | 26.0 bis 41.5 |

- **Die erste Anfrage dauert so lange wie in 0.1.16,** im Median auf 0.8 ms genau. Eine erste
  Anfrage von 0.1.16 ohne Pause brauchte 955.6 ms.

### Gewöhnliche Seiten in 0.1.17

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39`
und als dieselbe Funktion nativ in den Testprozess übersetzt, 2,000 Mal pro Lauf nach 300 ms zum
Aufwärmen gemessen. Die nativen Zeiten sind in Mikrosekunden.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.16 | Schritte pro Anfrage, 0.1.17 | 0.1.16 Median | 0.1.17 Median | 0.1.17 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.177 bis 0.191 | 0.165 bis 0.168 | 0.204 bis 0.226 | 0.03 bis 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.218 bis 0.232 | 0.215 bis 0.261 | 0.289 bis 0.336 | 0.32 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.326 bis 0.366 | 0.314 bis 0.332 | 0.370 bis 0.556 | 0.49 bis 0.50 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 bis 0.431 | 0.367 bis 0.414 | 0.407 bis 0.452 | 1.31 bis 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.381 bis 0.385 | 0.370 bis 0.408 | 0.468 bis 0.623 | 1.61 bis 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.472 bis 0.477 | 0.451 bis 0.456 | 0.500 bis 0.555 | 1.79 bis 1.92 |
| `system.rs` | 101 | 39,785 bis 39,915 | 39,743 bis 39,915 | 0.497 bis 0.538 | 0.485 bis 0.532 | 0.554 bis 0.574 | 1.26 bis 1.28 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 bis 0.871 | 0.823 bis 0.852 | 0.920 bis 1.006 | 4.37 bis 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.080 bis 1.089 | 1.044 bis 1.061 | 1.193 bis 1.253 | 5.13 bis 5.44 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.457 bis 3.498 | 3.359 bis 3.399 | 3.772 bis 4.472 | 24.76 bis 26.60 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.125 bis 9.247 | 8.687 bis 9.048 | 10.021 bis 10.326 | 77.77 bis 82.37 |

- **Sechs Programme überlappen den Bereich von 0.1.16, und fünf antworten darunter:** `doubled.rs`
  mit 0.165 bis 0.168 ms gegen 0.177 bis 0.191 ms, und `numbers.rs`, `collections.rs`, `math.rs` und
  `integers.rs`, deren Bereiche unterhalb dessen enden, wo die von 0.1.16 beginnen. Jedes Programm
  braucht dieselbe Zahl an Schritten; `system.rs` startet seine `HashMap` in beiden Versionen aus
  zufälligen Bytes. Warum diese fünf niedriger liegen, wurde nicht untersucht.

### Derselbe Aufruf auf vier Wegen in 0.1.17

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen von einem Client in Python befragt. Die Phase misst
nur das neue Programm. Im Durchgang lief sie von 21:47 bis 21:50, mit 0.02 Prozessoren anderer
Prozesse.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.341 bis 0.343 | 0.424 bis 0.448 | 0.755 bis 0.998 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.399 bis 0.473 | 0.432 bis 0.550 | 0.597 bis 0.801 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.431 bis 0.475 | 0.465 bis 0.561 | 0.647 bis 0.873 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.118 bis 0.138 | 0.126 bis 0.262 | 0.165 bis 0.317 |
| Browser: GET | `/large` | 196 | 2000 | 0.592 bis 0.672 | 0.689 bis 0.727 | 1.201 bis 1.396 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.649 bis 0.650 | 0.749 bis 0.762 | 1.141 bis 1.223 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.678 bis 0.682 | 0.763 bis 0.782 | 1.327 bis 1.480 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.330 bis 0.337 | 0.360 bis 0.571 | 0.642 bis 0.738 |

Die erste Anfrage nach einer Änderung, 200 Änderungen pro Lauf, das Speichern und die Anfrage
getrennt gemessen:

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 7.095 bis 7.268 | 0.084 bis 0.099 | 2.447 bis 25.195 | 6.996 bis 7.156 |
| HTTP-API | `/small` | 7.373 bis 7.425 | 0.392 bis 0.414 | 0.851 bis 21.805 | 6.984 bis 7.019 |
| MCP über HTTP | `/small` | 7.437 bis 7.798 | 0.413 bis 0.558 | 0.737 bis 0.799 | 7.001 bis 7.242 |
| MCP über die Standardeingabe | `/small` | 6.859 bis 6.979 | 0.117 bis 0.119 | 4.758 bis 21.742 | 6.726 bis 6.853 |
| Browser | `/large` | 36.804 bis 37.362 | 0.211 bis 0.219 | 0.292 bis 0.425 | 36.596 bis 37.126 |
| HTTP-API | `/large` | 37.460 bis 37.661 | 0.789 bis 0.799 | 1.063 bis 1.083 | 36.699 bis 36.866 |
| MCP über HTTP | `/large` | 37.327 bis 37.763 | 0.822 bis 0.834 | 1.082 bis 1.136 | 36.553 bis 36.930 |
| MCP über die Standardeingabe | `/large` | 36.666 bis 37.119 | 0.232 bis 0.237 | 0.345 bis 0.429 | 36.425 bis 36.824 |

Beide Programme abwechselnd, je drei Läufe, von 22:46 bis 22:51, mit 0.02 Prozessoren anderer
Prozesse: eine unveränderte Seite und die Anfrage nach einem Speichern.

| Messung | Weg | Seite | 0.1.16 Median | 0.1.16 p95 | 0.1.17 Median | 0.1.17 p95 |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Eine unveränderte Seite | Browser | `/small` | 0.339 bis 0.424 | 0.436 bis 0.506 | 0.358 bis 0.453 | 0.410 bis 0.513 |
| Eine unveränderte Seite | HTTP-API | `/small` | 0.458 bis 0.500 | 0.491 bis 0.580 | 0.436 bis 0.463 | 0.503 bis 0.538 |
| Eine unveränderte Seite | MCP über HTTP | `/small` | 0.444 bis 0.485 | 0.504 bis 0.557 | 0.483 bis 0.486 | 0.556 bis 0.560 |
| Eine unveränderte Seite | MCP über die Standardeingabe | `/small` | 0.139 bis 0.151 | 0.148 bis 0.267 | 0.148 bis 0.150 | 0.162 bis 0.301 |
| Eine unveränderte Seite | Browser | `/large` | 0.615 bis 0.674 | 0.683 bis 0.734 | 0.610 bis 0.612 | 0.688 bis 0.702 |
| Eine unveränderte Seite | HTTP-API | `/large` | 0.681 bis 0.737 | 0.913 bis 0.938 | 0.671 bis 0.672 | 0.839 bis 0.916 |
| Eine unveränderte Seite | MCP über HTTP | `/large` | 0.706 bis 0.707 | 0.808 bis 0.822 | 0.699 bis 0.705 | 0.800 bis 0.957 |
| Eine unveränderte Seite | MCP über die Standardeingabe | `/large` | 0.343 bis 0.351 | 0.580 bis 0.617 | 0.334 bis 0.342 | 0.571 bis 0.824 |
| Die Anfrage nach einem Speichern | Browser | `/small` | 6.881 bis 7.167 | 7.553 bis 8.354 | 7.092 bis 7.239 | 8.088 bis 8.822 |
| Die Anfrage nach einem Speichern | HTTP-API | `/small` | 7.059 bis 7.166 | 7.467 bis 8.002 | 7.223 bis 7.275 | 7.986 bis 8.076 |
| Die Anfrage nach einem Speichern | MCP über HTTP | `/small` | 6.979 bis 7.231 | 7.481 bis 8.155 | 7.269 bis 7.335 | 8.148 bis 8.257 |
| Die Anfrage nach einem Speichern | MCP über die Standardeingabe | `/small` | 6.650 bis 6.727 | 7.542 bis 8.412 | 6.805 bis 6.873 | 7.760 bis 9.258 |
| Die Anfrage nach einem Speichern | Browser | `/large` | 36.241 bis 37.075 | 42.765 bis 43.872 | 36.799 bis 37.036 | 43.666 bis 45.181 |
| Die Anfrage nach einem Speichern | HTTP-API | `/large` | 36.505 bis 36.871 | 48.155 bis 49.829 | 36.638 bis 36.842 | 43.825 bis 50.150 |
| Die Anfrage nach einem Speichern | MCP über HTTP | `/large` | 36.646 bis 37.034 | 45.499 bis 46.630 | 36.492 bis 37.210 | 44.016 bis 49.794 |
| Die Anfrage nach einem Speichern | MCP über die Standardeingabe | `/large` | 36.186 bis 36.489 | 40.093 bis 42.307 | 36.237 bis 36.682 | 42.401 bis 45.053 |

- **Nach einer Änderung der kleinen Seite braucht die Anfrage auf jedem Weg 0.1 bis 0.2 ms mehr als
  in 0.1.16,** 6.805 bis 7.335 ms gegen 6.650 bis 7.231 ms, und auf drei der vier Wege überlappen
  sich die Bereiche der beiden Programme nicht. Es ist die Prüfung der Seite bei jeder Vorbereitung.
- **Die große Seite überlappt nach einer Änderung auf jedem Weg den Bereich von 0.1.16,** ebenso
  eine unveränderte kleine Seite. Eine unveränderte große Seite lag auf jedem Weg knapp unter
  0.1.16, um höchstens 0.07 ms.
- **Ein Speichern brauchte im Durchgang im Median 0.08 bis 0.83 ms, und einzelne Speichervorgänge
  der kleinen Seite bis zu 25.2 ms.** Das Speichern von etwa 20 ms im Median, auf das der Durchgang
  von 0.1.16 traf, kam nicht wieder.

### Der Playground in 0.1.17

Die Phase `playground`, wie im Abschnitt von 0.1.13, drei Läufe, jeder ein Playground für 15
Sitzungen ohne Grenze, mit seinen Vorschauen an einem zweiten Port. Die Seite ist
`examples/playground/index.rs` mit 124 Zeilen. Die Läufe trafen auf 0.02 bis 0.03 Prozessoren
anderer Prozesse.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 8.044 bis 8.795 | 8.787 bis 9.511 | 8.963 bis 10.968 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 72.181 bis 74.275 | 75.027 bis 87.610 | 82.145 bis 89.599 |
| Eine unveränderte Vorschau | 2000 | 0.434 bis 0.539 | 0.534 bis 0.741 | 1.088 bis 1.362 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 23.632 bis 24.174 | 26.953 bis 29.178 | 35.045 bis 106.459 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 11.059 bis 11.641 | 12.158 bis 12.257 | 12.328 bis 12.989 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 71.954 bis 73.544 | 77.569 bis 85.327 | 85.904 bis 88.903 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.404 bis 0.431 | 0.489 bis 0.509 | 0.897 bis 0.967 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.391 bis 23.504 | 24.863 bis 26.132 | 33.061 bis 37.038 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.4 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.6 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 129.0 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 143.6 bis 158.5 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 29.1 bis 29.3 MiB |

- **Eine Sitzung startet in 8.0 bis 8.8 ms,** gegen 7.9 bis 8.8 ms im Abschnitt von 0.1.16, und ihre
  erste Vorschau braucht 72.2 bis 74.3 ms, gegen 71.5 bis 73.7 ms. Ein Speichern, bis die Vorschau
  es zeigt, brauchte 23.6 bis 24.2 ms, gegen 24.2 bis 25.2 ms, und dieselbe Seite aus `serve` 23.4
  bis 23.5 ms in denselben Läufen.
- **Eine Sitzung hält nach ihrer ersten Vorschau 129.0 MiB in ihren zwei Prozessen,** 0.8 bis 0.9
  MiB mehr als in 0.1.16: der Server 32.4 MiB gegen 32.1 MiB und der Analyseprozess 96.6 MiB gegen
  96.1 bis 96.2 MiB. Nach 200 Speichervorgängen hielt eine Sitzung in zwei Läufen 143.6 und 144.1
  MiB und in einem 158.5 MiB, gegen 142.7 bis 142.9 MiB in 0.1.16.

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.17

Die Phase `crates`, wie im Abschnitt von 0.1.15, drei Läufe im Durchgang von 21:51 bis 21:52, mit
0.02 bis 0.03 Prozessoren anderer Prozesse.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 476.04 bis 484.95 |  |  |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 467 bis 476 |  |  |
| Die späteren Starts auf demselben Projekt | 4 | 276.97 bis 289.56 | 284.39 bis 291.94 |  |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 265 bis 274 | 269 bis 281 |  |
| Eine unveränderte Anfrage | 2000 | 0.39 bis 0.51 | 0.48 bis 0.59 | 36.82 bis 37.71 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 7.52 bis 7.72 | 8.29 bis 9.29 | 11.07 bis 36.07 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 272.87 bis 275.27 | 279.98 bis 285.52 | 286.13 bis 290.49 |

Die Mediane derselben Phase mit drei Programmen abwechselnd, je drei Läufe, am 2026-12-06 von 04:21
bis 04:22, mit dem Ordner der Ergebnisse außerhalb des Checkouts und 0.01 bis 0.02 Prozessoren
anderer Prozesse: 0.1.16, 0.1.17 und ein Build des Codes von 0.1.17 ohne den Aufruf
`cargo config get env`.

| Messung, Median | 0.1.16 | 0.1.17 | 0.1.17 ohne den Aufruf |
| --- | ---: | ---: | ---: |
| Der erste Start auf dem Projekt | 454.77 bis 499.39 | 468.43 bis 478.85 | 466.18 bis 487.76 |
| Die späteren Starts auf demselben Projekt | 267.21 bis 272.82 | 273.82 bis 285.10 | 263.32 bis 271.56 |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 256 bis 259 | 265 bis 271 | 255 bis 259 |
| Eine unveränderte Anfrage | 0.38 bis 0.39 | 0.38 bis 0.50 | 0.39 bis 0.51 |
| Speichern und `GET` nach einer Änderung der Seite | 7.13 bis 7.21 | 7.24 bis 7.77 | 7.30 bis 7.52 |
| Speichern und `GET` nach einer Änderung von `Cargo.toml` | 263.63 bis 264.40 | 273.18 bis 276.23 | 262.06 bis 265.42 |

- **Ein späterer Start und eine Änderung von `Cargo.toml` brauchen etwa 10 ms mehr als in 0.1.16,**
  3 bis 4 Prozent: 273.82 bis 285.10 ms gegen 267.21 bis 272.82 ms, und 273.18 bis 276.23 ms gegen
  263.63 bis 264.40 ms. Seit 0.1.17 fragt ein Server ohne die Schnittstelle cargo bei jeder
  Vorbereitung der Abhängigkeiten nach der Tabelle `env` seiner Konfiguration, ein weiterer Prozess
  von cargo, damit eine Seite, die nach einem Namen aus `[env]` fragt, abgelehnt wird und keinen
  anderen Wert bekommt als bei `cargo run`. Der Build ohne diesen Aufruf erreicht die Zeiten von
  0.1.16, 263.32 bis 271.56 ms und 262.06 bis 265.42 ms.
- **Eine Änderung der Seite braucht 7.24 bis 7.77 ms,** gegen 7.13 bis 7.21 ms für 0.1.16. Der Build
  ohne den Aufruf brauchte 7.30 bis 7.52 ms, der Aufruf ist also nicht das, was eine Änderung der
  Seite bezahlt.
- **Der erste Start auf dem Projekt** brauchte 468 bis 479 ms gegen 455 bis 499 ms.
- **Zwei Paare, die davor gemessen wurden, ergaben dasselbe Bild,** mit dem Ordner der Ergebnisse im
  Checkout: 0.1.16 und 0.1.17 am 2026-12-05 um 23:10 mit 265.00 bis 271.10 ms und 274.68 bis 279.43
  ms für einen späteren Start, und 0.1.17 und der Build ohne den Aufruf am 2026-12-06 um 03:42 mit
  275.34 bis 283.36 ms und 267.07 bis 273.95 ms (`side-by-side-22-50/` und `crates-without-env/` im
  Ordner der Rohausgabe).

### Eigene Bibliotheken in 0.1.17

`research/2026-12-05-local-library/probe.py` am 2026-12-05 von 21:14 bis 21:16, bei einer Last von
0.7 bis 1.2, Release-Builds, 40 Anfragen jeder Art, eine nach der anderen, jede Änderung unmittelbar
vor ihrer Anfrage geschrieben, ein Lauf pro Programm. Der Code von 0.1.17 steht neben `e8ab26d`,
weil 0.1.16 kein Projekt mit einer lokalen Bibliothek ausliefert. Jede Antwort wurde mit dem Wert
verglichen, den `cargo run` ausgibt.

| Von der Änderung bis zur Antwort | 0.1.17 Median | 0.1.17 p95 | `e8ab26d` Median | `e8ab26d` p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, unveränderte Anfrage | 0.5 | 0.7 | 0.4 | 0.6 |
| `project/`, Änderung einer Funktion der Bibliothek | 16.3 | 18.3 | 16.4 | 20.2 |
| `project/`, Änderung der Seite | 10.0 | 10.3 | 9.8 | 10.3 |
| `project/`, Änderung der `Cargo.toml`, mit cargo | 202.0 | 210.6 | 202.2 | 208.0 |
| Eine Bibliothek mit 400 Funktionen, die Seite ruft 200: Änderung einer Funktion | 100.6 | 112.5 | 100.1 | 111.1 |
| Dieselbe, Änderung der Seite | 18.5 | 19.2 | 18.5 | 19.6 |
| Eine Seite mit `pxfm` 0.1.30 (3,715 KiB Rust), Änderung der Seite | 9.0 | 12.7 | 8.9 | 9.9 |
| Eine Seite mit `linux-raw-sys` 0.12.1 (16,495 KiB), Änderung der Seite | 8.4 | 9.3 | 9.1 | 9.9 |

Die erste Anfrage nach einem Start des Servers, der Median von 15 Starts, in zwei Runden mit den
beiden Programmen abwechselnd, am 2026-12-06 um 04:10, bei einer Last von 1.7 bis 2.2:

| Die erste Anfrage nach einem Start | 0.1.17 | `e8ab26d` |
| --- | ---: | ---: |
| Eine Seite mit `pxfm` 0.1.30 | 315.8 und 317.3 | 276.9 und 277.4 |
| Eine Seite mit `linux-raw-sys` 0.12.1 | 265.7 und 265.9 | 260.6 und 260.0 |

- **Eine Änderung dauert so lange wie vor den Prüfungen.** Jeder Median der ersten Tabelle liegt
  höchstens 1 ms von `e8ab26d` entfernt; das p95 mit `pxfm` liegt 2.8 ms höher.
- **Die erste Anfrage nach einem Start bezahlt die Prüfung einer Crate einmal:** 39 bis 40 ms mit
  `pxfm` und 5 bis 6 ms mit `linux-raw-sys`. Die Prüfung fragt das MIR jeder Funktion der Crate ab,
  und der Analyseprozess behält ihr Ergebnis unter dem Crate-Hash.
- **Ohne diesen Zwischenspeicher** brauchte eine Änderung der Seite mit `pxfm` 39.6 ms und nicht 9.0
  ms, und mit `linux-raw-sys` 18.0 ms und nicht 8.9 ms (`results/check-without-cache.txt`), weil
  jede Vorbereitung jede Crate erneut prüfte.
- **Was eine Änderung einer Bibliothek kostet, hängt davon ab, was die Seite von ihr benutzt.**
  Zwischen den Vorbereitungen wird nichts von einer lokalen Bibliothek behalten, also übersetzt jede
  Vorbereitung erneut, was die Seite benutzt: bei einer Bibliothek mit 400 Funktionen, von denen die
  Seite 200 aufruft, 100.6 ms für eine Änderung der Bibliothek und 18.5 ms für eine Änderung der
  Seite.

| Residenter Speicher, eine Bibliothek mit 400 Funktionen | Server | Analyseprozess |
| --- | ---: | ---: |
| 0.1.17 nach der ersten Anfrage | 33,780 KiB | 105,348 KiB |
| 0.1.17 nach 100 Änderungen einer Funktion | 34,560 KiB | 133,768 KiB |
| 0.1.17 nach 1,000 Änderungen | 34,756 KiB | 135,212 KiB |
| `e8ab26d`, nach der ersten Anfrage und nach 100 Änderungen | 33,688 und 34,468 KiB | 104,264 und 135,296 KiB |
| 0.1.17 im selben Lauf, nach der ersten Anfrage und nach 100 Änderungen | 33,872 und 34,652 KiB | 98,492 und 134,236 KiB |

- **Der Analyseprozess wächst in den ersten 100 Änderungen auf 133,768 bis 135,296 KiB und danach
  kaum noch,** in `e8ab26d` wie in 0.1.17, die Prüfungen und ihr Zwischenspeicher ändern das also
  nicht. Die Ursache wurde nicht untersucht. Die Bibliotheksfunktionen, die der Analyseprozess
  behält, blieben bei 980, und keine Antwort war falsch.

### Eine frische Installation unter Linux in 0.1.17

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, am 2026-12-06 von 04:12 bis 04:16, aus
dem Checkout auf `e222cae`, dessen Code der endgültige ist, bei einer Last von 0.54 bis 2.05; alle
drei Wartezeiten von `measure.py` auf eine Last unter 0.9 erreichten sie. Jede Antwort wurde auf
ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren Body geprüft. Es ist der dritte
Durchgang dieser Phase; die beiden davor nennt der Text unter den Tabellen.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.8 s | 0.6 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 21.0 s | 19.6 s | 19.4 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 11.8 s | 11.8 s | 11.3 s |
| Größe des installierten Befehls | 2,151,264 Bytes | 2,151,264 Bytes | 2,151,304 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.59 s | 14.51 s | 14.41 s |
| Davon die Vorbereitung der Standardbibliothek | 14.59 s | 14.50 s | 14.40 s |
| Größe des Cache-Ordners danach | 105,776,010 Bytes | 105,776,401 Bytes | 105,776,139 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 114.06 ms | 113.44 ms | 110.54 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.41 bis 31.09 | 31.88 bis 41.76 | 48.38 bis 50.31 | 52.08 bis 54.32 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.287 bis 0.300 | 0.364 bis 0.377 | 0.429 bis 0.516 | 0.475 bis 0.573 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.395 bis 6.450 | 8.466 bis 9.910 | 22.792 bis 23.135 | 24.164 bis 25.724 |
| Das Speichern selbst | 200 | 0.152 bis 0.155 | 171.392 bis 351.857 | 0.079 bis 0.186 | 0.228 bis 0.250 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.571 bis 6.608 | 179.507 bis 360.234 | 22.925 bis 23.315 | 24.422 bis 29.883 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.8 bis 92.9 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 152.4 bis 161.0 MiB |  |

- **Die einmalige Einrichtung dauerte 45.8 bis 48.2 Sekunden,** gegen 46.0 bis 48.4 Sekunden in
  0.1.16: die Toolchain 19.4 bis 21.0 s gegen 20.6 bis 22.6 s, der Build 11.3 bis 11.8 s gegen 10.3
  bis 10.4 s und der erste Start 14.4 bis 14.6 s gegen 14.3 bis 14.6 s. Der installierte Befehl hat
  2,151,264 bis 2,151,304 Bytes, 201,456 bis 201,656 Bytes mehr als 0.1.16.
- **Die erste Anfrage nach einer Änderung brauchte 6.40 bis 6.45 ms für `examples/calculator.rs`,**
  gegen 6.2 bis 6.8 ms, ab dem Ende des Speicherns gezählt, und 22.8 bis 23.1 ms für
  `examples/vorgaenge` gegen 22.5 bis 23.1 ms. Das Speichern der kleinen Datei, der ersten Seite
  jedes Laufs, brauchte im Median 0.15 ms und im p95 171 bis 352 ms; im Abschnitt von 0.1.16
  brauchte sein p95 47 bis 470 ms.
- **Der erste Durchgang, am 2026-12-05 von 21:52 bis 22:11,** bei einer Last von 0.12 bis 1.39, traf
  auf einen langsamen Download: rustup brauchte 34.3 bis 155.7 s und die Toolchain 81.0 bis 558.1 s.
  Sein Ordner der Ergebnisse lag im Checkout, und seine Toolchain hatte 1,551,792,329 Bytes,
  24,708,217 mehr, was bis auf 274 Bytes die Größe der Komponenten rustfmt und clippy ist;
  `rust-toolchain.toml` des Checkouts nennt beide für die Entwicklung. Welcher Schritt sie
  installierte, wurde nicht bestimmt. Mit dem Ordner außerhalb des Checkouts, wie in jedem Abschnitt
  davor, hat die Toolchain wieder 1,527,084,112 Bytes. Seine Anfragen stimmen mit der Tabelle
  überein: Die erste Anfrage nach einer Änderung brauchte 6.4 bis 6.7 ms und 23.0 bis 23.5 ms ab dem
  Ende des Speicherns.
- **Der zweite Durchgang, am 2026-12-06 von 03:43 bis 03:54,** fuhr seinen zweiten und dritten Lauf,
  während ein anderes Projekt der Maschine baute, bei einer Last von bis zu 7.46, und trägt nicht:
  Der erste Start seines dritten Laufs brauchte 20.34 s, und das Speichern der kleinen Datei dort im
  Median 18.5 ms. Sein erster Lauf, bei einer Last von 0.86 bis 2.11, brauchte 0.6 s, 21.1 s, 11.5 s
  und 14.26 s für die vier Schritte der Einrichtung.

### Der erste Start und die Größe in 0.1.17

| Messung | 0.1.16 | 0.1.17 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.48 bis 14.78 s | 14.39 bis 14.75 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,945,224 Bytes wie installiert | 2,141,872 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 10.42 s im Abschnitt von 0.1.16 | 11.59 s, bei einer Last von 0.9 |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 792,072 Bytes | 792,072 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 34.3 bis 34.4 MiB | 34.6 bis 36.5 MiB |
| Residenter Speicher des Servers danach | 34.3 bis 34.4 MiB | 34.6 bis 36.5 MiB |

Die ersten Starts der beiden Versionen überlappen sich, und die vorbereitete Bibliothek ist
dieselbe. Die Binärdatei ist 10.1 Prozent größer, 196,648 Bytes mehr als 0.1.16 wie installiert, und
der endgültige Code, der auch eine Option von ihrem Wert trennt, ergibt 2,146,264 Bytes, 10.3
Prozent mehr; 0.1.17 bringt den Plan und das Übersetzen lokaler Bibliotheken, die Umgebung, die
cargo einem Paket gibt, und die am Anfang dieses Abschnitts genannten Prüfungen dazu. Über die 2,000
Vorbereitungen des Benchmarks wuchs der Server in keiner der beiden Versionen. Er hielt 34.6 bis
36.5 MiB, gegen 34.3 bis 34.4 MiB für 0.1.16 in diesen Läufen und 34.2 bis 36.2 MiB im Abschnitt von
0.1.16.

### Speicher mit 24 Seiten in 0.1.17

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 21:47.

| Gemessen nach | 0.1.16, Server | 0.1.17, Server | 0.1.16, Analyseprozess | 0.1.17, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.8 MiB | 27.1 MiB |
| der ersten Vorbereitung aller 24 Seiten | 75.9 MiB | 76.0 MiB | 127.4 MiB | 121.7 MiB |
| der ersten Änderung jeder Seite | 82.1 MiB | 82.1 MiB | 129.5 MiB | 125.0 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 133.7 MiB | 134.0 MiB |

- **Der Server braucht so viel Speicher wie in 0.1.16.** Der Analyseprozess endet nach der zweiten
  Änderung bei 134.0 MiB gegen 133.7 MiB; nach den 24 Seiten lag er in diesem Lauf 5.7 MiB unter
  0.1.16. Ein Lauf pro Version trennt die beiden nicht.

## 0.1.16

Gemessen am 2026-12-05 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain.
Was sich auf dem Weg einer Anfrage geändert hat: Die Analyse zeichnet die Warnungen und die
Diagnosen des Compilers als Daten neben ihrem Text auf, und die Antworten der Schnittstelle tragen
sie. Die Maschine wurde am 2026-12-05 um 05:31 neu gestartet, nachdem die Tabellen von 0.1.15
gemessen waren. Deshalb wird 0.1.16 mit 0.1.15 abwechselnd verglichen, wo `measure.py` beide
Programme laufen lässt, im Benchmark und in den Phasen `starts`, `pause` und `pages`, mit den Läufen
von 0.1.15 vom selben Tag für `interface` und `playground` und mit dem Abschnitt von 0.1.15 für
`crates` und `install`.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-12-05 um 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Voreinstellungen von cargo, Binärdatei mit 1,945,056 Bytes |
| Verglichen mit | `rusterpret` 0.1.15 wie von crates.io installiert, 1,881,296 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang, von 16:42 bis 17:34, bei einer Last von 1.17 bis 4.47 in den Zeilen seines Logs; keine der 25 Wartezeiten von `measure.py` auf eine Last unter 0.9 erreichte sie. Ein Lauf von Miri eines anderen Agenten nahm während des Benchmarks etwa einen Prozessor: Seine behaltenen Läufe trafen auf 1.02 bis 1.08 Prozessoren anderer Prozesse, die späteren Phasen auf 0.10 bis 0.14; die Phase `crates` noch einmal allein von 19:20 bis 19:21, bei einer Last von 0.85 bis 0.91, mit `measure.py` von `2c629d6`, das nur die Phase `interface` änderte |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository auf dem Commit `a97e2db`
gemessen, dessen Programm das veröffentlichte ist. Jede Tabelle nennt den niedrigsten und den
höchsten Wert von drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes angibt, außer der
Tabelle der einmaligen Einrichtung mit einem Wert pro Lauf, der Tabelle der Phase `pause` mit 15
Starts pro Zeile und der mit 24 Seiten mit einem Lauf pro Version. Die vorbereiteten Bibliotheken
wurden vor jedem Lauf des Benchmarks aus dem Page Cache verdrängt. Die Phasen `written`,
`older_written`, `reread`, `long` und `endurance` liefen nicht, wie bei 0.1.15. Die Rohausgabe des
Durchgangs und der Läufe danach liegt in `research/2026-12-05-0.1.16/measurement/`.

### Anfragen in 0.1.16

Der Benchmark von `tests/acceptance.rs`, drei Läufe gegen 0.1.15 und drei gegen 0.1.16, abwechselnd,
jeder mit etwa einem Prozessor anderer Prozesse.

| Messung | Messwerte pro Lauf | 0.1.15 Median | 0.1.15 p95 | 0.1.16 Median | 0.1.16 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.529 bis 7.338 | 7.566 bis 10.901 | 6.507 bis 7.015 | 10.617 bis 11.100 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 35.191 bis 37.377 | 50.419 bis 51.073 | 35.823 bis 36.272 | 50.349 bis 53.149 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.156 bis 0.205 | 0.194 bis 0.246 | 0.146 bis 0.199 | 0.187 bis 0.236 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.349 bis 6.622 | 7.412 bis 8.525 | 6.462 bis 6.525 | 8.189 bis 9.051 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.059 bis 8.308 | 9.738 bis 11.266 | 8.262 bis 8.337 | 9.706 bis 12.083 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.335 bis 10.466 | 11.600 bis 22.417 | 10.454 bis 10.640 | 12.465 bis 15.906 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 37.122 bis 40.669 | 47.149 bis 50.271 | 37.627 bis 39.133 | 47.413 bis 49.686 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.496 bis 25.659 | 33.707 bis 36.199 | 25.471 bis 25.541 | 27.134 bis 33.381 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.721 bis 34.148 | 34.965 bis 35.206 | 33.926 bis 34.404 | 35.578 bis 41.065 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.601 bis 0.615 | 0.611 bis 0.630 | 0.607 bis 0.633 | 0.615 bis 0.643 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 520.766 bis 524.282 | 526.133 bis 537.256 | 520.962 bis 535.270 | 529.731 bis 560.337 |

- **Jede Zeile überlappte den Bereich von 0.1.15.** Eine Anfrage einer vorbereiteten Seite mit 7
  Zeilen brauchte im Median 0.146 bis 0.199 ms gegen 0.156 bis 0.205 ms, und die erste Anfrage nach
  einer Änderung von ihr 6.46 bis 6.53 ms gegen 6.35 bis 6.62 ms.
- **Die Antwort mit einer Diagnose lag am oberen Ende:** 10.454 bis 10.640 ms gegen 10.335 bis
  10.466 ms. Es ist der Weg, auf dem die Analyse jetzt die Daten der Diagnose aufzeichnet.

| Messung | Messwerte pro Lauf | 0.1.15 Median | 0.1.15 p95 | 0.1.16 Median | 0.1.16 p95 | 0.1.16 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 67.063 bis 67.082 | 78.150 bis 89.571 | 67.054 bis 67.057 | 68.307 bis 78.387 | 91.014 bis 133.961 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.394 bis 0.421 | 0.481 bis 0.675 | 0.416 bis 0.427 | 0.506 bis 0.709 | 0.905 bis 1.124 |
| Liste, aus der Ablage gelesen | 300 | 0.373 bis 0.386 | 0.395 bis 0.671 | 0.365 bis 0.391 | 0.384 bis 0.679 | 0.473 bis 0.728 |

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.15 Median | 0.1.15 niedrigster und höchster Wert | 0.1.16 Median | 0.1.16 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 41.3 | 33.5 bis 1340.4 | 36.0 | 33.5 bis 43.9 |
| 0.2 Sekunden | 27.0 | 24.9 bis 41.8 | 26.5 | 25.5 bis 42.3 |
| 0.5 Sekunden | 26.4 | 24.6 bis 39.4 | 26.7 | 25.4 bis 41.9 |
| 1.0 Sekunden | 26.5 | 25.5 bis 43.6 | 26.3 | 25.1 bis 41.9 |

- **Die erste Anfrage dauert so lange wie in 0.1.15,** im Median auf 0.5 ms genau, außer in der
  Zeile ohne Pause, in der eine erste Anfrage von 0.1.15 1340.4 ms brauchte und ihr Median bei 41.3
  ms lag.

### Gewöhnliche Seiten in 0.1.16

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39`
und als dieselbe Funktion nativ in den Testprozess übersetzt, 2,000 Mal pro Lauf nach 300 ms zum
Aufwärmen gemessen. Die nativen Zeiten sind in Mikrosekunden.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.15 | Schritte pro Anfrage, 0.1.16 | 0.1.15 Median | 0.1.16 Median | 0.1.16 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.170 bis 0.206 | 0.149 bis 0.171 | 0.171 bis 0.233 | 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.226 bis 0.267 | 0.224 bis 0.261 | 0.294 bis 0.330 | 0.38 bis 0.39 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.331 bis 0.339 | 0.328 bis 0.338 | 0.543 bis 0.574 | 0.51 bis 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.387 bis 0.422 | 0.376 bis 0.417 | 0.647 bis 0.660 | 1.34 bis 1.40 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.368 bis 0.417 | 0.374 bis 0.414 | 0.425 bis 0.623 | 1.65 bis 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.464 bis 0.502 | 0.463 bis 0.468 | 0.712 bis 0.806 | 1.92 bis 1.99 |
| `system.rs` | 101 | 39,775 bis 39,959 | 39,775 bis 39,915 | 0.505 bis 0.528 | 0.496 bis 0.505 | 0.669 bis 0.871 | 1.33 bis 1.36 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 bis 0.867 | 0.857 bis 0.868 | 0.951 bis 0.952 | 4.64 bis 4.79 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.042 bis 1.096 | 1.050 bis 1.098 | 1.153 bis 1.248 | 5.29 bis 5.60 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.422 bis 3.481 | 3.317 bis 3.437 | 3.945 bis 4.247 | 26.51 bis 27.24 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.945 bis 9.015 | 8.887 bis 9.213 | 10.125 bis 10.424 | 88.89 bis 90.29 |

- **Jedes Programm antwortet innerhalb der Bereiche von 0.1.15 oder überlappt sie,** mit derselben
  Zahl an Schritten; `system.rs` startet seine `HashMap` in beiden Versionen aus zufälligen Bytes.

### Derselbe Aufruf auf vier Wegen in 0.1.16

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen von einem Client in Python befragt. Die Phase misst
nur das neue Programm. Im Durchgang lief sie von 17:15 bis 17:20, mit 0.10 bis 0.12 Prozessoren
anderer Prozesse.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.295 bis 0.374 | 0.351 bis 0.401 | 0.794 bis 0.915 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.384 bis 0.389 | 0.397 bis 0.414 | 0.715 bis 0.816 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.408 bis 0.410 | 0.423 bis 0.450 | 0.738 bis 0.853 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.114 bis 0.123 | 0.198 bis 0.239 | 0.276 bis 0.323 |
| Browser: GET | `/large` | 196 | 2000 | 0.553 bis 0.554 | 0.582 bis 0.595 | 1.141 bis 1.374 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.587 bis 0.588 | 0.611 bis 0.629 | 1.227 bis 1.389 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.617 bis 0.619 | 0.645 bis 0.675 | 1.130 bis 1.220 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.295 bis 0.313 | 0.329 bis 0.570 | 0.401 bis 0.849 |

Die erste Anfrage nach einer Änderung, im Durchgang, wie gemessen:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 23.330 bis 25.822 | 37.450 bis 47.108 | 59.595 bis 85.128 |
| HTTP-API: write und run | `/small` | 8 | 200 | 24.287 bis 25.771 | 41.891 bis 45.544 | 58.460 bis 98.668 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 23.159 bis 24.930 | 38.417 bis 48.548 | 66.236 bis 375.909 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 20.314 bis 23.596 | 33.916 bis 36.992 | 51.522 bis 56.091 |
| Browser: speichern und GET | `/large` | 196 | 200 | 37.076 bis 37.229 | 43.454 bis 49.564 | 51.542 bis 258.187 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.472 bis 37.740 | 47.529 bis 50.064 | 54.724 bis 299.986 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.672 bis 37.876 | 46.853 bis 49.948 | 52.416 bis 202.844 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.439 bis 36.632 | 42.009 bis 43.638 | 46.528 bis 269.204 |

- **Nach einer Änderung der kleinen Seite brauchte der Durchgang 20.3 bis 25.8 ms,** wo 0.1.15 am
  selben Tag 6.13 bis 6.78 ms brauchte und in seinem Abschnitt 6.76 bis 7.58 ms. Die große Seite
  brauchte 36.4 bis 37.9 ms, gegen 34.0 bis 34.7 ms und 36.6 bis 37.7 ms. Eine unveränderte Seite
  überlappte die Bereiche von 0.1.15.
- **Dasselbe Programm war in keinem Lauf nach dem Durchgang langsamer.** Beide Programme
  nebeneinander in derselben Schleife von 100 Änderungen, um 17:36: die kleine Seite 6.84 bis 7.14 ms
  für 0.1.15 und 6.84 bis 7.07 ms für 0.1.16, die große Seite 37.4 bis 40.8 ms und 36.6 bis 37.9 ms.
  Die Phase allein um 17:40, die Phasen `pages` und `interface` um 17:47 und `starts`, `pause`,
  `pages` und `interface` um 17:57, jeweils mit drei Läufen: die kleine Seite 6.66 bis 7.69 ms auf
  jedem Weg, die große Seite 37.0 bis 42.7 ms. Diese Läufe trafen auf 0.94 bis 1.23 Prozessoren
  anderer Prozesse, mehr als der Durchgang.
- **Die Phase `interface` maß das Speichern und die Anfrage zusammen.** Die Phase `install`
  desselben Durchgangs misst sie getrennt, ebenfalls mit `examples/calculator.rs`: In ihrem ersten
  Lauf um 17:28 brauchte das Speichern allein im Median 19.694 ms und die Anfrage danach 6.801 ms; in
  ihren Läufen um 17:30 und 17:32 brauchte das Speichern 0.159 und 0.152 ms. Die Phase `crates`,
  von 17:25 bis 17:27, brauchte für ein Speichern und ein `GET` einer Seite mit 6 Zeilen 22.04 bis
  24.79 ms, gegen 7.03 bis 7.08 ms in 0.1.15. Dass das Speichern in der Phase `interface` selbst den
  Unterschied ausmachte, ist ein Schluss aus diesen Phasen, keine Messung von ihr. Warum ein
  Speichern einer kleinen Datei in diesem Zeitfenster etwa 20 ms brauchte, ist nicht bestimmt.

Seitdem misst die Phase das Speichern und die Anfrage getrennt, behält die Logs beider Server und
hält den Druck auf die Platte aus `/proc/pressure/io` fest. `measure.py` speichert mit
`Path.write_text`, das kürzt, schreibt und schließt, ohne Sync, und `write` der Schnittstelle öffnet
mit `truncate` und schreibt ohne `sync_all`. Ein Lauf nur dieser Phase damit, von 18:21 bis 18:31,
mit 1.02 bis 1.03 Prozessoren anderer Prozesse und 12 bis 17 ms je Lauf, in denen ein Prozess auf
die Platte wartete:

| Weg | Seite | Änderung bis zur Antwort, Median | Davon das Speichern, Median | Das Speichern, höchster Wert | Davon die Anfrage, Median |
| --- | --- | ---: | ---: | ---: | ---: |
| Browser | `/small` | 6.854 bis 7.186 | 0.109 bis 0.137 | 0.217 bis 25.263 | 6.741 bis 7.051 |
| HTTP-API | `/small` | 6.907 bis 7.578 | 0.379 bis 0.536 | 0.706 bis 18.218 | 6.529 bis 7.044 |
| MCP über HTTP | `/small` | 6.929 bis 7.614 | 0.393 bis 0.537 | 0.749 bis 29.651 | 6.520 bis 7.072 |
| MCP über die Standardeingabe | `/small` | 6.665 bis 6.748 | 0.125 bis 0.131 | 0.229 bis 26.334 | 6.504 bis 6.606 |
| Browser | `/large` | 37.205 bis 40.264 | 0.162 bis 0.217 | 0.300 bis 1.264 | 36.965 bis 40.033 |
| HTTP-API | `/large` | 36.836 bis 37.534 | 0.712 bis 0.831 | 1.027 bis 1.116 | 36.132 bis 36.741 |
| MCP über HTTP | `/large` | 37.108 bis 37.623 | 0.773 bis 0.861 | 1.050 bis 13.225 | 36.327 bis 36.739 |
| MCP über die Standardeingabe | `/large` | 40.112 bis 40.811 | 0.239 bis 0.247 | 0.389 bis 0.718 | 39.836 bis 40.588 |

- **In diesem Lauf brauchte ein Speichern im Median etwa 0.1 bis 0.9 ms, und einzelne Speichervorgänge
  der kleinen Seite bis zu 18 bis 29 ms.**

### Der Playground in 0.1.16

Die Phase `playground`, wie im Abschnitt von 0.1.13, drei Läufe, jeder ein Playground für 15
Sitzungen ohne Grenze, mit seinen Vorschauen an einem zweiten Port. Die Seite ist
`examples/playground/index.rs` mit 124 Zeilen. Die Läufe trafen auf 0.13 bis 0.14 Prozessoren
anderer Prozesse.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 7.861 bis 8.802 | 8.408 bis 10.652 | 8.430 bis 12.145 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 71.541 bis 73.710 | 82.742 bis 87.227 | 87.631 bis 89.821 |
| Eine unveränderte Vorschau | 2000 | 0.431 bis 0.687 | 0.546 bis 0.747 | 1.147 bis 1.214 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 24.154 bis 25.161 | 34.172 bis 35.061 | 38.925 bis 176.682 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.842 bis 11.110 | 11.503 bis 14.960 | 11.555 bis 15.686 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 70.600 bis 72.150 | 75.046 bis 85.504 | 84.888 bis 89.920 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.388 bis 0.463 | 0.472 bis 0.502 | 0.968 bis 1.084 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 24.076 bis 24.228 | 34.132 bis 35.489 | 45.083 bis 295.380 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 32.1 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.1 bis 96.2 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 128.1 bis 128.2 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 142.7 bis 142.9 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 28.9 bis 29.0 MiB |

- **Eine Sitzung startet in 7.9 bis 8.8 ms,** gegen 8.37 bis 8.42 ms für 0.1.15 am selben Tag, und
  ihre erste Vorschau braucht 71.5 bis 73.7 ms, gegen 72.4 bis 73.4 ms in seinem Abschnitt. Ein
  Speichern, bis die Vorschau es zeigt, brauchte 24.2 bis 25.2 ms, und dieselbe Seite aus `serve`
  24.1 bis 24.2 ms in denselben Läufen.
- **Eine Sitzung hält nach ihrer ersten Vorschau 128.1 bis 128.2 MiB in ihren zwei Prozessen,** wie
  in 0.1.15 mit 128.1 bis 128.3 MiB.

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.16

Die Phase `crates`, wie im Abschnitt von 0.1.15, drei Läufe allein am 2026-12-05 von 19:20 bis
19:21, bei einer Last von 0.85 bis 0.91, mit 0.03 bis 0.04 Prozessoren anderer Prozesse. Im
Durchgang lief sie von 17:25 bis 17:27, in dem Zeitfenster, in dem ein Speichern langsam war, siehe
die Phase `interface` oben; die Punkte unten nennen auch diese Läufe.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 465.90 bis 493.00 |  |  |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 458 bis 485 |  |  |
| Die späteren Starts auf demselben Projekt | 4 | 259.05 bis 265.04 | 260.11 bis 268.00 |  |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 248 bis 252 | 250 bis 253 |  |
| Eine unveränderte Anfrage | 2000 | 0.36 bis 0.48 | 0.51 bis 0.53 | 35.16 bis 35.30 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 6.88 bis 7.23 | 8.19 bis 8.50 | 11.09 bis 41.62 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 260.19 bis 263.49 | 265.82 bis 268.54 | 270.21 bis 275.04 |

- **Die späteren Starts und eine Änderung der `Cargo.toml` dauerten so lange wie in 0.1.15:** 259
  bis 265 ms gegen 265 bis 279 ms, und 260 bis 263 ms gegen 262 bis 265 ms; im Durchgang 267 bis 275
  ms und 258 bis 261 ms.
- **Eine Änderung der Seite brauchte 6.88 bis 7.23 ms,** gegen 7.03 bis 7.08 ms in 0.1.15. Im
  Durchgang brauchte sie 22.04 bis 24.79 ms im Median und 34.86 bis 43.69 ms im p95.
- **Der erste Start auf dem Projekt brauchte 466 bis 493 ms,** gegen 405 bis 467 ms in 0.1.15 und
  506 bis 536 ms im Durchgang, mit einem neuen Ordner des Projekts im Cache-Ordner in jedem Lauf.
  Warum, wurde nicht untersucht.

### Eine frische Installation unter Linux in 0.1.16

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout auf `a97e2db`, von
17:28 bis 17:34. Jede Antwort wurde auf ihren Status, ihre Version, die Art ihrer Vorbereitung und
ihren Body geprüft.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.9 s | 0.7 s | 1.0 s |
| Die Toolchain, heruntergeladen und installiert | 22.6 s | 20.6 s | 21.3 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 10.3 s | 10.4 s | 10.4 s |
| Größe des installierten Befehls | 1,949,696 Bytes | 1,949,808 Bytes | 1,949,648 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.59 s | 14.31 s | 14.60 s |
| Davon die Vorbereitung der Standardbibliothek | 14.58 s | 14.30 s | 14.60 s |
| Größe des Cache-Ordners danach | 105,764,226 Bytes | 105,764,337 Bytes | 105,764,642 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 112.15 ms | 115.70 ms | 109.60 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.46 bis 31.09 | 33.10 bis 39.76 | 48.85 bis 49.32 | 52.15 bis 54.39 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.281 | 0.365 bis 0.381 | 0.381 bis 0.499 | 0.490 bis 0.632 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.165 bis 6.801 | 8.524 bis 9.433 | 22.505 bis 23.104 | 24.490 bis 27.974 |
| Das Speichern selbst | 200 | 0.152 bis 19.694 | 46.946 bis 469.553 | 0.146 bis 0.242 | 0.237 bis 10.826 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.335 bis 26.798 | 54.376 bis 477.129 | 22.691 bis 24.202 | 28.271 bis 36.115 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.5 bis 92.7 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 159.6 bis 160.0 MiB |  |

- **Die einmalige Einrichtung dauerte 46.0 bis 48.4 Sekunden,** gegen 42.9 bis 44.3 Sekunden in
  0.1.15: die Toolchain 20.6 bis 22.6 s gegen 18.2 bis 19.9 s, der Build 10.3 bis 10.4 s gegen 9.3
  bis 9.7 s und der erste Start 14.3 bis 14.6 s gegen 14.3 bis 14.6 s. Der installierte Befehl hat
  1,949,648 bis 1,949,808 Bytes, 80,792 bis 81,056 Bytes mehr als 0.1.15.
- **Die erste Anfrage nach einer Änderung brauchte 6.2 bis 6.8 ms für `examples/calculator.rs`,**
  gegen 6.1 bis 6.3 ms, ab dem Ende des Speicherns gezählt, und 22.5 bis 23.1 ms für
  `examples/vorgaenge` gegen 22.6 bis 22.8 ms. Das Speichern selbst brauchte im ersten Lauf im Median
  19.7 ms und in den beiden anderen 0.15 ms.

### Der erste Start und die Größe in 0.1.16

| Messung | 0.1.15 | 0.1.16 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.94 bis 15.37 s | 14.86 bis 15.18 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,881,296 Bytes wie installiert | 1,945,056 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 9.50 s im Abschnitt von 0.1.15 | 10.42 s, bei einer Last von 2.5 |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 792,072 Bytes | 792,072 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 34.2 bis 36.1 MiB | 34.2 bis 36.2 MiB |
| Residenter Speicher des Servers danach | 34.2 bis 36.1 MiB | 34.2 bis 36.2 MiB |

Die ersten Starts der beiden Versionen überlappen sich, und die vorbereitete Bibliothek ist
dieselbe. Die Binärdatei ist 3.4 Prozent größer, 63,760 Bytes mehr als 0.1.15 wie installiert;
0.1.16 bringt den Emitter der Diagnosen, ihre Daten und die Prüfungen eines harten Links dazu. Über
die 2,000 Vorbereitungen des Benchmarks wuchs der Server in keiner der beiden Versionen.

### Speicher mit 24 Seiten in 0.1.16

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 17:14, und noch einmal in
zwei späteren Läufen um 17:47 und 18:11.

| Gemessen nach | 0.1.15, Server | 0.1.16, Server | 0.1.15, Analyseprozess | 0.1.16, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.7 MiB | 27.0 MiB |
| der ersten Vorbereitung aller 24 Seiten | 75.9 MiB | 75.9 MiB | 118.0 MiB | 126.2 MiB |
| der ersten Änderung jeder Seite | 82.0 MiB | 82.0 MiB | 120.7 MiB | 132.6 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 121.7 MiB | 133.2 MiB |

- **Der Server braucht so viel Speicher wie in 0.1.15.** Der Analyseprozess von 0.1.16 lag in diesem
  Lauf 8.2 bis 11.9 MiB über 0.1.15. In den beiden späteren Läufen lag er nach den 24 Seiten bei
  119.9 und 123.7 MiB, gegen 125.0 und 119.3 MiB für 0.1.15, und nach der zweiten Änderung bei 135.1
  und 133.6 MiB, gegen 133.4 und 134.9 MiB; in seinem eigenen Abschnitt lag 0.1.15 bei 121.0 und
  135.0 MiB. Ein Lauf pro Version trennt die beiden nicht.

## 0.1.15

Gemessen am 2026-12-04 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain und
nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.14. Was sich auf dem Weg einer
Anfrage geändert hat: Eine Seite eines Ordners mit einer `Cargo.toml` und einer `Cargo.lock` kann
die Bibliotheken ihrer Abhängigkeiten aufrufen, die der Server mit cargo vorbereitet, bevor er seine
Adresse ausgibt, und nach einer Änderung einer dieser Dateien erneut; das misst die neue Phase
`crates`. Für einen Ordner ohne sie vergleichen der Benchmark und die Phasen `pause`, `pages`,
`interface` und `playground` das neue Programm mit 0.1.14 und 0.1.13.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Voreinstellungen von cargo, Binärdatei mit 1,864,200 Bytes wie gemessen; das veröffentlichte Programm, mit der Startprüfung von `7d48808`, hat 1,881,248 Bytes |
| Verglichen mit | `rusterpret` 0.1.14 wie von crates.io installiert, 1,733,984 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang, von 21:49 bis 22:30, bei einer Last von 0.07 bis 3.26 in den Zeilen seines Logs; alle 28 Wartezeiten von `measure.py` auf eine Last unter 0.9 erreichten sie, und die behaltenen Läufe trafen auf 0.02 bis 0.09 Prozessoren anderer Prozesse. Die Prüfung des Ports hielt die Phase `crates` zweimal an, um 22:14 und um 22:16, siehe den letzten Teil dieses Abschnitts |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository auf dem Commit `cf1472e`
gemessen; als die Messung begann, stand der Checkout auf `1565303`, der sich davon nur in
`README.md` und `CHANGELOG.md` unterscheidet. Sein Programm ist das veröffentlichte, abgesehen von
der Startprüfung des Cache-Ordners aus `7d48808`, die nach der Messung kam und einmal läuft, wenn
ein Server startet; die Phasen `interface` und `playground` liefen mit ihr noch einmal, siehe den
Teil zur Startprüfung weiter unten. Jede Tabelle nennt den niedrigsten und den höchsten Wert von
drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes angibt, außer der Tabelle der
einmaligen Einrichtung mit einem Wert pro Lauf, der Tabelle der Phase `pause` mit 15 Starts pro
Zeile und der mit 24 Seiten mit einem Lauf pro Version. Die vorbereiteten Bibliotheken wurden vor
jedem Lauf des Benchmarks aus dem Page Cache verdrängt. Die Phasen `written`, `older_written`,
`reread`, `long` und `endurance` liefen nicht, wie bei 0.1.14. Die Phasen `crates` und `install`
liefen über eine Hülle um `measure.py`, wie der letzte Teil dieses Abschnitts beschreibt. Die
Rohausgabe, die Hülle und die Nachstellung des Ports liegen in
`research/2026-12-04-first-crate/measurement/`.

### Anfragen in 0.1.15

Der Benchmark von `tests/acceptance.rs`, drei Läufe gegen 0.1.14 und drei gegen 0.1.15, abwechselnd.
Die behaltenen Läufe trafen bei 0.1.14 auf 0.09, 0.07 und 0.04 Prozessoren anderer Prozesse und bei
0.1.15 auf 0.06, 0.04 und 0.04.

| Messung | Messwerte pro Lauf | 0.1.14 Median | 0.1.14 p95 | 0.1.15 Median | 0.1.15 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.754 bis 6.932 | 7.313 bis 8.205 | 6.781 bis 6.971 | 7.776 bis 8.780 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 35.092 bis 35.898 | 50.587 bis 52.257 | 35.793 bis 36.656 | 38.412 bis 52.291 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.145 bis 0.190 | 0.175 bis 0.234 | 0.155 bis 0.187 | 0.198 bis 0.246 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.500 bis 6.637 | 7.726 bis 9.202 | 6.439 bis 6.592 | 7.994 bis 9.168 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.262 bis 8.301 | 9.285 bis 11.075 | 8.063 bis 8.338 | 9.601 bis 11.126 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.276 bis 10.522 | 11.311 bis 14.395 | 10.142 bis 10.420 | 11.443 bis 15.607 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.246 bis 36.816 | 41.964 bis 43.889 | 36.030 bis 36.590 | 43.061 bis 45.561 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.315 bis 25.553 | 27.816 bis 33.991 | 25.417 bis 25.465 | 26.919 bis 27.835 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.239 bis 33.537 | 34.643 bis 41.899 | 33.423 bis 38.567 | 34.617 bis 42.918 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.601 bis 0.620 | 0.622 bis 0.631 | 0.589 bis 0.599 | 0.597 bis 0.618 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 514.167 bis 518.517 | 525.314 bis 527.225 | 513.429 bis 538.144 | 522.466 bis 561.685 |

- **Jede Zeile überlappte den Bereich von 0.1.14,** außer `fib(27)` in nativem Rust, das im
  Testprozess läuft und nicht in Rusterpret. Eine Anfrage einer vorbereiteten Seite mit 7 Zeilen
  dauerte im Median 0.155 bis 0.187 ms gegenüber 0.145 bis 0.190 ms, und die erste Anfrage nach
  einer Änderung an ihr 6.44 bis 6.59 ms gegenüber 6.50 bis 6.64 ms.
- **Im dritten Lauf von 0.1.15 lagen zwei Zeilen höher:** `fib(27)` dauerte im Median 38.57 ms und
  die Schrittgrenze 538.1 ms, wo die beiden anderen Läufe 33.42 bis 34.22 ms und 513.4 bis 520.5 ms
  brauchten, wie 0.1.14 mit 33.24 bis 33.54 ms und 514.2 bis 518.5 ms. Der Lauf traf auf 0.04
  Prozessoren anderer Prozesse, und warum er höher lag, wurde nicht untersucht.
- **In jedem Lauf dauerte eine erste Anfrage eines frischen Prozesses 918.7 bis 947.6 ms,**
  gegenüber 979.3 bis 983.7 ms in 0.1.14; welche, wurde nicht untersucht, wie im Abschnitt von
  0.1.14.

| Messung | Messwerte pro Lauf | 0.1.14 Median | 0.1.14 p95 | 0.1.15 Median | 0.1.15 p95 | 0.1.15 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 66.987 bis 67.079 | 67.967 bis 89.588 | 66.999 bis 67.051 | 68.003 bis 89.627 | 102.063 bis 122.453 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.402 bis 0.419 | 0.568 bis 0.801 | 0.419 bis 0.433 | 0.746 bis 0.777 | 1.055 bis 1.313 |
| Liste, aus der Ablage gelesen | 300 | 0.364 bis 0.387 | 0.431 bis 0.638 | 0.370 bis 0.384 | 0.402 bis 0.578 | 0.697 bis 0.711 |

- **Das Speichern eines Vorgangs dauerte im Median 67.00 bis 67.05 ms,** gegenüber 66.99 bis 67.08
  ms. Ein Vorgang, der schon gespeichert ist, dauerte 0.419 bis 0.433 ms gegenüber 0.402 bis 0.419
  ms, und die Liste 0.370 bis 0.384 ms gegenüber 0.364 bis 0.387 ms.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen mit der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.14 Median | 0.1.14 niedrigster und höchster Wert | 0.1.15 Median | 0.1.15 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 36.3 | 34.1 bis 960.1 | 35.7 | 34.6 bis 52.5 |
| 0.2 Sekunden | 27.3 | 25.8 bis 39.1 | 27.3 | 26.3 bis 37.1 |
| 0.5 Sekunden | 27.4 | 25.8 bis 37.7 | 26.9 | 26.1 bis 42.0 |
| 1.0 Sekunden | 27.3 | 26.3 bis 42.8 | 27.5 | 26.0 bis 29.3 |

- **Die erste Anfrage dauert so lange wie in 0.1.14,** im Median auf jeder Zeile innerhalb von 0.6
  ms. Eine der 15 ersten Anfragen von 0.1.14 ohne Pause dauerte 960.1 ms.

### Gewöhnliche Seiten in 0.1.15

Die Testprogramme des Projekts und das Beispiel der Abnahme, jeweils als vorbereitete Seite mit
`x=39` und als dieselbe Funktion, nativ in den Testprozess kompiliert, 2,000 Mal pro Lauf nach 300
ms Aufwärmen gemessen. Die nativen Zeiten sind in Mikrosekunden.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.14 | Schritte pro Anfrage, 0.1.15 | 0.1.14 Median | 0.1.15 Median | 0.1.15 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.148 bis 0.185 | 0.146 bis 0.184 | 0.169 bis 0.237 | 0.03 bis 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.219 bis 0.259 | 0.219 bis 0.252 | 0.268 bis 0.329 | 0.32 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.328 bis 0.370 | 0.311 bis 0.340 | 0.353 bis 0.557 | 0.51 bis 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.380 bis 0.419 | 0.381 bis 0.427 | 0.443 bis 0.494 | 1.26 bis 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 bis 0.376 | 0.370 bis 0.417 | 0.469 bis 0.626 | 1.54 bis 1.62 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.460 bis 0.498 | 0.456 bis 0.496 | 0.499 bis 0.545 | 1.77 bis 1.87 |
| `system.rs` | 101 | 39,664 bis 39,834 | 39,755 bis 39,846 | 0.500 bis 0.549 | 0.487 bis 0.520 | 0.549 bis 0.569 | 1.23 bis 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 bis 0.863 | 0.821 bis 0.858 | 0.944 bis 1.040 | 4.49 bis 4.53 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.045 bis 1.055 | 1.056 bis 1.065 | 1.167 bis 1.229 | 5.15 bis 5.38 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.316 bis 3.405 | 3.314 bis 3.384 | 3.650 bis 4.446 | 24.79 bis 26.32 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.822 bis 8.925 | 8.918 bis 9.055 | 10.061 bis 10.383 | 79.05 bis 81.11 |

- **Zehn der elf Programme antworten innerhalb der Bereiche von 0.1.14 oder überlappen sie,** mit
  derselben Zahl von Schritten; `system.rs` startet seine `HashMap` in beiden Versionen aus
  zufälligen Bytes.
- **`collections.rs` lag in jedem Lauf höher,** 1.056 bis 1.065 ms gegenüber 1.045 bis 1.055 ms, mit
  denselben Schritten. Warum, wurde nicht untersucht.

### Derselbe Aufruf auf vier Wegen in 0.1.15

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` über einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, von einem Client in Python auf vier Wegen gefragt, bei 0.02 bis
0.04 Prozessoren anderer Prozesse. Die Phase misst nur das neue Programm; die Zahlen von 0.1.14 sind
die seines Abschnitts.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.291 bis 0.354 | 0.367 bis 0.370 | 0.836 bis 0.912 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.321 bis 0.383 | 0.397 bis 0.405 | 0.558 bis 0.688 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.406 bis 0.453 | 0.423 bis 0.511 | 0.582 bis 0.700 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.099 bis 0.113 | 0.105 bis 0.206 | 0.261 bis 0.613 |
| Browser: GET | `/large` | 196 | 2000 | 0.555 bis 0.621 | 0.587 bis 0.667 | 1.115 bis 1.181 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.585 bis 0.587 | 0.611 bis 0.617 | 1.117 bis 1.144 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.615 bis 0.616 | 0.643 bis 0.656 | 1.114 bis 1.219 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.300 bis 0.305 | 0.308 bis 0.562 | 0.377 bis 0.682 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 6.924 bis 7.217 | 7.985 bis 10.424 | 10.129 bis 46.791 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.250 bis 7.498 | 7.817 bis 10.360 | 9.165 bis 44.615 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.388 bis 7.584 | 8.119 bis 8.490 | 10.655 bis 26.348 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.761 bis 6.813 | 7.873 bis 9.209 | 14.169 bis 30.865 |
| Browser: speichern und GET | `/large` | 196 | 200 | 37.161 bis 37.264 | 43.632 bis 44.164 | 50.409 bis 56.220 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.350 bis 37.529 | 47.669 bis 50.923 | 52.140 bis 53.581 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.455 bis 37.648 | 47.613 bis 48.356 | 52.676 bis 53.935 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.640 bis 36.959 | 42.516 bis 43.665 | 46.382 bis 54.109 |

- **Nach einer Änderung überlappte jede Zeile den Bereich von 0.1.14:** 6.76 bis 7.58 ms für die
  kleine Seite, gegenüber 6.66 bis 7.49 ms, und 36.64 bis 37.65 ms für die große, gegenüber 36.46
  bis 37.78 ms.
- **Für eine unveränderte Seite lagen zwei Zeilen der großen Seite in jedem Lauf höher:** Die
  HTTP-API brauchte im Median 0.585 bis 0.587 ms gegenüber 0.580 bis 0.582 ms, und MCP über HTTP
  0.615 bis 0.616 ms gegenüber 0.609 bis 0.612 ms, 0.003 bis 0.007 ms mehr. Warum, wurde nicht
  untersucht. Die übrigen Zeilen überlappten die Bereiche von 0.1.14.

### Der Playground in 0.1.15

Die Phase `playground`, wie im Abschnitt von 0.1.13, drei Läufe, jeder ein Playground für 15
Sitzungen ohne Grenze, mit seinen Vorschauen an einem zweiten Port. Die Seite ist
`examples/playground/index.rs` mit 124 Zeilen. Die Läufe trafen auf 0.03, 0.02 und 0.04 Prozessoren
anderer Prozesse, bei einer Last von 0.95 bis 1.01 an ihrem Ende. Für 0.1.14 wurde der Playground
nicht gemessen; die Zahlen von 0.1.13 sind die seines Abschnitts, der auf einer beschäftigten
Maschine gemessen wurde.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 7.718 bis 8.351 | 8.440 bis 10.546 | 8.588 bis 10.577 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 72.355 bis 73.354 | 74.635 bis 86.284 | 79.814 bis 86.892 |
| Eine unveränderte Vorschau | 2000 | 0.508 bis 0.613 | 0.553 bis 0.769 | 1.096 bis 1.236 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 23.872 bis 24.341 | 26.060 bis 27.845 | 34.700 bis 37.144 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.751 bis 10.764 | 11.549 bis 11.910 | 11.578 bis 12.382 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 70.922 bis 73.701 | 75.168 bis 77.169 | 76.299 bis 85.191 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.373 bis 0.441 | 0.454 bis 0.581 | 0.910 bis 1.096 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.346 bis 23.503 | 25.584 bis 26.725 | 32.971 bis 34.827 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 31.9 bis 32.0 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.2 bis 96.3 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 128.1 bis 128.3 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 142.6 bis 142.8 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 28.8 MiB |

- **Eine Sitzung startet in etwa 8 ms, und ihre erste Vorschau dauert 72 bis 73 ms,** wie in 0.1.13
  mit 7.8 bis 8.3 ms und 71 bis 74 ms; ein Zurücksetzen dauert 10.8 ms und die erste Vorschau danach
  71 bis 74 ms.
- **Eine unveränderte Vorschau dauerte im Median 0.508 bis 0.613 ms,** 0.08 bis 0.23 ms mehr als
  dieselbe Seite aus `serve` im selben Lauf; in 0.1.13 dauerte sie 0.507 bis 0.512 ms. **Ein
  Speichern, bis die Vorschau es zeigt, dauerte 23.9 bis 24.3 ms,** 0.4 bis 1.0 ms mehr als ein
  Speichern auf der Platte und ein `GET` aus `serve` im selben Lauf.
- **Eine Sitzung belegt nach ihrer ersten Vorschau 128.1 bis 128.3 MiB in ihren beiden Prozessen,**
  gegenüber 127.8 bis 127.9 MiB in 0.1.13, und nach 200 Speichervorgängen 142.6 bis 142.8 MiB,
  gegenüber 142.4 bis 142.5 MiB. Der Server einer Sitzung wuchs von 31.7 auf 31.9 bis 32.0 MiB.

### Ein Projekt mit einer Bibliothek von crates.io in 0.1.15

Die Phase `crates`, neu in dieser Version, drei Läufe. Jeder kopiert das Projekt der Abnahme,
`research/2026-12-04-first-crate/project/`, dessen Seite mit 6 Zeilen `strsim` 0.11.1 aufruft, in
einen eigenen Ordner, mit einem Cargo-Home, dessen `config.toml` crates.io aus der Verzeichnisquelle
`tests/crates/` nimmt, damit nichts heruntergeladen wird. Er startet den Server fünfmal auf dem
Projekt und liest aus seinem Log, wie lange die Vorbereitung der Abhängigkeiten dauerte, fragt dann
die Seite 2,000 Mal, speichert die Seite 200 Mal, jedes Mal mit dem anderen der Werte `3` und `1`,
und speichert `Cargo.toml` 20 Mal mit einem hinzugefügten Kommentar, auf jedes Speichern folgt eine
Anfrage. Jede Antwort wird auf ihren Wert geprüft, und jede Antwort nach einem Speichern darauf, ob
diese Anfrage sie vorbereitet hat. Die Läufe trafen auf 0.02, 0.02 und 0.04 Prozessoren anderer
Prozesse. Ein Client in Python, eine neue Verbindung für jede Anfrage.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der erste Start auf dem Projekt, bis die Adresse ausgegeben wird | 1 | 405.27 bis 466.72 |  |  |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 1 | 398 bis 459 |  |  |
| Die späteren Starts auf demselben Projekt | 4 | 265.31 bis 279.32 | 265.71 bis 279.72 |  |
| Davon die Vorbereitung der Abhängigkeiten, laut Log | 4 | 257 bis 261 | 258 bis 272 |  |
| Eine unveränderte Anfrage | 2000 | 0.37 bis 0.49 | 0.46 bis 0.56 | 35.80 bis 36.19 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung der Seite | 200 | 7.03 bis 7.08 | 7.80 bis 8.21 | 10.41 bis 122.19 |
| Speichern und `GET`, die erste Anfrage nach einer Änderung von `Cargo.toml` | 20 | 262.29 bis 265.05 | 268.01 bis 270.03 | 268.49 bis 281.17 |

- **Eine Änderung der Seite ist so schnell wie in einem Ordner ohne `Cargo.toml`:** 7.03 bis 7.08 ms
  vom Speichern bis zur Antwort, wo die kleine Seite der Phase `interface`, mit 8 Zeilen und ohne
  Bibliothek, 6.92 bis 7.22 ms brauchte, wenn sie wie von einem Browser gespeichert und gefragt
  wird. Eine unveränderte Anfrage dauerte 0.37 bis 0.49 ms.
- **Ein Start auf dem Projekt und die erste Anfrage nach einer Änderung von `Cargo.toml` dauern etwa
  eine Viertelsekunde länger,** für cargo: Ein späterer Start dauerte 265 bis 279 ms bis zur
  Adresse, davon 257 bis 261 ms die Vorbereitung der Abhängigkeiten, und eine Änderung von
  `Cargo.toml` 262 bis 265 ms bis zur Antwort.
- **Der erste Start eines Laufs dauerte 405.27, 466.72 und 461.73 ms,** davon 398, 459 und 454 ms
  die Vorbereitung. Der Cache-Ordner behält, was cargo geprüft hat, in einem Ordner pro Projekt; im
  zweiten und dritten Lauf war der Ordner des Projekts neu, während der Ordner des ersten Laufs
  schon vorher vorbereitet worden war, von den beiden Versuchen, die die Prüfung des Ports anhielt,
  und von der Nachstellung des Ports. Was der erste Start des ersten Laufs über die späteren hinaus
  tat, wurde nicht untersucht.

### Eine frische Installation unter Linux in 0.1.15

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout bei `cf1472e`, von
22:25 bis 22:30. Ein erster Start der Phase um 22:23 hielt den Checkout als geändert fest, weil die
Hülle einen Ordner mit kompiliertem Python, `__pycache__`, darin hinterlassen hatte; er wurde nach
seinem ersten Lauf angehalten, der Ordner wurde entfernt, und seine Zahlen werden nicht verwendet.
Jede Antwort wurde auf ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren Inhalt
geprüft. Die Läufe begannen bei einer Last von 0.84 bis 0.88.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.8 s | 0.7 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 18.6 s | 18.2 s | 19.9 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 9.5 s | 9.7 s | 9.3 s |
| Größe des installierten Befehls | 1,868,856 Bytes | 1,868,776 Bytes | 1,868,752 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.57 s | 14.30 s | 14.44 s |
| Davon die Vorbereitung der Standardbibliothek | 14.56 s | 14.30 s | 14.43 s |
| Größe des Cache-Ordners danach | 105,764,329 Bytes | 105,764,201 Bytes | 105,764,605 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 109.58 ms | 124.84 ms | 113.06 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.11 bis 30.77 | 31.28 bis 32.90 | 47.52 bis 48.64 | 49.37 bis 50.64 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.279 bis 0.292 | 0.355 bis 0.390 | 0.370 bis 0.504 | 0.480 bis 0.534 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.111 bis 6.317 | 8.627 bis 9.428 | 22.556 bis 22.759 | 24.346 bis 27.285 |
| Das Speichern selbst | 200 | 0.146 bis 0.151 | 172.888 bis 348.331 | 0.078 bis 0.121 | 0.219 bis 0.230 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.271 bis 6.490 | 182.588 bis 355.903 | 22.743 bis 22.866 | 24.620 bis 27.369 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 6 bis 8 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.5 bis 92.6 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 156.3 bis 160.4 MiB |  |

Was die Zahlen sagen, gegenüber dem Abschnitt von 0.1.14:

- **Die einmalige Einrichtung dauerte 42.9 bis 44.3 Sekunden,** gegenüber 43.9 bis 44.7 Sekunden in
  0.1.14: die Toolchain 18.2 bis 19.9 s gegenüber 20.3 bis 21.0 s, der Build 9.3 bis 9.7 s gegenüber
  8.8 bis 8.9 s und der erste Start 14.3 bis 14.6 s gegenüber 13.9 bis 14.4 s. Der installierte
  Befehl hat 1,868,752 bis 1,868,856 Bytes, 130,176 bis 130,480 Bytes mehr als 0.1.14.
- **Die erste Anfrage nach einem Start des Servers dauerte 30.1 bis 30.8 ms für
  `examples/calculator.rs`,** gegenüber 29.7 bis 30.1 ms, und 47.5 bis 48.6 ms für
  `examples/vorgaenge` gegenüber 48.5 bis 48.6 ms. Die erste Anfrage nach einer Änderung dauerte 6.1
  bis 6.3 ms gegenüber 6.1 bis 6.3 ms, ab dem Ende des Speicherns gezählt, und eine unveränderte
  Anfrage 0.279 bis 0.292 ms gegenüber 0.278 bis 0.377 ms.
- **Das Speichern selbst dauerte im Median 0.15 ms und bei p95 173 bis 348 ms** für die kleine
  Seite; die Platte ist eine Festplatte.

### Der erste Start und die Größe in 0.1.15

| Messung | 0.1.14 | 0.1.15 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.03 bis 14.71 s | 14.64 bis 14.83 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,733,984 Bytes wie installiert | 1,864,200 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 8.80 s im Abschnitt von 0.1.14 | 9.50 s, bei einer Last von 0.87 |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 792,072 Bytes | 792,072 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 35.9 MiB | 34.1 bis 36.1 MiB |
| Residenter Speicher des Servers danach | 35.9 MiB | 34.1 bis 36.1 MiB |

Die ersten Starts der beiden Versionen überlappen sich. Die vorbereitete Bibliothek ist dieselbe.
Die Binärdatei ist 7.5 Prozent größer, 130,216 Bytes mehr als 0.1.14 wie installiert; 0.1.15 bringt
die Vorbereitung der Abhängigkeiten mit cargo und ihre Prüfungen hinzu. Über die 2,000
Vorbereitungen des Benchmarks wuchs der Server in keiner der beiden Versionen.

### Speicher mit 24 Seiten in 0.1.15

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 22:10, bei einer Last von
0.6 bis 0.7.

| Gemessen nach | 0.1.14, Server | 0.1.15, Server | 0.1.14, Analyseprozess | 0.1.15, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.3 MiB | 26.3 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 75.9 MiB | 126.2 MiB | 121.0 MiB |
| der ersten Änderung jeder Seite | 82.0 MiB | 82.0 MiB | 132.3 MiB | 133.9 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 133.7 MiB | 135.0 MiB |

- **Der Server braucht so viel Speicher wie in 0.1.14.** Der Analyseprozess lag nach der ersten
  Vorbereitung der 24 Seiten 5.2 MiB unter 0.1.14 und nach den beiden Änderungen 1.6 und 1.3 MiB
  darüber, mit je einem Lauf; in 0.1.14 hatten dieselben Zeilen zwischen 2.7 MiB unter und 8.5 MiB
  über 0.1.13 gelegen.

### Die Startprüfung, noch einmal gemessen in 0.1.15

Die Startprüfung des Cache-Ordners hat sich nach der Messung geändert, bis `7d48808`: Jeder Start
löst den Pfad des Cache-Ordners jetzt einmal auf, und ein Start mit eingeschalteter Schnittstelle
geht ihn Teil für Teil ab. Die Phasen `interface` und `playground` starten Server und Sitzungen mit
eingeschalteter Schnittstelle und liefen am 2026-12-05 von 13:27 bis 13:31 noch einmal auf
`7d48808`, je drei Läufe, bei 0.02 bis 0.04 Prozessoren anderer Prozesse. Die Maschine war an dem
Tag um 05:31 neu gestartet worden; diese Läufe teilen den Start der Maschine also nicht mit den
Tabellen oben und ersetzen sie nicht. Die Rohausgabe liegt in
`research/2026-12-04-first-crate/measurement/start-check/`.

- **Keine Anfrage war langsamer.** Jede Zeile der Phase `interface` überlappte ihre Tabelle oder lag
  darunter: Die erste Anfrage nach einer Änderung dauerte 6.13 bis 6.78 ms für die kleine Seite und
  34.00 bis 34.74 ms für die große, gegenüber 6.76 bis 7.58 ms und 36.64 bis 37.65 ms. Dieselbe
  Seite aus `serve`, ohne Schnittstelle, war ebenfalls schneller, 21.15 bis 21.40 ms für ein
  Speichern und ein `GET` gegenüber 23.35 bis 23.50 ms; der Unterschied kommt also mit dem Neustart
  der Maschine und nicht mit dem Code.
- **Der Start einer Sitzung dauerte im Median 8.37 bis 8.42 ms,** gegenüber 7.72 bis 8.35 ms, und
  ein Zurücksetzen 10.87 bis 10.90 ms gegenüber 10.75 bis 10.76 ms. Eine Sitzung startet einen
  Server mit eingeschalteter Schnittstelle, der die Prüfung macht. Ob die Prüfung oder der Neustart
  der Maschine den Unterschied ausmacht, wurde nicht gesondert gemessen.

### Die Prüfung des Ports in 0.1.15

Vor jedem Server, den es startet, prüft `measure.py`, dass sein Port frei ist. Die Phase `crates`
startet den Server fünfmal hintereinander und beendet jeden Start direkt, nachdem er seine Adresse
ausgegeben hat. Um 22:14 und um 22:16 fand die Prüfung den Port etwa eine Sekunde nach dem Beginn
der Phase belegt, und die Messung hielt an. Die Nachstellung in
`research/2026-12-04-first-crate/measurement/port-release.py` startet den Server 50 Mal auf dieselbe
Weise: Bei 5 Starts war der lauschende Socket nach dem Beenden und dem Warten auf den Prozess noch
gebunden, von keinem Prozess gehalten, und nach weniger als einer Millisekunde wieder frei
(`port-release.txt`); eine erste Nachstellung, die nicht aufbewahrt wurde, fand 3 von 25. Viele
Verbindungen im Zustand `TIME-WAIT` sind nicht die Ursache: Nach 3,000 Anfragen war der Port frei.

Die Phasen `crates` und `install` liefen danach über
`research/2026-12-04-first-crate/measurement/measure-retry.py`, die die Prüfung des Ports von
`measure.py` so umhüllt, dass sie bis zu 2 Sekunden auf den Port wartet; sie wartete zweimal, jedes
Mal 10 ms, beide Male in der Phase `crates`. `measure.py` bekam nach der Messung dieselbe Änderung,
in `e1536ad`, und die Phase `crates` lief danach dreimal hintereinander ohne die Hülle. Das betrifft
nur die Messung: Kein Test startet einen Server zweimal auf einem festen Port, und ein Mensch
startet einen Server nicht innerhalb einer Millisekunde neu.

## 0.1.14

Gemessen am 2026-12-04 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain und
nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.13. Was sich auf dem Weg einer
Anfrage geändert hat: Ein Server mit eingeschalteter Schnittstelle für Programme vergleicht die
Kopfzeile `Host` einer Anfrage aus dem Netz mit seinen eigenen Namen, bevor er antwortet; ohne
Schnittstelle prüft er nur, dass die Schnittstelle aus ist. Der Interpreter, die Vorbereitung und
der Playground haben sich nicht geändert.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,733,920 Bytes |
| Verglichen mit | `rusterpret` 0.1.13, wie von crates.io installiert, 1,727,488 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ein Durchgang, von 18:27 bis 18:55, bei einer Last von 0.40 bis 2.30; alle 19 Wartevorgänge von `measure.py` auf eine Last unter 0.9 erreichten sie, und die behaltenen Läufe trafen auf 0.02 bis 0.06 Prozessoren anderer Prozesse |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository auf dem Commit `9311720`
gemessen, dessen Programm das veröffentlichte ist, abgesehen von der Versionsnummer, die
`Cargo.toml` noch als 0.1.13 angab; die veröffentlichte Version ändert außerdem einen Test. Jede
Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden, sofern eine
Spalte nichts anderes angibt, außer der Tabelle der einmaligen Einrichtung mit einem Wert pro Lauf,
der Tabelle der Phase `pause` mit 15 Starts pro Zeile und der mit 24 Seiten mit einem Lauf pro
Version. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks aus dem Page Cache
verdrängt. Die Phasen `written`, `long` und `endurance` liefen nicht, weil sich der Interpreter und
die Vorbereitung nicht geändert haben, und `playground` lief nicht, weil die Sitzungen eines
Playgrounds auf keinem Port lauschen und der Playground seine eigenen Anfragen beantwortet. Die
Rohausgabe liegt in `research/2026-12-04-clients/measure/`.

### Anfragen in 0.1.14

Der Benchmark von `tests/acceptance.rs`, drei Läufe gegen 0.1.13 und drei gegen 0.1.14, abwechselnd.
Die behaltenen Läufe trafen bei 0.1.13 auf 0.06, 0.04 und 0.04 Prozessoren anderer Prozesse und bei
0.1.14 auf 0.04, 0.03 und 0.04.

| Messung | Messwerte pro Lauf | 0.1.13 Median | 0.1.13 p95 | 0.1.14 Median | 0.1.14 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.867 bis 6.883 | 9.165 bis 10.820 | 6.788 bis 7.148 | 7.564 bis 10.814 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 35.705 bis 36.788 | 49.160 bis 53.057 | 35.577 bis 37.553 | 46.033 bis 58.433 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.145 bis 0.185 | 0.177 bis 0.222 | 0.156 bis 0.186 | 0.209 bis 0.239 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.447 bis 6.618 | 7.535 bis 8.958 | 6.502 bis 6.712 | 7.404 bis 8.914 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 7.998 bis 8.352 | 8.895 bis 12.225 | 8.189 bis 8.329 | 9.321 bis 9.567 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.286 bis 10.407 | 11.099 bis 15.307 | 10.330 bis 10.393 | 11.079 bis 16.363 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.403 bis 36.738 | 43.328 bis 46.736 | 36.591 bis 36.785 | 43.066 bis 43.514 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.248 bis 25.423 | 27.169 bis 27.758 | 25.323 bis 25.428 | 26.698 bis 27.121 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.606 bis 33.696 | 34.949 bis 36.848 | 33.414 bis 33.585 | 34.417 bis 34.909 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.550 bis 0.597 | 0.558 bis 0.606 | 0.565 bis 0.586 | 0.577 bis 0.592 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 515.185 bis 521.239 | 521.624 bis 569.365 | 512.346 bis 516.297 | 521.449 bis 528.140 |

- **Jede Zeile überlappte den Bereich von 0.1.13 bis auf eine:** `fib(27)` dauerte im Median 33.41
  bis 33.59 ms gegenüber 33.61 bis 33.70 ms, bei unverändertem Interpreter; warum es niedriger lag,
  wurde nicht untersucht. Eine Anfrage einer vorbereiteten Seite mit 7 Zeilen dauerte 0.156 bis
  0.186 ms gegenüber 0.145 bis 0.185 ms, und die erste Anfrage nach einer Änderung an ihr 6.50 bis
  6.71 ms gegenüber 6.45 bis 6.62 ms. In jedem Lauf beider Versionen dauerte eine erste Anfrage
  eines frischen Prozesses 869 bis 942 ms; welche, wurde nicht untersucht.

| Messung | Messwerte pro Lauf | 0.1.13 Median | 0.1.13 p95 | 0.1.14 Median | 0.1.14 p95 | 0.1.14 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 66.974 bis 67.050 | 67.932 bis 68.242 | 66.968 bis 66.983 | 67.901 bis 68.242 | 89.475 bis 145.155 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.426 bis 0.429 | 0.568 bis 0.769 | 0.404 bis 0.419 | 0.729 bis 0.752 | 1.043 bis 1.308 |
| Liste, aus der Ablage gelesen | 300 | 0.367 bis 0.378 | 0.397 bis 0.444 | 0.363 bis 0.385 | 0.390 bis 0.653 | 0.679 bis 0.702 |

- **Das Speichern eines Vorgangs dauerte im Median 66.97 bis 66.98 ms,** gegenüber 66.97 bis 67.05
  ms. Ein Vorgang, der schon gespeichert ist, dauerte 0.404 bis 0.419 ms gegenüber 0.426 bis 0.429
  ms, und die Liste 0.363 bis 0.385 ms gegenüber 0.367 bis 0.378 ms.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen mit der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.13 Median | 0.1.13 niedrigster und höchster Wert | 0.1.14 Median | 0.1.14 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 36.9 | 34.1 bis 48.2 | 37.4 | 34.4 bis 50.9 |
| 0.2 Sekunden | 27.3 | 25.6 bis 43.8 | 27.0 | 25.9 bis 40.5 |
| 0.5 Sekunden | 27.3 | 26.2 bis 27.8 | 27.2 | 25.9 bis 38.1 |
| 1.0 Sekunden | 26.9 | 26.1 bis 36.4 | 27.4 | 26.1 bis 28.8 |

- **Die erste Anfrage dauert so lange wie in 0.1.13,** im Median auf jeder Zeile innerhalb von 0.5
  ms.

### Gewöhnliche Seiten in 0.1.14

Die Testprogramme des Projekts und das Beispiel der Abnahme, jeweils als vorbereitete Seite mit
`x=39` und als dieselbe Funktion, nativ in den Testprozess kompiliert, 2,000 Mal pro Lauf nach 300
ms Aufwärmen gemessen. Die nativen Zeiten sind in Mikrosekunden.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.13 | Schritte pro Anfrage, 0.1.14 | 0.1.13 Median | 0.1.14 Median | 0.1.14 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.144 bis 0.191 | 0.153 bis 0.171 | 0.189 bis 0.219 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.253 bis 0.262 | 0.220 bis 0.230 | 0.248 bis 0.315 | 0.36 bis 0.39 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.330 bis 0.364 | 0.321 bis 0.384 | 0.414 bis 0.472 | 0.51 bis 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.378 bis 0.431 | 0.378 bis 0.422 | 0.479 bis 0.626 | 1.29 bis 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 bis 0.422 | 0.377 bis 0.402 | 0.459 bis 0.622 | 1.60 bis 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.458 bis 0.466 | 0.460 bis 0.495 | 0.492 bis 0.534 | 1.79 bis 1.93 |
| `system.rs` | 101 | 39,775 bis 39,852 | 39,775 bis 39,785 | 0.485 bis 0.529 | 0.507 bis 0.524 | 0.540 bis 0.582 | 1.20 bis 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.858 bis 0.879 | 0.829 bis 0.845 | 0.985 bis 1.012 | 4.48 bis 4.77 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.047 bis 1.076 | 1.041 bis 1.049 | 1.111 bis 1.197 | 5.13 bis 5.47 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.378 bis 3.451 | 3.369 bis 3.395 | 3.995 bis 4.490 | 26.80 bis 27.17 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.025 bis 9.068 | 8.922 bis 9.069 | 9.937 bis 10.400 | 85.10 bis 91.10 |

- **Neun der elf Programme antworten innerhalb der Bereiche von 0.1.13 oder überlappen sie,** mit
  derselben Zahl von Schritten; `system.rs` startet seine `HashMap` in beiden Versionen aus
  zufälligen Bytes.
- **`waiting.rs` und `details.rs` lagen in jedem Lauf niedriger,** 0.220 bis 0.230 ms gegenüber
  0.253 bis 0.262 ms und 0.829 bis 0.845 ms gegenüber 0.858 bis 0.879 ms, mit denselben Schritten.
  Der Interpreter hat sich nicht geändert, und warum sie niedriger lagen, wurde nicht untersucht.

### Derselbe Aufruf auf vier Wegen in 0.1.14

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` über einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, von einem Client in Python auf vier Wegen gefragt, bei 0.02 bis
0.04 Prozessoren anderer Prozesse. Die Phase misst nur das neue Programm; die Zahlen von 0.1.13 sind
die seines Abschnitts. Beide Server haben die Schnittstelle an, also durchläuft jede Anfrage eines
Browsers und der HTTP-API den Vergleich ihrer Kopfzeile `Host`.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.293 bis 0.393 | 0.324 bis 0.427 | 0.617 bis 0.856 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.318 bis 0.379 | 0.394 bis 0.397 | 0.631 bis 0.867 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.402 bis 0.459 | 0.419 bis 0.494 | 0.549 bis 0.714 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.091 bis 0.107 | 0.097 bis 0.113 | 0.148 bis 0.178 |
| Browser: GET | `/large` | 196 | 2000 | 0.548 bis 0.617 | 0.578 bis 0.648 | 1.037 bis 1.253 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.580 bis 0.582 | 0.606 bis 0.618 | 1.141 bis 1.210 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.609 bis 0.612 | 0.640 bis 0.653 | 1.037 bis 1.270 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.298 bis 0.307 | 0.317 bis 0.566 | 0.390 bis 0.671 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 6.656 bis 7.106 | 7.343 bis 8.398 | 10.631 bis 59.537 |
| HTTP-API: write und run | `/small` | 8 | 200 | 6.858 bis 7.442 | 7.393 bis 7.969 | 8.831 bis 30.426 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 6.836 bis 7.492 | 7.638 bis 8.293 | 9.793 bis 69.949 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.754 bis 6.786 | 7.748 bis 8.392 | 12.054 bis 45.564 |
| Browser: speichern und GET | `/large` | 196 | 200 | 36.405 bis 37.408 | 43.195 bis 45.344 | 52.074 bis 58.543 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.331 bis 37.528 | 47.112 bis 51.229 | 53.127 bis 55.620 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.589 bis 37.780 | 47.378 bis 51.004 | 52.468 bis 55.564 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.460 bis 36.686 | 42.825 bis 43.798 | 50.379 bis 52.657 |

- **Nach einer Änderung überlappte jede Zeile den Bereich von 0.1.13 oder lag darunter:** 6.66 bis
  7.49 ms für die kleine Seite, gegenüber 6.82 bis 7.59 ms, und 36.46 bis 37.78 ms für die große,
  gegenüber 36.59 bis 38.24 ms.
- **Für eine unveränderte Seite lag der erste Lauf auf drei Zeilen höher:** Ein `GET` dauerte im
  Median 0.393 ms für die kleine Seite und 0.617 ms für die große, wo die beiden anderen Läufe 0.293
  bis 0.350 ms und 0.548 bis 0.550 ms brauchten, wie 0.1.13 mit 0.282 bis 0.349 ms und 0.489 bis
  0.551 ms, und MCP über HTTP dauerte 0.459 ms gegenüber 0.402 bis 0.403 ms; die HTTP-API brauchte
  im selben Lauf 0.318 ms, weniger als in 0.1.13. Die übrigen Zeilen lagen innerhalb von 0.012 ms um
  die Bereiche von 0.1.13. Ob der Vergleich der Kopfzeile `Host` etwas kostet, wurde nicht gesondert
  gemessen.

### Eine frische Installation unter Linux in 0.1.14

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout bei `9311720`, dessen
Programm das veröffentlichte ist, abgesehen von der Versionsnummer, die `Cargo.toml` noch als 0.1.13
angab; deshalb nennt die Rohausgabe 0.1.13. Jede Antwort wurde auf ihren Status, ihre Version, die
Art ihrer Vorbereitung und ihren Inhalt geprüft. Die Läufe begannen bei einer Last von 0.83 bis
0.84.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.7 s | 0.7 s | 0.8 s |
| Die Toolchain, heruntergeladen und installiert | 21.0 s | 20.4 s | 20.3 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 8.9 s | 8.8 s | 8.9 s |
| Größe des installierten Befehls | 1,738,576 Bytes | 1,738,376 Bytes | 1,738,536 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.11 s | 14.36 s | 13.90 s |
| Davon die Vorbereitung der Standardbibliothek | 14.10 s | 14.35 s | 13.90 s |
| Größe des Cache-Ordners danach | 105,764,320 Bytes | 105,764,447 Bytes | 105,764,724 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 115.80 ms | 110.47 ms | 112.79 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 29.69 bis 30.09 | 30.86 bis 39.72 | 48.54 bis 48.58 | 50.60 bis 53.27 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.278 bis 0.377 | 0.350 bis 0.407 | 0.503 bis 0.505 | 0.533 bis 0.541 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.105 bis 6.274 | 8.692 bis 9.011 | 22.713 bis 22.888 | 24.181 bis 29.193 |
| Das Speichern selbst | 200 | 0.090 bis 0.155 | 181.182 bis 258.586 | 0.078 bis 0.145 | 0.154 bis 0.197 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.246 bis 6.435 | 188.848 bis 266.902 | 22.832 bis 23.040 | 24.280 bis 29.415 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 ms | 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.5 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 153.3 bis 159.6 MiB |  |

Was die Zahlen sagen, gegenüber dem Abschnitt von 0.1.13, der auf einer beschäftigten Maschine gemessen wurde:

- **Die einmalige Einrichtung dauerte 43.9 bis 44.7 Sekunden,** gegenüber 52.2 bis 62.2 Sekunden in
  0.1.13: die Toolchain 20.3 bis 21.0 s gegenüber 25.0 bis 30.1 s, der Build 8.8 bis 8.9 s gegenüber
  9.7 bis 11.5 s und der erste Start 13.9 bis 14.4 s gegenüber 16.6 bis 16.9 s, bei geringerer Last.
  Der installierte Befehl hat 1,738,376 bis 1,738,576 Bytes, 6,208 bis 6,448 Bytes mehr als 0.1.13.
- **Die erste Anfrage nach einem Start des Servers und die erste Anfrage nach einer Änderung dauern
  so lange wie in 0.1.13 oder kürzer:** 29.7 bis 30.1 ms gegenüber 30.1 bis 30.4 ms, und 6.1 bis 6.3
  ms gegenüber 6.3 bis 8.0 ms für `examples/calculator.rs`, ab dem Ende des Speicherns gezählt. Eine
  unveränderte Anfrage dauerte in zwei Läufen 0.278 und 0.286 ms, wie bisher, und im zweiten 0.377
  ms.
- **Das Speichern selbst dauerte im Median 0.09 bis 0.16 ms und bei p95 181 bis 259 ms** für die
  kleine Seite; die Platte ist eine Festplatte.

### Der erste Start und die Größe in 0.1.14

| Messung | 0.1.13 | 0.1.14 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.61 bis 14.77 s | 14.32 bis 14.89 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,727,488 Bytes wie installiert | 1,733,920 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 8.62 s im Abschnitt von 0.1.13 | 8.80 s, bei einer Last von 0.86 |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 792,072 Bytes | 792,072 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 34.0 bis 35.9 MiB | 34.0 bis 35.9 MiB |
| Residenter Speicher des Servers danach | 34.0 bis 35.9 MiB | 34.0 bis 35.9 MiB |

Die ersten Starts der beiden Versionen überlappen sich. Die vorbereitete Bibliothek ist dieselbe.
Die Binärdatei ist 0.4 Prozent größer, 6,432 Bytes mehr als 0.1.13 wie installiert. Über die 2,000
Vorbereitungen des Benchmarks wuchs der Server in keiner der beiden Versionen.

### Speicher mit 24 Seiten in 0.1.14

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 18:47, bei einer Last von
0.6.

| Gemessen nach | 0.1.13, Server | 0.1.14, Server | 0.1.13, Analyseprozess | 0.1.14, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 75.9 MiB | 118.2 MiB | 126.7 MiB |
| der ersten Änderung jeder Seite | 82.0 MiB | 82.0 MiB | 134.2 MiB | 131.5 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 134.8 MiB | 132.6 MiB |

- **Der Server braucht so viel Speicher wie in 0.1.13.** Der Analyseprozess lag nach der ersten
  Vorbereitung der 24 Seiten 8.5 MiB über 0.1.13 und nach den beiden Änderungen 2.7 und 2.2 MiB
  darunter, mit je einem Lauf. Der Code des Analyseprozesses hat sich nicht geändert; in 0.1.13
  hatte dieselbe Zeile zwischen 2.3 MiB unter und 2.7 MiB über 0.1.12 gelegen.

## 0.1.13

Gemessen am 2026-12-04 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit derselben Toolchain
und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.12, in zwei Durchgängen
(siehe die Last unten). Was sich auf dem Weg einer Anfrage geändert hat: für `serve` und `mcp` nur,
wo die Bytes des Kopfes einer Anfrage aufbewahrt werden, während sie gelesen wird, damit die Antwort
auf eine Anfrage, die nicht gelesen werden kann, die Kopfzeilen der Tür bekommen kann, an der sie
ankam; der Server gibt eine solche Antwort unverändert weiter. Neu ist der Playground, der eine
eigene Phase hat.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,727,504 Bytes |
| Verglichen mit | `rusterpret` 0.1.12, wie von crates.io installiert, 1,516,368 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | zwei Durchgänge. Der erste, von 14:08 bis 15:27, lief mit jeder Phase, während ein anderes Projekt der Maschine seine Tests und Builds laufen ließ, bei einer Last der letzten Minute bis 54 (`rustc` und `rust-lld` für dessen Crates); 2 der 24 Wartevorgänge von `measure.py` auf eine Last unter 0.9 erreichten sie. Seine Phasen `benchmarks` und `starts` trugen keinen Vergleich und liefen erneut, zusammen mit `pause` und `interface`, in einem zweiten Durchgang von 15:40 bis 16:15, bei einer Last von 0.4 bis 3.5, in dem 10 von 17 Wartevorgängen die Schwelle erreichten und die behaltenen Läufe auf 0.02 bis 1.06 Prozessoren anderer Prozesse trafen. Die Tabellen dieser vier Phasen stammen aus dem zweiten Durchgang; der erste Durchgang ist am Ende dieses Abschnitts beschrieben und liegt in `research/2026-12-04-playground/measure/` |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository auf dem Commit `aa1e014`
gemessen, dessen Code der veröffentlichte Code ist, abgesehen von der Versionsnummer, die
`Cargo.toml` noch als 0.1.12 angab. Jede Tabelle nennt den niedrigsten und den höchsten Wert von
drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes angibt, außer der Tabelle der
einmaligen Einrichtung mit einem Wert pro Lauf, der Tabelle der Phase `pause` mit 15 Starts pro
Zeile und der mit 24 Seiten mit einem Lauf pro Version. Die vorbereiteten Bibliotheken wurden vor
jedem Lauf des Benchmarks aus dem Page Cache verdrängt. Die Phasen `written`, `long` und
`endurance` liefen für 0.1.13 nicht: Der Code des Interpreters und der Vorbereitung hat sich nicht
geändert.

### Anfragen in 0.1.13

Der Benchmark von `tests/acceptance.rs`, drei Läufe gegen 0.1.12 und drei gegen 0.1.13,
abwechselnd, im zweiten Durchgang. Die behaltenen Läufe trafen bei 0.1.12 auf 1.04, 1.06 und 0.51
Prozessoren anderer Prozesse und bei 0.1.13 auf 0.75, 0.48 und 0.15.

| Messung | Messwerte pro Lauf | 0.1.12 Median | 0.1.12 p95 | 0.1.13 Median | 0.1.13 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.860 bis 7.330 | 10.145 bis 11.102 | 6.742 bis 7.330 | 7.583 bis 9.914 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 36.009 bis 37.749 | 46.652 bis 52.253 | 35.191 bis 41.117 | 38.647 bis 51.099 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.160 bis 0.174 | 0.206 bis 0.259 | 0.159 bis 0.186 | 0.224 bis 0.228 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.614 bis 6.704 | 7.472 bis 29.795 | 6.351 bis 9.865 | 7.602 bis 35.831 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.278 bis 8.543 | 9.355 bis 36.347 | 7.949 bis 22.450 | 11.102 bis 39.586 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.287 bis 14.336 | 11.785 bis 38.417 | 10.278 bis 24.108 | 10.997 bis 39.159 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.243 bis 38.483 | 46.623 bis 51.133 | 36.647 bis 37.899 | 45.588 bis 49.275 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.301 bis 25.611 | 30.756 bis 34.832 | 25.419 bis 25.990 | 26.751 bis 35.791 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.827 bis 34.724 | 35.392 bis 36.770 | 33.337 bis 33.853 | 34.476 bis 35.172 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.610 bis 0.620 | 0.619 bis 0.630 | 0.617 bis 0.667 | 0.629 bis 0.675 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 525.397 bis 532.090 | 545.978 bis 552.805 | 516.398 bis 527.815 | 524.712 bis 555.037 |

- **Eine Anfrage einer vorbereiteten Seite mit 7 Zeilen dauerte im Median 0.159 bis 0.186 ms,**
  gegenüber 0.160 bis 0.174 ms, und jede Zeile überlappte den Bereich von 0.1.12. Im ersten Lauf
  von 0.1.13, mit 0.75 Prozessoren anderer Prozesse, lagen drei Zeilen höher: Die erste Anfrage nach
  einer Änderung dauerte im Median 9.87, 22.45 und 24.11 ms für das Programm mit 7 Zeilen, das
  Programm mit 59 Zeilen und den Typfehler, wo seine beiden anderen Läufe 6.35 bis 6.41, 7.95 bis
  8.12 und 10.28 bis 10.36 ms brauchten, wie 0.1.12 mit 6.61 bis 6.70, 8.28 bis 8.54 und 10.29 bis
  14.34 ms.

| Messung | Messwerte pro Lauf | 0.1.12 Median | 0.1.12 p95 | 0.1.13 Median | 0.1.13 p95 | 0.1.13 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 67.079 bis 111.681 | 86.514 bis 177.960 | 67.036 bis 68.028 | 68.298 bis 189.929 | 100.287 bis 823.904 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.404 bis 0.438 | 0.491 bis 0.756 | 0.405 bis 0.432 | 0.482 bis 0.683 | 0.922 bis 1.205 |
| Liste, aus der Ablage gelesen | 300 | 0.376 bis 0.398 | 0.426 bis 0.698 | 0.366 bis 0.427 | 0.409 bis 0.447 | 0.697 bis 0.745 |

- **Das Speichern eines Vorgangs, das zweimal auf die Festplatte wartet, dauerte im Median 67.04
  bis 68.03 ms,** gegenüber 67.08 bis 111.68 ms; der höchste Wert, der dritte Lauf von 0.1.12, traf
  auf 0.51 Prozessoren anderer Prozesse, und was ihn verlangsamte, wurde nicht untersucht. Ein
  Vorgang, der schon gespeichert ist, dauerte 0.405 bis 0.432 ms gegenüber 0.404 bis 0.438 ms, und
  die Liste 0.366 bis 0.427 ms gegenüber 0.376 bis 0.398 ms.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen mit der Phase
`pause` im zweiten Durchgang: 15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.12 Median | 0.1.12 niedrigster und höchster Wert | 0.1.13 Median | 0.1.13 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 37.8 | 34.6 bis 44.5 | 35.5 | 34.2 bis 50.1 |
| 0.2 Sekunden | 27.7 | 26.0 bis 40.3 | 27.6 | 25.9 bis 41.9 |
| 0.5 Sekunden | 27.9 | 26.6 bis 43.0 | 27.6 | 26.8 bis 38.4 |
| 1.0 Sekunden | 27.1 | 25.7 bis 30.0 | 27.1 | 25.7 bis 39.4 |

- **Die erste Anfrage dauert so lange wie in 0.1.12,** nach einer Pause innerhalb von 0.3 ms und
  ohne Pause 35.5 ms gegenüber 37.8 ms, was innerhalb der Streuung beider liegt: Im ersten
  Durchgang war dieselbe Zeile 37.4 ms gegenüber 35.2 ms.

### Gewöhnliche Seiten in 0.1.13

Die Testprogramme des Projekts und das Beispiel der Abnahme, jeweils als vorbereitete Seite mit
`x=39` und als dieselbe Funktion, nativ in den Testprozess kompiliert, 2,000 Mal pro Lauf nach
300 ms Aufwärmen gemessen, im zweiten Durchgang. Die nativen Zeiten sind in Mikrosekunden.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.12 | Schritte pro Anfrage, 0.1.13 | 0.1.12 Median | 0.1.13 Median | 0.1.13 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.152 bis 0.168 | 0.143 bis 0.173 | 0.161 bis 0.241 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.235 bis 0.266 | 0.218 bis 0.257 | 0.248 bis 0.326 | 0.34 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.337 bis 0.367 | 0.325 bis 0.330 | 0.384 bis 0.532 | 0.50 bis 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.408 bis 0.442 | 0.381 bis 0.417 | 0.430 bis 0.659 | 1.29 bis 1.39 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.384 bis 0.411 | 0.377 bis 0.416 | 0.628 bis 0.658 | 1.69 bis 1.71 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 bis 0.513 | 0.460 bis 0.510 | 0.499 bis 0.709 | 1.86 bis 1.97 |
| `system.rs` | 101 | 39,743 bis 39,908 | 39,775 bis 39,915 | 0.500 bis 0.516 | 0.494 bis 0.535 | 0.535 bis 0.875 | 1.31 bis 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 bis 0.899 | 0.844 bis 0.869 | 0.947 bis 0.997 | 4.46 bis 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.095 bis 1.109 | 1.058 bis 1.084 | 1.135 bis 1.206 | 5.36 bis 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.418 bis 3.493 | 3.347 bis 3.497 | 3.907 bis 4.679 | 26.45 bis 27.43 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.136 bis 9.167 | 8.714 bis 8.907 | 9.844 bis 10.115 | 81.68 bis 85.60 |

- **Acht der elf Programme antworten innerhalb der Bereiche von 0.1.12 oder überlappen sie,** mit
  derselben Zahl von Schritten; `system.rs` startet seine `HashMap` in beiden Versionen aus
  zufälligen Bytes.
- **`examples/vorgaenge`, `collections.rs` und `integers.rs` lagen in jedem Lauf niedriger,** 0.325
  bis 0.330 ms gegenüber 0.337 bis 0.367 ms, 1.058 bis 1.084 ms gegenüber 1.095 bis 1.109 ms und
  8.71 bis 8.91 ms gegenüber 9.14 bis 9.17 ms, mit denselben Schritten. Der Interpreter hat sich
  nicht geändert, und warum sie niedriger lagen, wurde nicht untersucht. Im ersten Durchgang lag
  `examples/vorgaenge` ebenfalls niedriger, 0.327 bis 0.335 ms gegenüber 0.341 bis 0.361 ms,
  während sich `collections.rs`, 1.054 bis 1.082 ms gegenüber 1.071 bis 1.074 ms, und
  `integers.rs`, 8.87 bis 9.32 ms gegenüber 9.09 bis 9.19 ms, überlappten.

### Derselbe Aufruf auf vier Wegen in 0.1.13

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, von einem Client in Python auf vier Wegen angefragt, im zweiten
Durchgang, mit 0.02 bis 0.04 Prozessoren anderer Prozesse. Die Phase misst nur das neue Programm.
Die Zahlen von 0.1.12 sind die seines Abschnitts, der auf einer ausgelasteten Maschine gemessen
wurde.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.282 bis 0.349 | 0.334 bis 0.387 | 0.780 bis 0.911 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.377 bis 0.390 | 0.391 bis 0.403 | 0.594 bis 0.945 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.399 bis 0.402 | 0.416 bis 0.425 | 0.587 bis 0.798 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.091 bis 0.095 | 0.097 bis 0.107 | 0.140 bis 0.168 |
| Browser: GET | `/large` | 196 | 2000 | 0.489 bis 0.551 | 0.566 bis 0.597 | 1.137 bis 1.225 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.579 | 0.603 bis 0.608 | 1.193 bis 1.318 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.608 bis 0.609 | 0.634 bis 0.638 | 1.186 bis 1.368 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.289 bis 0.299 | 0.298 bis 0.594 | 0.458 bis 0.696 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 6.995 bis 7.100 | 7.579 bis 8.058 | 11.921 bis 56.627 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.408 bis 7.520 | 7.915 bis 8.043 | 9.135 bis 11.068 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.505 bis 7.591 | 8.101 bis 8.137 | 10.904 bis 39.652 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.824 bis 6.871 | 7.708 bis 9.456 | 33.949 bis 65.633 |
| Browser: speichern und GET | `/large` | 196 | 200 | 37.231 bis 37.476 | 43.457 bis 44.519 | 51.933 bis 58.017 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.460 bis 37.586 | 48.844 bis 49.779 | 52.096 bis 54.555 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.437 bis 38.238 | 44.398 bis 51.118 | 51.490 bis 56.676 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.587 bis 37.077 | 41.088 bis 43.207 | 49.751 bis 50.772 |

- **Jede Zeile lag innerhalb der Bereiche des Abschnitts von 0.1.12 oder darunter,** für eine
  unveränderte Seite und nach einer Änderung: 6.82 bis 7.59 ms für die kleine Seite nach einer
  Änderung, gegenüber 6.70 bis 11.64 ms, und 36.59 bis 38.24 ms für die große, gegenüber 37.36 bis
  136.10 ms.

### Der Playground in 0.1.13

Die Phase `playground`, neu in dieser Version, drei Läufe, jeder ein Playground für 15 Sitzungen
ohne Grenze, mit seinen Vorschauen an einem zweiten Port und den Ordnern seiner Sitzungen auf der
Festplatte. Jeder Lauf startet die 15 Sitzungen nacheinander und fragt jede nach ihrer ersten
Vorschau, liest den residenten Speicher beider Prozesse jeder Sitzung und des Playgrounds selbst,
fragt eine Sitzung 2,000 Mal an und speichert ihre Seite 200 Mal, jedes Speichern eine neue
Beschriftung des Knopfes, und setzt jede Sitzung zurück. Danach liefert er dieselbe Seite mit
`serve` aus und fragt und speichert sie ebenso oft, als Maß, mit dem der Playground verglichen
wird. Jede Antwort wird auf die Beschriftung geprüft, die sie zeigen muss, und darauf, ob diese
Anfrage sie vorbereitet hat. Die Seite ist `examples/playground/index.rs`, 124 Zeilen. Die Läufe
trafen auf 0.04, 0.89 und 1.05 Prozessoren anderer Prozesse, bei einer Last von 3.3 bis 4.0 an
ihrem Ende. Ein Client in Python, eine neue Verbindung für jede Anfrage.

| Messung | Messwerte pro Lauf | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| Der Start einer Sitzung: `POST /.rusterpret/playground/session` bis zu seiner Antwort | 15 | 7.798 bis 8.278 | 8.241 bis 8.769 | 8.433 bis 11.574 |
| Die erste Vorschau einer Sitzung, die ihre Seite vorbereitet | 15 | 71.027 bis 74.184 | 76.057 bis 81.528 | 80.605 bis 89.293 |
| Eine unveränderte Vorschau | 2000 | 0.507 bis 0.512 | 0.544 bis 0.683 | 1.122 bis 4.606 |
| Ein Speichern über die Schnittstelle, bis die Vorschau es zeigt | 200 | 24.211 bis 29.481 | 33.028 bis 49.072 | 65.665 bis 224.742 |
| Ein Zurücksetzen: Die Sitzung endet, und eine neue startet | 15 | 10.734 bis 11.067 | 11.336 bis 14.659 | 12.168 bis 191.696 |
| Die erste Vorschau nach einem Zurücksetzen | 15 | 71.786 bis 74.789 | 78.588 bis 86.766 | 84.756 bis 86.893 |
| Dieselbe Seite von `serve`: ein unverändertes `GET` | 2000 | 0.379 bis 0.393 | 0.449 bis 0.502 | 0.859 bis 4.205 |
| Dieselbe Seite von `serve`: ein Speichern auf der Platte und das `GET` | 200 | 23.633 bis 27.146 | 28.110 bis 91.019 | 60.187 bis 383.226 |

| Residenter Speicher | Messwerte pro Lauf | Median |
| --- | ---: | ---: |
| Der Server einer Sitzung nach ihrer ersten Vorschau | 15 | 31.7 MiB |
| Der Analyseprozess einer Sitzung nach ihrer ersten Vorschau | 15 | 96.1 bis 96.3 MiB |
| Beide Prozesse einer Sitzung nach ihrer ersten Vorschau | 15 | 127.8 bis 127.9 MiB |
| Beide Prozesse einer Sitzung nach 200 Speichervorgängen | 1 | 142.4 bis 142.5 MiB |
| Der Playground selbst mit 15 Sitzungen | 1 | 28.8 MiB |

- **Eine Sitzung startet in etwa 8 ms, und ihre erste Vorschau dauert 71 bis 74 ms.** Eine Sitzung
  ist ein eigener Prozess mit einem eigenen Analyseprozess, also bereitet ihre erste Vorschau ihre
  Seite in einem frischen Analyseprozess vor; ein Zurücksetzen ist dasselbe noch einmal, 11 ms und
  72 bis 75 ms.
- **Eine unveränderte Vorschau dauert im Median 0.51 ms, 0.12 bis 0.13 ms mehr als dieselbe Seite
  von `serve` im selben Lauf.** Die Anfrage durchläuft den Playground und die Sitzung, und die
  Antwort kommt als JSON über eine Pipe zurück.
- **Ein Speichern, bis die Vorschau es zeigt, dauert im Median 24.2 bis 29.5 ms, 0.6 bis 2.3 ms
  mehr als ein Speichern auf der Platte und ein `GET` von `serve` im selben Lauf.**
- **Eine Sitzung hält nach ihrer ersten Vorschau 128 MiB in ihren beiden Prozessen,** 31.7 MiB in
  ihrem Server und 96 MiB in ihrem Analyseprozess, und 142 MiB nach 200 Speichervorgängen. Die 15
  Sitzungen eines Laufs hielten zusammen etwa 1.9 GiB, und die 8 Sitzungen, die ein Playground
  standardmäßig hält, brauchen etwa 1.0 GiB. Der Playground selbst braucht mit 15 Sitzungen
  28.8 MiB.

### Eine frische Installation unter Linux in 0.1.13

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout auf `aa1e014`,
dessen Code der veröffentlichte Code ist, abgesehen von der Versionsnummer, die `Cargo.toml` noch
als 0.1.12 angab; deshalb nennt die Tabelle 0.1.12. Jede Antwort wurde auf ihren Status, ihre
Version, die Art ihrer Vorbereitung und ihren Body geprüft, und jede Antwort ist eine Zeile einer
Rohdatei. Die Läufe begannen bei einer Last von 3.5, 5.8 und 11.5, der letzte während eines Builds
eines anderen Projekts der Maschine.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.8 s | 0.7 s | 3.7 s |
| Die Toolchain, heruntergeladen und installiert | 28.1 s | 25.0 s | 30.1 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 11.4 s | 9.7 s | 11.5 s |
| Größe des installierten Befehls | 1,732,168 Bytes | 1,732,128 Bytes | 1,732,160 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 16.59 s | 16.78 s | 16.86 s |
| Davon die Vorbereitung der Standardbibliothek | 16.58 s | 16.77 s | 16.86 s |
| Größe des Cache-Ordners danach | 105,767,704 Bytes | 105,768,205 Bytes | 105,768,126 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 117.89 ms | 115.38 ms | 114.97 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.08 bis 30.37 | 31.98 bis 34.36 | 49.45 bis 50.59 | 55.86 bis 73.20 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.276 bis 0.292 | 0.357 bis 0.398 | 0.390 bis 0.537 | 0.550 bis 0.605 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.292 bis 8.002 | 7.469 bis 10.944 | 23.024 bis 23.251 | 25.153 bis 25.959 |
| Das Speichern selbst | 200 | 0.139 bis 130.974 | 38.687 bis 453.123 | 0.225 bis 5.901 | 0.267 bis 24.101 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.471 bis 139.651 | 45.312 bis 461.034 | 23.328 bis 28.859 | 27.484 bis 51.409 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.5 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 155.1 bis 162.2 MiB |  |

Was die Zahlen sagen, gegenüber dem Abschnitt von 0.1.12, der ebenfalls auf einer ausgelasteten
Maschine gemessen wurde:

- **Die einmalige Einrichtung dauerte 52.2 bis 62.2 Sekunden,** gegenüber 44.9 und 47.5 Sekunden
  in zwei Läufen von 0.1.12 und 102.5 in dessen drittem. Die Toolchain brauchte 25.0 bis 30.1 s zum
  Herunterladen und Installieren, gegenüber 20.5 bis 23.1 s in den beiden ruhigeren Läufen von
  0.1.12, der Build 9.7 bis 11.5 s gegenüber 8.5 bis 9.2 s und der erste Start 16.6 bis 16.9 s
  gegenüber 15.1 s. Welcher Teil davon die Last ist und welcher der neue Code, wurde nicht getrennt
  gemessen; die ersten Starts des zweiten Durchgangs, abwechselnd mit 0.1.12 bei geringerer Last,
  überlappen (unten). Der installierte Befehl hat 1,732,128 bis 1,732,168 Bytes, 207,568 bis
  207,688 Bytes mehr als 0.1.12; 58,721 Bytes davon sind die Dateien der Seite des Playgrounds und
  ihres Beispiels, die in ihn kompiliert werden.
- **Die erste Anfrage nach einem Start des Servers, eine unveränderte Anfrage und die erste Anfrage
  nach einer Änderung dauern so lange wie in 0.1.12, innerhalb der Bereiche der Läufe:** 30.1 bis
  30.4 ms gegenüber 30.1 bis 31.6 ms, 0.28 bis 0.29 ms gegenüber 0.28 bis 0.30 ms und 6.3 bis
  8.0 ms gegenüber 6.5 bis 7.4 ms für `examples/calculator.rs`, gezählt ab dem Ende des
  Speicherns.
- **Das Speichern selbst dauerte im Median in zwei Läufen 79 und 131 ms,** bei der kleinen Seite,
  und 0.14 ms im dritten; die Platte ist eine Festplatte, auf die andere Projekte der Maschine zur
  selben Zeit schrieben. Ein Speichern von 0.1.12 hatte in einem seiner Läufe auf dieselbe Weise
  41 bis 45 ms gedauert.

### Der erste Start und die Größe in 0.1.13

| Messung | 0.1.12 | 0.1.13 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd, im zweiten Durchgang | 14.41 bis 14.77 s | 13.85 bis 14.62 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,516,368 Bytes wie installiert | 1,727,504 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 7.87 s im Abschnitt von 0.1.12 | 8.62 s, bei einer Last von 0.85 |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 792,072 Bytes | 792,072 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 33.8 bis 35.7 MiB | 34.0 MiB |
| Residenter Speicher des Servers danach | 33.8 bis 35.7 MiB | 34.0 MiB |

Die ersten Starts der beiden Versionen überlappen. Die vorbereitete Bibliothek ist dieselbe. Die
Binärdatei ist 13.9 Prozent größer, 211,136 Bytes mehr als 0.1.12 wie installiert. Die Dateien der
Seite des Playgrounds und ihres Beispiels, 58,721 Bytes, werden in sie kompiliert; wie sich der
Rest aufteilt, wurde nicht gemessen. Über die 2,000 Vorbereitungen des Benchmarks wuchs der Server
in keiner der beiden Versionen.

### Speicher mit 24 Seiten in 0.1.13

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 15:08, bei einer Last
von 4.3.

| Gemessen nach | 0.1.12, Server | 0.1.13, Server | 0.1.12, Analyseprozess | 0.1.13, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.6 MiB | 27.1 MiB |
| der ersten Vorbereitung aller 24 Seiten | 75.9 MiB | 75.9 MiB | 112.2 MiB | 114.9 MiB |
| der ersten Änderung jeder Seite | 82.0 MiB | 82.0 MiB | 130.5 MiB | 130.3 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 132.8 MiB | 130.5 MiB |

- **Der Server braucht so viel Speicher wie in 0.1.12,** und der Analyseprozess liegt zwischen
  2.3 MiB darunter und 2.7 MiB darüber, mit je einem Lauf, wie zwischen früheren Versionen.

### Der erste Durchgang der Messung von 0.1.13

Der erste Durchgang lief mit allen sieben Phasen von 14:08 bis 15:27, während ein anderes Projekt
der Maschine seine Tests und Builds laufen ließ. Seine Zahlen liegen mit dem Log und den
Wartevorgängen in `research/2026-12-04-playground/measure/first-pass/`, der zweite Durchgang in
`second-pass/`. Die Phasen `pages`, `playground` und `install` oben stammen aus dem ersten
Durchgang: Die Läufe des Playgrounds trafen auf 0.04 bis 1.05 Prozessoren anderer Prozesse, und
der Vergleich von `pages` gilt dem Speicher. Die anderen wurden aus diesen Gründen erneut gemessen:

- **`benchmarks`:** Der dritte Lauf von 0.1.13 begann bei einer Last von 3.3, geriet in einen
  Build des anderen Projekts mit einer Last bis 54 und dauerte 9 Minuten statt 2. `measure.py`
  wiederholte ihn zweimal und behielt den Lauf mit 1.55 Prozessoren anderer Prozesse, in dem die
  erste Anfrage nach einer Änderung des Programms mit 196 Zeilen im Median 121.8 ms dauerte und ein
  gespeicherter Vorgang 1085 ms. Läufe von 0.1.12 trafen auf 0.75 und 1.48 Prozessoren und lagen
  in einzelnen Zeilen auf dieselbe Weise höher.
- **`starts`:** Der erste Start von 0.1.12 mit leerem Cache-Ordner dauerte einmal 150.34 s, bei
  einer Last von 7.4, gegenüber 15.1 bis 18.0 s bei seinen beiden anderen Starts und 14.9 bis
  15.9 s bei 0.1.13, und der Release-Build bei leerem Target-Verzeichnis dauerte 46.26 s bei einer
  Last von 5.2. Das sind Belege der Last, keine Ergebnisse.
- **`interface`:** In allen drei Läufen und auf allen vier Wegen dauerte die erste Anfrage nach
  einer Änderung der kleinen Seite im Median 22.73 bis 33.17 ms, und einmal 97.14 ms über MCP über
  HTTP, mit 0.31 bis 0.94 Prozessoren anderer Prozesse, wo der Abschnitt von 0.1.12 6.70 bis
  11.64 ms hatte; die große Seite dauerte 36.52 bis 39.06 ms, wie zuvor. Nebeneinander im selben
  Ordner, mit `serve --api`, einem `rusterpret mcp` daneben und 2,000 Anfragen vor den Änderungen,
  brauchten beide Programme 7.0 bis 7.6 ms bei einer Last von 5 bis 7, und im zweiten Durchgang
  ergab die Phase 6.8 bis 7.6 ms. Was den ersten Durchgang bei der kleinen Seite langsamer machte,
  wurde nicht gefunden; es ist keine Eigenschaft der Version.
- **`pause`** wurde erneut gemessen, weil sie eine Minute dauert: Ohne Pause ergab sie im ersten
  Durchgang 37.4 ms gegenüber 35.2 ms und im zweiten 35.5 ms gegenüber 37.8 ms.

## 0.1.12

Gemessen am 2026-12-04 zwischen 10:07 und 10:56 auf der unter 0.0.3 beschriebenen Linux-Maschine,
mit derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis
0.1.11, auf einer ausgelasteten Maschine (siehe die Last unten). Was sich auf dem Weg einer Anfrage
geändert hat: Der Server liest die Quelle einer Seite bei jeder Anfrage und jede Datei, die er
ausliefert, von einem offenen Deskriptor des ausgelieferten Ordners aus mit `O_NOFOLLOW`; das ist
ein `openat`, ein `close` und ein `lseek` mehr bei jeder Anfrage einer vorbereiteten Seite (siehe
„Ein offener Ordner mehr pro Anfrage in 0.1.12“). Die Operationen der Schnittstelle durchlaufen ihre
Pfade so, wie es die Aufrufe einer Seite tun, und solange die Schnittstelle eingeschaltet ist, liest
der Compiler die Dateien einer Seite über denselben Gang.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,520,104 Bytes |
| Verglichen mit | `rusterpret` 0.1.11, wie von crates.io installiert, 1,487,272 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ausgelastet. Die Tests, das Fuzzing und Miri von zwei anderen Projekten der Maschine liefen den ganzen Vormittag, auf derselben Platte, und ein Warten auf eine ruhige Maschine von 08:00 bis 10:07 fand keine. Vor jedem Lauf wartete `measure.py` auf einen Load Average der letzten Minute unter 0.9 und gab das Warten aus: Von 19 Wartevorgängen erreichten 9 die Schwelle und 10 nicht, acht nach 60 s und zwei nach 300 s, bei einer Last von 1.80 bis 11.06 an ihrem Ende, wonach es trotzdem maß. Andere Prozesse verbrauchten während der Läufe des Benchmarks gegen 0.1.11 0.34 bis 1.33 Prozessoren und während derer von 0.1.12 0.05 bis 0.61, und während der drei Läufe der Phase `interface` 0.12, 1.67 und 2.08 Prozessoren. Die Phase `install` zählt sie nicht; ihre drei Läufe begannen bei einer Last von 4.75, 4.03 und 2.86 |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `starts`, `pause`, `pages`, `interface` und `install`, auf dem Commit `3f7f65c`,
dessen Code der veröffentlichte Code ist. Die Vergleiche nebeneinander sagen, wie sie gemessen
wurden. Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden,
sofern eine Spalte nichts anderes angibt, außer der Tabelle der einmaligen Einrichtung mit einem
Wert pro Lauf, der Tabelle der Phase `pause` mit 15 Starts pro Zeile, der mit 24 Seiten mit einem
Lauf pro Version und den Vergleichen nebeneinander. Die vorbereiteten Bibliotheken wurden vor jedem
Lauf des Benchmarks aus dem Page Cache verdrängt. Die Phasen `written`, `long` und `endurance`
liefen für 0.1.12 nicht: Die Analyseprozesse lesen die Dateien einer Seite nur dann auf andere
Weise, wenn die Schnittstelle eingeschaltet ist, was diese Phasen nicht nutzen, und die Zahlen der
Phase `endurance` von 0.1.8 stehen für sie. Wegen der Last sind die Zahlen dieses Abschnitts nicht
die einer ruhigen Maschine. Wo die beiden Versionen in derselben Phase abwechselnd liefen, trafen
sie auf dieselbe Art von Last; wo eine Zeile mit dem Abschnitt von 0.1.11 verglichen wird, der auf
einer ruhigen Maschine gemessen wurde, sagt der Text das.

### Eine frische Installation unter Linux in 0.1.12

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout auf `3f7f65c`. Jede
Antwort wurde auf ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren Body geprüft, und
jede Antwort ist eine Zeile einer Rohdatei. Alle drei Läufe trafen auf die oben beschriebene Last,
der erste am stärksten.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.9 s | 0.8 s | 0.8 s |
| Die Toolchain, heruntergeladen und installiert | 50.8 s | 20.5 s | 23.1 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 9.2 s | 8.5 s | 8.5 s |
| Größe des installierten Befehls | 1,524,480 Bytes | 1,524,520 Bytes | 1,524,560 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 41.58 s | 15.12 s | 15.12 s |
| Davon die Vorbereitung der Standardbibliothek | 41.57 s | 15.11 s | 15.11 s |
| Größe des Cache-Ordners danach | 105,752,850 Bytes | 105,752,128 Bytes | 105,752,064 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 113.48 ms | 114.08 ms | 117.44 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.10 bis 31.56 | 34.06 bis 42.06 | 49.49 bis 50.74 | 57.56 bis 64.69 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.277 bis 0.302 | 0.371 bis 0.388 | 0.381 bis 0.458 | 0.554 bis 0.601 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.486 bis 7.358 | 9.258 bis 12.039 | 23.344 bis 24.294 | 26.730 bis 34.536 |
| Das Speichern selbst | 200 | 0.162 bis 45.167 | 30.310 bis 400.027 | 0.193 bis 41.014 | 0.268 bis 276.456 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.774 bis 53.834 | 39.210 bis 410.190 | 23.550 bis 66.202 | 27.200 bis 301.836 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 81.1 bis 92.3 MiB |  |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 156.6 bis 160.8 MiB |  |

Was die Zahlen sagen, gegenüber dem Abschnitt von 0.1.11, der auf einer ruhigen Maschine gemessen
wurde:

- **Die einmalige Einrichtung dauerte im zweiten und im dritten Lauf 44.9 und 47.5 Sekunden,**
  gegenüber 41.8 bis 43.4 Sekunden bei 0.1.11, und im ersten 102.5 Sekunden; dessen Toolchain
  brauchte 50.8 s zum Herunterladen und Installieren und dessen erster Start 41.6 s, bei einer Last
  von 4.75 zu Beginn. Die Standardbibliothek brauchte beim ersten Start in den beiden anderen Läufen
  15.1 s, gegenüber 14.2 bis 14.5 s, und der Build 8.5 bis 9.2 s, gegenüber 7.6 bis 7.9 s. Der
  installierte Befehl hat 1,524,480 bis 1,524,560 Bytes, gegenüber 1,491,808 bis 1,491,880, und der
  Cache-Ordner ist 11,246 bis 12,392 Bytes kleiner, dem wurde nicht nachgegangen.

- **Die erste Anfrage nach dem ersten Start dauert 113 bis 117 ms,** gegenüber 111 bis 116 ms. Nach
  einem späteren Start des Servers dauert sie 30.1 bis 31.6 ms bei der kleinen Seite und 49.5 bis
  50.7 ms bei der Seite mit einem Modul, gegenüber 29.5 bis 30.1 ms und 47.9 bis 49.6 ms.

- **Eine unveränderte Anfrage dauert 0.28 bis 0.30 ms** bei der kleinen Seite, gegenüber 0.28 bis
  0.29 ms, und 0.38 bis 0.46 ms bei der Seite mit einem Modul, gegenüber 0.39 bis 0.51 ms, mit dem
  Client in Python.

- **Die erste Anfrage nach einer Änderung dauert 6.5 bis 7.4 ms** bei der kleinen Seite und 23.3 bis
  24.3 ms bei der Seite mit einem Modul, gezählt ab dem Ende des Speicherns, gegenüber 6.2 bis 6.3
  ms und 22.4 bis 22.7 ms. Das Speichern selbst dauerte im Median in den ersten beiden Läufen 0.16
  bis 0.21 ms und im dritten 41 bis 45 ms; dessen Ursache wurde nicht untersucht.

### Anfragen in 0.1.12

Der Benchmark von `tests/acceptance.rs`, drei Läufe gegen 0.1.11 und drei gegen 0.1.12, abwechselnd.

| Messung | Messwerte pro Lauf | 0.1.11 Median | 0.1.11 p95 | 0.1.12 Median | 0.1.12 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.739 bis 7.209 | 10.148 bis 11.518 | 6.734 bis 7.085 | 7.442 bis 10.777 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.960 bis 35.518 | 47.221 bis 50.534 | 34.982 bis 47.973 | 48.951 bis 56.515 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.144 bis 0.198 | 0.173 bis 0.250 | 0.179 bis 0.206 | 0.220 bis 0.270 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.202 bis 6.622 | 6.904 bis 7.573 | 6.374 bis 6.624 | 7.318 bis 7.831 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.189 bis 8.268 | 9.418 bis 36.969 | 8.037 bis 8.339 | 8.773 bis 11.660 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.326 bis 10.693 | 15.387 bis 46.151 | 10.257 bis 10.410 | 15.108 bis 15.968 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 37.358 bis 40.291 | 50.003 bis 52.240 | 36.686 bis 37.178 | 43.347 bis 50.052 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.592 bis 25.952 | 29.091 bis 38.784 | 25.389 bis 33.583 | 27.894 bis 119.152 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.885 bis 34.569 | 35.351 bis 42.064 | 32.512 bis 34.189 | 34.883 bis 35.064 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.554 bis 0.559 | 0.567 bis 0.573 | 0.530 bis 0.557 | 0.562 bis 0.569 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 518.741 bis 524.226 | 524.431 bis 537.178 | 506.139 bis 525.614 | 524.977 bis 544.513 |

- **Eine Anfrage einer vorbereiteten Seite mit 7 Zeilen dauerte im Median 0.179 bis 0.206 ms,**
  gegenüber 0.144 bis 0.198 ms, und ihre schnellste Anfrage lag in jedem Paar von Läufen 6 bis 16 µs
  über der von 0.1.11, 0.140 bis 0.151 ms gegenüber 0.134 bis 0.135 ms. Der Grund ist ein offener
  Ordner mehr pro Anfrage, siehe unten.

- **Die anderen Zeilen dauern so lange wie in 0.1.11 oder kürzer, innerhalb der Bereiche der
  Läufe,** zum Beispiel 6.37 bis 6.62 ms gegenüber 6.20 bis 6.62 ms nach einer Änderung des
  Programms mit 7 Zeilen, 36.69 bis 37.18 ms gegenüber 37.36 bis 40.29 ms nach einer Änderung des
  Programms mit 196 Zeilen und 32.51 bis 34.19 ms gegenüber 33.89 bis 34.57 ms für `fib(27)`. Zwei
  Zeilen lagen in einzelnen Läufen höher: Die erste Anfrage eines frischen Prozesses dauerte im
  Median in zwei Läufen 34.98 und 36.30 ms und im dritten 47.97 ms, dessen schnellste Anfrage 34.20
  ms dauerte, und die erste Anfrage nach einer Änderung an einem Modul dauerte in einem Lauf 25.39
  ms und in den beiden anderen 30.23 und 33.58 ms, die auf 0.59 und 0.61 Prozessoren anderer
  Prozesse und ein p95 von 49.4 und 119.2 ms trafen, gegenüber 25.59 bis 25.95 ms bei 0.1.11.

| Messung | Messwerte pro Lauf | 0.1.11 Median | 0.1.11 p95 | 0.1.12 Median | 0.1.12 p95 | 0.1.12 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 78.128 bis 78.525 | 134.608 bis 301.749 | 67.220 bis 137.792 | 78.817 bis 226.415 | 100.593 bis 1443.084 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.392 bis 0.426 | 0.539 bis 0.739 | 0.423 bis 0.429 | 0.504 bis 0.732 | 1.022 bis 1.216 |
| Liste, aus der Ablage gelesen | 300 | 0.369 bis 0.396 | 0.397 bis 0.419 | 0.376 bis 0.398 | 0.397 bis 0.660 | 0.709 bis 0.718 |

- **Das Speichern eines Vorgangs, das zweimal auf die Festplatte wartet, dauerte im Median 67.22 bis
  137.79 ms** gegenüber 78.13 bis 78.53 ms, wo 0.1.11 in seinem eigenen Abschnitt, auf einer ruhigen
  Maschine, 67.00 bis 67.02 ms gebraucht hatte. Ein Vorgang, der schon gespeichert ist, dauerte
  0.423 bis 0.429 ms gegenüber 0.392 bis 0.426 ms, und die Liste 0.376 bis 0.398 ms gegenüber 0.369
  bis 0.396 ms.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.11 Median | 0.1.11 niedrigster und höchster Wert | 0.1.12 Median | 0.1.12 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 35.1 | 34.1 bis 1254.5 | 35.9 | 34.5 bis 49.5 |
| 0.2 Sekunden | 27.3 | 25.7 bis 35.0 | 27.2 | 25.9 bis 30.2 |
| 0.5 Sekunden | 26.6 | 25.8 bis 29.2 | 27.5 | 26.4 bis 44.0 |
| 1.0 Sekunden | 27.3 | 25.8 bis 40.8 | 27.6 | 26.6 bis 28.3 |

- **Die erste Anfrage dauert so lange wie in 0.1.11 oder bis zu 0.9 ms länger** im Median: 35.9 ms
  gegenüber 35.1 ms ohne Pause und 27.2 bis 27.6 ms gegenüber 26.6 bis 27.3 ms nach einer.

### Ein offener Ordner mehr pro Anfrage in 0.1.12

0.1.11 las die Quelle einer Seite bei jeder Anfrage über ihren Pfad. 0.1.12 öffnet den
ausgelieferten Ordner über seinen kanonischen Pfad mit `O_PATH` und `O_NOFOLLOW` und dann die Quelle
relativ zu ihm, damit ein Ordner, der in der Zwischenzeit gegen einen Link getauscht wird, nirgendwo
anders hinführt. Gezählt mit `strace` über 100 unveränderte Anfragen von `tests/programs/doubled.rs`
nach 3 Anfragen zum Aufwärmen, mit beiden Versionen mit `cargo install --path` aus ihrem Tag und
Commit gebaut, macht eine Anfrage von 0.1.12 ein `openat`, ein `close` und ein `lseek` mehr als eine
von 0.1.11 und jeden anderen Systemaufruf gleich oft: 2 `openat` gegenüber 1, 3 `close` gegenüber 2
und das `lseek`, das `read_to_string` auf einer offenen Datei macht. Abwechselnd über HTTP mit einem
Client in Python gefragt, in neun Runden von 300 Anfragen bei einer Last von 5.5 bis 9.1, brauchte
das installierte 0.1.11 in den Medianen der Runden 0.269 bis 0.295 ms, der Code von 0.1.11 0.273 bis
0.312 ms und der Code von 0.1.12 0.273 bis 0.306 ms, beide auf dieselbe Weise gebaut: Ein
Unterschied von einigen Mikrosekunden ist kleiner als die Streuung dieses Clients. Der Benchmark mit
seinem Client in Rust zeigt bei den schnellsten Anfragen einen Unterschied von 6 bis 16 µs; wie viel
davon die drei Aufrufe ausmachen, wurde nicht getrennt gemessen. Den Ordner zwischen den Anfragen
offen zu halten, würde sie einsparen, und ist offene Arbeit (`research/2026-12-04-request-reads`).

### Gewöhnliche Seiten in 0.1.12

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.11 | Schritte pro Anfrage, 0.1.12 | 0.1.11 Median | 0.1.12 Median | 0.1.12 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.143 bis 0.192 | 0.177 bis 0.193 | 0.220 bis 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.204 bis 0.247 | 0.229 bis 0.271 | 0.329 bis 0.372 | 0.34 bis 0.36 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.323 bis 0.357 | 0.335 bis 0.349 | 0.399 bis 0.545 | 0.54 bis 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 bis 0.395 | 0.390 bis 0.427 | 0.450 bis 0.692 | 1.26 bis 1.35 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.379 bis 0.389 | 0.372 bis 0.388 | 0.430 bis 0.652 | 1.67 bis 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.461 bis 0.483 | 0.469 bis 0.478 | 0.507 bis 0.740 | 1.87 bis 1.90 |
| `system.rs` | 101 | 39,745 bis 39,852 | 39,775 bis 39,912 | 0.507 bis 0.523 | 0.502 bis 0.529 | 0.536 bis 0.877 | 1.25 bis 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.833 bis 0.851 | 0.842 bis 0.849 | 0.941 bis 0.965 | 4.23 bis 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.052 bis 1.088 | 1.061 bis 1.106 | 1.154 bis 1.793 | 5.22 bis 5.40 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.329 bis 3.381 | 3.428 bis 3.470 | 3.678 bis 4.606 | 24.87 bis 25.96 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.983 bis 9.145 | 9.131 bis 9.168 | 10.470 bis 16.016 | 82.02 bis 85.43 |

- **Zehn der elf Programme antworten so schnell wie in 0.1.11.** Ihre Bereiche überlappen sich, und
  jedes von ihnen führt dieselbe Zahl von Schritten aus wie vorher; `system.rs` startet seine
  `HashMap` in beiden Versionen aus zufälligen Bytes.

- **`math.rs` lag in jedem Lauf höher,** bei denselben Schritten: 3.43 bis 3.47 ms gegenüber 3.33
  bis 3.38 ms. Nebeneinander, in sieben Runden von 200 Anfragen mit einem Client in Python bei einer
  Last von 10.7 bis 11.0, brauchten das installierte 0.1.11, der Code von 0.1.11 und der Code von
  0.1.12, beide mit `cargo install --path` gebaut, in den Medianen der Runden 3.618 bis 3.760, 3.579
  bis 3.760 und 3.568 bis 3.723 ms, ohne eine Reihenfolge, die dem Code folgt, wie bei 0.1.11
  (`research/2026-12-04-request-reads`).

### Derselbe Aufruf auf vier Wegen in 0.1.12

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, von einem Client in Python über vier Wege gefragt. Die Phase misst
nur das neue Programm. Die Zahlen von 0.1.11 sind die aus seinem Abschnitt, auf einer ruhigen
Maschine gemessen.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.298 bis 0.353 | 0.377 bis 0.411 | 0.757 bis 0.898 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.385 bis 0.402 | 0.400 bis 0.462 | 0.654 bis 0.831 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.408 bis 0.428 | 0.426 bis 0.491 | 0.552 bis 0.932 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.091 bis 0.097 | 0.097 bis 0.103 | 0.167 bis 0.200 |
| Browser: GET | `/large` | 196 | 2000 | 0.561 bis 0.589 | 0.626 bis 0.916 | 1.240 bis 2.524 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.591 bis 0.638 | 0.623 bis 1.072 | 1.204 bis 4.480 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.622 bis 0.676 | 0.659 bis 1.329 | 1.188 bis 3.763 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.293 bis 0.315 | 0.560 bis 0.564 | 0.692 bis 0.717 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 7.111 bis 7.904 | 7.808 bis 9.005 | 9.055 bis 50.419 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.408 bis 8.554 | 8.164 bis 154.014 | 59.912 bis 521.879 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.268 bis 11.637 | 8.138 bis 230.837 | 11.242 bis 1014.234 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.698 bis 7.639 | 8.309 bis 9.933 | 33.637 bis 63.889 |
| Browser: speichern und GET | `/large` | 196 | 200 | 37.356 bis 42.906 | 44.248 bis 90.308 | 54.003 bis 358.259 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.709 bis 51.374 | 50.273 bis 232.571 | 54.640 bis 527.526 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 38.018 bis 62.001 | 49.198 bis 250.643 | 52.443 bis 657.871 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 37.391 bis 136.103 | 50.424 bis 240.904 | 113.487 bis 827.357 |

- **Im ersten Lauf, mit 0.12 Prozessoren anderer Prozesse, lag jede Zeile für eine unveränderte
  Seite im Bereich von 0.1.11 oder höchstens 0.006 ms darüber:** 0.353, 0.385 und 0.408 ms für die
  kleine Seite über den Browser, die HTTP-API und MCP über HTTP, gegenüber höchstens 0.349, 0.380
  und 0.404 ms, und 0.622 ms gegenüber 0.616 ms für die große Seite über MCP über HTTP, einige
  Mikrosekunden wie im Benchmark. **Nach einer Änderung lag sie höchstens 0.38 ms darüber,** 37.391
  ms gegenüber höchstens 37.010 ms für die große Seite über MCP über die Standardeingabe.

- **Die beiden anderen Läufe trafen auf 1.67 und 2.08 Prozessoren anderer Prozesse** und lagen
  höher, bis zu 0.676 ms für eine unveränderte Seite und im Median bis zu 136.1 ms nach einer
  Änderung der großen Seite.

### Der erste Start und die Größe in 0.1.12

| Messung | 0.1.11 | 0.1.12 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.07 bis 14.80 s | 14.64 bis 14.78 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,487,272 Bytes wie installiert | 1,520,104 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 7.75 s im Abschnitt von 0.1.11 | 7.87 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 792,072 Bytes | 792,072 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 33.7 bis 35.6 MiB | 33.8 bis 35.7 MiB |
| Residenter Speicher des Servers danach | 33.7 bis 35.6 MiB | 33.8 bis 35.7 MiB |

Die ersten Starts der beiden Versionen überlappen sich; jeder wartete auf eine Last unter 0.9 und
erreichte sie. Die vorbereitete Bibliothek ist dieselbe. Die Binärdatei ist 2.2 Prozent größer,
32,832 Bytes mehr als 0.1.11, wie installiert. 0.1.12 fügt den Gang für die Operationen der
Schnittstelle und für den Compiler hinzu, die gebundenen Lesevorgänge des Servers und die Regel für
eine Datei ohne Endung. Über die 2,000 Vorbereitungen des Benchmarks wuchs der Server in keiner der
beiden Versionen.

### Speicher mit 24 Seiten in 0.1.12

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 10:47, bei einer Last von 8.

| Gemessen nach | 0.1.11, Server | 0.1.12, Server | 0.1.11, Analyseprozess | 0.1.12, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.5 MiB |
| der ersten Vorbereitung aller 24 Seiten | 75.9 MiB | 75.9 MiB | 124.2 MiB | 124.0 MiB |
| der ersten Änderung jeder Seite | 82.0 MiB | 82.0 MiB | 130.5 MiB | 129.2 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 130.6 MiB | 135.4 MiB |

- **Der Server braucht so viel Speicher wie in 0.1.11,** und der Analyseprozess liegt zwischen 1.3
  MiB darunter und 4.8 MiB darüber, mit je einem Lauf; in 0.1.11 lag er auf dieselbe Weise 0.5 bis
  3.9 MiB über 0.1.10.

## 0.1.11

Gemessen am 2026-12-03 zwischen 23:34 und 00:02 des nächsten Tages auf der unter 0.0.3 beschriebenen
Linux-Maschine, mit derselben Toolchain und nach demselben Start der Maschine wie die Messungen von
0.1.1 bis 0.1.10. Was sich auf dem Weg einer Anfrage geändert hat: Jeder Aufruf einer Seite, der einen
Pfad nimmt, durchläuft ihn von einem offenen Deskriptor des ausgelieferten Ordners aus, eine Anfrage
öffnet diesen Deskriptor bei ihrem ersten solchen Aufruf, und der Interpreter beantwortet `chdir`,
`futimens` und `fsetattrlist`. Eine Seite, die keine Funktion für Dateien aufruft, führt denselben
Code aus wie in 0.1.10. Ein erster Start der Messung um 23:26 wurde abgebrochen, weil der Kandidat
noch die Nummer 0.1.10 trug und deshalb seine vorbereitete Bibliothek mit dem älteren Programm
teilte; ein Abbruch, der den messenden Prozess nicht erreichte, ließ diesen sechs Minuten lang neben
dem zweiten Start weiterlaufen. Beide wurden abgebrochen, der Ordner der Ergebnisse wurde geleert,
und alles in diesem Abschnitt stammt aus dem Start um 23:34.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,487,232 Bytes |
| Verglichen mit | `rusterpret` 0.1.10, wie von crates.io installiert, 1,442,272 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. Vor jedem Lauf wartete `measure.py` auf einen Load Average der letzten Minute unter 0.9 und gab das Warten aus: 19 Wartevorgänge, die alle die Schwelle erreichten, der längste nach 60 s. Andere Prozesse verbrauchten während jedes Laufs des Benchmarks 0.04 bis 0.09 Prozessoren. Die Phase `install` zählt sie nicht. Ein anderes Projekt der Maschine hielt seine schwere Arbeit für das Zeitfenster zurück |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `starts`, `pause`, `pages`, `interface` und `install`, auf dem Commit `e5d4f0e`,
dessen Code der veröffentlichte Code ist; der Arbeitsbaum enthielt nur Änderungen an den Dokumenten.
Die Vergleiche nebeneinander sagen, wie sie gemessen wurden. Jede Tabelle nennt den niedrigsten und
den höchsten Wert von drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes angibt, außer
der Tabelle der einmaligen Einrichtung mit einem Wert pro Lauf, der Tabelle der Phase `pause` mit 15
Starts pro Zeile, der mit 24 Seiten mit einem Lauf pro Version und den Vergleichen nebeneinander. Die
vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks aus dem Page Cache verdrängt. Die
Phasen `written`, `long` und `endurance` liefen für 0.1.11 nicht: Die Analyseprozesse haben sich
nicht geändert, und die Zahlen der Phase `endurance` von 0.1.8 stehen für sie.

### Eine frische Installation unter Linux in 0.1.11

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout auf `e5d4f0e`. Jede
Antwort wurde auf ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren Body geprüft, und
jede Antwort ist eine Zeile einer Rohdatei.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.6 s | 0.7 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 20.6 s | 19.0 s | 20.5 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 7.6 s | 7.7 s | 7.9 s |
| Größe des installierten Befehls | 1,491,808 Bytes | 1,491,880 Bytes | 1,491,808 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.50 s | 14.42 s | 14.25 s |
| Davon die Vorbereitung der Standardbibliothek | 14.50 s | 14.42 s | 14.24 s |
| Größe des Cache-Ordners danach | 105,764,168 Bytes | 105,764,096 Bytes | 105,764,456 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 111.41 ms | 115.40 ms | 116.21 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 29.54 bis 30.13 | 31.76 bis 33.06 | 47.93 bis 49.58 | 50.16 bis 67.46 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.280 bis 0.292 | 0.349 bis 0.354 | 0.388 bis 0.506 | 0.483 bis 0.534 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.246 bis 6.345 | 8.579 bis 9.392 | 22.438 bis 22.691 | 23.395 bis 31.691 |
| Das Speichern selbst | 200 | 0.152 bis 0.185 | 459.439 bis 506.471 | 0.081 bis 0.148 | 0.179 bis 0.249 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.403 bis 6.538 | 468.155 bis 517.465 | 22.565 bis 22.858 | 23.580 bis 32.001 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 ms | 7 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.2 MiB | |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 156.5 bis 159.4 MiB | |

Was die Zahlen sagen, gegenüber dem Abschnitt von 0.1.10:

- **Die einmalige Einrichtung dauert auf dieser Maschine 41.8 bis 43.4 Sekunden,** gegenüber 42.2
  bis 42.6 Sekunden bei 0.1.10: 0.6 bis 0.7 s für rustup, 19.0 bis 20.6 s für die Toolchain von
  1.5 GB, was vom Netz abhängt, 7.6 bis 7.9 s für den Build, gegenüber 7.3 bis 7.5 s, und 14.2 bis
  14.5 s für die Standardbibliothek beim ersten Start. Der installierte Befehl hat 1,491,808 bis
  1,491,880 Bytes, gegenüber 1,446,672 bis 1,446,824, und der Cache-Ordner ist 11,097 bis 12,231
  Bytes größer, dem wurde nicht nachgegangen.
- **Die erste Anfrage nach dem ersten Start dauert 111 bis 116 ms,** gegenüber 112 bis 118 ms. Nach
  einem späteren Start des Servers dauert sie 29.5 bis 30.1 ms bei der kleinen Seite und 47.9 bis
  49.6 ms bei der Seite mit einem Modul, gegenüber 29.6 bis 30.3 ms und 47.8 bis 49.1 ms.
- **Eine unveränderte Anfrage dauert 0.28 bis 0.29 ms** bei der kleinen Seite, gegenüber 0.28 ms,
  und 0.39 bis 0.51 ms bei der Seite mit einem Modul, gegenüber 0.38 bis 0.50 ms, mit dem Client in
  Python.
- **Die erste Anfrage nach einer Änderung dauert 6.2 bis 6.3 ms** bei der kleinen Seite und 22.4
  bis 22.7 ms bei der Seite mit einem Modul, gezählt ab dem Ende des Speicherns, gegenüber 6.4 bis
  6.5 ms und 22.4 bis 22.9 ms. Das Speichern selbst dauerte im Median 0.08 bis 0.19 ms, und sein p95
  lag bei der kleinen Seite bei 459 bis 506 ms, auf der Festplatte dieser Maschine, wie bei 0.1.10.

### Anfragen in 0.1.11

Der Benchmark von `tests/acceptance.rs`, drei Läufe gegen 0.1.10 und drei gegen 0.1.11, abwechselnd.

| Messung | Messwerte pro Lauf | 0.1.10 Median | 0.1.10 p95 | 0.1.11 Median | 0.1.11 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.813 bis 7.016 | 7.727 bis 10.241 | 6.955 bis 7.148 | 8.153 bis 10.149 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 35.422 bis 35.751 | 51.149 bis 53.446 | 35.092 bis 35.971 | 50.187 bis 52.572 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.174 bis 0.194 | 0.233 bis 0.257 | 0.144 bis 0.165 | 0.181 bis 0.223 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.441 bis 6.659 | 7.567 bis 9.787 | 6.388 bis 6.506 | 7.433 bis 8.066 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.260 bis 8.370 | 10.478 bis 12.398 | 8.091 bis 8.170 | 10.952 bis 11.779 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.149 bis 10.582 | 15.641 bis 16.663 | 10.275 bis 10.316 | 14.278 bis 16.299 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.412 bis 37.202 | 42.812 bis 47.380 | 36.304 bis 36.663 | 43.179 bis 43.964 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.303 bis 25.844 | 26.812 bis 33.023 | 25.265 bis 25.507 | 27.747 bis 28.831 |
| Anfrage `fib(27)`, interpretiert | 30 | 32.361 bis 33.369 | 34.425 bis 45.572 | 33.471 bis 33.782 | 34.959 bis 36.104 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.602 bis 0.624 | 0.610 bis 0.631 | 0.608 bis 0.650 | 0.617 bis 0.661 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 497.417 bis 514.858 | 520.192 bis 544.723 | 499.488 bis 517.631 | 530.534 bis 546.586 |

- **Die Anfragen dieser Tabelle dauern so lange wie in 0.1.10 oder kürzer, außer `fib(27)`.** Eine
  Anfrage einer vorbereiteten Seite mit 7 Zeilen dauerte im Median 0.144 bis 0.165 ms gegenüber
  0.174 bis 0.194 ms, und die erste Anfrage nach einer Änderung des Programms mit 59 Zeilen 8.09 bis
  8.17 ms gegenüber 8.26 bis 8.37 ms. Die Bereiche der Mediane überlappen sich in jeder anderen
  Zeile, zum Beispiel 6.39 bis 6.51 ms gegenüber 6.44 bis 6.66 ms nach einer Änderung des Programms
  mit 7 Zeilen, 36.30 bis 36.66 ms gegenüber 36.41 bis 37.20 ms nach einer Änderung des Programms
  mit 196 Zeilen und 499.5 bis 517.6 ms gegenüber 497.4 bis 514.9 ms am Schrittlimit.
- **`fib(27)` lag in jedem Lauf höher,** 33.47 bis 33.78 ms gegenüber 32.36 bis 33.37 ms, 1.2 bis
  3.4 Prozent, niedrigster gegen niedrigsten und höchster gegen höchsten Wert. Nebeneinander, in zwei
  Serien von sieben Runden, lieferte jedes Programm dieselbe Seite auf einem eigenen Port aus,
  abwechselnd: 0.1.10, wie von crates.io installiert, und der Code von 0.1.10 und der Code von
  0.1.11, je mit `cargo install --path` aus einem Checkout gebaut, in beiden Serien; in der zweiten
  Serie außerdem der Code von 0.1.10 und der Code von 0.1.11, je aus einem gepackten Crate gebaut,
  wie crates.io es baut, und in der ersten der Release-Build des Checkouts, der gemessen wurde, mit
  32.35 ms. Die Mediane der Runden lagen beim installierten
  0.1.10 bei 31.55 und 31.38 ms, in der ersten und der zweiten Serie, und damit war es schneller als
  jeder Build seines eigenen Codes, der hier gemacht wurde: 32.26 und 33.34 ms aus dem Checkout und
  32.69 ms aus dem gepackten Crate. Der Code von 0.1.11 brauchte 32.43 und 32.34 ms aus dem Checkout
  und 32.58 ms aus dem gepackten Crate. Auf dieselbe Weise gebaut, ist 0.1.11 so schnell wie 0.1.10;
  der Unterschied folgt dem Build, wie die offenen Arbeiten es für zwei Builds eines Interpreters
  beschreiben (`research/2026-12-04-side-by-side`).

| Messung | Messwerte pro Lauf | 0.1.10 Median | 0.1.10 p95 | 0.1.11 Median | 0.1.11 p95 | 0.1.11 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 67.016 bis 67.326 | 100.594 bis 129.209 | 66.996 bis 67.020 | 68.313 bis 100.326 | 111.753 bis 156.160 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.477 bis 0.507 | 0.841 bis 0.910 | 0.415 bis 0.420 | 0.553 bis 0.768 | 1.151 bis 1.274 |
| Liste, aus der Ablage gelesen | 300 | 0.385 bis 0.413 | 0.436 bis 0.469 | 0.388 bis 0.390 | 0.458 bis 0.666 | 0.716 bis 0.728 |

- **Speichern dauert so lange wie in 0.1.10, und bei einem Vorgang, der schon gespeichert ist,
  kürzer:** 67.00 bis 67.02 ms gegenüber 67.02 bis 67.33 ms für einen neuen Vorgang, 0.415 bis
  0.420 ms gegenüber 0.477 bis 0.507 ms für einen Vorgang, der schon gespeichert ist, und 0.388 bis
  0.390 ms gegenüber 0.385 bis 0.413 ms für die Liste.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.10 Median | 0.1.10 niedrigster und höchster Wert | 0.1.11 Median | 0.1.11 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 35.7 | 33.6 bis 1229.5 | 35.3 | 33.8 bis 49.2 |
| 0.2 Sekunden | 27.3 | 25.0 bis 40.1 | 27.1 | 25.4 bis 41.8 |
| 0.5 Sekunden | 26.8 | 26.3 bis 41.4 | 26.9 | 26.1 bis 42.4 |
| 1.0 Sekunden | 27.2 | 26.4 bis 40.0 | 27.2 | 26.4 bis 29.2 |

- **Die erste Anfrage dauert nach jeder Pause so lange wie in 0.1.10:** 35.3 ms gegenüber 35.7 ms im
  Median ohne Pause und 26.9 bis 27.2 ms gegenüber 26.8 bis 27.3 ms nach einer.

### Gewöhnliche Seiten in 0.1.11

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.10 | Schritte pro Anfrage, 0.1.11 | 0.1.10 Median | 0.1.11 Median | 0.1.11 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.167 bis 0.210 | 0.144 bis 0.192 | 0.164 bis 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.215 bis 0.254 | 0.225 bis 0.265 | 0.329 bis 0.368 | 0.33 bis 0.34 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.332 bis 0.337 | 0.334 bis 0.372 | 0.385 bis 0.536 | 0.49 bis 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.382 bis 0.428 | 0.392 bis 0.395 | 0.467 bis 0.651 | 1.30 bis 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.375 bis 0.413 | 0.386 bis 0.420 | 0.571 bis 0.640 | 1.66 bis 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 bis 0.461 | 0.465 bis 0.531 | 0.506 bis 0.745 | 1.88 bis 1.89 |
| `system.rs` | 101 | 39,745 bis 39,863 | 39,745 bis 39,940 | 0.509 bis 0.539 | 0.503 bis 0.540 | 0.573 bis 0.604 | 1.24 bis 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 bis 0.874 | 0.842 bis 0.885 | 0.942 bis 1.026 | 4.30 bis 4.60 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.051 bis 1.095 | 1.073 bis 1.161 | 1.241 bis 1.302 | 5.39 bis 5.54 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.326 bis 3.349 | 3.406 bis 3.463 | 4.076 bis 4.617 | 24.56 bis 26.42 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.798 bis 9.088 | 9.004 bis 9.131 | 10.201 bis 10.552 | 76.63 bis 84.95 |

- **Neun der elf Programme antworten so schnell wie in 0.1.10.** Ihre Bereiche überlappen sich, und
  jedes von ihnen führt dieselbe Zahl von Schritten aus wie zuvor; `system.rs` beginnt seine
  `HashMap` in beiden Versionen mit Zufallsbytes.
- **`numbers.rs` und `math.rs` lagen in jedem Lauf höher,** bei denselben Schritten: 0.465 bis
  0.531 ms gegenüber 0.454 bis 0.461 ms und 3.41 bis 3.46 ms gegenüber 3.33 bis 3.35 ms.
  Nebeneinander, wie bei `fib(27)`, dauerte `math.rs` 3.32 bis 3.50 ms mit dem installierten 0.1.10,
  3.585 bis 3.635 ms mit dem Code von 0.1.10 aus einem gepackten Crate und 3.578 bis 3.619 ms mit dem
  Code von 0.1.11, auf dieselbe Weise gebaut. Aus dem Checkout gebaut, lag 0.1.11 im Median der
  Runden 2.2 Prozent über 0.1.10, 3.600 gegenüber 3.522 ms. `integers.rs` dauerte mit allen fünf
  Programmen 9.05 bis 9.96 ms und `numbers.rs` 0.570 bis 0.761 ms, ohne eine Reihenfolge, die dem
  Code folgt.

### Derselbe Aufruf auf vier Wegen in 0.1.11

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python. Die Phase
misst nur das neue Programm. Die Zahlen von 0.1.10 sind die aus seinem Abschnitt.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.289 bis 0.349 | 0.357 bis 0.373 | 0.695 bis 0.884 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.319 bis 0.380 | 0.347 bis 0.398 | 0.561 bis 0.626 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.343 bis 0.404 | 0.420 bis 0.446 | 0.581 bis 0.640 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.088 bis 0.110 | 0.102 bis 0.180 | 0.142 bis 0.251 |
| Browser: GET | `/large` | 196 | 2000 | 0.555 bis 0.628 | 0.589 bis 0.722 | 1.083 bis 1.226 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.587 bis 0.699 | 0.612 bis 0.731 | 1.164 bis 1.209 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.615 bis 0.616 | 0.642 bis 0.647 | 1.217 bis 1.283 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.274 bis 0.299 | 0.552 bis 0.590 | 0.649 bis 0.685 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 7.041 bis 7.089 | 7.558 bis 7.928 | 10.224 bis 13.347 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.235 bis 7.515 | 7.908 bis 8.445 | 10.995 bis 30.355 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.414 bis 7.491 | 7.867 bis 8.527 | 11.268 bis 26.066 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.770 bis 6.845 | 7.733 bis 10.141 | 14.822 bis 71.092 |
| Browser: speichern und GET | `/large` | 196 | 200 | 36.902 bis 37.650 | 47.308 bis 47.772 | 55.716 bis 62.164 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.378 bis 37.854 | 45.135 bis 50.819 | 51.743 bis 59.869 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.665 bis 37.893 | 48.092 bis 50.864 | 53.788 bis 151.778 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.501 bis 37.010 | 42.773 bis 44.259 | 48.228 bis 63.559 |

- **Jeder Weg dauert so lange wie im Abschnitt von 0.1.10,** in allen sechzehn Zeilen überlappen
  sich die Bereiche der Mediane. Der erste der drei Läufe lag bei der großen Seite über den Browser
  und die HTTP-API höher, 0.628 und 0.699 ms gegenüber 0.552 bis 0.555 und 0.584 bis 0.588 ms; die
  beiden anderen Läufe brauchten 0.555 bis 0.556 und 0.587 bis 0.588 ms.

### Der erste Start und die Größe in 0.1.11

| Messung | 0.1.10 | 0.1.11 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.40 bis 14.56 s | 14.34 bis 14.70 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,442,272 Bytes wie installiert | 1,487,232 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 7.21 s im Abschnitt von 0.1.10 | 7.75 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 792,072 Bytes | 792,072 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 33.8 bis 35.7 MiB | 33.8 bis 35.8 MiB |
| Residenter Speicher des Servers danach | 33.8 bis 35.7 MiB | 33.8 bis 35.8 MiB |

Die ersten Starts der beiden Versionen überlappen sich. Die vorbereitete Bibliothek ist dieselbe. Die
Binärdatei ist 3.1 Prozent größer, 44,960 Bytes mehr als 0.1.10 wie installiert. 0.1.11 fügt den
Gang durch einen Pfad, die Regeln des jeweiligen Systems für einen Schrägstrich am Ende und drei
Aufrufe hinzu. Über die 2,000 Vorbereitungen des Benchmarks wuchs der Server in keiner der beiden
Versionen.

### Speicher mit 24 Seiten in 0.1.11

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 23:54.

| Gemessen nach | 0.1.10, Server | 0.1.11, Server | 0.1.10, Analyseprozess | 0.1.11, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| der ersten Vorbereitung aller 24 Seiten | 75.9 MiB | 75.9 MiB | 123.1 MiB | 124.8 MiB |
| der ersten Änderung jeder Seite | 82.0 MiB | 82.0 MiB | 129.2 MiB | 131.2 MiB |
| der zweiten Änderung jeder Seite | 82.3 MiB | 82.3 MiB | 130.7 MiB | 134.6 MiB |

- **Der Server belegt so viel Speicher wie in 0.1.10,** und der Analyseprozess liegt 0.5 bis 3.9 MiB
  darüber, mit je einem Lauf; sein Code hat sich nicht geändert, und in 0.1.10 lag er auf dieselbe
  Weise 0.2 bis 4.3 MiB unter 0.1.9.

## 0.1.10

Gemessen am 2026-12-03 zwischen 20:33 und 21:05 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.9.
Was sich auf dem Weg einer Anfrage geändert hat: Eine Funktion der Bibliothek, deren
`#[track_caller]` nur für Miri existiert, bekommt nicht mehr die Stelle ihres Aufrufers, die Analyse
liest die Zeile eines solchen Attributs aus dem Quelltext der Toolchain, ein Schreibvorgang auf die
Standardfehlerausgabe wird mit den beiden Hinweisen des Panic-Hooks abgeglichen, und ein Ordner wird
über `/.vol` aufgelistet, wo `/proc` fehlt. Eine erste Messung des Kandidaten `38ea394` um 15:47
zeigte jede Anfrage einer vorbereiteten Seite langsamer als in 0.1.9; die Ursache wurde gefunden und
korrigiert, und keine Zahl dieser Messung wird als eine von 0.1.10 angeführt (siehe „Eine
vorbereitete Seite, die bei jeder Anfrage die Bibliothek las“ im [Changelog](CHANGELOG.md)). Eine
zweite Messung, die von `664db9f` um 19:44, lief teilweise auf einer ausgelasteten Maschine und wird
ebenfalls nicht angeführt.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,442,416 Bytes |
| Verglichen mit | `rusterpret` 0.1.9, wie von crates.io installiert, 1,422,912 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. Vor jedem Lauf wartete `measure.py` auf einen Load Average der letzten Minute unter 0.9 und gab das Warten aus: 19 Wartevorgänge, die alle die Schwelle erreichten, der längste nach 175 s. Andere Prozesse verbrauchten während jedes Laufs des Benchmarks 0.04 bis 0.08 Prozessoren. Die Phase `install` zählt sie nicht. Ein anderes Projekt der Maschine hielt seine schwere Arbeit für das Zeitfenster zurück |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface`, `pages` und `install`, auf dem Commit `58ec278`,
dessen Code der veröffentlichte Code ist, außer den Vergleichen nebeneinander, die sagen, wie sie
gemessen wurden. Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in
Millisekunden, sofern eine Spalte nichts anderes angibt, außer der Tabelle der einmaligen Einrichtung
mit einem Wert pro Lauf, der Tabelle der Phase `pause` mit 15 Starts pro Zeile, der mit 24 Seiten
mit einem Lauf pro Version und den Vergleichen nebeneinander. Die vorbereiteten Bibliotheken wurden
vor jedem Lauf des Benchmarks aus dem Page Cache verdrängt. Die Phasen `written`, `long` und
`endurance` liefen für 0.1.10 nicht: Die Analyseprozesse haben sich nicht auf eine Weise geändert,
die Speicher behält, und die Zahlen der Phase `endurance` von 0.1.8 stehen für sie.

### Eine frische Installation unter Linux in 0.1.10

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout auf `58ec278`. Jede
Antwort wurde auf ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren Body geprüft, und
jede Antwort ist eine Zeile einer Rohdatei.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.7 s | 0.7 s | 0.9 s |
| Die Toolchain, heruntergeladen und installiert | 19.8 s | 20.1 s | 19.3 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 7.3 s | 7.3 s | 7.5 s |
| Größe des installierten Befehls | 1,446,824 Bytes | 1,446,752 Bytes | 1,446,672 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.41 s | 14.52 s | 14.48 s |
| Davon die Vorbereitung der Standardbibliothek | 14.41 s | 14.51 s | 14.47 s |
| Größe des Cache-Ordners danach | 105,752,416 Bytes | 105,752,225 Bytes | 105,752,999 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 112.12 ms | 117.88 ms | 113.58 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 29.63 bis 30.33 | 31.03 bis 35.49 | 47.82 bis 49.06 | 50.38 bis 50.73 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.277 bis 0.281 | 0.355 bis 0.372 | 0.382 bis 0.504 | 0.485 bis 0.543 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.381 bis 6.510 | 9.541 bis 9.943 | 22.358 bis 22.874 | 23.610 bis 26.861 |
| Das Speichern selbst | 200 | 0.168 bis 0.184 | 518.539 bis 580.035 | 0.080 bis 0.103 | 0.199 bis 0.249 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.596 bis 6.778 | 526.273 bis 591.186 | 22.476 bis 23.005 | 23.762 bis 30.038 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 bis 6 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 91.2 bis 92.2 MiB | |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 151.8 bis 159.9 MiB | |

Was die Zahlen sagen, gegenüber dem Abschnitt von 0.1.9, früher am selben Tag gemessen:

- **Die einmalige Einrichtung dauert auf dieser Maschine 42 bis 43 Sekunden,** gegenüber 42 bis 45
  Sekunden bei 0.1.9: 0.7 bis 0.9 s für rustup, 19.3 bis 20.1 s für die Toolchain von 1.5 GB, was
  vom Netz abhängt, 7.3 bis 7.5 s für den Build und 14.4 bis 14.5 s für die Standardbibliothek beim
  ersten Start.
- **Die erste Anfrage nach dem ersten Start dauert 112 bis 118 ms,** gegenüber 106 bis 114 ms. Nach
  einem späteren Start des Servers dauert sie 29.6 bis 30.3 ms bei der kleinen Seite und 47.8 bis
  49.1 ms bei der Seite mit einem Modul, gegenüber 30.0 bis 30.4 ms und 47.3 bis 48.4 ms.
- **Eine unveränderte Anfrage dauert 0.28 ms** bei der kleinen Seite, wie in 0.1.9, und 0.38 bis
  0.50 ms bei der Seite mit einem Modul, gegenüber 0.50 bis 0.51 ms, mit dem Client in Python.
- **Die erste Anfrage nach einer Änderung dauert 6.4 bis 6.5 ms** bei der kleinen Seite und 22.4
  bis 22.9 ms bei der Seite mit einem Modul, gezählt ab dem Ende des Speicherns, gegenüber 6.2 bis
  6.4 ms und 22.2 bis 22.4 ms. Das Speichern selbst dauerte im Median 0.08 bis 0.18 ms, und sein p95
  lag bei der kleinen Seite bei 519 bis 580 ms, auf der Festplatte dieser Maschine.

### Anfragen in 0.1.10

| Messung | Messwerte pro Lauf | 0.1.9 Median | 0.1.9 p95 | 0.1.10 Median | 0.1.10 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.960 bis 7.213 | 7.852 bis 10.219 | 6.800 bis 7.063 | 9.275 bis 11.147 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 35.529 bis 37.348 | 52.228 bis 53.038 | 35.333 bis 36.837 | 49.262 bis 52.554 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.142 bis 0.209 | 0.172 bis 0.259 | 0.162 bis 0.193 | 0.217 bis 0.233 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.437 bis 6.446 | 7.921 bis 9.300 | 6.357 bis 6.569 | 7.310 bis 9.037 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.065 bis 8.241 | 9.232 bis 11.698 | 8.035 bis 8.326 | 9.562 bis 10.991 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.257 bis 10.353 | 13.813 bis 15.121 | 10.293 bis 10.367 | 11.446 bis 13.330 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.374 bis 36.770 | 43.304 bis 45.542 | 36.543 bis 37.051 | 44.031 bis 44.913 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.252 bis 25.509 | 27.313 bis 33.047 | 25.327 bis 25.588 | 26.751 bis 31.748 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.312 bis 33.483 | 34.510 bis 35.196 | 33.777 bis 34.277 | 35.416 bis 35.482 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.579 bis 0.606 | 0.589 bis 0.611 | 0.570 bis 0.609 | 0.578 bis 0.615 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 509.183 bis 532.577 | 539.932 bis 562.619 | 521.000 bis 523.128 | 527.237 bis 555.438 |

- **Jede Anfrage dieser Tabelle dauert so lange wie in 0.1.9, außer `fib(27)`.** Die Bereiche der
  Mediane überlappen sich in jeder anderen Zeile, zum Beispiel 6.36 bis 6.57 ms gegenüber 6.44 bis
  6.45 ms nach einer Änderung des Programms mit 7 Zeilen, 36.54 bis 37.05 ms gegenüber 36.37 bis
  36.77 ms nach einer Änderung des Programms mit 196 Zeilen und 521.0 bis 523.1 ms gegenüber 509.2
  bis 532.6 ms am Schrittlimit.
- **`fib(27)` lag in jedem Lauf höher,** 33.78 bis 34.28 ms gegenüber 33.31 bis 33.48 ms, 1.4 bis
  2.4 Prozent, niedrigster gegen niedrigsten und höchster gegen höchsten Wert. Nebeneinander, mit dem
  Code von 0.1.9, als 0.1.10 gebaut, und drei Commits von 0.1.10, auf dieselbe Weise gebaut, dauerte
  `fib(27)` 31.7 bis 32.9 ms mit dem Code von 0.1.9, 31.8 bis 32.6 ms mit `eebaa8f`, der jede
  Änderung von 0.1.10 an der Schleife des Interpreters enthält, 32.4 bis 33.4 ms mit dem Commit davor
  und 32.2 bis 32.9 ms mit dem Code der Veröffentlichung, der sich von `eebaa8f` nur in der
  Übersetzung unterscheidet (`fib-side-by-side.txt` in `research/2026-12-03-library-sources`). Der
  Unterschied wandert von Build zu Build und nicht mit dem Code, wie die offenen Arbeiten es für zwei
  Builds eines Interpreters beschreiben.

| Messung | Messwerte pro Lauf | 0.1.9 Median | 0.1.9 p95 | 0.1.10 Median | 0.1.10 p95 | 0.1.10 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 66.938 bis 67.314 | 78.388 bis 112.121 | 66.851 bis 67.054 | 68.163 bis 78.895 | 90.052 bis 145.831 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.486 bis 0.515 | 0.593 bis 0.851 | 0.478 bis 0.515 | 0.628 bis 0.944 | 1.341 bis 1.457 |
| Liste, aus der Ablage gelesen | 300 | 0.391 bis 0.430 | 0.440 bis 0.469 | 0.387 bis 0.396 | 0.404 bis 0.680 | 0.707 bis 0.742 |

- **Speichern dauert so lange wie in 0.1.9,** im selben Zeitfenster: 66.9 bis 67.1 ms gegenüber 66.9
  bis 67.3 ms für einen neuen Vorgang, 0.48 bis 0.52 ms gegenüber 0.49 bis 0.52 ms für einen
  Vorgang, der schon gespeichert ist, und 0.39 bis 0.40 ms gegenüber 0.39 bis 0.43 ms für die Liste.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.9 Median | 0.1.9 niedrigster und höchster Wert | 0.1.10 Median | 0.1.10 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 37.2 | 33.4 bis 1133.8 | 35.5 | 34.0 bis 50.7 |
| 0.2 Sekunden | 26.8 | 26.0 bis 41.9 | 26.7 | 26.3 bis 36.6 |
| 0.5 Sekunden | 27.0 | 26.0 bis 28.2 | 26.9 | 25.8 bis 42.6 |
| 1.0 Sekunden | 27.1 | 26.2 bis 43.6 | 26.9 | 25.5 bis 39.1 |

- **Die erste Anfrage dauert nach jeder Pause so lange wie in 0.1.9 oder kürzer:** 35.5 ms gegenüber
  37.2 ms im Median ohne Pause und 26.7 bis 26.9 ms gegenüber 26.8 bis 27.1 ms nach einer.

### Gewöhnliche Seiten in 0.1.10

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.9 | Schritte pro Anfrage, 0.1.10 | 0.1.9 Median | 0.1.10 Median | 0.1.10 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.162 bis 0.195 | 0.144 bis 0.187 | 0.164 bis 0.242 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.224 bis 0.264 | 0.222 bis 0.254 | 0.273 bis 0.333 | 0.34 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.333 bis 0.353 | 0.331 bis 0.346 | 0.546 bis 0.556 | 0.50 bis 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.384 bis 0.427 | 0.391 bis 0.434 | 0.472 bis 0.489 | 1.30 bis 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 bis 0.376 | 0.378 bis 0.428 | 0.613 bis 0.645 | 1.62 bis 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 bis 0.487 | 0.474 bis 0.513 | 0.544 bis 0.566 | 1.79 bis 1.94 |
| `system.rs` | 101 | 39,664 bis 39,775 | 39,862 bis 39,925 | 0.486 bis 0.497 | 0.503 bis 0.553 | 0.571 bis 0.580 | 1.24 bis 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 bis 0.870 | 0.867 bis 0.870 | 1.002 bis 1.049 | 4.30 bis 4.65 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.054 bis 1.104 | 1.066 bis 1.098 | 1.217 bis 1.255 | 5.19 bis 5.59 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.357 bis 3.376 | 3.390 bis 3.441 | 4.384 bis 4.641 | 24.92 bis 27.13 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.926 bis 8.957 | 8.992 bis 9.092 | 10.290 bis 10.469 | 82.66 bis 87.55 |

- **Sieben der elf Programme antworten so schnell wie in 0.1.9.** Ihre Bereiche überlappen sich, und
  jedes von ihnen führt dieselbe Zahl von Schritten aus wie zuvor.
- **`shapes.rs`, `math.rs` und `integers.rs` lagen in jedem Lauf höher,** bei denselben Schritten:
  0.378 bis 0.428 ms gegenüber 0.370 bis 0.376 ms, 3.39 bis 3.44 ms gegenüber 3.36 bis 3.38 ms und
  8.99 bis 9.09 ms gegenüber 8.93 bis 8.96 ms. Bei `math.rs` und `integers.rs` sind das 0.7 bis 1.9
  Prozent, gerechnet wie bei `fib(27)`, dieselbe Richtung wie bei `fib(27)` und innerhalb des dort
  beschriebenen Unterschieds zwischen zwei Builds; `shapes.rs` lag in zwei Läufen 0.002 bis 0.008 ms
  höher und in einem 0.058 ms.
- **`system.rs` lag in jedem Lauf höher,** 0.503 bis 0.553 ms gegenüber 0.486 bis 0.497 ms. Seine
  `HashMap` geht in beiden Versionen von Zufallsbytes aus, und in jedem Lauf von 0.1.10 führte es 87
  bis 261 Schritte mehr aus als in den Läufen von 0.1.9.
- **Der Kandidat `38ea394` brauchte bei neun dieser Programme 0.18 bis 0.69 ms länger,** und die
  Ursache ist korrigiert. Nebeneinander, die Seite `numbers.rs` mit 35,693 Schritten:

| Programm | Median einer Runde, niedrigster Wert | Median einer Runde, höchster Wert |
| --- | ---: | ---: |
| `99000d0`, der Code von 0.1.9 | 0.568 | 0.718 |
| `6ee3bd3`, die Korrektur der Stelle einer Panic | 1.019 | 1.087 |
| `662a14a`, ein späterer Kandidat | 0.958 | 1.150 |
| `fa1d51d`, die erste Korrektur, nach dem Ort einer Datei | 0.555 | 0.736 |
| `9a3a1d5`, die Korrektur nach der Herkunft | 0.573 | 0.791 |

Jedes Programm lieferte die Seite auf einem eigenen Port aus und wurde pro Runde 300-mal abwechselnd
angefragt, fünf bis sieben Runden, nach 20 Anfragen zum Aufwärmen, auf einer Maschine, auf der andere
Projekte einen Load Average von 11 bis 17 hielten. `strace` zeigte den Grund: Jede Anfrage von
`6ee3bd3` öffnete 13 Quellen der Bibliothek mit 1,057,755 Bytes, und jede Anfrage der Korrekturen
öffnete keine (`research/2026-12-03-library-sources`).

### Derselbe Aufruf auf vier Wegen in 0.1.10

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python. Die Phase
misst nur das neue Programm. Die Zahlen von 0.1.9 sind die aus seinem Abschnitt, früher am selben
Tag gemessen.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.296 bis 0.350 | 0.375 bis 0.388 | 0.864 bis 1.029 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.379 bis 0.381 | 0.395 bis 0.398 | 0.570 bis 0.620 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.402 bis 0.404 | 0.417 bis 0.421 | 0.551 bis 0.569 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.088 bis 0.104 | 0.111 bis 0.181 | 0.170 bis 0.252 |
| Browser: GET | `/large` | 196 | 2000 | 0.552 bis 0.555 | 0.578 bis 0.603 | 1.139 bis 1.211 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.584 bis 0.588 | 0.613 bis 0.614 | 1.264 bis 1.326 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.613 bis 0.616 | 0.635 bis 0.644 | 1.164 bis 1.383 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.291 bis 0.300 | 0.305 bis 0.658 | 0.651 bis 0.749 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 7.050 bis 7.103 | 8.122 bis 8.545 | 10.003 bis 37.061 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.474 bis 7.529 | 8.094 bis 8.615 | 11.118 bis 42.154 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.472 bis 7.555 | 8.032 bis 8.728 | 10.941 bis 32.499 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.761 bis 6.789 | 7.785 bis 8.512 | 10.451 bis 60.013 |
| Browser: speichern und GET | `/large` | 196 | 200 | 37.182 bis 37.552 | 43.677 bis 45.712 | 50.127 bis 57.470 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.424 bis 37.761 | 43.896 bis 50.685 | 53.050 bis 298.873 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.461 bis 37.904 | 45.366 bis 48.624 | 52.483 bis 97.615 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.989 bis 37.061 | 42.944 bis 44.471 | 51.136 bis 149.608 |

- **Eine unveränderte Seite dauert auf jedem Weg bis auf einen so lange wie im Abschnitt von
  0.1.9.** Die Mediane überlappen sich in sieben der acht Zeilen, zum Beispiel 0.552 bis 0.555 ms
  gegenüber 0.555 bis 0.626 ms, wie ein Browser die große Seite anfragt. Die HTTP-API brauchte bei
  der kleinen Seite 0.379 bis 0.381 ms gegenüber 0.307 bis 0.325 ms, wieder den Wert des Abschnitts
  von 0.1.8.
- **Nach einer Änderung liegen vier der acht Zeilen höher,** um 0.2 bis 0.6 ms zwischen den Mitten
  ihrer Bereiche: die kleine Seite im Browser, 7.05 bis 7.10 ms gegenüber 6.78 bis 6.90 ms, und mit
  der HTTP-API, und die große Seite mit der HTTP-API, 37.42 bis 37.76 ms gegenüber 36.67 bis
  37.32 ms, und mit MCP über die Standardeingabe. Der Abschnitt von 0.1.9 wurde acht Stunden
  früher gemessen. Der Benchmark, der beide Versionen abwechselnd ausführt, findet die erste Anfrage
  nach einer Änderung des Programms mit 7 Zeilen und des Programms mit 196 Zeilen so schnell wie in
  0.1.9.

### Der erste Start und die Größe in 0.1.10

| Messung | 0.1.9 | 0.1.10 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.13 bis 14.83 s | 14.51 bis 14.76 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,422,912 Bytes wie installiert | 1,442,416 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 7.34 s im Abschnitt von 0.1.9 | 7.21 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 787,551 Bytes | 792,072 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 33.9 bis 34.0 MiB | 33.8 bis 35.7 MiB |
| Residenter Speicher des Servers danach | 33.9 bis 34.0 MiB | 33.8 bis 35.7 MiB |

Die ersten Starts der beiden Versionen überlappen sich. Die vorbereitete Bibliothek ist dieselbe. Die
Binärdatei ist 1.4 Prozent größer, 19,504 Bytes mehr als 0.1.9 wie installiert. Die Datei der
übersetzten Bibliotheksfunktionen ist 4,521 Bytes größer: Sie behält die Antwort der Prüfung von
`track_caller` für jede Funktion der Bibliothek, die sie enthält. Über die 2,000 Vorbereitungen des
Benchmarks wuchs der Server in keiner der beiden Versionen.

### Speicher mit 24 Seiten in 0.1.10

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 21:00.

| Gemessen nach | 0.1.9, Server | 0.1.10, Server | 0.1.9, Analyseprozess | 0.1.10, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.7 MiB | 26.5 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 75.9 MiB | 124.9 MiB | 120.6 MiB |
| der ersten Änderung jeder Seite | 82.4 MiB | 82.0 MiB | 132.9 MiB | 130.3 MiB |
| der zweiten Änderung jeder Seite | 82.7 MiB | 82.3 MiB | 135.0 MiB | 134.1 MiB |

- **Der Server belegt so viel Speicher wie in 0.1.9, höchstens 0.4 MiB weniger,** und der
  Analyseprozess liegt 0.2 bis 4.3 MiB darunter, mit je einem Lauf.

## 0.1.9

Gemessen am 2026-12-03 zwischen 12:32 und 13:01 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.8.
Was sich auf dem Weg einer Anfrage geändert hat: Der Interpreter beantwortet mehr Aufrufe der
C-Bibliothek für Dateien, die Dateien einer Anfrage wissen, welche Deskriptoren sich eine Sperre
teilen und welche Auflistungen offen sind, und ein Warten auf eine Sperre versucht es mit Pausen
erneut. Die Vorbereitung und die Analyseprozesse haben sich nicht geändert. Eine erste Messung des
Kandidaten `703bb68` am Mittag zeigte den Interpreter langsamer als 0.1.8; die Ursache wurde
gefunden und korrigiert, und keine Zahl dieser Messung wird als eine von 0.1.9 angeführt (siehe
„Eine Instruktion, die das Layout eines Fehlers langsamer machte“).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,424,224 Bytes |
| Verglichen mit | `rusterpret` 0.1.8, wie von crates.io installiert, 1,366,816 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. Vor jedem Lauf wartete `measure.py` auf einen Load Average der letzten Minute unter 0.9 und gab das Warten aus: 19 Wartevorgänge, die alle die Schwelle erreichten, der längste nach 55 s. Andere Prozesse verbrauchten während jedes Laufs, der sie zählt, 0.03 bis 0.17 Prozessoren, 0.17 in einem Lauf von 0.1.8 und höchstens 0.05 in jedem anderen, deshalb wurde kein Lauf wiederholt. Die Phase `install` zählt sie nicht. Ein anderes Projekt der Maschine hatte zugesagt, seine schwere Arbeit für das Zeitfenster zurückzuhalten |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface`, `pages` und `install`, auf dem Commit `1e71aea`,
dessen Code bis auf eine Prüfung, die nur beim Kompilieren des Programms läuft, der veröffentlichte
Code ist, außer den Vergleichen nebeneinander, die sagen, wie sie gemessen wurden. Jede Tabelle
nennt den niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden, sofern eine Spalte
nichts anderes angibt, außer der Tabelle der einmaligen Einrichtung mit einem Wert pro Lauf, der
Tabelle der Phase `pause` mit 15 Starts pro Zeile, der mit 24 Seiten mit einem Lauf pro Version und
den Vergleichen nebeneinander. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks
aus dem Page Cache verdrängt. Die Phasen `written`, `long` und `endurance` liefen für 0.1.9 nicht:
Die Vorbereitung und die Analyseprozesse haben sich nicht geändert, und die Zahlen der Phase
`endurance` von 0.1.8 stehen für sie. Die Phasen `written` und `long` liefen auch für 0.1.8 nicht.

### Eine frische Installation unter Linux in 0.1.9

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout auf `1e71aea`. Jede
Antwort wurde auf ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren Body geprüft, und
jede Antwort ist eine Zeile einer Rohdatei.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.7 s | 0.7 s | 0.6 s |
| Die Toolchain, heruntergeladen und installiert | 22.3 s | 20.8 s | 19.7 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 7.2 s | 7.3 s | 7.4 s |
| Größe des installierten Befehls | 1,428,488 Bytes | 1,428,448 Bytes | 1,428,496 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.42 s | 14.54 s | 14.47 s |
| Davon die Vorbereitung der Standardbibliothek | 14.41 s | 14.54 s | 14.46 s |
| Größe des Cache-Ordners danach | 105,752,958 Bytes | 105,752,708 Bytes | 105,752,446 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 105.98 ms | 114.45 ms | 112.17 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 30.04 bis 30.37 | 31.90 bis 36.16 | 47.31 bis 48.42 | 48.94 bis 51.93 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.280 bis 0.292 | 0.350 bis 0.371 | 0.496 bis 0.506 | 0.527 bis 0.537 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.217 bis 6.377 | 9.406 bis 10.720 | 22.180 bis 22.419 | 23.364 bis 23.857 |
| Das Speichern selbst | 200 | 0.156 bis 0.165 | 433.291 bis 570.521 | 0.079 bis 0.145 | 0.172 bis 0.193 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.414 bis 6.566 | 441.128 bis 579.393 | 22.297 bis 22.570 | 23.587 bis 24.018 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.2 bis 92.3 MiB | |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 158.2 bis 162.5 MiB | |

Was die Zahlen sagen, gegenüber dem Abschnitt von 0.1.8, zwei Tage zuvor gemessen:

- **Die einmalige Einrichtung dauert auf dieser Maschine 42 bis 45 Sekunden,** gegenüber 39 bis 43
  Sekunden bei 0.1.8: 0.6 bis 0.7 s für rustup, 19.7 bis 22.3 s für die Toolchain von 1.5 GB, was
  vom Netz abhängt, 7.2 bis 7.4 s für den Build und 14.4 bis 14.5 s für die Standardbibliothek beim
  ersten Start.
- **Die erste Anfrage nach dem ersten Start dauert 106 bis 114 ms,** gegenüber 109 bis 123 ms. Nach
  einem späteren Start des Servers dauert sie 30.0 bis 30.4 ms bei der kleinen Seite und 47.3 bis
  48.4 ms bei der Seite mit einem Modul, gegenüber 29.3 bis 30.1 ms und 47.1 bis 47.5 ms.
- **Eine unveränderte Anfrage dauert 0.28 bis 0.29 ms** bei der kleinen Seite, wie in 0.1.8, und
  0.50 bis 0.51 ms bei der Seite mit einem Modul, gegenüber 0.39 bis 0.51 ms, mit dem Client in
  Python.
- **Die erste Anfrage nach einer Änderung dauert 6.2 bis 6.4 ms** bei der kleinen Seite und 22.2
  bis 22.4 ms bei der Seite mit einem Modul, gezählt ab dem Ende des Speicherns, gegenüber 5.9 bis
  6.3 ms und 22.2 bis 22.6 ms. Das Speichern selbst dauerte im Median 0.08 bis 0.17 ms, und sein p95
  lag bei der kleinen Seite bei 433 bis 571 ms, auf der Festplatte dieser Maschine.

### Anfragen in 0.1.9

| Messung | Messwerte pro Lauf | 0.1.8 Median | 0.1.8 p95 | 0.1.9 Median | 0.1.9 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.733 bis 6.820 | 7.171 bis 9.823 | 6.720 bis 7.008 | 7.478 bis 10.813 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.731 bis 35.226 | 45.202 bis 51.365 | 34.977 bis 35.375 | 37.480 bis 52.312 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.144 bis 0.199 | 0.177 bis 0.224 | 0.168 bis 0.193 | 0.217 bis 0.232 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.492 bis 6.614 | 7.810 bis 14.587 | 6.403 bis 6.520 | 7.413 bis 8.813 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.126 bis 8.218 | 9.123 bis 10.585 | 8.110 bis 8.163 | 10.133 bis 11.314 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.288 bis 10.417 | 11.717 bis 25.147 | 10.116 bis 10.334 | 15.307 bis 15.434 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.450 bis 36.778 | 43.663 bis 46.761 | 36.222 bis 36.738 | 42.871 bis 43.634 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.140 bis 25.334 | 27.044 bis 28.458 | 25.154 bis 25.351 | 26.744 bis 27.524 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.276 bis 33.848 | 34.539 bis 36.025 | 33.329 bis 33.600 | 34.284 bis 35.168 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.605 bis 0.661 | 0.608 bis 0.668 | 0.563 bis 0.625 | 0.577 bis 0.634 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 517.379 bis 520.444 | 527.925 bis 548.396 | 513.697 bis 521.112 | 523.942 bis 537.269 |

- **Jede Anfrage dieser Tabelle dauert so lange wie in 0.1.8.** Die Bereiche der Mediane überlappen
  sich in jeder Zeile, zum Beispiel 6.40 bis 6.52 ms gegenüber 6.49 bis 6.61 ms nach einer Änderung
  des Programms mit 7 Zeilen, 33.33 bis 33.60 ms gegenüber 33.28 bis 33.85 ms bei `fib(27)` und
  513.7 bis 521.1 ms gegenüber 517.4 bis 520.4 ms am Schrittlimit. Der Benchmark meldete 190.1 bis
  191.8 Millionen Schritte pro Sekunde für 0.1.9 und 188.6 bis 192.0 Millionen für 0.1.8.

| Messung | Messwerte pro Lauf | 0.1.8 Median | 0.1.8 p95 | 0.1.9 Median | 0.1.9 p95 | 0.1.9 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 78.003 bis 78.123 | 78.977 bis 88.991 | 77.318 bis 78.038 | 78.912 bis 79.062 | 100.631 bis 133.786 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.472 bis 0.509 | 0.667 bis 0.907 | 0.476 bis 0.501 | 0.863 bis 0.902 | 1.122 bis 1.317 |
| Liste, aus der Ablage gelesen | 300 | 0.388 bis 0.408 | 0.406 bis 0.450 | 0.391 bis 0.408 | 0.417 bis 0.482 | 0.720 bis 0.767 |

- **Speichern dauert so lange wie in 0.1.8,** im selben Zeitfenster. Das Speichern eines Vorgangs
  dauerte am 2026-12-03 in beiden Versionen 77 bis 78 ms, wo der Abschnitt von 0.1.8 zwei Tage zuvor
  56 bis 67 ms hatte: Die Zeit ist die von `sync_all` auf der Festplatte dieser Maschine.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.8 Median | 0.1.8 niedrigster und höchster Wert | 0.1.9 Median | 0.1.9 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 40.9 | 33.9 bis 1109.5 | 35.9 | 33.8 bis 52.1 |
| 0.2 Sekunden | 26.6 | 25.3 bis 38.1 | 26.6 | 24.9 bis 42.3 |
| 0.5 Sekunden | 27.4 | 26.0 bis 42.8 | 27.2 | 25.8 bis 41.3 |
| 1.0 Sekunden | 27.0 | 26.4 bis 36.6 | 27.2 | 26.2 bis 27.8 |

### Gewöhnliche Seiten in 0.1.9

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.8 | Schritte pro Anfrage, 0.1.9 | 0.1.8 Median | 0.1.9 Median | 0.1.9 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.164 bis 0.198 | 0.161 bis 0.166 | 0.189 bis 0.227 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.217 bis 0.231 | 0.222 bis 0.228 | 0.330 bis 0.336 | 0.31 bis 0.36 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.312 bis 0.343 | 0.317 bis 0.358 | 0.365 bis 0.539 | 0.49 bis 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.376 bis 0.384 | 0.380 bis 0.386 | 0.460 bis 0.624 | 1.27 bis 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 bis 0.377 | 0.375 bis 0.421 | 0.455 bis 0.631 | 1.58 bis 1.68 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 bis 0.462 | 0.462 bis 0.472 | 0.511 bis 0.663 | 1.78 bis 1.90 |
| `system.rs` | 101 | 39,664 bis 39,925 | 39,755 bis 39,937 | 0.484 bis 0.525 | 0.485 bis 0.531 | 0.553 bis 0.575 | 1.23 bis 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.817 bis 0.840 | 0.824 bis 0.864 | 0.966 bis 1.012 | 4.41 bis 4.59 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.036 bis 1.051 | 1.062 bis 1.105 | 1.178 bis 1.234 | 5.37 bis 5.66 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.235 bis 3.362 | 3.316 bis 3.433 | 3.992 bis 4.609 | 25.63 bis 26.47 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.719 bis 9.211 | 8.723 bis 9.092 | 10.052 bis 10.360 | 74.86 bis 86.94 |

- **Zehn der elf Programme antworten so schnell wie in 0.1.8.** Ihre Bereiche überlappen sich, und
  jedes von ihnen führt dieselbe Zahl von Schritten aus wie zuvor, außer `system.rs`, dessen
  `HashMap` in beiden Versionen von Zufallsbytes ausgeht.
- **`collections.rs` lag in jedem Lauf höher,** 1.062 bis 1.105 ms gegenüber 1.036 bis 1.051 ms,
  bei denselben Schritten. Nebeneinander brauchten die beiden Versionen dieselbe Zeit:
  `research/2026-12-03-fault/page.py` lieferte die Seite mit 0.1.8 und 0.1.9 auf drei Ports aus,
  0.1.8 zweimal, und fragte jeden 300-mal pro Runde abwechselnd an, sieben Runden, bei einem Load
  Average von etwa 1. Die Mediane der Runden lagen bei 1.17 bis 1.35 ms und 1.25 bis 1.32 ms für die
  beiden Server von 0.1.8 und bei 1.16 bis 1.32 ms für 0.1.9 (`collections-1.txt` dort).

### Eine Instruktion, die das Layout eines Fehlers langsamer machte

Die erste Messung, die des Kandidaten `703bb68` am Mittag, fand `fib(27)` bei 35.0 bis 35.5 ms
gegenüber 33.3 bis 34.3 ms bei 0.1.8 und das Schrittlimit bei 539 bis 545 ms gegenüber 508 bis
525 ms, in jedem Lauf. `research/2026-12-03-fault/fib.py` lieferte dann `fib(27)` mit sechs
Programmen nebeneinander auf sechs Ports aus und fragte jedes 40-mal pro Runde abwechselnd an,
sieben Runden, nach 20 Anfragen zum Aufwärmen, bei einem Load Average von 0.4 bis 1.1 (`fib-1.txt`
dort). Die Mediane der Runden, in ms:

| Programm | Niedrigster Wert | Höchster Wert |
| --- | ---: | ---: |
| 0.1.8, wie von crates.io installiert | 31.476 | 32.044 |
| 0.1.8, mit `cargo install --path` aus seinem Quelltext gebaut | 31.435 | 32.303 |
| `703bb68`, auf dieselbe Weise gebaut | 35.179 | 35.410 |
| `703bb68` mit `#[inline(never)]` an der Funktion, die Aufrufe des Systems beantwortet | 35.102 | 35.485 |
| `703bb68` mit `Fault::Waited(String)` statt `Fault::Waited(String, u64)` | 31.438 | 31.840 |
| `1e71aea`, der Release-Build des Checkouts | 31.528 | 32.172 |

`Fault` ist der Fehler, den jede Instruktion des Interpreters zurückgeben kann, und jede Instruktion
prüft, ob sie einen bekommen hat. Mit der Variante `Waited(String, u64)` behielt der Typ seine Größe
von 32 Bytes, aber der Compiler speicherte die Art des Fehlers in einer Nische eines Felds von 8
Bytes statt in einem eigenen Tag von 4 Bytes: `research/2026-12-03-fault/layout.rs` zeigt das `i32`
der Variante `Exit` bei Byte 8 mit zwei Feldern und bei Byte 4 mit einem (`layout.txt` dort). Mit
einem Feld ist die Instruktion so schnell wie in 0.1.8. `Fault::LAID_OUT` sichert dieses Layout
jetzt, wenn das Programm kompiliert wird.

### Derselbe Aufruf auf vier Wegen in 0.1.9

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python. Die Phase
misst nur das neue Programm. Die Zahlen von 0.1.8 sind die aus seinem Abschnitt, zwei Tage zuvor
gemessen.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.281 bis 0.389 | 0.387 bis 0.418 | 0.856 bis 0.896 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.307 bis 0.325 | 0.334 bis 0.438 | 0.514 bis 0.539 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.339 bis 0.405 | 0.376 bis 0.454 | 0.550 bis 0.602 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.087 bis 0.110 | 0.095 bis 0.187 | 0.146 bis 0.274 |
| Browser: GET | `/large` | 196 | 2000 | 0.555 bis 0.626 | 0.584 bis 0.656 | 0.992 bis 1.707 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.586 bis 0.670 | 0.613 bis 0.718 | 1.107 bis 1.391 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.611 bis 0.645 | 0.643 bis 0.731 | 1.111 bis 2.648 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.285 bis 0.296 | 0.296 bis 0.485 | 0.383 bis 0.571 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 6.779 bis 6.904 | 7.240 bis 8.821 | 14.269 bis 73.160 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.242 bis 7.386 | 7.830 bis 8.030 | 10.976 bis 56.541 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.187 bis 7.499 | 7.582 bis 8.356 | 9.359 bis 28.877 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.725 bis 6.761 | 7.705 bis 9.628 | 13.150 bis 38.608 |
| Browser: speichern und GET | `/large` | 196 | 200 | 36.832 bis 37.496 | 43.643 bis 45.363 | 51.184 bis 54.019 |
| HTTP-API: write und run | `/large` | 196 | 200 | 36.674 bis 37.315 | 44.156 bis 44.984 | 51.456 bis 56.933 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.289 bis 37.640 | 45.228 bis 49.579 | 51.434 bis 52.103 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.668 bis 36.741 | 42.043 bis 43.184 | 45.564 bis 55.410 |

- **Jeder Weg dauert so lange wie im Abschnitt von 0.1.8 oder kürzer.** Die Mediane überlappen sich
  in 14 der 16 Zeilen, zum Beispiel 0.087 bis 0.110 ms gegenüber 0.102 bis 0.107 ms mit MCP über die
  Standardeingabe bei der kleinen Seite und 36.83 bis 37.50 ms gegenüber 36.90 bis 37.36 ms, wie ein
  Browser die große Seite nach einer Änderung anfragt. Zwei Zeilen liegen niedriger: die HTTP-API
  bei der kleinen unveränderten Seite, 0.307 bis 0.325 ms gegenüber 0.379 bis 0.380 ms, und der
  Browser bei der kleinen Seite nach einer Änderung, 6.78 bis 6.90 ms gegenüber 6.98 bis 7.02 ms.

### Der erste Start und die Größe in 0.1.9

| Messung | 0.1.8 | 0.1.9 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.10 bis 14.60 s | 13.98 bis 14.73 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,366,728 Bytes im Checkout, 1,366,816 Bytes wie installiert | 1,424,224 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 6.62 bis 13.08 s im Abschnitt von 0.1.8 | 7.34 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 787,551 Bytes | 787,551 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 33.8 bis 33.9 MiB | 33.9 bis 35.7 MiB |
| Residenter Speicher des Servers danach | 33.8 bis 33.9 MiB | 33.9 bis 35.7 MiB |

Die ersten Starts der beiden Versionen überlappen sich, in den Paaren 0.06 s länger, 0.30 s kürzer
und 0.13 s länger. Die vorbereitete Bibliothek ist dieselbe. Die Binärdatei ist 4.2 Prozent größer,
57,496 Bytes mehr als der Build von 0.1.8 in seinem Checkout. Der endgültige Code fügt
`Fault::LAID_OUT` hinzu, eine Prüfung, die läuft, wenn das Programm kompiliert wird, und sein Build
hat 1,424,248 Bytes, 24 mehr. Über die 2,000 Vorbereitungen des Benchmarks wuchs der Server in
keiner der beiden Versionen.

### Speicher mit 24 Seiten in 0.1.9

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 12:55.

| Gemessen nach | 0.1.8, Server | 0.1.9, Server | 0.1.8, Analyseprozess | 0.1.9, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.9 MiB | 26.1 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 112.8 MiB | 123.9 MiB |
| der ersten Änderung jeder Seite | 82.4 MiB | 82.4 MiB | 127.5 MiB | 132.6 MiB |
| der zweiten Änderung jeder Seite | 82.7 MiB | 82.7 MiB | 128.9 MiB | 133.2 MiB |

- **Der Server belegt genau so viel Speicher wie in 0.1.8.** Der Analyseprozess, der sich nicht
  geändert hat, liegt 0.8 MiB darunter und bis zu 11.1 MiB darüber, mit je einem Lauf; im Abschnitt
  von 0.1.8 hatte dasselbe Programm in den letzten drei Zeilen 116.9, 134.4 und 135.2 MiB.

## 0.1.8

Gemessen am 2026-12-01 zwischen 23:01 und 23:58 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.7.
Was sich auf dem Weg einer Anfrage geändert hat: Der Server vergleicht eine Adresse mit dem
kanonischen Pfad der Datei, die er gefunden hat, und fragt außerhalb von macOS nach dem Namen jedes
Teils mit vertauschten Groß- und Kleinbuchstaben; eine Anfrage über einen Link oder in einer anderen
Schreibweise liest die Ordner auf ihrem Weg. Und die Dateien einer Anfrage kennen die Adresse und das
Log des Servers, um zu melden, wenn eine Anfrage auf eine Sperre wartet. Der Interpreter, die
Vorbereitung und die Analyseprozesse haben sich nicht geändert.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,366,728 Bytes |
| Verglichen mit | `rusterpret` 0.1.7, wie von crates.io installiert, 1,359,928 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. Vor jedem Lauf wartete `measure.py` auf einen Load Average der letzten Minute unter 0.9 und gab das Warten aus: 22 Wartevorgänge, die alle die Schwelle erreichten, der längste nach 105 s. Andere Prozesse verbrauchten während jedes Laufs, der sie zählt, 0.03 bis 0.06 Prozessoren, deshalb wurde kein Lauf wiederholt. Die Phase `install` zählt sie nicht; ihre Läufe begannen bei einem Load Average von 0.87 bis 0.89. Ein anderes Projekt der Maschine hielt seine eigene Arbeit für dieses Zeitfenster zurück |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface`, `endurance`, `pages` und `install`, auf dem Commit
`39cb19e`, dessen Code der veröffentlichte Code ist, außer dem Vergleich unter „Die Schreibweise
einer Adresse, nebeneinander“, der sagt, wie er gemessen wurde. Jede Tabelle nennt den niedrigsten
und den höchsten Wert von drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes angibt,
außer der Tabelle der einmaligen Einrichtung mit einem Wert pro Lauf, der Tabelle der Phase `pause`
mit 15 Starts pro Zeile, der mit 24 Seiten mit einem Lauf pro Version und den Vergleichen
nebeneinander. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks und von
`endurance` aus dem Page Cache verdrängt. Die Phasen `written` und `long` liefen für 0.1.8 nicht.

### Eine frische Installation unter Linux in 0.1.8

Die Phase `install`, drei Läufe, wie unter 0.1.7 beschrieben, aus dem Checkout auf `39cb19e`. Jede
Antwort wurde auf ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren Body geprüft, und
jede Antwort ist eine Zeile einer Rohdatei.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.6 s | 0.6 s | 0.6 s |
| Die Toolchain, heruntergeladen und installiert | 21.5 s | 17.7 s | 20.2 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 6.8 s | 6.6 s | 6.8 s |
| Größe des installierten Befehls | 1,371,008 Bytes | 1,370,992 Bytes | 1,371,064 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.36 s | 14.46 s | 14.29 s |
| Davon die Vorbereitung der Standardbibliothek | 14.35 s | 14.45 s | 14.29 s |
| Größe des Cache-Ordners danach | 105,749,054 Bytes | 105,748,803 Bytes | 105,749,222 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 122.66 ms | 109.12 ms | 111.34 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 29.30 bis 30.12 | 31.44 bis 41.79 | 47.05 bis 47.54 | 50.78 bis 54.33 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.282 bis 0.291 | 0.350 bis 0.383 | 0.387 bis 0.505 | 0.466 bis 0.541 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 5.903 bis 6.338 | 7.136 bis 10.132 | 22.206 bis 22.633 | 23.379 bis 30.779 |
| Das Speichern selbst | 200 | 0.075 bis 0.176 | 0.138 bis 488.434 | 0.081 bis 0.165 | 0.183 bis 201.361 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.012 bis 6.560 | 7.554 bis 499.004 | 22.312 bis 22.839 | 23.594 bis 224.896 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.1 bis 92.2 MiB | |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 156.4 bis 161.7 MiB | |

Was die Zahlen sagen:

- **Die einmalige Einrichtung dauert auf dieser Maschine 39 bis 43 Sekunden,** gegenüber 41 bis 44
  Sekunden bei 0.1.7: 0.6 s für rustup, 18 bis 22 s für die Toolchain von 1.5 GB, was vom Netz
  abhängt, 6.6 bis 6.8 s für den Build und 14.3 bis 14.5 s für die Standardbibliothek beim ersten
  Start.
- **Die erste Anfrage nach dem ersten Start dauert 109 bis 123 ms,** gegenüber 106 bis 111 ms bei
  0.1.7. Nach einem späteren Start des Servers dauert sie 29.3 bis 30.1 ms bei der kleinen Seite und
  47.1 bis 47.5 ms bei der Seite mit einem Modul, gegenüber 29.3 bis 29.7 ms und 46.9 bis 47.2 ms.
- **Eine unveränderte Anfrage dauert 0.28 bis 0.29 ms** bei der kleinen Seite und 0.39 bis 0.51 ms
  bei der Seite mit einem Modul, mit dem Client in Python, wie in 0.1.7.
- **Die erste Anfrage nach einer Änderung dauert 5.9 bis 6.3 ms** bei der kleinen Seite und 22.2
  bis 22.6 ms bei der Seite mit einem Modul, gezählt ab dem Ende des Speicherns, mit einem p95 von
  höchstens 10.1 ms und 30.8 ms, wie in 0.1.7. Das Speichern selbst dauerte im Median 0.08 bis
  0.18 ms. 131 der 1,200 Speichervorgänge dauerten länger als 10 ms, der längste 1,131 ms, auf der
  Festplatte dieser Maschine, wie in 0.1.7.

### Anfragen in 0.1.8

| Messung | Messwerte pro Lauf | 0.1.7 Median | 0.1.7 p95 | 0.1.8 Median | 0.1.8 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.706 bis 6.938 | 7.486 bis 10.865 | 6.733 bis 6.852 | 8.451 bis 11.044 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.917 bis 35.418 | 48.471 bis 51.261 | 34.633 bis 35.809 | 50.753 bis 55.708 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.144 bis 0.209 | 0.189 bis 0.247 | 0.149 bis 0.199 | 0.191 bis 0.241 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.353 bis 6.434 | 7.455 bis 8.378 | 6.381 bis 6.568 | 7.809 bis 8.655 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.028 bis 8.234 | 8.968 bis 11.307 | 8.004 bis 8.263 | 8.951 bis 10.003 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.066 bis 10.480 | 11.876 bis 14.833 | 10.124 bis 10.283 | 11.685 bis 16.026 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.286 bis 36.561 | 42.338 bis 44.365 | 36.212 bis 36.876 | 44.562 bis 45.465 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 24.836 bis 25.427 | 26.618 bis 32.474 | 25.135 bis 25.191 | 26.426 bis 34.182 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.840 bis 34.278 | 35.483 bis 37.331 | 33.279 bis 34.172 | 34.670 bis 42.667 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.555 bis 0.606 | 0.567 bis 0.614 | 0.576 bis 0.634 | 0.590 bis 0.662 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 511.731 bis 525.237 | 524.219 bis 537.549 | 511.148 bis 514.921 | 526.856 bis 536.564 |

Was die Zahlen sagen:

- **Jede Anfrage dieser Tabelle dauert so lange wie in 0.1.7.** Die Bereiche der Mediane überlappen
  sich in jeder Zeile, zum Beispiel 6.38 bis 6.57 ms gegenüber 6.35 bis 6.43 ms nach einer Änderung
  des Programms mit 7 Zeilen, 36.21 bis 36.88 ms gegenüber 36.29 bis 36.56 ms bei 196 Zeilen und
  0.149 bis 0.199 ms gegenüber 0.144 bis 0.209 ms auf einer wiederverwendeten Version. Der Benchmark
  meldete 187.1 bis 190.8 Millionen Schritte pro Sekunde für 0.1.8 und 186.4 bis 191.9 Millionen
  für 0.1.7.

| Messung | Messwerte pro Lauf | 0.1.7 Median | 0.1.7 p95 | 0.1.8 Median | 0.1.8 p95 | 0.1.8 höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 56.482 bis 66.943 | 67.926 bis 68.369 | 56.027 bis 66.803 | 68.303 bis 78.378 | 100.439 bis 235.154 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.489 bis 0.512 | 0.596 bis 0.858 | 0.500 bis 0.539 | 0.848 bis 0.941 | 1.199 bis 1.228 |
| Liste, aus der Ablage gelesen | 300 | 0.384 bis 0.404 | 0.442 bis 0.473 | 0.407 bis 0.436 | 0.452 bis 0.623 | 0.490 bis 0.766 |

- **Eine Zeile der Ablage lag in jedem Lauf höher:** die Liste, aus der Ablage gelesen, 0.407 bis
  0.436 ms gegenüber 0.384 bis 0.404 ms. Nebeneinander antwortete dieselbe Seite in beiden Versionen
  in derselben Zeit (siehe „Die Schreibweise einer Adresse, nebeneinander“). Das Speichern eines
  Vorgangs und ein Vorgang, der schon gespeichert ist, überlappen sich.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.7 Median | 0.1.7 niedrigster und höchster Wert | 0.1.8 Median | 0.1.8 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 36.4 | 33.4 bis 1037.6 | 34.3 | 33.3 bis 50.8 |
| 0.2 Sekunden | 27.1 | 26.0 bis 36.7 | 27.0 | 25.2 bis 42.8 |
| 0.5 Sekunden | 27.1 | 25.3 bis 28.4 | 27.3 | 26.0 bis 42.2 |
| 1.0 Sekunden | 26.9 | 25.3 bis 42.2 | 26.6 | 25.4 bis 43.9 |

### Gewöhnliche Seiten in 0.1.8

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.7 | Schritte pro Anfrage, 0.1.8 | 0.1.7 Median | 0.1.8 Median | 0.1.8 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.141 bis 0.163 | 0.142 bis 0.180 | 0.164 bis 0.215 | 0.03 bis 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.225 bis 0.231 | 0.221 bis 0.229 | 0.248 bis 0.335 | 0.34 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.322 bis 0.332 | 0.310 bis 0.357 | 0.359 bis 0.554 | 0.49 bis 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 bis 0.387 | 0.366 bis 0.387 | 0.446 bis 0.628 | 1.29 bis 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 bis 0.381 | 0.371 bis 0.373 | 0.421 bis 0.617 | 1.67 bis 1.73 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.466 bis 0.469 | 0.463 bis 0.469 | 0.505 bis 0.532 | 1.82 bis 1.95 |
| `system.rs` | 101 | 39,743 bis 39,915 | 39,775 bis 39,848 | 0.499 bis 0.505 | 0.490 bis 0.530 | 0.531 bis 0.565 | 1.27 bis 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.849 bis 0.857 | 0.823 bis 0.864 | 0.904 bis 0.996 | 4.36 bis 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.069 bis 1.114 | 1.047 bis 1.086 | 1.075 bis 1.235 | 5.32 bis 5.64 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.405 bis 3.455 | 3.309 bis 3.335 | 3.695 bis 4.621 | 24.90 bis 26.75 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.996 bis 9.123 | 8.711 bis 8.862 | 9.784 bis 9.989 | 79.37 bis 82.53 |

- **Neun der elf Programme antworten so schnell wie in 0.1.7.** Ihre Bereiche überlappen sich, und
  jedes von ihnen führt dieselbe Zahl von Schritten aus wie zuvor, außer `system.rs`, dessen
  `HashMap` in beiden Versionen von Zufallsbytes ausgeht.
- **Zwei Programme sind in jedem Lauf schneller,** verglichen an den Grenzen der Bereiche: `math.rs`
  um 2.1 bis 4.2 Prozent und `integers.rs` um 1.5 bis 4.5 Prozent, bei denselben Schritten. 0.1.8
  hat keine der Instruktionen geändert, die sie ausführen; die offenen Arbeiten halten fest, dass
  zwei Builds eines Interpreters um einige Prozent voneinander abweichen.

### Die Schreibweise einer Adresse, nebeneinander

Was die Prüfung der Schreibweise kostet, wurde mit einem eigenen Programm gemessen,
`research/2026-12-01-spelling/cost.py`: 0.1.7 und 0.1.8 lieferten denselben Ordner nebeneinander
aus, auf zwei Ports, und ein Client in Python fragte jede Adresse der Tabelle 2,000-mal pro Programm
an, abwechselnd, jedes Mal über eine neue Verbindung, nach 50 Anfragen zum Aufwärmen. Der Ordner
enthält eine Seite, eine Datei, einen Link auf die Datei, eine Seite drei Ordner tief, eine Seite in
einem Ordner mit 1,000 Dateien, einen Link auf diesen Ordner und die Liste des Beispiels zum
Speichern. Zwei Läufe, um 23:58, direkt nach der Messung, bei einem Load Average von 1.63 und 1.23
vor ihnen. Ein erster Lauf um 18:25 hatte keine Liste des Beispiels zum Speichern und wird nicht
gezählt. Die Rohausgabe aller drei, eine Zeile pro Anfrage, ist bei den Ergebnissen der Messung
aufbewahrt.

| Adresse | Was sie erreicht | 0.1.7 Median, zwei Läufe | 0.1.8 Median, zwei Läufe | 0.1.7 p95 | 0.1.8 p95 |
| --- | --- | ---: | ---: | ---: | ---: |
| `/` | eine Seite, `index.rs` | 0.230 und 0.251 | 0.226 und 0.253 | 0.282 und 0.290 | 0.279 und 0.286 |
| `/style.css` | eine Datei | 0.205 und 0.230 | 0.205 und 0.232 | 0.251 | 0.250 und 0.254 |
| `/linked.css` | ein Link auf diese Datei | 0.208 und 0.231 | 0.221 und 0.246 | 0.246 und 0.253 | 0.267 und 0.273 |
| `/deep/er/still/page` | eine Seite drei Ordner tief | 0.262 und 0.283 | 0.268 und 0.293 | 0.303 und 0.306 | 0.315 |
| `/big/page` | eine Seite in einem Ordner mit 1,000 Dateien | 0.249 und 0.266 | 0.250 und 0.272 | 0.289 und 0.292 | 0.293 und 0.297 |
| `/via/page` | dieselbe Seite über einen Link auf diesen Ordner | 0.256 und 0.273 | 0.583 und 0.595 | 0.298 | 0.625 und 0.637 |
| `/vorgaenge` | die Liste des Beispiels zum Speichern | 0.375 und 0.388 | 0.370 und 0.389 | 0.418 und 0.423 | 0.420 und 0.428 |

- **Eine Seite oder eine Datei kostet höchstens 0.010 ms mehr,** in manchen Läufen weniger: Die
  Mediane liegen zwischen 0.005 ms unter und 0.010 ms über denen von 0.1.7, am meisten bei der Seite
  drei Ordner tief, für deren Ordner jeweils nach dem Namen in der anderen Schreibweise gefragt wird.
- **Eine Datei über einen Link dauert 0.013 bis 0.014 ms länger,** weil der kanonische Pfad von der
  Adresse abweicht und der Server den Ordner des Links liest.
- **Eine Seite über einen Link auf einen Ordner mit 1,000 Dateien dauert 0.32 bis 0.33 ms länger,**
  weil dieser Ordner auf dem Weg gelesen wird. Eine Seite im selben Ordner, ohne den Link angefragt,
  kostet so viel wie zuvor.
- **Die Liste des Beispiels zum Speichern dauert so lange wie in 0.1.7,** 0.370 und 0.389 ms
  gegenüber 0.375 und 0.388 ms. Der Unterschied im Benchmark kommt von den Läufen, nicht von der
  Version.

### Derselbe Aufruf auf vier Wegen in 0.1.8

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python. Die Phase
misst nur das neue Programm. Die Zahlen von 0.1.7 sind die aus seinem Abschnitt, am selben Tag um
15:41 gemessen.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.280 bis 0.348 | 0.351 bis 0.379 | 0.758 bis 0.850 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.379 bis 0.380 | 0.395 bis 0.396 | 0.588 bis 0.688 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.402 bis 0.403 | 0.418 bis 0.420 | 0.569 bis 0.577 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.102 bis 0.107 | 0.108 bis 0.174 | 0.138 bis 0.260 |
| Browser: GET | `/large` | 196 | 2000 | 0.551 bis 0.555 | 0.584 bis 0.598 | 1.144 bis 1.231 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.585 bis 0.587 | 0.610 bis 0.617 | 1.151 bis 1.287 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.614 bis 0.618 | 0.640 bis 0.656 | 1.154 bis 1.350 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.288 bis 0.298 | 0.306 bis 0.541 | 0.339 bis 0.662 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 6.980 bis 7.017 | 7.611 bis 7.941 | 10.614 bis 49.060 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.362 bis 7.401 | 7.832 bis 8.299 | 11.370 bis 33.875 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.399 bis 7.432 | 7.849 bis 8.111 | 11.156 bis 37.705 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.606 bis 6.760 | 8.352 bis 8.938 | 10.282 bis 30.944 |
| Browser: speichern und GET | `/large` | 196 | 200 | 36.896 bis 37.355 | 42.847 bis 44.418 | 52.761 bis 59.341 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.197 bis 37.488 | 45.631 bis 47.079 | 51.200 bis 52.049 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.316 bis 37.412 | 48.004 bis 50.639 | 54.648 bis 56.465 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.554 bis 36.796 | 42.362 bis 43.520 | 53.773 bis 54.971 |

- **Über einen Browser, die HTTP-API und MCP über HTTP dauert jeder Aufruf so lange wie in 0.1.7.**
  Die Mediane überlappen sich oder liegen höchstens 0.006 ms auseinander, zum Beispiel 0.280 bis
  0.348 ms gegenüber 0.278 bis 0.346 ms, wie ein Browser die kleine Seite anfragt, und 36.90 bis
  37.36 ms gegenüber 37.03 bis 37.21 ms bei der ersten Anfrage nach einer Änderung der großen.
- **MCP über die Standardeingabe lag bei einer unveränderten Seite in jedem Lauf höher,** 0.102 bis
  0.107 ms gegenüber 0.085 bis 0.089 ms bei der kleinen Seite und 0.288 bis 0.298 ms gegenüber 0.265
  bis 0.286 ms bei der großen. Die erste Anfrage nach einer Änderung überlappt sich. Nebeneinander
  brauchten 0.1.7 und 0.1.8 dieselbe Zeit: `research/2026-12-01-spelling/stdio.py` startete beide
  mit `rusterpret mcp` auf denselben zwei Seiten und rief `run` 2,000-mal pro Programm und Seite
  auf, in zehn Runden zu 200 abwechselnd, zweimal, um 00:40, während ein anderes Projekt der
  Maschine seinen Code baute, bei einem Load Average von 2.6 bis 2.9.

| Lauf | Seite | 0.1.7 Median | 0.1.8 Median | 0.1.7 p95 | 0.1.8 p95 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | `/small` | 0.092 | 0.091 | 0.166 | 0.169 |
| 1 | `/large` | 0.293 | 0.286 | 0.493 | 0.482 |
| 2 | `/small` | 0.100 | 0.102 | 0.107 | 0.109 |
| 2 | `/large` | 0.295 | 0.296 | 0.303 | 0.304 |

Die Mediane der beiden Programme liegen höchstens 0.007 ms auseinander, in beide Richtungen. Der
Unterschied in der Phase kommt von den Stunden zwischen den beiden Messungen, nicht von der Version.

### Der erste Start und die Größe in 0.1.8

| Messung | 0.1.7 | 0.1.8 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.37 bis 14.60 s | 14.60 bis 14.80 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,359,824 Bytes im Checkout, 1,359,928 Bytes wie installiert | 1,366,728 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 6.58 s | 13.08 s in der Phase `starts`, 6.87 und 6.62 s bei zwei Builds danach |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 787,551 Bytes | 787,551 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 33.8 bis 35.7 MiB | 33.8 bis 35.6 MiB |
| Residenter Speicher des Servers danach | 33.8 bis 35.7 MiB | 33.8 bis 35.6 MiB |

Der erste Start dauert in jedem Paar 0.0 bis 0.4 s länger, und die vorbereitete Bibliothek ist
dieselbe. Die Binärdatei ist 0.5 Prozent größer, 6,904 Bytes mehr als der Build von 0.1.7 in seinem
Checkout. Der Build in der Phase `starts` dauerte 13.08 s; zweimal erneut gebaut, um 23:58 aus
einem leeren Target-Verzeichnis, dauerte er 6.87 und 6.62 s, wie bei 0.1.7. Warum der erste länger
dauerte, wurde nicht untersucht. Über die 2,000 Vorbereitungen des Benchmarks wuchs der Server in
keiner der beiden Versionen. Die Build-Zeit von 0.1.7 ist die für seinen eigenen Abschnitt
gemessene.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine in 0.1.8

Der ignorierte Test `endurance`, wie im Abschnitt von 0.1.0, drei Läufe, und vor jedem Lauf wurde
die Bibliothek aus dem Page Cache verdrängt. „Ausgelastet“ heißt, dass während der Messung ein
Prozess pro Prozessor, 32 insgesamt, eine Endlosschleife ausführte. Die Zahlen von 0.1.7 sind die
aus seinem Abschnitt, am selben Tag zwischen 15:44 und 16:11 gemessen.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 77.668 bis 81.435 | 89.670 bis 97.306 | 104.053 bis 105.512 | 862.546 bis 1042.920 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 33.882 bis 34.646 | 36.384 bis 36.460 | 43.052 bis 45.210 | 50.354 bis 56.867 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 30.668 bis 31.205 | 36.174 bis 36.430 | 42.858 bis 45.111 | 53.272 bis 54.665 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 61.111 bis 74.844 | 103.816 bis 103.891 | 113.859 bis 116.029 | 123.369 bis 137.866 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 49.704 bis 55.574 | 102.715 bis 102.915 | 114.684 bis 115.151 | 130.272 bis 136.015 |

- **Vorbereitungen dauern so lange wie in 0.1.7 oder bis zu 1.7 Prozent länger:** 36.4 bis 36.5 ms
  mit einem Client auf einer ruhigen Maschine gegenüber 36.2 bis 36.3 ms, 36.2 bis 36.4 ms mit vier
  Clients gegenüber 36.0 bis 36.3 ms und 103.8 bis 103.9 ms mit einem Client auf einer ausgelasteten
  Maschine gegenüber 102.1 bis 103.2 ms. Sie wurden im Abstand von acht Stunden gemessen, nicht
  abwechselnd, und die Vorbereitung hat sich nicht geändert.
- **Ein frischer Analyseprozess braucht 90 bis 97 ms für seine erste Vorbereitung dieses
  Programms,** gegenüber 94 bis 98 ms.

### Speicher über 25,005 Vorbereitungen in 0.1.8

Dieselben drei Läufe von `endurance` lasen die residente Größe jedes Prozesses und seinen anonymen
Speicher aus `/proc/<pid>/smaps_rollup`: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 bis 27.8 | 1 | 30.4 | 58.2 | 12.7 |
| 1 | 1 | 31.7 bis 31.8 | 1 | 98.6 bis 98.8 | 130.3 bis 130.5 | 37.4 bis 37.6 |
| 1,001 | 1 | 32.3 bis 32.4 | 1 | 119.9 bis 120.6 | 152.3 bis 152.9 | 59.0 bis 59.7 |
| 3,001 | 1 | 32.6 bis 32.7 | 1 | 115.8 bis 121.1 | 148.5 bis 153.7 | 55.2 bis 60.5 |
| 5,001 | 1 | 32.6 bis 32.7 | 1 | 119.7 bis 121.2 | 152.3 bis 153.8 | 59.1 bis 60.5 |
| 4 | 4 | 41.0 bis 42.9 | 4 | 98.3 bis 98.9 | 435.5 bis 437.9 | 137.5 bis 139.3 |
| 4,004 | 4 | 44.9 bis 45.4 | 4 | 116.8 bis 139.1 | 540.0 bis 579.3 | 240.5 bis 280.3 |
| 12,004 | 4 | 45.1 bis 45.4 | 4 | 119.9 bis 139.1 | 548.7 bis 580.7 | 249.2 bis 281.6 |
| 20,004 | 4 | 45.1 bis 46.0 | 4 | 120.0 bis 139.4 | 555.8 bis 572.9 | 256.1 bis 273.6 |

- **Der Speicher ist derselbe wie in 0.1.7.** Die Bereiche aller Prozesse zusammen überlappen sich
  in jeder Zeile außer den ersten beiden, die 0.1 bis 0.4 MiB niedriger liegen. Ab 4,004
  Vorbereitungen liegt jeder der vier Analyseprozesse zwischen 116.8 und 139.4 MiB, von Lauf zu Lauf
  verschieden, wie in 0.1.7.

### Speicher mit 24 Seiten in 0.1.8

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 23:51, direkt nach der
Messung `endurance`.

| Gemessen nach | 0.1.7, Server | 0.1.8, Server | 0.1.7, Analyseprozess | 0.1.8, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.2 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 124.1 MiB | 116.9 MiB |
| der ersten Änderung jeder Seite | 82.4 MiB | 82.4 MiB | 131.1 MiB | 134.4 MiB |
| der zweiten Änderung jeder Seite | 82.7 MiB | 82.7 MiB | 131.7 MiB | 135.2 MiB |

- **Der Server belegt genau so viel Speicher wie in 0.1.7.** Der Analyseprozess, der sich nicht
  geändert hat, liegt bis zu 7.2 MiB darunter und bis zu 3.5 MiB darüber; im Abschnitt von 0.1.7
  hatte dasselbe Programm 124.8, 132.1 und 133.1 MiB.

### 0.1.7 auf einem Mac

Gemessen vom Agenten „Rusterpret Debugger“ am 2026-12-01 zwischen 17:07 und 17:57 mit `measure.py`,
auf dem Kandidaten `9396fd0`, dessen Code der von 0.1.7 ist: zuerst die Phase `install` aus dem
Checkout, dann die Phasen `benchmarks`, `starts` und `pause` gegen `rusterpret` 0.1.6, gebaut vom
Tag `v0.1.6`. Der Mac war in Benutzung, diese Zahlen sind also kein Vergleich mit der
Linux-Maschine, und der Benchmark hat keinen Vergleich mit 0.1.6 (siehe unten).

| Umgebung | Wert |
| --- | --- |
| Maschine | MacBook mit Apple M5 Max, 18 logische Prozessoren, 64 GiB Arbeitsspeicher, am Stromnetz |
| System | macOS 27.0.1 (26A434), `aarch64-apple-darwin`, APFS, das Groß- und Kleinschreibung nicht unterscheidet |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5, rustup 1.29.3 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,238,528 Bytes, in 5.17 s aus einem leeren Target-Verzeichnis gebaut |
| Last | geteilt. In 49 Ablesungen, eine pro Minute von 17:09 bis 17:57, lag der Load Average der letzten Minute bei 2.83 bis 7.29. Vor jedem Lauf wartete `measure.py` auf eine Last unter 0.9, zuerst 5 Minuten und nach einem Warten, das sie nicht erreichte, 1 Minute, und maß trotzdem. Während der drei Läufe des Benchmarks, die behalten wurden, verbrauchten andere Prozesse im Mittel 1.12, 1.32 und 3.08 Prozessoren |
| Page Cache | macOS kann eine Datei ohne besondere Rechte nicht daraus verdrängen, die vorbereiteten Bibliotheken blieben also darin |

Die Phase `install`, drei Läufe, wie für Linux unter 0.1.7 beschrieben, mit denselben beiden Seiten.
Jede der 13,299 Antworten wurde geprüft und hatte den Status 200.

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 5.1 s | 4.4 s | 5.2 s |
| Die Toolchain, heruntergeladen und installiert | 114.9 s | 110.5 s | 96.6 s |
| Größe der Toolchain | 1,120,459,555 Bytes | 1,120,459,555 Bytes | 1,120,459,555 Bytes |
| `cargo install` | 9.0 s | 6.9 s | 9.4 s |
| Größe des installierten Befehls | 1,238,528 Bytes | 1,238,528 Bytes | 1,238,528 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 7.69 s | 7.72 s | 8.31 s |
| Davon die Vorbereitung der Standardbibliothek | 7.46 s | 7.48 s | 8.04 s |
| Größe des Cache-Ordners danach | 99,568,908 Bytes | 99,568,796 Bytes | 99,569,070 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 146.93 ms | 147.42 ms | 152.29 ms |

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 25.24 bis 27.38 | 26.24 bis 28.29 | 32.34 bis 35.97 | 33.09 bis 39.56 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.137 bis 0.147 | 0.198 bis 0.201 | 0.189 bis 0.195 | 0.233 bis 0.256 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 2.393 bis 3.321 | 2.614 bis 4.176 | 10.631 bis 12.167 | 11.371 bis 13.023 |
| Das Speichern selbst | 200 | 0.068 bis 0.135 | 0.090 bis 0.216 | 0.158 bis 0.188 | 0.177 bis 0.228 |
| Von vor dem Speichern bis zur Antwort | 200 | 2.470 bis 3.471 | 2.687 bis 4.332 | 10.799 bis 12.375 | 11.536 bis 13.242 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 17 bis 19 ms | 18 bis 20 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 34.0 MiB | |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 93.6 bis 95.7 MiB | |

Der Benchmark von 0.1.7, drei Läufe. Jeder der neun Läufe gegen 0.1.6 endete bei `system.rs`, weil
0.1.6 es unter macOS mit 501 beantwortet (siehe das Changelog von 0.1.8), deshalb gibt es keine
Spalte von 0.1.6. Die erste Zeile enthält die Zeit, die ein Wrapper des Debuggers brauchte, um mit
`lsof` einen freien Port aus dem Bereich zu wählen, den der Runner des Agenten nutzen darf, und ist
nicht der Start von Rusterpret allein.

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist, mit der Wahl des Ports | 20 | 44.539 bis 45.406 | 47.392 bis 49.110 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 25.356 bis 25.684 | 25.861 bis 26.979 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.089 | 0.105 bis 0.108 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 2.280 bis 2.310 | 2.585 bis 2.686 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 3.031 bis 3.137 | 3.299 bis 3.596 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 3.329 bis 3.437 | 3.624 bis 3.971 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 14.608 bis 15.046 | 15.608 bis 16.316 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 9.982 bis 10.461 | 10.704 bis 14.481 |
| Anfrage `fib(27)`, interpretiert | 30 | 17.402 bis 17.477 | 17.946 bis 18.070 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.262 | 0.272 bis 0.283 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 271.083 bis 274.630 | 272.984 bis 279.399 |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 8.804 bis 8.964 | 9.757 bis 9.909 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.329 bis 0.373 | 0.801 bis 0.888 |
| Liste, aus der Ablage gelesen | 300 | 0.204 bis 0.243 | 0.269 bis 0.280 |

| Programm | Zeilen | Schritte pro Anfrage | Median | p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 485 | 0.089 bis 0.091 | 0.101 bis 0.103 | 0.00 |
| `waiting.rs` | 49 | 5,018 | 0.107 bis 0.113 | 0.120 bis 0.123 | 0.12 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,995 | 0.155 bis 0.164 | 0.169 bis 0.185 | 0.25 bis 0.29 |
| `abstractions.rs` | 196 | 25,710 | 0.194 bis 0.196 | 0.205 bis 0.211 | 0.54 bis 0.58 |
| `shapes.rs` | 169 | 26,563 | 0.182 bis 0.186 | 0.192 bis 0.199 | 0.75 bis 0.79 |
| `numbers.rs` | 72 | 35,731 | 0.217 bis 0.221 | 0.228 bis 0.243 | 0.75 bis 0.79 |
| `system.rs` | 101 | 40,003 bis 40,163 | 0.282 bis 0.290 | 0.304 bis 0.307 | 0.54 bis 0.58 |
| `details.rs` | 212 | 83,540 | 0.430 bis 0.436 | 0.456 bis 0.466 | 2.00 |
| `collections.rs` | 127 | 131,076 | 0.527 bis 0.531 | 0.557 bis 0.565 | 2.33 bis 2.46 |
| `math.rs` | 189 | 392,586 | 1.256 bis 1.271 | 1.331 bis 1.336 | 10.88 bis 11.04 |
| `integers.rs` | 214 | 1,148,999 | 3.391 bis 3.435 | 3.475 bis 3.535 | 28.67 bis 30.62 |

Die nativen Zeiten auf dem Mac kommen in Stufen von etwa 0.042 µs, der Auflösung der Uhr dort,
deshalb steht bei der kleinsten Seite 0.00.

Der erste Start mit leerem Cache-Ordner, dreimal pro Programm, abwechselnd: 7.65, 7.72 und 7.94 s
für 0.1.6, 7.47, 7.74 und 8.00 s für 0.1.7, jeweils mit 98,683,170 Bytes im Cache-Ordner.

Was die Zahlen sagen:

- **Die einmalige Einrichtung dauerte 120 bis 137 Sekunden:** rustup in 4.4 bis 5.2 s, die Toolchain
  von 1.1 GB in 97 bis 115 s, was vom Netz abhängt, `cargo install` in 6.9 bis 9.4 s und die
  Standardbibliothek in 7.5 bis 8.0 s beim ersten Start. Die erste Anfrage danach dauerte 147 bis
  152 ms.
- **Arbeiten mit dem installierten Befehl:** Nach einem Start des Servers dauerte die erste Anfrage
  25.2 bis 27.4 ms bei der kleinen Seite und 32.3 bis 36.0 ms bei der Seite mit einem Modul. Eine
  unveränderte Anfrage dauerte 0.14 bis 0.15 ms und 0.19 bis 0.20 ms mit dem Client in Python,
  0.089 ms im Benchmark, der in Rust geschrieben ist. Die erste Anfrage nach einer Änderung dauerte
  2.4 bis 3.3 ms und 10.6 bis 12.2 ms ab dem Ende des Speicherns, mit einem p95 von höchstens 4.2 ms
  und 13.0 ms.
- **Der Interpreter führte `fib(27)` in 17.4 bis 17.5 ms aus,** das 66-Fache der nativen 0.262 ms,
  bei etwa 366 Millionen Schritten pro Sekunde.
- **Auf dem Mac nicht gemessen:** die Phasen `endurance`, `pages`, `long` und `interface` und der
  Vergleich mit einer älteren Version.

## 0.1.7

Gemessen am 2026-12-01 zwischen 15:22 und 16:18 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.6.
0.1.7 beantwortet die Aufrufe, die die Standardbibliothek von macOS macht, und misst eine frische
Installation (siehe [`CHANGELOG.md`](CHANGELOG.md)). Was sich auf dem Weg einer Anfrage unter Linux
geändert hat: Jede Anfrage liest die Plattform, für die interpretiert wird, aus einem Wert, den der
Prozess hält, ein Fehler des Systems durchläuft eine Übersetzung, die nichts ändert, wenn das Ziel
der Host ist, und `Instant` liest eine Uhr der Anfrage. Die neue Tabelle „Eine frische Installation
unter Linux“ misst, wie ein Entwickler Rusterpret installiert und damit arbeitet, von rustup bis zur
ersten Anfrage nach einer Änderung. Nichts in diesem Abschnitt wurde auf einem Mac gemessen.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,359,824 Bytes |
| Verglichen mit | `rusterpret` 0.1.6, wie von crates.io installiert, 1,343,264 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. `measure.py` startet einen Lauf, wenn der Load Average der letzten Minute nicht über 0.9 liegt. Andere Prozesse verbrauchten während jedes Laufs, der sie zählt, 0.02 bis 0.04 Prozessoren, deshalb wurde kein Lauf wiederholt. Die Phase `install` zählt sie nicht; ihre Läufe begannen bei einem Load Average von 0.85 bis 0.90. Die Messung brach einmal ab, um 15:37, nach den Phasen `benchmarks` und `pause`, wegen eines Fehlers in `measure.py` (siehe das Changelog). Die übrigen Phasen liefen ab 15:38 auf demselben Programm |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface`, `endurance`, `pages` und `install`, auf dem Code, der
veröffentlicht wird, außer dem Vergleich unter „Eine Zeile noch einmal angesehen“, der sagt, wie er
gemessen wurde. Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in
Millisekunden, sofern eine Spalte nichts anderes angibt, außer der Tabelle der einmaligen
Einrichtung mit einem Wert pro Lauf, der Tabelle der Phase `pause` mit 15 Starts pro Zeile, der
mit 24 Seiten mit einem Lauf pro Version und der Tabelle der noch einmal angesehenen Zeile mit
einem Wert pro Runde. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks und von
`endurance` aus dem Page Cache verdrängt. Die Phasen `written` und `long` liefen für 0.1.7 nicht.

### Eine frische Installation unter Linux

Die Phase `install`, drei Läufe. Jeder Lauf beginnt mit einem leeren Home-Verzeichnis: zuerst der
offizielle Installer von rustup von https://sh.rustup.rs, dann die Toolchain mit den drei
Komponenten, die die README nennt, dann `cargo install` des Codes, der veröffentlicht wird, aus dem
Checkout, in einen leeren `CARGO_HOME` und ein leeres Target-Verzeichnis. Die Umgebung jedes
Schritts und des Servers enthält keine Variable von rustup, cargo, Rust oder Rusterpret aus der
Sitzung. Danach werden zwei Seiten des Repositorys aus einem eigenen Ordner ausgeliefert:
`examples/calculator.rs`, 8 Zeilen, unter `/calculator`, und Seite und Modul von
`examples/vorgaenge`, 101 Zeilen in zwei Dateien, unter `/vorgaenge?status=offen`. Jede Anfrage
öffnet eine neue Verbindung von einem Client in Python aus und wird bis zum letzten Byte der Antwort
gemessen. Jede Antwort wurde auf ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren
Body geprüft, und jede Antwort ist eine Zeile einer Rohdatei.

Die einmalige Einrichtung, ein Wert pro Lauf:

| Schritt | Lauf 1 | Lauf 2 | Lauf 3 |
| --- | ---: | ---: | ---: |
| rustup, heruntergeladen und eingerichtet | 0.7 s | 0.7 s | 0.7 s |
| Die Toolchain, heruntergeladen und installiert | 22.0 s | 19.2 s | 21.1 s |
| Größe der Toolchain | 1,527,084,112 Bytes | 1,527,084,112 Bytes | 1,527,084,112 Bytes |
| `cargo install` | 6.7 s | 6.6 s | 6.6 s |
| Größe des installierten Befehls | 1,364,200 Bytes | 1,364,168 Bytes | 1,364,168 Bytes |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird | 14.20 s | 14.32 s | 14.47 s |
| Davon die Vorbereitung der Standardbibliothek | 14.20 s | 14.32 s | 14.46 s |
| Größe des Cache-Ordners danach | 105,749,227 Bytes | 105,748,665 Bytes | 105,748,947 Bytes |
| Erste Anfrage nach dem ersten Start, `/calculator` | 109.87 ms | 105.85 ms | 111.20 ms |

Die Arbeit mit den beiden Seiten, pro Lauf und Seite: 15 Starts des Servers mit der vorbereiteten
Bibliothek, jeweils gefolgt von einer Anfrage; dann auf einem Server 2,000 unveränderte Anfragen
und 200 Änderungen, jede ein neuer Wert: `let x = 8;` mit einer anderen Zahl, und A-103 im Modul
abwechselnd auf offen und erledigt gesetzt.

| Messung | Messwerte pro Lauf | `/calculator` Median | `/calculator` p95 | `/vorgaenge` Median | `/vorgaenge` p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage nach einem Start des Servers | 15 | 29.30 bis 29.71 | 30.82 bis 33.00 | 46.89 bis 47.16 | 50.37 bis 57.58 |
| Unveränderte Anfrage der vorbereiteten Seite | 2000 | 0.272 bis 0.289 | 0.345 bis 0.362 | 0.370 bis 0.500 | 0.417 bis 0.527 |
| Erste Anfrage nach einer Änderung, ab dem Ende des Speicherns | 200 | 6.028 bis 6.168 | 7.782 bis 9.289 | 21.994 bis 22.728 | 23.220 bis 29.330 |
| Das Speichern selbst | 200 | 0.080 bis 0.155 | 62.059 bis 275.191 | 0.078 bis 0.145 | 0.159 bis 79.169 |
| Von vor dem Speichern bis zur Antwort | 200 | 6.132 bis 6.351 | 69.034 bis 283.352 | 22.116 bis 22.883 | 23.339 bis 102.564 |

| Messung | Messwerte pro Lauf | Median | p95 |
| --- | ---: | ---: | ---: |
| Start des Servers mit der vorbereiteten Bibliothek, bis die Adresse ausgegeben wird | 30 | 5 ms | 8 bis 9 ms |
| Residenter Speicher des Servers nach dem Lauf | 1 | 92.1 bis 92.2 MiB | |
| Residenter Speicher seiner Analyseprozesse nach dem Lauf | 1 | 157.9 bis 159.4 MiB | |

Was die Zahlen sagen:

- **Die einmalige Einrichtung dauert auf dieser Maschine 41 bis 44 Sekunden:** 0.7 s für rustup,
  19 bis 22 s für die Toolchain von 1.5 GB, was vom Netz abhängt, 6.6 bis 6.7 s für den Build und
  14.2 bis 14.5 s für die Standardbibliothek beim ersten Start. Vom ersten Start ist alles bis auf
  höchstens 0.01 s die Vorbereitung der Standardbibliothek.
- **Die erste Anfrage nach dem ersten Start dauert 106 bis 111 ms.** Der erste Analyseprozess eines
  neuen Cache-Ordners übersetzt die Bibliotheksfunktionen, mit denen er beginnt, und schreibt sie in
  den Cache-Ordner, und ein späterer liest sie von dort. Nach einem späteren Start des Servers dauert
  die erste Anfrage 29.3 bis 29.7 ms bei der kleinen Seite und 46.9 bis 47.2 ms bei der Seite mit
  einem Modul.
- **Eine unveränderte Anfrage dauert 0.27 bis 0.29 ms** bei der kleinen Seite und 0.37 bis 0.50 ms
  bei der Seite mit einem Modul, mit einem p95 von höchstens 0.53 ms. Der Client in Python kostet
  zusätzlich Zeit: Der Benchmark, der in Rust geschrieben ist, braucht 0.15 bis 0.20 ms für eine
  Seite mit 7 Zeilen.
- **Die erste Anfrage nach einer Änderung dauert 6.0 bis 6.2 ms** bei der kleinen Seite und 22.0
  bis 22.7 ms bei der Seite mit einem Modul, gezählt ab dem Ende des Speicherns, mit einem p95 von
  höchstens 9.3 ms und 29.3 ms. Das Speichern selbst dauerte im Median 0.08 bis 0.16 ms. 91 der
  1,200 Speichervorgänge dauerten länger als 10 ms, der längste 946 ms. Ein Speichern heißt,
  dass der Client die Datei auf diese Festplatte schreibt, bevor er Rusterpret fragt, deshalb stehen
  diese Zeiten im p95 der letzten Zeile und nicht in der Zeit von Rusterpret. Warum manche
  Speichervorgänge so lange warteten, wurde nicht untersucht.

### Anfragen in 0.1.7

| Messung | Messwerte pro Lauf | 0.1.6 Median | 0.1.6 p95 | 0.1.7 Median | 0.1.7 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.799 bis 7.384 | 7.851 bis 9.763 | 6.774 bis 6.846 | 8.004 bis 10.904 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.841 bis 36.287 | 49.800 bis 51.375 | 34.747 bis 35.657 | 42.199 bis 53.308 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.142 bis 0.160 | 0.174 bis 0.205 | 0.161 bis 0.204 | 0.188 bis 0.270 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.355 bis 6.600 | 7.428 bis 8.942 | 6.376 bis 6.590 | 8.365 bis 9.906 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.126 bis 8.215 | 9.433 bis 11.670 | 8.098 bis 8.281 | 8.708 bis 11.029 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.272 bis 10.469 | 15.160 bis 16.180 | 10.260 bis 10.402 | 10.791 bis 14.834 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.592 bis 36.628 | 43.626 bis 45.963 | 36.146 bis 36.656 | 43.079 bis 43.867 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.320 bis 25.401 | 26.859 bis 27.142 | 25.343 bis 25.588 | 26.935 bis 29.456 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.460 bis 33.858 | 34.892 bis 36.451 | 33.704 bis 33.898 | 34.388 bis 35.778 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.601 bis 0.619 | 0.606 bis 0.633 | 0.571 bis 0.601 | 0.581 bis 0.631 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 511.384 bis 518.749 | 521.450 bis 525.299 | 497.066 bis 516.023 | 529.805 bis 549.955 |
| Formular, das einen Vorgang speichert (`examples/ablage`) | 300 | 55.997 bis 57.613 | 67.824 bis 68.331 | 56.031 bis 56.123 | 67.723 bis 68.240 |
| Formular für einen Vorgang, der schon gespeichert ist | 300 | 0.486 bis 0.525 | 0.639 bis 0.894 | 0.486 bis 0.528 | 0.603 bis 0.895 |
| Liste, aus der Ablage gelesen | 300 | 0.386 bis 0.403 | 0.423 bis 0.450 | 0.400 bis 0.449 | 0.427 bis 0.479 |

Was die Zahlen sagen:

- **Eine Anfrage nach einer Änderung dauert so lange wie in 0.1.6:** 6.38 bis 6.59 ms gegenüber
  6.36 bis 6.60 ms beim Programm mit 7 Zeilen, 36.15 bis 36.66 ms gegenüber 36.59 bis 36.63 ms bei
  196 Zeilen und 25.34 bis 25.59 ms gegenüber 25.32 bis 25.40 ms bei der Seite mit einem Modul. Die
  Bereiche überlappen sich.
- **`fib(27)`, das Schrittlimit, der Start und die Ablage dauern so lange wie in 0.1.6.** Die
  Bereiche überlappen sich. Der Benchmark meldete 188.7 bis 189.5 Millionen Schritte pro Sekunde für
  0.1.7 und 188.6 bis 190.8 Millionen für 0.1.6.
- **Eine Anfrage auf eine wiederverwendete Version lag in jedem Lauf höher,** 0.161 bis 0.204 ms
  gegenüber 0.142 bis 0.160 ms. Dieselbe Seite mit 7 Zeilen in der Tabelle unten, später in
  denselben Läufen angefragt, liegt bei 0.152 bis 0.189 ms gegenüber 0.163 bis 0.174 ms, und ein
  Vergleich nebeneinander zeigt keinen Unterschied (siehe unten).
- **Das Speichern eines Vorgangs dauerte in beiden Versionen im Median 56.0 bis 57.6 ms,** gegenüber
  66.4 bis 67.1 ms für 0.1.6 am Tag zuvor. Beide Versionen verschoben sich gleich, über diese Zeile
  entscheidet also die Platte, nicht die Version.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.6 Median | 0.1.6 niedrigster und höchster Wert | 0.1.7 Median | 0.1.7 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 35.5 | 33.4 bis 963.9 | 35.0 | 33.5 bis 43.9 |
| 0.2 Sekunden | 27.2 | 25.6 bis 31.5 | 26.8 | 25.5 bis 28.3 |
| 0.5 Sekunden | 27.6 | 26.6 bis 42.0 | 27.0 | 25.8 bis 40.5 |
| 1.0 Sekunden | 27.4 | 25.9 bis 42.4 | 27.0 | 25.6 bis 28.6 |

### Gewöhnliche Seiten in 0.1.7

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.6 | Schritte pro Anfrage, 0.1.7 | 0.1.6 Median | 0.1.7 Median | 0.1.7 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.163 bis 0.174 | 0.152 bis 0.189 | 0.193 bis 0.236 | 0.03 bis 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.193 bis 0.231 | 0.219 bis 0.259 | 0.246 bis 0.359 | 0.32 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.319 bis 0.335 | 0.314 bis 0.361 | 0.457 bis 0.532 | 0.50 bis 0.54 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.415 bis 0.428 | 0.376 bis 0.414 | 0.430 bis 0.492 | 1.27 bis 1.29 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.372 bis 0.381 | 0.367 bis 0.400 | 0.413 bis 0.464 | 1.59 bis 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.463 bis 0.498 | 0.455 bis 0.486 | 0.499 bis 0.571 | 1.80 bis 1.91 |
| `system.rs` | 101 | 39,834 bis 39,915 | 39,755 bis 39,862 | 0.491 bis 0.529 | 0.508 bis 0.532 | 0.556 bis 0.587 | 1.24 bis 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 bis 0.901 | 0.844 bis 0.874 | 0.906 bis 1.011 | 4.34 bis 4.42 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.049 bis 1.127 | 1.044 bis 1.080 | 1.175 bis 1.247 | 5.20 bis 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.456 bis 3.512 | 3.320 bis 3.380 | 3.786 bis 4.560 | 25.29 bis 26.09 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.985 bis 9.021 | 8.839 bis 8.950 | 10.029 bis 10.385 | 77.74 bis 83.91 |

- **Acht der elf Programme antworten so schnell wie in 0.1.6.** Ihre Bereiche überlappen sich, und
  jedes von ihnen führt dieselbe Zahl von Schritten aus wie zuvor, außer `system.rs`, dessen
  `HashMap` in beiden Versionen von Zufallsbytes ausgeht.
- **Drei Programme sind in jedem Lauf schneller,** verglichen an den Grenzen der Bereiche: `math.rs`
  um 2.2 bis 5.5 Prozent, `integers.rs` um 0.4 bis 2.0 Prozent und `abstractions.rs` um 0.2 bis
  12.1 Prozent, bei denselben Schritten: 0.1.7 hat keine der Instruktionen geändert, die sie
  ausführen. Die offenen Arbeiten halten fest, dass zwei Builds eines Interpreters um 1 bis 3
  Prozent voneinander abweichen und einzelne Läufe um mehr. Dem wurde nicht weiter nachgegangen.

### Eine Zeile noch einmal angesehen

Die Anfrage auf eine wiederverwendete Version lag in jedem Lauf des Benchmarks höher. Nach der
Messung, um 16:24, startete ein kleiner Client in Python (`ab_probe.py` im Ordner der Sitzung, nicht
im Repository) 0.1.6 und 0.1.7 nebeneinander mit derselben Seite mit 7 Zeilen und fragte sie
abwechselnd an, vier Runden mit 5,000 Anfragen pro Programm, jede über eine neue Verbindung. Die
Rohausgabe ist bei den Ergebnissen aufbewahrt.

| Runde | 0.1.6 Median | 0.1.6 p95 | 0.1.7 Median | 0.1.7 p95 |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.157 | 0.202 | 0.169 | 0.206 |
| 2 | 0.154 | 0.211 | 0.179 | 0.235 |
| 3 | 0.182 | 0.232 | 0.178 | 0.227 |
| 4 | 0.192 | 0.226 | 0.179 | 0.225 |

In den ersten beiden Runden war 0.1.7 langsamer und in den letzten beiden schneller. Es zeigt sich
kein Unterschied, der größer ist als der Unterschied zwischen zwei Runden desselben Programms.

### Derselbe Aufruf auf vier Wegen

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python. Die Phase
misst nur das neue Programm. Die Zahlen von 0.1.6 sind die aus seinem Abschnitt, am Tag zuvor
gemessen.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.278 bis 0.346 | 0.307 bis 0.383 | 0.813 bis 0.866 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.374 bis 0.377 | 0.391 | 0.513 bis 0.591 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.400 bis 0.402 | 0.417 bis 0.420 | 0.569 bis 0.641 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.085 bis 0.089 | 0.095 bis 0.107 | 0.134 bis 0.166 |
| Browser: GET | `/large` | 196 | 2000 | 0.548 bis 0.551 | 0.570 bis 0.599 | 0.998 bis 1.108 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.582 bis 0.585 | 0.609 bis 0.616 | 1.170 bis 1.276 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.612 bis 0.614 | 0.643 bis 0.649 | 0.993 bis 1.324 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.265 bis 0.286 | 0.274 bis 0.589 | 0.335 bis 0.692 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 6.919 bis 7.012 | 7.458 bis 7.912 | 10.333 bis 33.665 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.370 bis 7.377 | 7.797 bis 8.296 | 10.993 bis 11.216 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.396 bis 7.443 | 7.977 bis 8.269 | 22.361 bis 41.685 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.617 bis 6.717 | 7.537 bis 8.279 | 9.776 bis 15.173 |
| Browser: speichern und GET | `/large` | 196 | 200 | 37.029 bis 37.207 | 43.208 bis 44.909 | 51.707 bis 55.368 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.268 bis 37.578 | 44.492 bis 50.647 | 51.400 bis 53.681 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.418 bis 37.460 | 46.951 bis 50.271 | 52.153 bis 54.541 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.614 bis 36.906 | 42.760 bis 43.468 | 47.968 bis 50.301 |

- **Jeder Weg dauert so lange wie in 0.1.6.** Die Mediane der ersten Anfrage nach einer Änderung
  überlappen sich auf jedem Weg und bei beiden Seiten mit denen von 0.1.6 oder liegen höchstens
  0.1 ms davon entfernt, zum Beispiel 6.92 bis 7.01 ms gegenüber 7.02 bis 7.10 ms, wie ein Browser
  die kleine Seite anfragt, und 37.03 bis 37.21 ms gegenüber 36.97 bis 37.53 ms bei der großen. Die
  Mediane eines unveränderten Aufrufs überlappen sich oder liegen höchstens 0.002 ms auseinander. Sie
  wurden im Abstand eines Tages gemessen, nicht abwechselnd.

### Der erste Start und die Größe in 0.1.7

| Messung | 0.1.6 | 0.1.7 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.48 bis 14.72 s | 14.57 bis 14.74 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,338,992 Bytes im Checkout, 1,343,264 Bytes wie installiert | 1,359,824 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 6.46 s | 6.58 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 787,551 Bytes | 787,551 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 32.9 bis 33.8 MiB | 33.8 bis 33.9 MiB |
| Residenter Speicher des Servers danach | 32.9 bis 33.8 MiB | 33.8 bis 33.9 MiB |

Der erste Start dauert so lange wie zuvor, und die vorbereitete Bibliothek ist dieselbe. Die
Binärdatei ist 1.6 Prozent größer, 20,832 Bytes. Über die 2,000 Vorbereitungen des Benchmarks wuchs
der Server in keiner der beiden Versionen. Die Build-Zeit von 0.1.6 ist die für seinen eigenen
Abschnitt gemessene.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine

Der ignorierte Test `endurance`, wie im Abschnitt von 0.1.0: Er ändert ein Programm mit 196 Zeilen
(`abstractions.rs`) immer wieder und fragt es an, jede Anfrage ist also eine Vorbereitung. Er lief
dreimal, und vor jedem Lauf wurde die Bibliothek aus dem Page Cache verdrängt. „Ausgelastet“ heißt,
dass während der Messung ein Prozess pro Prozessor, 32 insgesamt, eine Endlosschleife ausführte. Die
Zahlen von 0.1.6 sind die aus seinem Abschnitt, am Tag zuvor gemessen.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 78.037 bis 81.070 | 93.647 bis 98.362 | 102.719 bis 108.819 | 893.007 bis 913.645 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 32.806 bis 34.423 | 36.170 bis 36.271 | 42.679 bis 43.479 | 50.024 bis 51.309 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 30.527 bis 30.611 | 35.996 bis 36.254 | 42.079 bis 42.322 | 51.742 bis 56.056 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 56.016 bis 75.208 | 102.132 bis 103.190 | 113.818 bis 113.947 | 124.071 bis 130.847 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 52.991 bis 67.873 | 102.259 bis 103.029 | 114.864 bis 116.040 | 128.966 bis 136.941 |

- **Vorbereitungen dauern so lange wie in 0.1.6 oder etwas kürzer:** 36.2 bis 36.3 ms mit einem
  Client auf einer ruhigen Maschine gegenüber 36.4 bis 36.6 ms, 36.0 bis 36.3 ms mit vier Clients
  gegenüber 36.2 ms und 102.1 bis 103.2 ms mit einem Client auf einer ausgelasteten Maschine
  gegenüber 103.8 bis 104.5 ms. Sie wurden im Abstand eines Tages gemessen, nicht abwechselnd.
- **Ein frischer Analyseprozess braucht 94 bis 98 ms für seine erste Vorbereitung dieses
  Programms,** gegenüber 88 bis 98 ms.

### Speicher über 25,005 Vorbereitungen in 0.1.7

Dieselben drei Läufe von `endurance` lasen die residente Größe jedes Prozesses und seinen anonymen
Speicher aus `/proc/<pid>/smaps_rollup`: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 bis 28.0 | 1 | 30.5 | 58.3 bis 58.4 | 12.7 |
| 1 | 1 | 31.7 bis 31.8 | 1 | 98.8 bis 99.0 | 130.6 bis 130.7 | 37.5 bis 37.6 |
| 1,001 | 1 | 32.4 bis 32.5 | 1 | 120.1 bis 120.7 | 152.5 bis 153.1 | 59.1 bis 59.8 |
| 3,001 | 1 | 32.7 bis 32.8 | 1 | 120.4 bis 120.8 | 153.1 bis 153.5 | 59.7 bis 60.1 |
| 5,001 | 1 | 32.7 bis 32.8 | 1 | 120.3 bis 120.8 | 153.1 bis 153.5 | 59.6 bis 60.1 |
| 4 | 4 | 42.9 bis 43.0 | 4 | 97.4 bis 99.3 | 436.0 bis 438.8 | 139.5 bis 139.7 |
| 4,004 | 4 | 45.3 bis 45.8 | 4 | 118.2 bis 139.0 | 538.8 bis 560.9 | 241.2 bis 261.1 |
| 12,004 | 4 | 45.3 bis 45.9 | 4 | 118.3 bis 139.4 | 564.6 bis 569.4 | 265.1 bis 269.3 |
| 20,004 | 4 | 45.5 bis 46.2 | 4 | 116.3 bis 139.6 | 551.6 bis 572.1 | 253.7 bis 271.9 |

- **Der Server belegt so viel Speicher wie in 0.1.6:** 32.7 bis 32.8 MiB nach 5,001 Vorbereitungen
  mit einem Client, gegenüber 32.6 MiB, und 45.3 bis 46.2 MiB mit vier Clients, gegenüber 45.2 bis
  46.0 MiB.
- **Alle Prozesse zusammen belegen mit vier Clients 533 bis 572 MiB, gegenüber 536 bis 593 MiB,**
  über jede Ablesung ab 4,004 Vorbereitungen, auch die nach 8,004 und 16,004, die die Tabelle
  auslässt. Über dieselben Ablesungen belegte ein einzelner Analyseprozess 116 bis 140 MiB,
  gegenüber 112 bis 140 MiB.

### Speicher mit 24 Seiten

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 16:11, direkt nach der
Messung `endurance`.

| Gemessen nach | 0.1.6, Server | 0.1.7, Server | 0.1.6, Analyseprozess | 0.1.7, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.2 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 125.9 MiB | 124.8 MiB |
| der ersten Änderung jeder Seite | 82.4 MiB | 82.4 MiB | 132.3 MiB | 132.1 MiB |
| der zweiten Änderung jeder Seite | 82.7 MiB | 82.7 MiB | 132.6 MiB | 133.1 MiB |

- **24 Seiten belegen so viel Speicher wie in 0.1.6:** der Server genau so viel, der Analyseprozess
  höchstens 1.1 MiB mehr oder weniger.

## 0.1.6

Gemessen am 2026-11-30 zwischen 19:57 und 21:01 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.5.
0.1.6 lässt eine Seite Daten in Dateien speichern (siehe [`CHANGELOG.md`](CHANGELOG.md)). Was sich
auf dem Weg einer Anfrage geändert hat: Der Interpreter beantwortet die Aufrufe der Bibliothek für
Dateien, jede Anfrage bekommt eine Tabelle offener Dateien, die leer ist, bis eine Seite eine
öffnet, und eine Anfrage, die auf eine Vorbereitung gewartet hat, prüft die Dateien, aus denen
diese gebaut wurde. Keine der Seiten der früheren Tabellen öffnet eine Datei. Die neue Tabelle
„Speichern eines Vorgangs“ misst die Seiten, die es tun.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| Platte der gemessenen Ordner | WDC WD30EFRX, eine Festplatte von 3 TB, die sich dreht, mit ext4 (`noatime`) |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,338,992 Bytes |
| Verglichen mit | `rusterpret` 0.1.5, wie von crates.io installiert, 1,321,192 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. `measure.py` startet einen Lauf, wenn der Load Average der letzten Minute nicht über 0.9 liegt. Andere Prozesse verbrauchten während jedes Laufs 0.02 bis 0.07 Prozessoren, deshalb wurde kein Lauf wiederholt. Zwei frühere Starts der Messung wurden von Hand abgebrochen, weil der Code geändert wurde (siehe das Changelog): der von 19:39 vor seinem ersten Lauf, der von 19:43 nach fünf Läufen des Benchmarks. Nichts davon steht in diesem Abschnitt |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface`, `endurance` und `pages`, auf dem Code, der
veröffentlicht wird, außer der nativen Spalte von „Speichern eines Vorgangs“ und dem Vergleich unter
„Zwei Zeilen noch einmal angesehen“, die sagen, wie sie gemessen wurden. Jede Tabelle nennt den
niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden, sofern eine Spalte nichts
anderes angibt, außer der Tabelle der Phase `pause` mit 15 Starts pro Zeile und der mit 24 Seiten
mit einem Lauf pro Version. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks und
von `endurance` aus dem Page Cache verdrängt. Die Phasen `written` und `long` liefen für 0.1.6
nicht: Der Zustand des Page Cache steht im Abschnitt von 0.1.1, der Speicher über 100,000
Vorbereitungen im Abschnitt von 0.1.0.

### Anfragen in 0.1.6

| Messung | Messwerte pro Lauf | 0.1.5 Median | 0.1.5 p95 | 0.1.6 Median | 0.1.6 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.788 bis 6.929 | 7.527 bis 8.521 | 7.244 bis 7.394 | 10.119 bis 10.764 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.870 bis 36.194 | 50.800 bis 52.333 | 34.694 bis 42.349 | 52.793 bis 56.168 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.183 bis 0.200 | 0.223 bis 0.251 | 0.185 bis 0.198 | 0.231 bis 0.251 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.429 bis 6.535 | 9.234 bis 9.963 | 6.372 bis 6.613 | 7.447 bis 8.932 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.038 bis 8.232 | 11.190 bis 12.150 | 8.034 bis 8.221 | 10.916 bis 11.388 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.255 bis 10.388 | 10.927 bis 16.214 | 10.274 bis 10.416 | 15.485 bis 15.627 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.291 bis 36.837 | 44.062 bis 46.018 | 36.646 bis 37.181 | 43.787 bis 49.558 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.532 bis 25.897 | 27.691 bis 34.233 | 25.204 bis 25.606 | 27.435 bis 34.948 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.498 bis 34.496 | 35.551 bis 52.767 | 32.705 bis 33.863 | 34.954 bis 35.812 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.520 bis 0.554 | 0.526 bis 0.555 | 0.519 bis 0.539 | 0.528 bis 0.543 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 517.698 bis 529.204 | 531.618 bis 545.230 | 501.927 bis 519.015 | 526.720 bis 543.577 |

Was die Zahlen sagen:

- **Eine Anfrage nach einer Änderung dauert so lange wie in 0.1.5:** 6.37 bis 6.61 ms gegenüber
  6.43 bis 6.54 ms beim Programm mit 7 Zeilen, 36.65 bis 37.18 ms gegenüber 36.29 bis 36.84 ms bei
  196 Zeilen und 25.20 bis 25.61 ms gegenüber 25.53 bis 25.90 ms bei der Seite mit einem Modul. Die
  Bereiche überlappen sich.
- **`fib(27)` und das Schrittlimit dauern so lange wie in 0.1.5:** `fib(27)` dauert 32.71 bis
  33.86 ms gegenüber 33.50 bis 34.50 ms, und das Schrittlimit ist nach 501.9 bis 519.0 ms erreicht
  gegenüber 517.7 bis 529.2 ms. Die Bereiche überlappen sich. Der Benchmark meldete 188.8 bis 195.5
  Millionen Schritte pro Sekunde für 0.1.6 und 185.3 bis 190.8 Millionen für 0.1.5.
- **Der Prozessstart liegt im Benchmark etwa 0.46 ms höher,** 7.24 bis 7.39 ms gegenüber 6.79 bis
  6.93 ms, in jedem Lauf. Ein anschließender Vergleich der Starts allein zeigt keinen Unterschied
  (siehe unten).
- **Die erste Anfrage eines frischen Prozesses** hat denselben niedrigsten Median, 34.69 ms
  gegenüber 34.87 ms. Ein Lauf von 0.1.6 hatte einen Median von 42.35 ms; seine 20 Messwerte
  streuten von 34.6 bis 900.5 ms, wie es die erste Anfrage eines frischen Prozesses in jeder Version
  tut.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.5 Median | 0.1.5 niedrigster und höchster Wert | 0.1.6 Median | 0.1.6 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 35.6 | 34.4 bis 898.1 | 34.5 | 33.7 bis 52.3 |
| 0.2 Sekunden | 26.7 | 25.7 bis 36.2 | 27.8 | 26.5 bis 42.1 |
| 0.5 Sekunden | 27.3 | 26.4 bis 38.5 | 27.5 | 26.2 bis 33.8 |
| 1.0 Sekunden | 27.1 | 25.8 bis 27.9 | 27.4 | 26.2 bis 43.7 |

### Speichern eines Vorgangs

Drei neue Zeilen des Benchmarks, auf `examples/ablage` mit seinen zwei Dateien. Vor jedem Messwert
der ersten Zeile entfernt der Test die gespeicherte Liste, damit jedes Formular seinen Vorgang
erneut speichert. Die zweite Zeile sendet denselben Vorgang noch einmal; er wird in der Liste
gefunden, und nichts wird gespeichert. Die dritte fragt die Liste an. 0.1.5 kann nicht speichern,
deshalb lässt der Benchmark diese Zeilen dafür aus, und die native Spalte stammt aus einem eigenen
Programm: dieselbe `speicher.rs`, mit `rustc -C opt-level=3` kompiliert und pro Zeile 300-mal in
einem Ordner auf derselben Platte aufgerufen, drei Läufe von 21:00 bis 21:01, nach der Messung. Das
Programm ruft die Funktionen von `speicher.rs` ohne HTTP auf und baut keine Seite.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert | Nativer Median |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formular, das einen Vorgang speichert: Sperre, neue Datei, `sync_all`, `rename`, `sync_all` des Ordners | 300 | 43.913 bis 55.485 | 66.403 bis 67.111 | 78.138 bis 78.344 | 79.481 bis 122.846 | 67.057 bis 67.092 |
| Formular für einen Vorgang, der schon gespeichert ist: Sperre und Lesen | 300 | 0.442 bis 0.446 | 0.466 bis 0.501 | 0.800 bis 0.893 | 1.056 bis 1.294 | 0.029 |
| Liste, aus der Ablage gelesen | 300 | 0.362 bis 0.379 | 0.401 bis 0.427 | 0.429 bis 0.470 | 0.717 bis 0.794 | 0.012 bis 0.013 |

Was die Zahlen sagen:

- **Das Speichern eines Vorgangs dauert so lange, wie die Platte braucht:** 66.4 bis 67.1 ms über
  HTTP, interpretiert, gegenüber 67.1 ms für dieselbe Funktion in nativem Rust, ohne HTTP. Die
  beiden `sync_all` warten auf eine Festplatte, die sich dreht. Auf einer Platte ohne bewegliche
  Teile wäre die Zeile viel kürzer; das wurde nicht gemessen.
- **Ein Formular, dessen Vorgang schon gespeichert ist,** dauert 0.47 bis 0.50 ms, und die Liste
  0.40 bis 0.43 ms. Eine Anfrage an die kleinste vorbereitete Seite dauert in der Tabelle oben 0.19
  bis 0.20 ms, das Lesen der Ablage und der Aufbau der Seite dauern interpretiert also etwa 0.2 bis
  0.3 ms. Das native Programm braucht 0.01 bis 0.03 ms allein für die Aufrufe von `speicher.rs`.

### Gewöhnliche Seiten in 0.1.6

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.5 | Schritte pro Anfrage, 0.1.6 | 0.1.5 Median | 0.1.6 Median | 0.1.6 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.141 bis 0.167 | 0.157 bis 0.172 | 0.188 bis 0.238 | 0.03 bis 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.248 bis 0.263 | 0.209 bis 0.256 | 0.273 bis 0.347 | 0.33 bis 0.34 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.316 bis 0.361 | 0.324 bis 0.358 | 0.509 bis 0.541 | 0.50 bis 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.370 bis 0.418 | 0.376 bis 0.384 | 0.436 bis 0.634 | 1.29 bis 1.31 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.363 bis 0.395 | 0.369 bis 0.372 | 0.406 bis 0.625 | 1.54 bis 1.57 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 bis 0.492 | 0.459 bis 0.503 | 0.570 bis 0.745 | 1.75 bis 1.89 |
| `system.rs` | 101 | 39,745 bis 39,852 | 39,745 bis 39,808 | 0.472 bis 0.481 | 0.485 bis 0.487 | 0.557 bis 0.569 | 1.23 bis 1.26 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.792 bis 0.841 | 0.830 bis 0.834 | 0.981 bis 0.994 | 4.51 bis 4.66 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.012 bis 1.057 | 1.027 bis 1.036 | 1.141 bis 1.208 | 5.16 bis 5.30 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.142 bis 3.193 | 3.325 bis 3.364 | 4.463 bis 4.665 | 24.47 bis 25.88 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.546 bis 8.611 | 8.704 bis 8.847 | 9.803 bis 10.253 | 77.48 bis 83.74 |

- **Acht der elf Programme antworten so schnell wie in 0.1.5.** Ihre Bereiche überlappen sich, und
  jedes von ihnen führt dieselbe Zahl von Schritten aus wie zuvor.
- **Drei Programme sind in jedem Lauf langsamer,** verglichen an den Grenzen der Bereiche: `math.rs`
  um 4.1 bis 7.1 Prozent, 3.325 bis 3.364 ms gegenüber 3.142 bis 3.193 ms, `integers.rs` um 1.1
  bis 3.5 Prozent, 8.704 bis 8.847 ms gegenüber 8.546 bis 8.611 ms, und `system.rs` um 0.8 bis 3.2
  Prozent, 0.485 bis 0.487 ms gegenüber 0.472 bis 0.481 ms. Keines davon öffnet eine Datei.
  `math.rs` und `integers.rs` führen dieselben Schritte aus wie zuvor. `system.rs` füllt eine
  `HashMap`, deren Hashes von Zufallsbytes ausgehen, deshalb weicht seine Schrittzahl in beiden
  Versionen von Anfrage zu Anfrage ab. `math.rs` wurde noch einmal gemessen, siehe unten.

### Zwei Zeilen noch einmal angesehen

Vier Zeilen des Benchmarks lagen in jedem Lauf höher: der Prozessstart, `math.rs`, `integers.rs`
und `system.rs`. Nach der Messung wurden zwei davon, `math.rs` mit dem größten Unterschied der drei
Programme und der Start, noch einmal gemessen, von einem kleinen Client in Python (`tools/ab.py` im
Ordner der Sitzung, nicht im Repository), mit vier Servern nebeneinander, abwechselnd angefragt,
drei Serien direkt nacheinander von 20:58 bis 21:00, bei einem Load Average zwischen 0.4 und 1.0:

- 0.1.5, wie von crates.io mit `cargo install` installiert und dabei auf dieser Maschine gebaut,
- der Quellcode von 0.1.5 (`e74bcb5`), in einem Checkout mit `cargo build --release` gebaut,
- 0.1.6, wie oben gemessen,
- und ein Versuch von 0.1.6, bei dem der Code für Dateien aus der Funktion des Interpreters
  ausgelagert ist, die die Aufrufe der Bibliothek beantwortet und die `math.rs` für jede
  mathematische Funktion aufruft.

Pro Serie 2,000 Anfragen an `math.rs` mit `x=39` pro Server und 30 Starts pro Programm mit
`doubled.rs` als einzelner Datei, jeweils bis die Adresse ausgegeben wird.

| Programm | Median von `math.rs`, drei Serien | Median des Starts, drei Serien |
| --- | ---: | ---: |
| 0.1.5, wie installiert | 3.149 bis 3.210 | 6.340 bis 6.478 |
| 0.1.5, derselbe Quellcode in einem Checkout gebaut | 3.274 bis 3.322 | 6.451 bis 6.535 |
| 0.1.6 | 3.360 bis 3.414 | 6.366 bis 6.516 |
| 0.1.6 mit ausgelagertem Code für Dateien | 3.437 bis 3.462 | 6.373 bis 6.494 |

- **Etwa die Hälfte des Unterschieds bei `math.rs` kommt vom Bauen, die andere Hälfte vom Code:**
  Derselbe Quellcode von 0.1.5, in einem Checkout gebaut, ist in jeder Serie 2.6 bis 4.0 Prozent
  langsamer als das installierte Programm, und 0.1.6 liegt 1.5 bis 4.3 Prozent über diesem Build.
  Die beiden Bereiche überlappen sich. Die offenen Arbeiten halten seit 0.1.1 fest, dass zwei
  Builds eines Interpreters um 1 bis 3 Prozent voneinander abweichen; hier sind es bis zu 4.0
  Prozent.
- **Das Auslagern des Codes für Dateien machte es langsamer,** in allen drei Serien, die Größe
  dieser Funktion ist also nicht der Grund. Der Versuch wurde nicht übernommen.
- **Der Start dauert so lange wie in 0.1.5,** wenn die Programme nebeneinander gestartet werden:
  6.37 bis 6.52 ms gegenüber 6.34 bis 6.48 ms. Die 0.46 ms des Benchmarks zeigten sich hier nicht.
  Die beiden Messungen unterscheiden sich: Der Benchmark legt vor jedem Start einen Ordner an und
  schreibt den Quellcode, setzt die Variablen, die seine Tests setzen, und startet jedes Programm
  20-mal hintereinander, jeweils direkt nachdem das vorige mit seinem Analyseprozess beendet wurde.
  Der Unterschied im Benchmark ist nicht erklärt.

### Derselbe Aufruf auf vier Wegen

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python. Die Phase
misst nur das neue Programm. Die Zahlen von 0.1.5 sind die aus seinem Abschnitt, am selben Tag um
17:21 gemessen, drei Stunden früher.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.289 bis 0.343 | 0.324 bis 0.364 | 0.779 bis 0.858 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.357 bis 0.375 | 0.391 bis 0.411 | 0.614 bis 0.642 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.398 bis 0.400 | 0.414 bis 0.420 | 0.545 bis 0.647 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.085 bis 0.102 | 0.101 bis 0.196 | 0.119 bis 0.251 |
| Browser: GET | `/large` | 196 | 2000 | 0.546 bis 0.548 | 0.571 bis 0.586 | 1.143 bis 1.294 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.580 bis 0.581 | 0.609 bis 0.618 | 1.194 bis 1.375 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.608 bis 0.610 | 0.633 bis 0.639 | 1.107 bis 1.341 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.285 bis 0.290 | 0.295 bis 0.536 | 0.651 bis 0.819 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 7.024 bis 7.099 | 7.680 bis 7.978 | 10.372 bis 10.723 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.403 bis 7.438 | 8.170 bis 8.792 | 11.203 bis 11.805 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.471 bis 7.480 | 8.329 bis 8.617 | 32.258 bis 52.983 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.683 bis 6.848 | 8.297 bis 9.556 | 13.621 bis 23.558 |
| Browser: speichern und GET | `/large` | 196 | 200 | 36.966 bis 37.533 | 45.044 bis 51.834 | 55.171 bis 58.143 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.430 bis 37.723 | 44.240 bis 51.249 | 53.369 bis 57.219 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.556 bis 37.960 | 48.657 bis 50.882 | 55.975 bis 59.147 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.609 bis 37.120 | 43.746 bis 48.803 | 54.784 bis 57.396 |

- **Die erste Anfrage nach einer Änderung dauert auf jedem Weg so lange wie in 0.1.5.** Die Mediane
  überlappen sich auf jedem Weg und bei beiden Seiten mit denen von 0.1.5, zum Beispiel 7.02 bis
  7.10 ms gegenüber 7.04 bis 7.14 ms, wie ein Browser die kleine Seite anfragt, und 36.97 bis
  37.53 ms gegenüber 37.29 bis 37.62 ms bei der großen.
- **Ein unveränderter Aufruf der kleinen Seite liegt auf den drei Wegen der Schnittstelle niedriger
  als die Zahlen von 0.1.5:** 0.357 bis 0.375 ms gegenüber 0.381 bis 0.395 ms über die HTTP-API,
  0.398 bis 0.400 ms gegenüber 0.403 bis 0.414 ms über MCP über HTTP, 0.085 bis 0.102 ms gegenüber
  0.106 bis 0.108 ms über MCP über die Standardeingabe. Sie wurden im Abstand von drei Stunden
  gemessen, nicht abwechselnd.

### Der erste Start und die Größe in 0.1.6

| Messung | 0.1.5 | 0.1.6 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.47 bis 14.53 s | 14.44 bis 14.74 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,321,072 Bytes im Checkout, 1,321,192 Bytes wie installiert | 1,338,992 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 6.37 s | 6.46 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 787,551 Bytes | 787,551 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 35.6 bis 35.7 MiB | 33.8 bis 33.9 MiB |
| Residenter Speicher des Servers danach | 35.6 bis 35.7 MiB | 33.8 bis 33.9 MiB |

Der erste Start dauert so lange wie zuvor, und die vorbereitete Bibliothek ist dieselbe. Die
Binärdatei ist 1.4 Prozent größer. Über die 2,000 Vorbereitungen des Benchmarks wuchs der Server in
keiner der beiden Versionen. Im Benchmark belegte der Server von 0.1.6 in jedem Lauf 1.7 bis 1.9 MiB
weniger als der von 0.1.5; in `endurance` belegten beide gleich viel. Dem wurde nicht nachgegangen.
Die Build-Zeit von 0.1.5 ist die für seinen eigenen Abschnitt gemessene.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine

Der ignorierte Test `endurance`, wie im Abschnitt von 0.1.0: Er ändert ein Programm mit 196 Zeilen
(`abstractions.rs`) immer wieder und fragt es an, jede Anfrage ist also eine Vorbereitung. Er lief
dreimal, und vor jedem Lauf wurde die Bibliothek aus dem Page Cache verdrängt. „Ausgelastet“ heißt,
dass während der Messung ein Prozess pro Prozessor, 32 insgesamt, eine Endlosschleife ausführte. Die
Zahlen von 0.1.5 sind die aus seinem Abschnitt, am selben Tag von 17:24 bis 17:51 gemessen, drei
Stunden früher.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 79.660 bis 82.142 | 88.279 bis 98.064 | 104.151 bis 106.984 | 917.468 bis 945.028 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 33.951 bis 34.413 | 36.399 bis 36.627 | 45.470 bis 46.942 | 51.248 bis 62.753 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 30.675 bis 30.936 | 36.163 bis 36.218 | 43.242 bis 43.925 | 52.692 bis 55.007 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 55.298 bis 62.847 | 103.820 bis 104.499 | 114.820 bis 116.015 | 122.017 bis 130.709 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 52.688 bis 60.481 | 102.656 bis 103.409 | 115.111 bis 116.840 | 129.839 bis 133.812 |

- **Vorbereitungen auf einer ruhigen Maschine dauern so lange wie in 0.1.5:** 36.4 bis 36.6 ms mit
  einem Client gegenüber 36.3 bis 36.6 ms und 36.2 ms mit vier Clients gegenüber 36.1 bis 36.2 ms.
- **Auf einer ausgelasteten Maschine liegt ein Client 0.7 bis 2.4 ms höher,** 103.8 bis 104.5 ms
  gegenüber 102.1 bis 103.1 ms, verglichen an den Grenzen der Bereiche. Mit vier Clients überlappen
  sich die Bereiche: 102.7 bis 103.4 ms gegenüber 102.2 bis 102.9 ms. Die beiden Versionen wurden im
  Abstand von drei Stunden gemessen, mit 32 Endlosschleifen auf der Maschine, und dem wurde nicht
  weiter nachgegangen.
- **Ein frischer Analyseprozess braucht 88 bis 98 ms für seine erste Vorbereitung dieses
  Programms,** gegenüber 84 bis 98 ms.

### Speicher über 25,005 Vorbereitungen in 0.1.6

Dieselben drei Läufe von `endurance` lasen die residente Größe jedes Prozesses und seinen anonymen
Speicher aus `/proc/<pid>/smaps_rollup`: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.8 bis 27.9 | 1 | 30.4 bis 30.5 | 58.2 bis 58.3 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.8 bis 99.1 | 130.5 bis 130.8 | 37.5 bis 37.7 |
| 1,001 | 1 | 32.3 | 1 | 120.3 bis 120.8 | 152.6 bis 153.0 | 59.3 bis 59.7 |
| 3,001 | 1 | 32.6 | 1 | 120.5 bis 120.8 | 153.1 bis 153.3 | 59.7 bis 60.0 |
| 5,001 | 1 | 32.6 | 1 | 120.5 bis 121.0 | 153.1 bis 153.5 | 59.7 bis 60.2 |
| 4 | 4 | 42.8 bis 43.0 | 4 | 98.7 bis 99.2 | 438.1 bis 438.8 | 139.7 bis 140.0 |
| 4,004 | 4 | 45.2 bis 45.3 | 4 | 111.8 bis 139.0 | 536.3 bis 572.9 | 236.5 bis 272.9 |
| 12,004 | 4 | 45.3 bis 45.4 | 4 | 121.1 bis 139.6 | 568.2 bis 578.8 | 268.2 bis 278.6 |
| 20,004 | 4 | 45.3 bis 46.0 | 4 | 121.5 bis 139.8 | 568.8 bis 587.4 | 268.8 bis 287.1 |

- **Der Server belegt so viel Speicher wie in 0.1.5:** 32.6 MiB nach 5,001 Vorbereitungen mit einem
  Client, gegenüber 32.6 bis 32.7 MiB, und 45.2 bis 46.0 MiB mit vier Clients, gegenüber 45.1 bis
  45.5 MiB.
- **Alle Prozesse zusammen belegen mit vier Clients 536 bis 593 MiB, gegenüber 527 bis 598 MiB,**
  über jede Ablesung ab 4,004 Vorbereitungen, auch die nach 8,004 und 16,004, die die Tabelle
  auslässt. Über dieselben Ablesungen belegte ein einzelner Analyseprozess 112 bis 140 MiB,
  gegenüber 107 bis 140 MiB.

### Speicher mit 24 Seiten

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 20:47, direkt nach der
Messung `endurance`.

| Gemessen nach | 0.1.5, Server | 0.1.6, Server | 0.1.5, Analyseprozess | 0.1.6, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.5 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.0 MiB | 76.0 MiB | 119.7 MiB | 123.1 MiB |
| der ersten Änderung jeder Seite | 82.4 MiB | 82.4 MiB | 132.6 MiB | 130.0 MiB |
| der zweiten Änderung jeder Seite | 82.7 MiB | 82.7 MiB | 133.5 MiB | 130.3 MiB |

- **24 Seiten belegen im Server so viel Speicher wie in 0.1.5.** Der Analyseprozess war nach der
  ersten Vorbereitung jeder Seite 3.4 MiB größer und nach den Änderungen 2.6 bis 3.2 MiB kleiner.
  Im Lauf für den Abschnitt von 0.1.5 hatte 0.1.5, im Checkout gebaut, nach den ersten
  Vorbereitungen 124.8 MiB, zwei Läufe von 0.1.5 weichen dort also um 5 MiB voneinander ab.

## 0.1.5

Gemessen am 2026-11-30 zwischen 16:55 und 17:51 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.4.
0.1.5 lässt eine Seite ein Formular beantworten (siehe [`CHANGELOG.md`](CHANGELOG.md)). Was sich auf
dem Weg einer Anfrage geändert hat, die kein Formular ist: Der Server liest die Methode, bevor er die
Seite wählt, der Analyseprozess sucht beim Vorbereiten einer Seite nach einem zweiten Einstiegspunkt
`post`, und der Interpreter bekommt den Einstiegspunkt, den er aufrufen soll, statt ihn im Programm
zu suchen. Keine der hier gemessenen Seiten hat `pub fn post`, diese Zahlen zeigen also, was die
Änderung die Seiten kostet, die es schon gab.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,321,072 Bytes |
| Verglichen mit | `rusterpret` 0.1.4, wie von crates.io installiert, 1,291,176 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig, bis auf eine Störung. `measure.py` startet einen Lauf, wenn der Load Average der letzten Minute nicht über 0.9 liegt, und wiederholt einen Lauf des Benchmarks, in dem andere Prozesse viel Prozessorzeit verbraucht haben. Um 17:00 lief auf derselben Maschine etwa eine Minute lang eine Prüfung aus einer anderen Sitzung: Der erste Lauf des Benchmarks von 0.1.5 und der zweite Lauf von 0.1.4 wurden wiederholt, und im behaltenen ersten Lauf von 0.1.5 verbrauchten andere Prozesse 0.19 Prozessoren. In allen anderen Läufen verbrauchten andere Prozesse 0.04 bis 0.09 Prozessoren |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface`, `endurance` und `pages`, auf dem Code, der
veröffentlicht wird, außer dem direkten Vergleich unter der ersten Tabelle, der sagt, wie er
gemessen wurde. Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in
Millisekunden, sofern eine Spalte nichts anderes angibt, außer der Tabelle der Phase `pause` mit 15
Starts pro Zeile und der mit 24 Seiten mit einem Lauf pro Version. Die vorbereiteten Bibliotheken
wurden vor jedem Lauf des Benchmarks und von `endurance` aus dem Page Cache verdrängt. Die Phasen
`written` und `long` liefen für 0.1.5 nicht: Der Zustand des Page Cache steht im Abschnitt von
0.1.1, der Speicher über 100,000 Vorbereitungen im Abschnitt von 0.1.0.

### Anfragen in 0.1.5

| Messung | Messwerte pro Lauf | 0.1.4 Median | 0.1.4 p95 | 0.1.5 Median | 0.1.5 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.627 bis 6.718 | 7.619 bis 10.982 | 6.663 bis 7.174 | 8.848 bis 11.072 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.822 bis 36.073 | 51.711 bis 52.613 | 34.977 bis 36.702 | 48.356 bis 52.414 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.141 bis 0.182 | 0.171 bis 0.222 | 0.165 bis 0.203 | 0.206 bis 0.260 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 6.333 bis 6.553 | 7.271 bis 9.852 | 6.341 bis 6.537 | 7.165 bis 9.387 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 8.009 bis 8.216 | 9.142 bis 12.083 | 8.072 bis 8.253 | 8.861 bis 10.970 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.224 bis 10.301 | 15.030 bis 15.730 | 10.208 bis 10.309 | 11.485 bis 13.720 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 36.486 bis 36.694 | 43.281 bis 45.304 | 36.346 bis 36.858 | 43.529 bis 44.003 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 25.299 bis 25.680 | 27.443 bis 38.900 | 25.381 bis 25.594 | 27.402 bis 33.158 |
| Anfrage `fib(27)`, interpretiert | 30 | 34.670 bis 35.070 | 35.970 bis 38.366 | 34.866 bis 36.683 | 36.243 bis 58.171 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.574 bis 0.596 | 0.586 bis 0.601 | 0.578 bis 0.601 | 0.587 bis 0.612 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 525.530 bis 531.504 | 537.357 bis 548.200 | 530.292 bis 555.426 | 536.948 bis 569.071 |

Was die Zahlen sagen:

- **Eine Anfrage nach einer Änderung dauert so lange wie in 0.1.4:** 6.34 bis 6.54 ms gegenüber
  6.33 bis 6.55 ms beim Programm mit 7 Zeilen, 36.35 bis 36.86 ms gegenüber 36.49 bis 36.69 ms bei
  196 Zeilen und 25.38 bis 25.59 ms gegenüber 25.30 bis 25.68 ms bei der Seite mit einem Modul.
- **Ein Lauf von 0.1.5 war in jeder Zeile langsamer, in der nur gerechnet wird.** Der zweite Lauf
  brauchte 36.68 ms für `fib(27)` und 555.4 ms bis zum Schrittlimit, und der Benchmark meldete 174.2
  Millionen Schritte pro Sekunde, während die beiden anderen Läufe von 0.1.5 183.3 und 182.9
  Millionen meldeten und die von 0.1.4 182.0 bis 184.3 Millionen. Andere Prozesse verbrauchten
  während dieses Laufs 0.04 Prozessoren. Ein direkter Vergleich gleich nach der Serie, beide
  Programme nebeneinander gestartet und abwechselnd angefragt, zweimal 40 Runden, ergab für
  `fib(27)` bei beiden dieselbe Zeit: Mediane von 34.51 und 34.52 ms für 0.1.5 gegenüber 34.62 und
  34.40 ms für 0.1.4. Der Interpreter hat sich in 0.1.5 nicht geändert, abgesehen vom
  Einstiegspunkt, den er bekommt. Die offenen Arbeiten in `CONTRIBUTING.md` halten seit 0.1.1 fest,
  dass einzelne Läufe eines Builds stärker voneinander abweichen als zwei Builds.
- **Eine unveränderte Anfrage an das Programm mit 7 Zeilen** dauert 0.165 bis 0.203 ms gegenüber
  0.141 bis 0.182 ms. Die Bereiche überlappen sich. Im direkten Vergleich lagen die Mediane bei
  0.419 und 0.413 ms gegenüber 0.422 und 0.403 ms, gemessen aus Python mit einer neuen Verbindung
  pro Anfrage.
- **Die erste Anfrage eines frischen Prozesses** dauert 34.98 bis 36.70 ms gegenüber 34.82 bis
  36.07 ms.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.4 Median | 0.1.4 niedrigster und höchster Wert | 0.1.5 Median | 0.1.5 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 35.1 | 33.3 bis 1053.1 | 34.0 | 33.0 bis 49.3 |
| 0.2 Sekunden | 26.6 | 25.2 bis 30.4 | 26.3 | 25.3 bis 40.3 |
| 0.5 Sekunden | 26.6 | 25.2 bis 29.4 | 27.4 | 25.2 bis 40.8 |
| 1.0 Sekunden | 26.6 | 25.3 bis 42.5 | 26.6 | 25.0 bis 41.4 |

### Gewöhnliche Seiten in 0.1.5

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.4 | Schritte pro Anfrage, 0.1.5 | 0.1.4 Median | 0.1.5 Median | 0.1.5 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.158 bis 0.177 | 0.140 bis 0.164 | 0.158 bis 0.224 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.228 bis 0.248 | 0.210 bis 0.255 | 0.265 bis 0.335 | 0.32 bis 0.34 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.314 bis 0.329 | 0.324 bis 0.330 | 0.467 bis 0.538 | 0.50 bis 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.369 bis 0.378 | 0.373 bis 0.402 | 0.416 bis 0.614 | 1.27 bis 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.366 bis 0.368 | 0.346 bis 0.373 | 0.423 bis 0.609 | 1.62 bis 1.64 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.448 bis 0.452 | 0.444 bis 0.458 | 0.483 bis 0.677 | 1.82 bis 1.93 |
| `system.rs` | 101 | 39,664 bis 39,824 | 39,755 bis 39,834 | 0.479 bis 0.563 | 0.478 bis 0.552 | 0.533 bis 0.591 | 1.25 bis 1.30 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.795 bis 0.826 | 0.817 bis 0.845 | 0.920 bis 1.013 | 4.45 bis 4.62 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.017 bis 1.026 | 1.023 bis 1.067 | 1.131 bis 1.213 | 5.25 bis 5.58 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.194 bis 3.248 | 3.168 bis 3.365 | 3.727 bis 4.521 | 26.30 bis 26.57 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.628 bis 9.224 | 8.402 bis 9.015 | 9.644 bis 10.387 | 83.25 bis 86.48 |

- **Die elf Programme antworten so schnell wie in 0.1.4.** Ihre Bereiche überlappen sich, und jedes
  Programm führt dieselbe Zahl von Schritten aus, außer `system.rs`: Es füllt eine `HashMap`, deren
  Hashes von Zufallsbytes ausgehen, deshalb weicht seine Schrittzahl in beiden Versionen von Anfrage
  zu Anfrage ab.

### Derselbe Aufruf auf vier Wegen

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python. Die Phase
misst nur das neue Programm. Die Zahlen von 0.1.4 sind die aus seinem Abschnitt, am selben Tag um
13:06 gemessen, etwa vier Stunden früher.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.296 bis 0.349 | 0.368 bis 0.377 | 0.761 bis 0.874 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.381 bis 0.395 | 0.399 bis 0.412 | 0.564 bis 0.770 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.403 bis 0.414 | 0.420 bis 0.433 | 0.552 bis 0.793 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.106 bis 0.108 | 0.112 bis 0.194 | 0.147 bis 0.269 |
| Browser: GET | `/large` | 196 | 2000 | 0.548 bis 0.552 | 0.575 bis 0.606 | 1.143 bis 1.232 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.580 | 0.609 bis 0.613 | 1.214 bis 1.309 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.607 bis 0.611 | 0.634 bis 0.638 | 1.158 bis 1.241 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.282 bis 0.293 | 0.505 bis 0.538 | 0.617 bis 0.875 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 7.043 bis 7.141 | 7.816 bis 11.679 | 10.368 bis 131.280 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.355 bis 7.504 | 7.794 bis 8.823 | 11.015 bis 37.963 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.427 bis 7.471 | 7.917 bis 8.622 | 10.321 bis 23.509 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.681 bis 6.779 | 7.644 bis 10.121 | 10.591 bis 72.578 |
| Browser: speichern und GET | `/large` | 196 | 200 | 37.292 bis 37.622 | 42.958 bis 47.450 | 53.757 bis 62.141 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.425 bis 37.795 | 48.193 bis 50.585 | 55.525 bis 57.381 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.712 bis 37.957 | 44.717 bis 51.950 | 52.327 bis 70.860 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.197 bis 37.158 | 42.413 bis 45.246 | 53.580 bis 167.931 |

Was die Zahlen sagen:

- **Eine Änderung der kleinen Seite dauert auf jedem Weg so lange wie in 0.1.4,** zum Beispiel 7.04
  bis 7.14 ms gegenüber 7.00 bis 7.06 ms, wie ein Browser sie anfragt.
- **Eine Änderung der großen Seite liegt, wie ein Browser sie anfragt, über die HTTP-API und über
  MCP über HTTP 0.2 bis 0.5 ms höher,** verglichen an den Grenzen der Bereiche: 37.29 bis 37.62 ms
  gegenüber 37.09 bis 37.17 ms, wie ein Browser sie anfragt, und 37.71 bis 37.96 ms gegenüber 37.38
  bis 37.59 ms über MCP über HTTP. Über MCP über die Standardeingabe überlappen sich die Bereiche.
  Der Benchmark, der beide Versionen abwechselnd gemessen hat, zeigt für dasselbe Programm keinen
  Unterschied, 36.35 bis 36.86 ms gegenüber 36.49 bis 36.69 ms.
- **Ein unveränderter Aufruf der kleinen Seite liegt auf den drei Wegen der Schnittstelle 0.002 bis
  0.017 ms höher,** verglichen an den Grenzen der Bereiche: 0.381 bis 0.395 ms gegenüber 0.377 bis
  0.378 ms über die HTTP-API, 0.403 bis 0.414 ms gegenüber 0.401 bis 0.403 ms über MCP über HTTP und
  0.106 bis 0.108 ms gegenüber 0.089 bis 0.106 ms über MCP über die Standardeingabe. Wie ein Browser
  sie anfragt, dauert die kleine Seite 0.296 bis 0.349 ms gegenüber 0.291 bis 0.351 ms, und die
  große Seite weicht auf jedem Weg höchstens 0.004 ms von 0.1.4 ab.

### Der erste Start und die Größe in 0.1.5

| Messung | 0.1.4 | 0.1.5 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.67 bis 14.75 s | 14.53 bis 14.75 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,291,024 Bytes im Checkout, 1,291,176 Bytes wie installiert | 1,321,072 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 6.12 s | 6.37 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 787,551 Bytes | 787,551 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 33.8 bis 35.6 MiB | 35.7 MiB |
| Residenter Speicher des Servers danach | 33.8 bis 35.6 MiB | 35.7 MiB |

Der erste Start dauert so lange wie zuvor, und die vorbereitete Bibliothek ist dieselbe. Die
Binärdatei ist 2 Prozent größer. Über die 2,000 Vorbereitungen des Benchmarks wuchs der Server in
keiner der beiden Versionen. Die Build-Zeit von 0.1.4 ist die für seinen eigenen Abschnitt gemessene.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine

Der ignorierte Test `endurance`, wie im Abschnitt von 0.1.0: Er ändert ein Programm mit 196 Zeilen
(`abstractions.rs`) immer wieder und fragt es an, jede Anfrage ist also eine Vorbereitung. Er lief
dreimal, und vor jedem Lauf wurde die Bibliothek aus dem Page Cache verdrängt. „Ausgelastet“ heißt,
dass während der Messung ein Prozess pro Prozessor, 32 insgesamt, eine Endlosschleife ausführte. Die
Zahlen von 0.1.4 sind die aus seinem Abschnitt, am selben Tag um 13:09 gemessen, etwa vier Stunden
früher.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 78.228 bis 79.187 | 84.133 bis 97.614 | 99.558 bis 106.117 | 877.120 bis 903.681 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 34.263 bis 34.810 | 36.335 bis 36.586 | 43.585 bis 46.641 | 51.424 bis 60.888 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 30.489 bis 30.987 | 36.125 bis 36.202 | 42.672 bis 45.058 | 53.816 bis 56.697 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 61.260 bis 77.515 | 102.069 bis 103.122 | 113.808 bis 116.065 | 127.613 bis 132.931 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 51.918 bis 64.012 | 102.221 bis 102.870 | 114.054 bis 117.254 | 127.160 bis 135.650 |

Was die Zahlen sagen:

- **Vorbereitungen dauern so lange wie in 0.1.4:** 36.3 bis 36.6 ms mit einem Client gegenüber
  36.2 ms, 36.1 bis 36.2 ms mit vier Clients, wie zuvor, und 102 bis 103 ms auf einer ausgelasteten
  Maschine gegenüber 102 bis 104 ms.
- **Ein frischer Analyseprozess braucht 84 bis 98 ms für seine erste Vorbereitung dieses
  Programms,** gegenüber 85 bis 94 ms.

### Speicher über 25,005 Vorbereitungen in 0.1.5

Dieselben drei Läufe von `endurance` lasen die residente Größe jedes Prozesses und seinen anonymen
Speicher aus `/proc/<pid>/smaps_rollup`: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 | 1 | 30.3 bis 30.5 | 58.2 bis 58.4 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.7 bis 98.9 | 130.4 bis 130.7 | 37.5 bis 37.8 |
| 1,001 | 1 | 32.3 bis 32.4 | 1 | 120.0 bis 120.2 | 152.4 bis 152.6 | 59.2 bis 59.3 |
| 3,001 | 1 | 32.6 bis 32.7 | 1 | 120.1 bis 120.5 | 152.8 bis 153.2 | 59.6 bis 59.9 |
| 5,001 | 1 | 32.6 bis 32.7 | 1 | 120.1 bis 120.5 | 152.8 bis 153.2 | 59.5 bis 59.9 |
| 4 | 4 | 42.1 bis 42.9 | 4 | 98.8 bis 99.2 | 438.0 bis 438.5 | 139.1 bis 139.9 |
| 4,004 | 4 | 45.1 bis 45.3 | 4 | 106.7 bis 139.2 | 526.9 bis 560.7 | 227.1 bis 260.9 |
| 12,004 | 4 | 45.1 bis 45.5 | 4 | 119.4 bis 139.6 | 559.7 bis 582.0 | 259.9 bis 282.1 |
| 20,004 | 4 | 45.1 bis 45.5 | 4 | 124.4 bis 139.7 | 564.2 bis 592.7 | 264.3 bis 292.7 |

Was die Zahlen sagen:

- **Der Server belegt so viel Speicher wie in 0.1.4:** 32.6 bis 32.7 MiB nach 5,001 Vorbereitungen
  mit einem Client, gegenüber 32.6 MiB, und 45.1 bis 45.5 MiB mit vier Clients, gegenüber 45.2 bis
  45.9 MiB.
- **Alle Prozesse zusammen belegen mit vier Clients 527 bis 598 MiB, gegenüber 517 bis 574 MiB,**
  über jede Ablesung ab 4,004 Vorbereitungen, auch die nach 8,004 und 16,004, die die Tabelle
  auslässt. Die Bereiche überlappen sich, und 0.1.5 reicht 24 MiB höher. Über dieselben Ablesungen
  belegte ein einzelner Analyseprozess 107 bis 140 MiB, gegenüber 112 bis 140 MiB in 0.1.4: Der höchste Wert ist
  derselbe, und in 0.1.5 lagen bei derselben Ablesung mehr der vier Prozesse nahe daran. Ihr Code
  für eine Seite ohne Formular hat sich bis auf die Suche nach `post` nicht geändert.

### Speicher mit 24 Seiten

Die Phase `pages`, wie im Abschnitt von 0.1.4, ein Lauf pro Version, um 17:51, direkt nach der
Messung `endurance`.

| Gemessen nach | 0.1.4, Server | 0.1.5, Server | 0.1.4, Analyseprozess | 0.1.5, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.3 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.3 MiB | 76.0 MiB | 125.3 MiB | 124.8 MiB |
| der ersten Änderung jeder Seite | 82.6 MiB | 82.4 MiB | 132.4 MiB | 132.3 MiB |
| der zweiten Änderung jeder Seite | 82.9 MiB | 82.7 MiB | 133.1 MiB | 133.3 MiB |

- **24 Seiten belegen so viel Speicher wie in 0.1.4,** im Server und im Analyseprozess. Der
  Server von 0.1.4 belegte auf 0.1 MiB genau so viel wie im Lauf für seinen eigenen Abschnitt.

## 0.1.4

Gemessen am 2026-11-30 zwischen 12:50 und 13:39 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 bis 0.1.3.
0.1.4 ändert den Weg einer Vorbereitung (siehe [`CHANGELOG.md`](CHANGELOG.md)): Der Analyseprozess
schickt die behaltenen Bibliotheksfunktionen einer Seite einmal zum Server und danach nur noch die,
die er hinzugefügt hat, und eine Seite geht an den Analyseprozess, der ihre Funktionen behält, wann
immer dieser frei ist. Der Interpreter sucht eine Funktion in zwei Listen statt in einer.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,291,024 Bytes |
| Verglichen mit | `rusterpret` 0.1.3, wie von crates.io installiert, 1,254,872 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. `measure.py` startet einen Lauf, wenn der Load Average der letzten Minute nicht über 0.9 liegt. Andere Prozesse verbrauchten während der Läufe 0.02 bis 0.03 Prozessoren |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface`, `endurance` und `pages`, auf dem Code, der
veröffentlicht wird, außer dem Vergleich der ersten Anfrage unter der ersten Tabelle, der sagt, wie
er gemessen wurde. Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in
Millisekunden, sofern eine Spalte nichts anderes angibt, außer der Tabelle der Phase `pause` mit 15
Starts pro Zeile und der mit 24 Seiten mit einem Lauf pro Version. Die vorbereiteten Bibliotheken
wurden vor jedem Lauf des Benchmarks und von `endurance` aus dem Page Cache verdrängt. Die Phasen `written`
und `long` liefen für 0.1.4 nicht: Der Zustand des Page Cache steht im Abschnitt von 0.1.1, der
Speicher über 100,000 Vorbereitungen im Abschnitt von 0.1.0.

### Anfragen in 0.1.4

| Messung | Messwerte pro Lauf | 0.1.3 Median | 0.1.3 p95 | 0.1.4 Median | 0.1.4 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.597 bis 6.706 | 7.174 bis 7.535 | 6.583 bis 6.926 | 7.812 bis 10.042 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.405 bis 35.239 | 48.870 bis 50.916 | 34.813 bis 36.151 | 50.482 bis 54.412 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.141 bis 0.178 | 0.177 bis 0.229 | 0.141 bis 0.189 | 0.176 bis 0.220 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 10.042 bis 10.171 | 11.168 bis 11.474 | 6.334 bis 6.566 | 7.323 bis 9.229 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 11.601 bis 11.997 | 12.385 bis 13.218 | 7.985 bis 8.222 | 9.234 bis 11.304 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.218 bis 10.282 | 11.728 bis 14.100 | 10.147 bis 10.341 | 11.763 bis 13.386 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 40.894 bis 41.277 | 46.869 bis 47.417 | 36.134 bis 36.404 | 42.132 bis 42.520 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 28.875 bis 29.298 | 30.379 bis 31.236 | 25.089 bis 25.211 | 26.641 bis 26.966 |
| Anfrage `fib(27)`, interpretiert | 30 | 34.136 bis 34.728 | 35.615 bis 44.645 | 34.212 bis 34.974 | 35.418 bis 43.102 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.525 bis 0.567 | 0.537 bis 0.576 | 0.537 bis 0.545 | 0.547 bis 0.553 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 509.138 bis 528.476 | 529.812 bis 560.361 | 524.708 bis 526.547 | 537.160 bis 553.659 |

Was die Zahlen sagen:

- **Eine Anfrage nach einer Änderung dauert 3.4 bis 5.2 ms weniger:** 6.33 bis 6.57 ms gegenüber
  10.04 bis 10.17 ms beim Programm mit 7 Zeilen, 7.99 bis 8.22 ms gegenüber 11.60 bis 12.00 ms bei
  59 Zeilen, 36.13 bis 36.40 ms gegenüber 40.89 bis 41.28 ms bei 196 Zeilen und 25.09 bis 25.21 ms
  gegenüber 28.88 bis 29.30 ms bei der Seite mit einem Modul. Bei der kleinsten Seite ist das ein
  Drittel weniger. Der Abschnitt von 0.1.3 hatte etwa 0.004 ms für jede behaltene
  Bibliotheksfunktion gemessen, die eine Vorbereitung mitträgt, und 973 davon sind 3.9 ms.
- **Die Antwort mit einer Diagnose dauert so lange wie zuvor,** 10.15 bis 10.34 ms gegenüber 10.22
  bis 10.28 ms. Sie schickt kein Programm.
- **Der Interpreter ist so schnell wie in 0.1.3.** `fib(27)` braucht 34.21 bis 34.97 ms gegenüber
  34.14 bis 34.73 ms, der Benchmark meldet 182.5 bis 186.8 Millionen Schritte pro Sekunde gegenüber
  183.9 bis 187.0 Millionen, und eine Anfrage, die das Schrittlimit stoppt, dauert 524.7 bis
  526.5 ms gegenüber 509.1 bis 528.5 ms. Die Bereiche überlappen sich.
- **Die erste Anfrage eines frischen Prozesses** dauert in dieser Tabelle 34.81 bis 36.15 ms
  gegenüber 34.41 bis 35.24 ms. Ihre erste Vorbereitung schickt jede behaltene Funktion, wie zuvor.
  Ein direkter Vergleich danach startete jedes Programm 100-mal abwechselnd, dreimal, mit
  `examples/calculator.rs` und der Anfrage, sobald die Adresse ausgegeben war: Die Mediane waren
  34.19, 34.30 und 34.18 ms für 0.1.4 gegenüber 34.30, 34.24 und 34.16 ms für 0.1.3. Es gibt keinen
  Unterschied.
- **Eine unveränderte Anfrage an das Programm mit 7 Zeilen** dauert 0.141 bis 0.189 ms gegenüber
  0.141 bis 0.178 ms.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.3 Median | 0.1.3 niedrigster und höchster Wert | 0.1.4 Median | 0.1.4 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 34.8 | 33.3 bis 833.3 | 35.5 | 34.0 bis 52.1 |
| 0.2 Sekunden | 26.5 | 25.4 bis 28.2 | 26.7 | 25.7 bis 40.5 |
| 0.5 Sekunden | 26.9 | 26.0 bis 41.8 | 26.8 | 26.1 bis 27.7 |
| 1.0 Sekunden | 27.3 | 26.2 bis 43.2 | 26.8 | 26.1 bis 28.7 |

### Gewöhnliche Seiten in 0.1.4

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.3 | Schritte pro Anfrage, 0.1.4 | 0.1.3 Median | 0.1.4 Median | 0.1.4 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 447 | 447 | 0.142 bis 0.165 | 0.144 bis 0.180 | 0.169 bis 0.213 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.208 bis 0.229 | 0.213 bis 0.261 | 0.257 bis 0.319 | 0.32 bis 0.34 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,957 | 9,957 | 0.304 bis 0.316 | 0.301 bis 0.318 | 0.337 bis 0.530 | 0.49 bis 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 bis 0.383 | 0.372 bis 0.421 | 0.450 bis 0.627 | 1.25 bis 1.32 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.361 bis 0.369 | 0.368 bis 0.411 | 0.454 bis 0.601 | 1.56 bis 1.66 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 bis 0.511 | 0.451 bis 0.523 | 0.514 bis 0.564 | 1.78 bis 1.87 |
| `system.rs` | 101 | 39,692 bis 39,962 | 39,725 bis 40,045 | 0.475 bis 0.496 | 0.477 bis 0.509 | 0.528 bis 0.583 | 1.26 bis 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.813 bis 0.822 | 0.798 bis 0.849 | 0.905 bis 0.982 | 4.53 bis 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.020 bis 1.028 | 1.024 bis 1.049 | 1.149 bis 1.191 | 5.09 bis 5.48 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.234 bis 3.286 | 3.215 bis 3.284 | 4.266 bis 4.325 | 24.51 bis 26.19 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.580 bis 8.692 | 8.476 bis 8.990 | 9.849 bis 10.158 | 79.23 bis 87.20 |

- **Alle elf Programme antworten so schnell wie in 0.1.3.** Ihre Bereiche überlappen sich, und
  jedes Programm führt dieselbe Zahl von Schritten aus, außer `system.rs`: Es füllt eine
  `HashMap`, deren Hashes von Zufallsbytes ausgehen, deshalb weicht seine Schrittzahl in beiden
  Versionen von Anfrage zu Anfrage ab.

### Derselbe Aufruf auf vier Wegen

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python. Die Phase
misst nur das neue Programm. Die Zahlen von 0.1.3 sind die aus seinem Abschnitt, am Abend davor
gemessen, nach demselben Start der Maschine.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.291 bis 0.351 | 0.364 bis 0.394 | 0.730 bis 0.928 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.377 bis 0.378 | 0.393 bis 0.395 | 0.531 bis 0.576 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.401 bis 0.403 | 0.417 bis 0.421 | 0.558 bis 0.648 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.089 bis 0.106 | 0.095 bis 0.113 | 0.127 bis 0.176 |
| Browser: GET | `/large` | 196 | 2000 | 0.549 bis 0.551 | 0.575 bis 0.584 | 1.037 bis 1.232 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.577 bis 0.578 | 0.602 bis 0.611 | 1.133 bis 1.177 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.608 bis 0.609 | 0.633 bis 0.637 | 1.092 bis 1.215 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.279 bis 0.292 | 0.291 bis 0.538 | 0.455 bis 0.656 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 7.002 bis 7.055 | 7.586 bis 8.468 | 10.313 bis 21.189 |
| HTTP-API: write und run | `/small` | 8 | 200 | 7.336 bis 7.388 | 7.780 bis 8.055 | 10.731 bis 11.196 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 7.431 bis 7.478 | 8.257 bis 8.829 | 10.562 bis 54.539 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 6.668 bis 6.693 | 7.252 bis 7.869 | 10.572 bis 35.866 |
| Browser: speichern und GET | `/large` | 196 | 200 | 37.091 bis 37.168 | 43.678 bis 46.200 | 54.388 bis 59.272 |
| HTTP-API: write und run | `/large` | 196 | 200 | 37.211 bis 37.574 | 45.026 bis 50.365 | 51.474 bis 54.849 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 37.380 bis 37.586 | 48.057 bis 49.165 | 51.682 bis 58.481 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 36.456 bis 37.022 | 42.107 bis 44.128 | 48.312 bis 57.870 |

Was die Zahlen sagen:

- **Eine Änderung dauert auf jedem Weg 3.0 bis 5.4 ms weniger:** 7.00 bis 7.06 ms gegenüber 10.33
  bis 10.71 ms bei der kleinen Seite, wie ein Browser sie anfragt, und 37.09 bis 37.17 ms gegenüber
  41.70 bis 41.98 ms bei der großen. Am wenigsten spart die kleine Seite mit MCP über die
  Standardeingabe, 3.0 bis 3.4 ms, am meisten die große auf demselben Weg, bis zu 5.4 ms.
- **Ein unveränderter Aufruf dauert etwa so lange wie in 0.1.3:** 0.377 bis 0.378 ms über die
  HTTP-API bei der kleinen Seite, wie zuvor. Bei der großen Seite liegen die Mediane auf drei der
  vier Wege 0.002 bis 0.005 ms höher, zum Beispiel 0.577 bis 0.578 ms gegenüber 0.574 bis 0.576 ms
  über die HTTP-API, gemessen an zwei verschiedenen Tagen.

### Der erste Start und die Größe in 0.1.4

| Messung | 0.1.3 | 0.1.4 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.51 bis 14.63 s | 14.16 bis 14.66 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,254,856 Bytes im Checkout, 1,254,872 Bytes wie installiert | 1,291,024 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 5.84 s | 6.12 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 787,733 Bytes | 787,551 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 36.0 bis 38.0 MiB | 33.9 bis 35.7 MiB |
| Residenter Speicher des Servers danach | 36.0 bis 38.0 MiB | 33.9 bis 35.7 MiB |

Der erste Start dauert so lange wie zuvor. Die Binärdatei ist 3 Prozent größer, und die Build-Zeit
von 0.1.3 ist die für seinen eigenen Abschnitt gemessene. Im Benchmark belegt der Server 2.1 bis
2.4 MiB weniger, und über die 2,000 Vorbereitungen wuchs er in keiner der beiden Versionen.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine

Der ignorierte Test `endurance`, wie im Abschnitt von 0.1.0: Er ändert ein Programm mit 196 Zeilen
(`abstractions.rs`) immer wieder und fragt es an, jede Anfrage ist also eine Vorbereitung. Er lief
dreimal, und vor jedem Lauf wurde die Bibliothek aus dem Page Cache verdrängt. „Ausgelastet“ heißt,
dass während der Messung ein Prozess pro Prozessor, 32 insgesamt, eine Endlosschleife ausführte. Die
Zahlen von 0.1.3 sind die aus seinem Abschnitt.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 78.198 bis 78.687 | 85.496 bis 94.477 | 103.671 bis 105.657 | 849.806 bis 914.037 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 32.580 bis 34.827 | 36.206 bis 36.237 | 42.266 bis 43.177 | 50.059 bis 50.944 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 30.364 bis 31.093 | 36.098 bis 36.183 | 42.129 bis 42.994 | 53.530 bis 55.050 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 54.379 bis 67.119 | 102.102 bis 104.030 | 113.748 bis 114.840 | 124.003 bis 132.979 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 53.320 bis 54.439 | 102.048 bis 102.342 | 114.679 bis 115.688 | 131.573 bis 137.088 |

Was die Zahlen sagen:

- **Vorbereitungen dauern 9 bis 14 Prozent weniger als in 0.1.3:** 36.2 ms mit einem Client
  gegenüber 40.8 bis 41.5 ms, 36.1 bis 36.2 ms mit vier Clients gegenüber 41.8 bis 42.0 ms und 102
  bis 104 ms auf einer ausgelasteten Maschine gegenüber 114 bis 116 ms.
- **Ein frischer Analyseprozess braucht 85 bis 94 ms für seine erste Vorbereitung dieses
  Programms,** gegenüber 87 bis 97 ms.
- **Die langsamste Vorbereitung auf einer ausgelasteten Maschine dauerte 137 ms, die langsamste
  überhaupt 0.91 Sekunden.** Letztere ist die erste eines Laufs, wenn die Bibliothek nicht im Page
  Cache liegt und von der Festplatte gelesen wird.

### Speicher über 25,005 Vorbereitungen in 0.1.4

Dieselben drei Läufe von `endurance` lasen die residente Größe jedes Prozesses und seinen anonymen
Speicher aus `/proc/<pid>/smaps_rollup`: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 bis 27.8 | 1 | 30.5 | 58.2 bis 58.3 | 12.7 |
| 1 | 1 | 31.6 bis 31.7 | 1 | 98.7 bis 98.8 | 130.4 bis 130.5 | 37.4 bis 37.5 |
| 1,001 | 1 | 32.2 bis 32.3 | 1 | 120.0 bis 120.9 | 152.3 bis 153.2 | 59.0 bis 59.9 |
| 3,001 | 1 | 32.6 | 1 | 120.1 bis 121.0 | 152.7 bis 153.6 | 59.3 bis 60.2 |
| 5,001 | 1 | 32.6 | 1 | 120.1 bis 121.0 | 152.7 bis 153.6 | 59.4 bis 60.2 |
| 4 | 4 | 42.8 bis 42.9 | 4 | 98.4 bis 99.0 | 437.7 bis 438.7 | 139.1 bis 139.9 |
| 4,004 | 4 | 45.2 bis 45.3 | 4 | 112.4 bis 137.8 | 516.5 bis 544.0 | 216.4 bis 244.3 |
| 12,004 | 4 | 45.2 bis 45.9 | 4 | 112.6 bis 135.6 | 535.6 bis 554.0 | 235.5 bis 253.8 |
| 20,004 | 4 | 45.2 bis 45.9 | 4 | 116.0 bis 139.2 | 544.9 bis 563.4 | 245.1 bis 263.1 |

Was die Zahlen sagen:

- **Vor der ersten Anfrage belegen der Server und sein Analyseprozess zusammen 58 MiB,** wie in
  0.1.3.
- **Mit einem Client belegt der Server nach 5,001 Vorbereitungen 32.6 MiB, gegenüber 36.0 MiB,**
  und der Analyseprozess 120 bis 121 MiB gegenüber 121 bis 124 MiB.
- **Mit vier Clients belegt der Server 45 bis 46 MiB, gegenüber 51 bis 57 MiB in 0.1.3,** und alle
  Prozesse zusammen 517 bis 574 MiB gegenüber 616 bis 674 MiB. Wie im Abschnitt von 0.1.3 umfassen
  diese Bereiche jede Ablesung ab 4,004 Vorbereitungen, auch die nach 8,004 und 16,004, die die
  Tabelle auslässt. Der Server liest die behaltenen Funktionen einer Seite nicht mehr bei jeder
  Vorbereitung neu ein.

### Speicher mit 24 Seiten

Die Phase `pages`, wie im Abschnitt von 0.1.0: ein Ordner mit 24 Seiten, gebaut aus neun der
Testprogramme, jede Seite einmal angefragt und dann zweimal geändert, mit dem anonymen Speicher des
Analyseprozesses und des Servers nach jeder Seite. Ein Lauf pro Version, um 13:38.

| Gemessen nach | 0.1.3, Server | 0.1.4, Server | 0.1.3, Analyseprozess | 0.1.4, Analyseprozess |
| --- | ---: | ---: | ---: | ---: |
| der ersten Seite | 7.1 MiB | 7.1 MiB | 26.8 MiB | 26.8 MiB |
| der ersten Vorbereitung aller 24 Seiten | 76.2 MiB | 76.3 MiB | 125.7 MiB | 114.7 MiB |
| der ersten Änderung jeder Seite | 84.0 MiB | 82.6 MiB | 132.9 MiB | 133.7 MiB |
| der zweiten Änderung jeder Seite | 85.5 MiB | 82.9 MiB | 133.6 MiB | 134.4 MiB |

- **24 Seiten belegen im Server so viel Speicher wie zuvor,** etwa 3 MiB für jede. Die erste
  Vorbereitung jeder Seite schickt noch alle behaltenen Funktionen, und der Server hält für jede
  Seite eine eigene Kopie davon, weil der Analyseprozess die Funktionen jeder Seite getrennt behält.
  Die Änderungen danach fügen weniger hinzu: 6.6 MiB über zwei Änderungen jeder Seite, gegenüber
  9.3 MiB.
- **Eine gemeinsame Kopie für die Seiten eines Analyseprozesses** würde die 3 MiB pro Seite senken.
  Sie steht in den offenen Arbeiten.

## 0.1.3

Gemessen am 2026-11-29 zwischen 20:04 und 20:59 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1 und 0.1.2.
0.1.3 korrigiert den Interpreter (siehe [`CHANGELOG.md`](CHANGELOG.md)). Was sich auf dem Weg einer
Anfrage geändert hat: Vor `run` ruft der Interpreter auf, was die Laufzeitumgebung der Bibliothek
aufruft, um sich den Haupt-Thread zu merken, und nach `run` deren Aufräumen, zusammen 439 Schritte.
Eine Funktion wird mit einem Frame aufgerufen, der für ihre eigenen Werte ausgerichtet ist, und ein
Aufruf über einen Zeiger vergleicht die Zahl seiner Argumente. Was sich in der Vorbereitung einer
Seite geändert hat: Jeder direkte Aufruf wird mit der Funktion verglichen, die er aufruft, und 973
übersetzte Bibliotheksfunktionen werden behalten statt 924, weil die Funktionen, die um eine Seite
herum laufen, dazugehören.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,254,856 Bytes |
| Verglichen mit | `rusterpret` 0.1.2, wie von crates.io installiert, 1,213,952 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. `measure.py` startet einen Lauf, wenn der Load Average der letzten Minute nicht über 0.9 liegt. Andere Prozesse verbrauchten während der Läufe 0.02 bis 0.05 Prozessoren |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface` und `endurance`, auf dem Code, der veröffentlicht wird,
außer dem einen Vergleich der behaltenen Bibliotheksfunktionen unter der ersten Tabelle, der sagt,
wie er gemessen wurde, und der ersten Serie am Ende. Jede Tabelle nennt den niedrigsten und den
höchsten Wert von drei Läufen, in Millisekunden, sofern eine Spalte nichts anderes angibt. Die
vorbereiteten Bibliotheken wurden vor jedem Lauf des Benchmarks und von `endurance` aus dem Page
Cache verdrängt. Die Phasen `written`, `pages` und `long` liefen für 0.1.3 nicht: Der Zustand des
Page Cache steht im Abschnitt von 0.1.1, der Speicher mit 24 Seiten und über 100,000 Vorbereitungen
im Abschnitt von 0.1.0.

### Anfragen in 0.1.3

| Messung | Messwerte pro Lauf | 0.1.2 Median | 0.1.2 p95 | 0.1.3 Median | 0.1.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.599 bis 6.740 | 7.265 bis 7.744 | 6.589 bis 6.656 | 7.124 bis 10.048 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 33.520 bis 34.345 | 49.916 bis 50.994 | 34.589 bis 34.883 | 51.127 bis 51.900 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.144 bis 0.161 | 0.185 bis 0.212 | 0.155 bis 0.177 | 0.187 bis 0.228 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 9.681 bis 9.886 | 10.325 bis 17.139 | 9.975 bis 10.071 | 10.898 bis 11.370 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 11.317 bis 11.620 | 12.517 bis 19.381 | 11.708 bis 11.991 | 12.633 bis 13.255 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.249 bis 10.332 | 14.295 bis 17.875 | 10.288 bis 10.387 | 11.726 bis 15.085 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 40.398 bis 40.799 | 45.177 bis 47.377 | 41.153 bis 41.209 | 46.390 bis 47.120 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 28.528 bis 28.762 | 30.205 bis 30.719 | 29.049 bis 29.600 | 30.460 bis 31.862 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.358 bis 33.444 | 34.673 bis 48.406 | 33.186 bis 33.834 | 35.062 bis 41.851 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.524 bis 0.565 | 0.544 bis 0.578 | 0.501 bis 0.571 | 0.512 bis 0.578 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 511.849 bis 515.973 | 520.269 bis 532.361 | 519.938 bis 525.301 | 525.236 bis 539.782 |

Was die Zahlen sagen:

- **Der Interpreter ist so schnell wie in 0.1.2.** `fib(27)` braucht 33.19 bis 33.83 ms gegenüber
  33.36 bis 33.44 ms, und der Benchmark meldet 188.7 bis 192.6 Millionen Schritte pro Sekunde für
  0.1.3 und 191.0 bis 191.4 Millionen für 0.1.2.
- **Eine Anfrage nach einer Änderung dauert 0.1 bis 1.1 ms länger:** 9.98 bis 10.07 ms gegenüber
  9.68 bis 9.89 ms beim Programm mit 7 Zeilen, 11.71 bis 11.99 ms gegenüber 11.32 bis 11.62 ms bei
  59 Zeilen, 41.15 bis 41.21 ms gegenüber 40.40 bis 40.80 ms bei 196 Zeilen und 29.05 bis 29.60 ms
  gegenüber 28.53 bis 28.76 ms bei der Seite mit einem Modul. Nur die Antwort mit einer Diagnose
  dauert so lange wie zuvor, 10.29 bis 10.39 ms gegenüber 10.25 bis 10.33 ms.
- **Die Ursache ist die Zahl der behaltenen Bibliotheksfunktionen.** Eine vorbereitete Seite trägt
  sie alle vom Analyseprozess zum Server, bei jeder Vorbereitung, und 0.1.3 behält von Anfang an
  973, wo es in 0.1.2 924 waren: Die Funktionen, die um eine Seite herum laufen, sind 49 mehr. Die
  Datei, die sie im Cache-Ordner hält, hat 787,733 Bytes gegenüber 716,455. Ein direkter Vergleich
  nach der Serie hat das bestätigt: Ein kleiner Client änderte das Programm mit 7 Zeilen als
  einzige Seite eines Servers 300-mal pro Wert, drei Werte hintereinander, zweimal pro Version,
  nachdem die Dateien der Bibliothek von Anfang bis Ende gelesen worden waren. Dann wurde die Seite
  einmal durch das Programm mit 196 Zeilen ersetzt, wodurch der Analyseprozess 242 Funktionen mehr
  behält, und das Programm mit 7 Zeilen wurde erneut geändert. In 0.1.2 dauerte eine Vorbereitung
  davor 8.8 bis 9.2 ms und danach 9.8 bis 10.0 ms, in 0.1.3 davor 8.9 bis 9.5 ms und danach 10.1
  bis 10.6 ms. Das sind 0.7 bis 1.2 ms für 242 Funktionen in beiden Versionen, etwa 0.004 ms für
  jede, und 0.2 ms für die 49, die 0.1.3 hinzufügt. Das erklärt, was die kleinen Seiten länger
  brauchen. Das Programm mit 196 Zeilen und die Seite mit einem Modul brauchen 0.3 bis 1.1 ms
  länger, und für das, was über 0.2 ms hinausgeht, wurde keine Ursache eingegrenzt. Die behaltenen
  Funktionen einmal zu senden statt jedes Mal, ist jetzt der erste Punkt der offenen Arbeiten.
- **Die erste Anfrage eines frischen Prozesses dauert 0.2 bis 1.4 ms länger,** 34.59 bis 34.88 ms
  gegenüber 33.52 bis 34.35 ms, aus demselben Grund.
- **Eine Anfrage, die das Schrittlimit stoppt, dauert 520 bis 525 ms gegenüber 512 bis 516 ms.**
  Das sind 1 bis 3 Prozent mehr für dieselben 100,000,000 Schritte, wo `fib(27)` keinen Unterschied
  zeigt. Die Ursache wurde nicht eingegrenzt.
- **Eine unveränderte Anfrage an das Programm mit 7 Zeilen** dauert 0.155 bis 0.177 ms gegenüber
  0.144 bis 0.161 ms. Die Bereiche überlappen sich. Die Tabelle der vier Wege weiter unten misst
  dasselbe mit weniger Streuung.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.2 Median | 0.1.2 niedrigster und höchster Wert | 0.1.3 Median | 0.1.3 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 33.8 | 33.0 bis 943.7 | 34.6 | 33.6 bis 46.6 |
| 0.2 Sekunden | 26.2 | 24.4 bis 39.6 | 26.0 | 25.3 bis 28.5 |
| 0.5 Sekunden | 26.6 | 25.6 bis 40.7 | 27.8 | 26.0 bis 43.0 |
| 1.0 Sekunden | 26.3 | 25.4 bis 41.7 | 27.0 | 25.0 bis 42.2 |

- **Nach einer Pause dauert die erste Anfrage 26.0 bis 27.8 ms gegenüber 26.2 bis 26.6 ms,**
  zwischen 0.2 ms weniger und 1.2 ms mehr.

### Gewöhnliche Seiten in 0.1.3

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.2 | Schritte pro Anfrage, 0.1.3 | 0.1.2 Median | 0.1.3 Median | 0.1.3 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 8 | 447 | 0.136 bis 0.140 | 0.149 bis 0.191 | 0.185 bis 0.228 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,980 | 0.222 bis 0.245 | 0.213 bis 0.223 | 0.317 bis 0.329 | 0.32 bis 0.34 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,518 | 9,957 | 0.308 bis 0.322 | 0.303 bis 0.322 | 0.354 bis 0.458 | 0.50 bis 0.52 |
| `abstractions.rs` | 196 | 25,233 | 25,672 | 0.359 bis 0.408 | 0.372 bis 0.377 | 0.612 bis 0.621 | 1.31 bis 1.38 |
| `shapes.rs` | 169 | 26,086 | 26,525 | 0.359 bis 0.392 | 0.348 bis 0.395 | 0.400 bis 0.562 | 1.66 bis 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,693 | 0.433 bis 0.480 | 0.480 bis 0.488 | 0.527 bis 0.593 | 1.80 bis 1.91 |
| `system.rs` | 101 | 39,225 bis 39,332 | 39,743 bis 39,862 | 0.466 bis 0.483 | 0.479 bis 0.481 | 0.514 bis 0.522 | 1.24 bis 1.30 |
| `details.rs` | 212 | 82,898 | 83,337 | 0.787 bis 0.800 | 0.782 bis 0.842 | 0.868 bis 0.986 | 4.28 bis 4.55 |
| `collections.rs` | 127 | 130,466 | 130,905 | 0.997 bis 1.040 | 1.011 bis 1.022 | 1.065 bis 1.170 | 5.13 bis 5.57 |
| `math.rs` | 189 | 392,109 | 392,548 | 3.243 bis 3.263 | 3.241 bis 3.255 | 3.440 bis 4.281 | 25.80 bis 26.07 |
| `integers.rs` | 214 | 1,148,522 | 1,148,961 | 8.464 bis 8.515 | 8.463 bis 8.587 | 9.511 bis 9.966 | 77.69 bis 88.63 |

Was die Zahlen sagen:

- **Jedes Programm führt 439 Schritte mehr aus,** die Schritte der Bibliothek vor und nach `run`.
  Für die kleinste Seite sind das 447 Schritte statt 8.
- **Die kleinste Seite braucht 0.149 bis 0.191 ms gegenüber 0.136 bis 0.140 ms.** Ihre drei Läufe
  ergaben 0.149, 0.191 und 0.178 ms. Die nächste Tabelle nennt den Preis der 439 Schritte mit
  weniger Streuung.
- **Zehn der elf Programme antworten so schnell wie in 0.1.2.** Ihre Bereiche überlappen sich oder
  berühren sich, wie die von `numbers.rs`.

### Derselbe Aufruf auf vier Wegen

Die Phase `interface`, wie im Abschnitt von 0.1.2: ein Server mit `--api` und einer mit
`rusterpret mcp` auf einem Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und
`abstractions.rs` mit 196 Zeilen, auf vier Wegen angefragt von einem Client in Python.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.298 bis 0.350 | 0.365 bis 0.402 | 0.649 bis 0.915 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.377 bis 0.378 | 0.392 bis 0.395 | 0.646 bis 0.746 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.403 bis 0.404 | 0.425 bis 0.436 | 0.575 bis 0.658 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.090 bis 0.109 | 0.096 bis 0.228 | 0.133 bis 0.274 |
| Browser: GET | `/large` | 196 | 2000 | 0.546 bis 0.548 | 0.591 bis 0.596 | 0.945 bis 1.152 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.574 bis 0.576 | 0.596 bis 0.598 | 1.173 bis 1.217 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.603 bis 0.606 | 0.628 bis 0.634 | 1.066 bis 1.457 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.279 bis 0.293 | 0.300 bis 0.547 | 0.374 bis 0.639 |

Die erste Anfrage nach einer Änderung:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 10.326 bis 10.708 | 11.998 bis 12.478 | 14.363 bis 20.668 |
| HTTP-API: write und run | `/small` | 8 | 200 | 10.659 bis 10.783 | 12.026 bis 13.408 | 23.635 bis 26.055 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 10.654 bis 10.708 | 11.752 bis 12.791 | 14.751 bis 16.103 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 9.691 bis 10.052 | 11.706 bis 12.649 | 24.510 bis 40.040 |
| Browser: speichern und GET | `/large` | 196 | 200 | 41.703 bis 41.979 | 48.130 bis 50.249 | 55.241 bis 59.428 |
| HTTP-API: write und run | `/large` | 196 | 200 | 41.830 bis 42.117 | 53.665 bis 54.784 | 58.252 bis 65.006 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 41.776 bis 41.931 | 48.416 bis 54.497 | 57.762 bis 64.813 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 40.736 bis 41.818 | 44.452 bis 46.685 | 53.456 bis 58.950 |

Was die Zahlen sagen:

- **Ein unveränderter Aufruf dauert 0.006 bis 0.021 ms länger als in 0.1.2, auf jedem Weg.** Über
  die HTTP-API braucht die kleine Seite 0.377 bis 0.378 ms gegenüber 0.370 bis 0.371 ms und die
  große 0.574 bis 0.576 ms gegenüber 0.558 bis 0.562 ms. Mit MCP über die Standardeingabe, wo keine
  Verbindung geöffnet wird, braucht die kleine Seite 0.090 bis 0.109 ms gegenüber 0.084 bis
  0.102 ms. Das ist der Preis für den Start und das Ende der Laufzeitumgebung um jede Seite, 2
  Prozent eines Aufrufs über HTTP und 7 Prozent eines Aufrufs über die Standardeingabe.
- **Eine Änderung dauert auf sieben der acht Wege bis zu 0.8 ms länger,** wie im Benchmark: 10.33
  bis 10.71 ms gegenüber 10.19 bis 10.25 ms bei der kleinen Seite, wie ein Browser sie anfragt, und
  41.70 bis 41.98 ms gegenüber 41.02 bis 41.18 ms bei der großen. Der achte, die große Seite mit
  MCP über die Standardeingabe, fiel 0.5 bis 0.6 ms schneller aus, 40.74 bis 41.82 ms gegenüber
  41.32 bis 42.32 ms.

### Der erste Start und die Größe in 0.1.3

| Messung | 0.1.2 | 0.1.3 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.54 bis 14.78 s | 13.70 bis 14.55 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 1,213,016 Bytes im Checkout, 1,213,952 Bytes wie installiert | 1,254,856 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 5.59 s | 5.84 s |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | 716,455 Bytes | 787,733 Bytes |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 35.0 bis 36.7 MiB | 37.1 bis 37.9 MiB |
| Residenter Speicher des Servers danach | 35.1 bis 36.8 MiB | 36.8 bis 37.9 MiB |

Der erste Start dauert so lange wie zuvor, und die vorbereitete Bibliothek ist dieselbe. Die
Binärdatei ist 3 Prozent größer. Im Benchmark belegt der Server vor den 2,000 Vorbereitungen 0.4 bis
2.9 MiB mehr, und über sie hinweg wuchs er nicht: um 0.00, -0.18 und -0.17 KiB pro Vorbereitung in
den drei Läufen, gegenüber 0.05 bis 0.06 KiB in 0.1.2. Die Build-Zeit von 0.1.2 ist die für seinen
eigenen Abschnitt gemessene.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine

Der ignorierte Test `endurance`, wie im Abschnitt von 0.1.0: Er ändert ein Programm mit 196 Zeilen
(`abstractions.rs`) immer wieder und fragt es an, jede Anfrage ist also eine Vorbereitung. Er lief
dreimal, und vor jedem Lauf wurde die Bibliothek aus dem Page Cache verdrängt. „Ausgelastet“ heißt,
dass während der Messung ein Prozess pro Prozessor, 32 insgesamt, eine Endlosschleife ausführte.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 77.103 bis 79.250 | 86.863 bis 97.490 | 102.483 bis 103.660 | 900.037 bis 904.282 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 38.445 bis 38.994 | 40.845 bis 41.540 | 45.941 bis 48.175 | 55.341 bis 67.197 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 35.337 bis 35.758 | 41.818 bis 42.002 | 49.718 bis 51.504 | 64.212 bis 69.248 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 67.838 bis 78.571 | 114.367 bis 116.118 | 136.716 bis 141.756 | 146.430 bis 157.942 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 56.908 bis 66.795 | 114.034 bis 115.048 | 139.234 bis 140.377 | 153.844 bis 160.994 |

Was die Zahlen sagen:

- **Vorbereitungen dauern bis zu 2 Prozent länger als in 0.1.2:** 40.8 bis 41.5 ms mit einem Client
  gegenüber 40.8 bis 41.2 ms, 41.8 bis 42.0 ms mit vier Clients gegenüber 41.3 bis 41.6 ms und 114
  bis 116 ms auf einer ausgelasteten Maschine gegenüber 112 bis 114 ms.
- **Ein frischer Analyseprozess braucht 87 bis 97 ms für seine erste Vorbereitung dieses
  Programms,** gegenüber 86 bis 94 ms.
- **Die langsamste Vorbereitung auf einer ausgelasteten Maschine dauerte 161 ms, die langsamste
  überhaupt 0.90 Sekunden.** Letztere ist die erste eines Laufs, wenn die Bibliothek nicht im Page
  Cache liegt und von der Festplatte gelesen wird.

### Speicher über 25,005 Vorbereitungen in 0.1.3

Dieselben drei Läufe von `endurance` lasen die residente Größe jedes Prozesses und seinen anonymen
Speicher aus `/proc/<pid>/smaps_rollup`: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 | 1 | 30.4 bis 30.5 | 58.1 bis 58.2 | 12.7 |
| 1 | 1 | 31.6 bis 31.7 | 1 | 98.9 | 130.6 | 37.5 bis 37.7 |
| 1,001 | 1 | 35.6 bis 35.7 | 1 | 123.2 bis 124.1 | 158.8 bis 159.7 | 65.5 bis 66.4 |
| 3,001 | 1 | 36.0 | 1 | 123.0 bis 124.2 | 159.0 bis 160.2 | 65.6 bis 66.8 |
| 5,001 | 1 | 36.0 | 1 | 120.7 bis 124.2 | 156.7 bis 160.2 | 63.3 bis 66.9 |
| 4 | 4 | 42.2 bis 42.3 | 4 | 98.6 bis 99.1 | 437.1 bis 437.7 | 138.6 bis 138.9 |
| 4,004 | 4 | 53.4 bis 57.1 | 4 | 132.4 bis 155.2 | 621.4 bis 647.3 | 321.7 bis 347.4 |
| 12,004 | 4 | 52.7 bis 54.5 | 4 | 132.4 bis 155.9 | 623.1 bis 648.8 | 323.4 bis 348.8 |
| 20,004 | 4 | 55.0 bis 56.4 | 4 | 132.4 bis 155.9 | 635.4 bis 672.3 | 335.3 bis 372.3 |

Was die Zahlen sagen:

- **Vor der ersten Anfrage belegen der Server und sein Analyseprozess zusammen 58 MiB,** wie in
  0.1.2.
- **Mit einem Client ist der Server 0.7 MiB größer,** 35.6 bis 36.0 MiB gegenüber 34.9 bis
  35.3 MiB, und der Analyseprozess hat 120 bis 124 MiB wie zuvor.
- **Mit vier Clients belegt der Server 51 bis 57 MiB,** gegenüber 45 bis 56 MiB in 0.1.2, und alle
  Prozesse zusammen 616 bis 674 MiB gegenüber 574 bis 653 MiB. Beide Bereiche überlappen sich mit
  denen von 0.1.2 und reichen 1 und 22 MiB höher. Eine vorbereitete Seite ist um die 49 Funktionen
  größer, und der Server hält eine pro Seite.
- **Für 0.1.3 nicht gemessen:** der Speicher über 100,000 Vorbereitungen und mit 24 Seiten.

### Eine erste Serie und was sie gezeigt hat

Der Benchmark war schon einmal gelaufen, zwischen 16:52 und 17:04 desselben Tages, auf dem Code, wie
er damals war, mit den Aufrufen der Laufzeitumgebung um eine Seite herum und ohne die späteren
Korrekturen. Er zeigte die beiden Kosten dieser Version früh: Der niedrigste Wert von 5,000
unveränderten Anfragen lag bei 0.132 bis 0.135 ms gegenüber 0.127 bis 0.128 ms, und eine Anfrage
nach einer Änderung des Programms mit 7 Zeilen dauerte 9.99 bis 10.04 ms gegenüber 9.76 bis
9.78 ms. Danach wurde der Analyseprozess so geändert, dass er die Funktionen um eine Seite herum
einmal sucht statt bei jeder Vorbereitung. Die Serie oben zeigt, dass das die zweiten Kosten nicht
beseitigt hat, und der Vergleich unter der ersten Tabelle zeigt, wo sie liegen.

## 0.1.2

Gemessen am 2026-11-29 zwischen 13:20 und 14:09 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.1. 0.1.2 bringt
die Schnittstelle für Programme mit, einen MCP-Server und eine HTTP-API (siehe
[`CHANGELOG.md`](CHANGELOG.md)). Der Interpreter und die Vorbereitung einer Seite sind die von 0.1.1.
Was sich auf dem Weg einer Anfrage geändert hat: Der Server behält die letzten 2,000 Zeilen seines
Logs, und er liest eine Anfrage in zwei Schritten, den Kopf und, für die Schnittstelle, den Body.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 1,213,016 Bytes |
| Verglichen mit | `rusterpret` 0.1.1, wie von crates.io installiert, 934,376 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. `measure.py` startet einen Lauf, wenn der Load Average der letzten Minute nicht über 0.9 liegt. Einen Moment später abgelesen, nachdem die Bibliotheken aus dem Page Cache verdrängt worden waren, betrug er 0.70 bis 0.87 am Anfang der sechs Läufe des Vergleichs. Andere Prozesse verbrauchten während dieser Läufe 0.03 bis 0.06 Prozessoren und während der anderen Läufe 0.02 bis 0.03 Prozessoren |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `interface` und `endurance`, auf dem Code, der veröffentlicht wird.
Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden, sofern
eine Spalte nichts anderes angibt. Die vorbereiteten Bibliotheken wurden vor jedem Lauf des
Benchmarks und von `endurance` aus dem Page Cache verdrängt. Die Phasen `written` und `pages` liefen
für 0.1.2 nicht, und `long` nur über 8,000 Vorbereitungen, für den Vergleich am Ende dieses
Abschnitts: Der Zustand des Page Cache steht im Abschnitt von 0.1.1, der Speicher mit 24 Seiten und
über 100,000 Vorbereitungen im Abschnitt von 0.1.0.

### Anfragen in 0.1.2

| Messung | Messwerte pro Lauf | 0.1.1 Median | 0.1.1 p95 | 0.1.2 Median | 0.1.2 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.490 bis 6.603 | 7.353 bis 9.541 | 6.507 bis 6.652 | 7.443 bis 10.816 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 33.544 bis 34.130 | 46.563 bis 50.830 | 33.736 bis 34.411 | 35.335 bis 51.355 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.131 bis 0.154 | 0.161 bis 0.198 | 0.139 bis 0.180 | 0.169 bis 0.234 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 9.787 bis 9.882 | 10.659 bis 19.618 | 9.433 bis 9.911 | 10.816 bis 11.837 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 11.501 bis 11.593 | 12.008 bis 27.747 | 11.367 bis 11.563 | 12.208 bis 13.136 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.186 bis 10.434 | 12.557 bis 16.141 | 10.294 bis 10.324 | 11.467 bis 13.922 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 40.689 bis 40.914 | 46.995 bis 47.408 | 40.195 bis 41.050 | 46.889 bis 48.271 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 28.471 bis 28.652 | 30.074 bis 30.931 | 28.762 bis 29.184 | 30.336 bis 30.854 |
| Anfrage `fib(27)`, interpretiert | 30 | 32.907 bis 33.402 | 34.541 bis 38.281 | 33.726 bis 33.853 | 34.700 bis 43.618 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.554 bis 0.601 | 0.564 bis 0.617 | 0.574 bis 0.597 | 0.582 bis 0.603 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 504.249 bis 519.016 | 520.237 bis 536.349 | 500.970 bis 513.433 | 520.437 bis 533.186 |

Was die Zahlen sagen:

- **Eine Anfrage dauert so lange wie in 0.1.1.** Die erste Anfrage eines frischen Prozesses dauert
  33.7 bis 34.4 ms gegenüber 33.5 bis 34.1 ms, eine Anfrage nach einer Änderung 9.4 bis 9.9 ms beim
  Programm mit 7 Zeilen gegenüber 9.8 bis 9.9 ms und 40.2 bis 41.1 ms beim Programm mit 196 Zeilen
  gegenüber 40.7 bis 40.9 ms. Eine Anfrage, die das Schrittlimit stoppt, dauert 501 bis 513 ms
  gegenüber 504 bis 519 ms. Alle diese Bereiche überlappen sich.
- **Zwei Zeilen liegen über dem Bereich von 0.1.1.** Die Seite mit einem Modul brauchte 28.76 bis
  29.18 ms gegenüber 28.47 bis 28.65 ms, das sind 0.4 bis 2.5 Prozent mehr, und `fib(27)` 33.73 bis
  33.85 ms gegenüber 32.91 bis 33.40 ms, das sind 1 bis 3 Prozent mehr. Der Interpreter hat
  denselben Quellcode, und die Ursache wurde nicht eingegrenzt. Das Programm ist 30 Prozent größer,
  und zwei Builds eines Quellcodes haben sich schon ebenso stark unterschieden (siehe den Abschnitt
  von 0.1.1). In der ersten Serie dieser Version, die am Ende dieses Abschnitts beschrieben ist,
  hatte `fib(27)` 33.3 bis 33.8 ms gebraucht, gegenüber 33.1 bis 33.5 ms.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile.

| Pause vor der ersten Anfrage | 0.1.1 Median | 0.1.1 niedrigster und höchster Wert | 0.1.2 Median | 0.1.2 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 33.4 | 32.3 bis 877.8 | 33.2 | 31.8 bis 49.5 |
| 0.2 Sekunden | 25.5 | 24.6 bis 39.9 | 25.2 | 24.8 bis 41.7 |
| 0.5 Sekunden | 25.5 | 24.8 bis 28.0 | 26.0 | 24.2 bis 39.2 |
| 1.0 Sekunden | 26.0 | 24.9 bis 26.8 | 25.8 | 24.8 bis 27.4 |

- **Nach einer Pause dauert die erste Anfrage so lange wie in 0.1.1,** 25.2 bis 26.0 ms gegenüber
  25.5 bis 26.0 ms.

### Gewöhnliche Seiten in 0.1.2

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.1 | Schritte pro Anfrage, 0.1.2 | 0.1.1 Median | 0.1.2 Median | 0.1.2 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 8 | 8 | 0.129 bis 0.176 | 0.146 bis 0.162 | 0.189 bis 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.197 bis 0.201 | 0.209 bis 0.250 | 0.239 bis 0.310 | 0.32 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,518 | 9,518 | 0.288 bis 0.324 | 0.313 bis 0.315 | 0.488 bis 0.515 | 0.48 bis 0.53 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.361 bis 0.398 | 0.364 bis 0.401 | 0.441 bis 0.612 | 1.30 bis 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.342 bis 0.383 | 0.357 bis 0.384 | 0.436 bis 0.597 | 1.61 bis 1.68 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 bis 0.473 | 0.428 bis 0.447 | 0.481 bis 0.730 | 1.83 bis 1.89 |
| `system.rs` | 101 | 39,225 bis 39,488 | 39,338 bis 39,488 | 0.452 bis 0.500 | 0.464 bis 0.508 | 0.537 bis 0.542 | 1.28 bis 1.34 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.762 bis 0.812 | 0.772 bis 0.822 | 0.901 bis 0.943 | 4.40 bis 4.66 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.992 bis 1.021 | 0.994 bis 1.038 | 1.082 bis 1.129 | 5.22 bis 5.45 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.119 bis 3.141 | 3.168 bis 3.317 | 3.971 bis 4.345 | 24.29 bis 25.00 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.396 bis 8.831 | 8.402 bis 8.758 | 9.503 bis 9.885 | 77.20 bis 85.13 |

Was die Zahlen sagen:

- **Jedes Programm führt dieselben Schritte aus wie in 0.1.1.** `system.rs` füllt eine `HashMap`,
  deren Hashes von Zufallsbytes ausgehen, seine Schrittzahl weicht deshalb in beiden Versionen von
  Anfrage zu Anfrage ab.
- **Neun der elf Programme antworten so schnell wie in 0.1.1.** Ihre Bereiche überlappen sich.
- **Zwei liegen darüber:** `waiting.rs` mit 0.209 bis 0.250 ms gegenüber 0.197 bis 0.201 ms und
  `math.rs` mit 3.17 bis 3.32 ms gegenüber 3.12 bis 3.14 ms. In der ersten Serie dieser Version
  hatten vier andere Programme um bis zu 0.065 ms darüber gelegen und diese beiden nicht,
  Unterschiede dieser Größe sind also keine Eigenschaft der Version. Der Weg einer Anfrage ist zwar
  länger geworden, weil jede Zeile des Logs behalten und eine Anfrage in zwei Schritten gelesen
  wird, aber nicht um einen Betrag, den diese Läufe zeigen können.

### Derselbe Aufruf auf vier Wegen

Die Phase `interface` startet einen Server mit `--api` und einen mit `rusterpret mcp` auf einem
Ordner mit zwei Seiten, `examples/calculator.rs` mit 8 Zeilen und `abstractions.rs` mit 196 Zeilen,
und fragt jede Seite auf vier Wegen an: wie ein Browser, über die HTTP-API, mit MCP über HTTP und
mit MCP über die Standardeingabe. Der Client ist Python mit `http.client`. Über HTTP öffnet er für
jede Anfrage eine neue Verbindung, weil Rusterpret die Verbindung nach jeder Antwort schließt. Über
die Standardeingabe schreibt er eine Zeile und liest eine. Die Zeiten der API und von MCP schließen
das Schreiben und Lesen des JSON im Client ein.

Eine unveränderte Seite:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: GET | `/small` | 8 | 2000 | 0.289 bis 0.343 | 0.357 bis 0.379 | 0.671 bis 0.803 |
| HTTP-API: run | `/small` | 8 | 2000 | 0.370 bis 0.371 | 0.385 bis 0.387 | 0.558 bis 0.617 |
| MCP über HTTP: run | `/small` | 8 | 2000 | 0.397 bis 0.398 | 0.417 bis 0.425 | 0.569 bis 0.749 |
| MCP über die Standardeingabe: run | `/small` | 8 | 2000 | 0.084 bis 0.102 | 0.091 bis 0.197 | 0.124 bis 0.273 |
| Browser: GET | `/large` | 196 | 2000 | 0.535 | 0.558 bis 0.569 | 0.962 bis 1.131 |
| HTTP-API: run | `/large` | 196 | 2000 | 0.558 bis 0.562 | 0.583 bis 0.587 | 1.075 bis 1.157 |
| MCP über HTTP: run | `/large` | 196 | 2000 | 0.590 bis 0.592 | 0.620 bis 0.623 | 1.126 bis 1.304 |
| MCP über die Standardeingabe: run | `/large` | 196 | 2000 | 0.258 bis 0.284 | 0.294 bis 0.518 | 0.344 bis 0.626 |

Die erste Anfrage nach einer Änderung. Von Hand heißt das „die Datei speichern, dann anfragen“. Über
die Schnittstelle sind es zwei Aufrufe, `write` und `run`, und die Zeit ist die beider Aufrufe:

| Weg | Seite | Zeilen | Aufrufe pro Lauf | Median | p95 | Höchster Wert |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Browser: speichern und GET | `/small` | 8 | 200 | 10.192 bis 10.245 | 11.966 bis 12.975 | 14.444 bis 38.070 |
| HTTP-API: write und run | `/small` | 8 | 200 | 10.476 bis 10.527 | 11.823 bis 11.972 | 14.096 bis 29.398 |
| MCP über HTTP: write und run | `/small` | 8 | 200 | 10.446 bis 10.665 | 11.491 bis 13.163 | 14.253 bis 157.888 |
| MCP über die Standardeingabe: write und run | `/small` | 8 | 200 | 9.320 bis 9.489 | 11.538 bis 11.967 | 13.064 bis 50.224 |
| Browser: speichern und GET | `/large` | 196 | 200 | 41.021 bis 41.177 | 46.993 bis 47.501 | 56.339 bis 59.198 |
| HTTP-API: write und run | `/large` | 196 | 200 | 41.251 bis 41.780 | 47.261 bis 49.043 | 56.042 bis 58.826 |
| MCP über HTTP: write und run | `/large` | 196 | 200 | 41.282 bis 41.826 | 48.879 bis 52.078 | 55.709 bis 62.469 |
| MCP über die Standardeingabe: write und run | `/large` | 196 | 200 | 41.323 bis 42.323 | 45.237 bis 46.222 | 55.628 bis 63.575 |

Was die Zahlen sagen:

- **Über die HTTP-API dauert ein Aufruf 0.02 bis 0.08 ms länger als die Anfrage eines Browsers, mit
  MCP über HTTP 0.05 bis 0.11 ms länger.** Die Antwort wird in JSON verpackt, und bei MCP zweimal,
  als strukturierter Inhalt und als Text.
- **MCP über die Standardeingabe ist der schnellste Weg:** 0.08 bis 0.10 ms bei der kleinen Seite
  und 0.26 bis 0.28 ms bei der großen, weil keine Verbindung geöffnet wird.
- **Eine Änderung kostet auf jedem Weg etwa dasselbe.** Bei der großen Seite brauchen alle vier Wege
  41.0 bis 42.3 ms. Bei der kleinen Seite brauchen die drei Wege über HTTP 10.2 bis 10.7 ms und die
  Standardeingabe 9.3 bis 9.5 ms, das sind 0.7 bis 1.3 ms weniger. Was die Zeit kostet, ist die
  Vorbereitung, und es ist dieselbe Vorbereitung.
- **Diese Zeiten schließen den Client ein, und der ist hier Python.** Der Client des Benchmarks, in
  Rust geschrieben, braucht 0.14 bis 0.18 ms für eine Anfrage an eine kleine vorbereitete Seite
  (erste Tabelle), wo dieser 0.29 bis 0.34 ms braucht.

### Der erste Start und die Größe in 0.1.2

| Messung | 0.1.1 | 0.1.2 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 13.96 bis 14.81 s | 14.13 bis 14.63 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Release-Binärdatei | 934,160 Bytes im Checkout, 934,376 Bytes wie installiert | 1,213,016 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 3.91 s | 5.59 s |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 34.3 bis 34.5 MiB | 35.1 bis 36.7 MiB |
| Residenter Speicher des Servers danach | 34.4 bis 34.6 MiB | 35.2 bis 36.8 MiB |

Der erste Start dauert so lange wie zuvor. Die Binärdatei ist 30 Prozent größer, und ihr Build
dauert 1.7 Sekunden länger: Die Schnittstelle macht etwa 2,800 Zeilen des Programms aus, mit den
Beschreibungen und den Schemas der Operationen als Text. Im Benchmark belegt der Server 0.6 bis
2.4 MiB mehr. Über die 2,000 Vorbereitungen wuchs er in beiden Versionen um 0.05 bis 0.06 KiB pro
Vorbereitung. Die Build-Zeit von 0.1.1 ist die für seinen eigenen Abschnitt gemessene.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine

Der ignorierte Test `endurance`, wie im Abschnitt von 0.1.0: Er ändert ein Programm mit 196 Zeilen
(`abstractions.rs`) immer wieder und fragt es an, jede Anfrage ist also eine Vorbereitung. Er lief
dreimal, zwischen 13:39 und 14:09, und vor jedem Lauf wurde die Bibliothek aus dem Page Cache
verdrängt. „Ausgelastet“ heißt, dass während der Messung ein Prozess pro Prozessor, 32 insgesamt,
eine Endlosschleife ausführte.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 76.802 bis 78.192 | 85.659 bis 93.947 | 99.675 bis 104.302 | 882.123 bis 904.586 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 38.533 bis 39.358 | 40.820 bis 41.156 | 46.663 bis 47.932 | 58.672 bis 63.471 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 34.539 bis 35.541 | 41.341 bis 41.625 | 50.103 bis 51.128 | 61.651 bis 67.826 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 70.262 bis 79.358 | 112.617 bis 114.330 | 134.920 bis 138.472 | 142.276 bis 147.643 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 60.421 bis 64.624 | 112.392 bis 113.780 | 136.225 bis 138.349 | 152.062 bis 155.881 |

Was die Zahlen sagen:

- **Vorbereitungen dauern so lange wie in 0.1.1:** 40.8 bis 41.2 ms mit einem Client gegenüber 40.8
  bis 41.6 ms, 41.3 bis 41.6 ms mit vier Clients gegenüber 41.6 bis 41.8 ms und 112 bis 114 ms auf
  einer ausgelasteten Maschine gegenüber 113 bis 116 ms.
- **Ein frischer Analyseprozess braucht 86 bis 94 ms für seine erste Vorbereitung dieses
  Programms,** wie in 0.1.1.
- **Die langsamste Vorbereitung auf einer ausgelasteten Maschine dauerte 156 ms, die langsamste
  überhaupt 0.90 Sekunden.** Letztere ist die erste eines Laufs, wenn die Bibliothek nicht im Page
  Cache liegt und von der Festplatte gelesen wird. Die Frist einer Analyse, 30 Sekunden, ist das
  33-Fache davon.

### Speicher über 25,005 Vorbereitungen in 0.1.2

Dieselben drei Läufe von `endurance` lasen die residente Größe jedes Prozesses und seinen anonymen
Speicher aus `/proc/<pid>/smaps_rollup`: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 bis 27.8 | 1 | 30.0 bis 30.1 | 57.7 bis 57.9 | 12.4 |
| 1 | 1 | 31.3 bis 31.4 | 1 | 98.3 bis 98.4 | 129.7 | 36.8 bis 36.9 |
| 1,001 | 1 | 34.9 bis 35.0 | 1 | 123.0 bis 123.2 | 158.0 bis 158.2 | 64.8 bis 65.0 |
| 3,001 | 1 | 35.3 | 1 | 123.1 bis 123.3 | 158.5 bis 158.6 | 65.2 bis 65.4 |
| 5,001 | 1 | 35.3 | 1 | 123.2 bis 123.8 | 158.5 bis 159.0 | 65.3 bis 65.8 |
| 4 | 4 | 40.3 bis 41.1 | 4 | 98.0 bis 98.5 | 433.0 bis 434.8 | 135.2 bis 136.2 |
| 4,004 | 4 | 44.8 bis 55.1 | 4 | 131.1 bis 153.0 | 573.9 bis 630.2 | 274.5 bis 331.1 |
| 12,004 | 4 | 48.9 bis 52.6 | 4 | 131.7 bis 153.3 | 619.5 bis 641.5 | 319.6 bis 342.1 |
| 20,004 | 4 | 48.0 bis 54.3 | 4 | 132.9 bis 153.4 | 637.8 bis 652.5 | 337.8 bis 353.1 |

Was die Zahlen sagen:

- **Der Speicher ist der von 0.1.1.** Vor der ersten Anfrage belegen der Server und sein
  Analyseprozess zusammen 58 MiB. Mit vier Clients belegten alle Prozesse zusammen 574 bis 653 MiB,
  gegenüber 592 bis 644 MiB in 0.1.1, und der Server 45 bis 56 MiB gegenüber 46 bis 54 MiB. Das
  sind der niedrigste und der höchste Wert der fünf Ablesungen jedes Laufs, von denen die Tabelle
  drei zeigt.
- **Mit einem Client ist der Server in `endurance` 0.4 bis 0.8 MiB größer:** 34.9 bis 35.3 MiB
  gegenüber 34.5 MiB. Der Ring des Logs, der höchstens 512 KiB fasst, ist ein Teil davon.
- **Der Analyseprozess blieb in diesen Läufen bei einer Größe,** 123.0 bis 123.8 MiB bei jeder
  Ablesung mit einem Client, wo die Läufe von 0.1.1 etwa 122 oder etwa 140 MiB gezeigt hatten. 0.1.2
  ändert nichts daran, was ein Analyseprozess behält, das sagt also mehr über die Läufe als über
  die Version.
- **Für 0.1.2 nicht gemessen:** der Speicher über 100,000 Vorbereitungen und mit 24 Seiten.

### Eine erste Serie und was sie gefunden hat

Dieselben Phasen waren schon einmal gelaufen, zwischen 11:52 und 12:48 desselben Tages, auf dem
Code, wie er damals war. Der Speicher des Servers mit vier Clients passte nicht zu 0.1.1:

| Messung | 0.1.1 | 0.1.2, erste Serie | 0.1.2 wie veröffentlicht |
| --- | ---: | ---: | ---: |
| Server mit vier Clients, Ablesungen von `endurance` ab 4,004 Vorbereitungen, MiB | 46.1 bis 53.9 | 75.2 bis 79.6 | 44.8 bis 56.0 |
| Server nach 4,000 und 8,000 Vorbereitungen mit vier Clients, ein kurzer Lauf der Phase `long`, MiB | 48.6 bis 53.5 | 81.1 | 48.9 bis 51.5 |
| Dasselbe, wenn das Behalten der Zeilen des Logs abgeschaltet ist, MiB | | 47.0 | |

Der Server dieser ersten Form behielt jede Zeile seines Logs als eigene Allokation, vorgenommen im
Thread der Anfrage. Ohne die behaltenen Zeilen belegte der Server 47.0 MiB, so viel, wie 0.1.1 in
`endurance` belegt, sie waren also die Ursache. Das Log wurde in einen Ring verlegt, der einmal
angelegt wird (siehe [`CHANGELOG.md`](CHANGELOG.md)), und jede Phase wurde erneut gemessen. Jede
Zahl dieses Abschnitts, die nicht als Zahl der ersten Serie bezeichnet ist, stammt aus der zweiten.

## 0.1.1

Gemessen am 2026-11-29 zwischen 06:57 und 07:54 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.1.0. 0.1.1 behält
die Bibliotheksfunktionen einer Panic, die ein Analyseprozess bei jedem Start übersetzte, im
Cache-Ordner (siehe [`CHANGELOG.md`](CHANGELOG.md)). Der Interpreter ist der von 0.1.0.

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 934,160 Bytes |
| Verglichen mit | `rusterpret` 0.1.0, wie von crates.io installiert, 902,496 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. `measure.py` startet einen Lauf, wenn der Load Average der letzten Minute nicht über 0.9 liegt. Einen Moment später abgelesen, nachdem die Bibliotheken aus dem Page Cache verdrängt worden waren, betrug er 0.13 bis 0.92 am Anfang der sechs Läufe des Vergleichs. Andere Prozesse verbrauchten während dieser Läufe 0.03 bis 0.05 Prozessoren und während der anderen Läufe 0.03 bis 0.08 Prozessoren |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Alles in diesem Abschnitt wurde mit `measure.py` aus dem Repository gemessen, mit den Phasen
`benchmarks`, `pause`, `starts`, `written` und `endurance`, auf dem Code, der veröffentlicht wird.
Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden, sofern
eine Spalte nichts anderes angibt. Die vorbereiteten Bibliotheken wurden vor jedem Lauf aus dem Page
Cache verdrängt, außer wo „geschrieben“ dabeisteht. Die Phasen `pages` und `long` liefen für 0.1.1
nicht: Was sie messen, der Speicher mit 24 Seiten und über 100,000 Vorbereitungen, steht im Abschnitt
von 0.1.0.

### Anfragen in 0.1.1

| Messung | Messwerte pro Lauf | 0.1.0 Median | 0.1.0 p95 | 0.1.1 Median | 0.1.1 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.455 bis 6.709 | 6.928 bis 8.810 | 6.381 bis 6.622 | 7.479 bis 9.788 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 114.529 bis 115.512 | 129.948 bis 135.918 | 33.469 bis 33.782 | 47.513 bis 50.722 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.143 bis 0.170 | 0.181 bis 0.215 | 0.132 bis 0.154 | 0.168 bis 0.199 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 9.833 bis 9.926 | 10.827 bis 11.892 | 9.772 bis 9.865 | 10.387 bis 11.252 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 11.505 bis 11.734 | 12.579 bis 13.219 | 11.507 bis 11.618 | 12.291 bis 15.305 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.223 bis 10.459 | 10.954 bis 14.203 | 10.215 bis 10.305 | 15.347 bis 15.651 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 40.803 bis 41.783 | 46.902 bis 50.051 | 40.798 bis 41.252 | 47.137 bis 48.004 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 29.801 bis 29.963 | 31.607 bis 32.523 | 28.690 bis 29.092 | 30.421 bis 31.277 |
| Anfrage `fib(27)`, interpretiert | 30 | 32.979 bis 33.423 | 34.077 bis 34.785 | 33.349 bis 33.490 | 34.596 bis 36.365 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.568 bis 0.628 | 0.573 bis 0.632 | 0.566 bis 0.628 | 0.576 bis 0.634 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 509.149 bis 521.256 | 520.632 bis 530.378 | 513.234 bis 517.875 | 526.030 bis 528.806 |

Was die Zahlen sagen:

- **Die erste Anfrage eines frischen Prozesses dauert 33.5 bis 33.8 ms statt 114.5 bis 115.5 ms.**
  Das ist wieder die Zeit von 0.0.3, die im Vergleich von 0.1.0 bei 34.3 bis 35.1 ms lag. Der
  Analyseprozess liest die Bibliotheksfunktionen einer Panic aus dem Cache-Ordner, statt sie zu
  übersetzen.
- **Eine Anfrage nach einer Änderung dauert so lange wie in 0.1.0.** Die Bereiche überlappen sich
  beim Programm mit 7 Zeilen, beim Programm mit 59 Zeilen, beim Typfehler und beim Programm mit 196
  Zeilen. Die Seite mit einem Modul war 0.7 bis 1.3 ms schneller. In 0.1.1 ist nichts bekannt, was
  das erklärt, und es wird nicht als Gewinn ausgegeben. Das 95. Perzentil des Typfehlers beträgt
  15.3 bis 15.7 ms gegenüber 11.0 bis 14.2 ms. Für 0.1.0 allein lag dieser Wert in dessen eigenem
  Vergleich bei 11.0 bis 18.2 ms, diese Zeile schwankt also stärker, als sich die beiden Versionen
  unterscheiden.
- **`fib(27)` dauert so lange wie in 0.1.0,** 33.3 bis 33.5 ms gegenüber 33.0 bis 33.4 ms, und
  ebenso eine Anfrage, die das Schrittlimit stoppt.

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet, gemessen von der Phase `pause`:
15 Starts des Servers mit `examples/calculator.rs` pro Zeile, beide Bibliotheken im Zustand
„verdrängt“ aus dem Abschnitt von 0.1.0.

| Pause vor der ersten Anfrage | 0.1.0 Median | 0.1.0 niedrigster und höchster Wert | 0.1.1 Median | 0.1.1 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 115.7 | 108.4 bis 961.1 | 34.4 | 32.8 bis 58.5 |
| 0.2 Sekunden | 22.1 | 20.0 bis 29.1 | 25.9 | 24.5 bis 27.3 |
| 0.5 Sekunden | 24.4 | 23.4 bis 34.0 | 26.0 | 25.4 bis 28.0 |
| 1.0 Sekunden | 24.1 | 21.8 bis 35.8 | 26.7 | 25.4 bis 29.1 |

- **Sofort gesendet, ist die erste Anfrage 81 ms schneller. Nach einer Pause ist sie 1.6 bis 3.8 ms
  langsamer.** In 0.1.0 war die Übersetzung beim Start zugleich die erste Arbeit des Compilers im
  Analyseprozess, und eine Anfrage, die später kam, fand den Compiler warm vor. In 0.1.1 ist die
  erste Anfrage die erste Arbeit des Compilers. Betroffen ist nur die erste Vorbereitung eines
  Analyseprozesses.

### Gewöhnliche Seiten in 0.1.1

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.1.0 | Schritte pro Anfrage, 0.1.1 | 0.1.0 Median | 0.1.1 Median | 0.1.1 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 8 | 8 | 0.129 bis 0.144 | 0.131 bis 0.178 | 0.146 bis 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.198 bis 0.236 | 0.202 bis 0.225 | 0.230 bis 0.290 | 0.33 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,518 | 9,518 | 0.299 bis 0.308 | 0.304 bis 0.344 | 0.369 bis 0.485 | 0.51 bis 0.54 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.353 bis 0.420 | 0.355 bis 0.358 | 0.408 bis 0.590 | 1.28 bis 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.338 bis 0.349 | 0.346 bis 0.352 | 0.404 bis 0.571 | 1.60 bis 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 bis 0.425 | 0.427 bis 0.456 | 0.476 bis 0.556 | 1.83 bis 1.90 |
| `system.rs` | 101 | 39,379 bis 39,486 | 39,462 bis 39,488 | 0.451 bis 0.458 | 0.450 bis 0.461 | 0.512 bis 0.540 | 1.24 bis 1.32 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.769 bis 0.802 | 0.775 bis 0.795 | 0.912 bis 0.946 | 4.31 bis 4.54 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.978 bis 0.982 | 0.983 bis 0.989 | 1.025 bis 1.078 | 4.93 bis 5.27 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.100 bis 3.170 | 3.181 bis 3.466 | 4.109 bis 4.555 | 24.40 bis 26.72 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.348 bis 8.431 | 8.508 bis 9.162 | 9.842 bis 10.406 | 79.42 bis 83.74 |

Was die Zahlen sagen:

- **Jedes Programm führt dieselben Schritte aus wie in 0.1.0.** `system.rs` füllt eine `HashMap`,
  deren Hashes von Zufallsbytes ausgehen, seine Schrittzahl weicht deshalb in beiden Versionen von
  Anfrage zu Anfrage ab.
- **Neun der elf Programme antworten so schnell wie in 0.1.0.** Ihre Bereiche überlappen sich oder
  liegen höchstens 0.002 ms auseinander.
- **Die beiden Programme, die am meisten rechnen, fielen langsamer aus.** `integers.rs` brauchte
  8.508 bis 9.162 ms gegenüber 8.348 bis 8.431 ms und `math.rs` 3.181 bis 3.466 ms gegenüber 3.100
  bis 3.170 ms. In zwei der drei Läufe liegt jedes 0.3 bis 2.7 Prozent über 0.1.0, im dritten Lauf
  8.7 bis 11.8 Prozent. Der Interpreter hat in beiden Versionen denselben Quellcode. Verglichen
  werden zwei Builds von `rusterpret`, das installierte 0.1.0 und der Build von 0.1.1 im Checkout,
  und Builds desselben Quellcodes haben sich schon früher unterschieden: Im Vergleich von 0.1.0
  brauchte der Build von 0.1.0 im Checkout 8.452 bis 8.633 ms für `integers.rs` und 3.200 bis
  3.235 ms für `math.rs`. Die beiden gewöhnlichen Läufe von 0.1.1 brauchten so viel oder weniger.
  Der dritte Lauf, der für `integers.rs` und für `math.rs` nicht derselbe Lauf war, ist nicht
  erklärt.

### Der erste Start, die Größe und eine geschriebene Bibliothek

| Messung | 0.1.0 | 0.1.1 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.23 bis 14.73 s | 14.15 bis 14.62 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 104,683,038 Bytes | 104,683,038 Bytes |
| Datei der übersetzten Bibliotheksfunktionen im Cache-Ordner | keine | 716,455 Bytes |
| Release-Binärdatei | 902,376 Bytes im Checkout, 902,496 Bytes wie installiert | 934,160 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 3.89 s | 3.91 s |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 34.3 bis 35.4 MiB | 34.3 bis 35.3 MiB |
| Residenter Speicher des Servers danach | 34.4 bis 35.5 MiB | 34.4 bis 35.4 MiB |

Der erste Start dauert so lange wie zuvor. Die Binärdatei ist 3.5 Prozent größer, und im Cache-Ordner
liegt eine weitere Datei von 0.7 MB, die der erste Analyseprozess schreibt, nachdem die Adresse
ausgegeben ist. Über die 2,000 Vorbereitungen wuchs der Server in beiden Versionen um 0.05 bis
0.06 KiB pro Vorbereitung. Die Build-Zeit von 0.1.0 ist die für seinen eigenen Abschnitt gemessene,
und sein Speicher ist der aus den drei Läufen gegen das installierte 0.1.0 hier.

Derselbe Benchmark, bei dem die Bibliothek von 0.1.1 vor jedem Lauf neu geschrieben wurde, das ist
der Zustand „geschrieben“ aus dem Abschnitt von 0.1.0, gegenüber dem Zustand „verdrängt“ der Tabellen
oben:

| Messung | Messwerte pro Lauf | Verdrängt, Median | Verdrängt, p95 | Geschrieben, Median | Geschrieben, p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.381 bis 6.622 | 7.479 bis 9.788 | 6.404 bis 6.472 | 9.443 bis 9.975 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 33.469 bis 33.782 | 47.513 bis 50.722 | 31.763 bis 32.523 | 45.922 bis 46.644 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.132 bis 0.154 | 0.168 bis 0.199 | 0.129 bis 0.174 | 0.163 bis 0.207 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 9.772 bis 9.865 | 10.387 bis 11.252 | 8.596 bis 9.122 | 10.712 bis 11.056 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 11.507 bis 11.618 | 12.291 bis 15.305 | 10.602 bis 10.885 | 11.336 bis 11.806 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.215 bis 10.305 | 15.347 bis 15.651 | 8.627 bis 8.754 | 9.521 bis 10.345 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 40.798 bis 41.252 | 47.137 bis 48.004 | 37.975 bis 38.299 | 43.230 bis 44.674 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 28.690 bis 29.092 | 30.421 bis 31.277 | 26.425 bis 26.561 | 28.447 bis 30.083 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.349 bis 33.490 | 34.596 bis 36.365 | 32.963 bis 33.426 | 34.529 bis 43.845 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.566 bis 0.628 | 0.576 bis 0.634 | 0.575 bis 0.605 | 0.586 bis 0.613 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 513.234 bis 517.875 | 526.030 bis 528.806 | 505.621 bis 515.513 | 528.263 bis 538.261 |

- **Der Page Cache entscheidet weiterhin über 0.6 bis 3.3 ms einer Vorbereitung,** wie der Abschnitt
  von 0.1.0 festgestellt hat. Mit einer gerade geschriebenen Bibliothek dauert eine Anfrage nach
  einer Änderung 8.6 bis 9.1 ms beim Programm mit 7 Zeilen statt 9.8 bis 9.9 ms und 38.0 bis 38.3 ms
  beim Programm mit 196 Zeilen statt 40.8 bis 41.3 ms. Die Tabellen oben zeigen für beide Versionen
  den langsameren Zustand.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine

Der ignorierte Test `endurance`, wie im Abschnitt von 0.1.0: Er ändert ein Programm mit 196 Zeilen
(`abstractions.rs`) immer wieder und fragt es an, jede Anfrage ist also eine Vorbereitung. Er lief
dreimal, zwischen 07:24 und 07:54, und vor jedem Lauf wurde die Bibliothek aus dem Page Cache
verdrängt. „Ausgelastet“ heißt, dass während der Messung ein Prozess pro Prozessor, 32 insgesamt,
eine Endlosschleife ausführte.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 75.498 bis 78.939 | 85.620 bis 94.458 | 102.509 bis 106.378 | 951.939 bis 998.948 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 37.831 bis 39.077 | 40.772 bis 41.558 | 47.095 bis 49.318 | 56.903 bis 69.641 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 35.999 bis 36.130 | 41.642 bis 41.761 | 49.374 bis 51.861 | 66.937 bis 72.508 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 66.355 bis 81.839 | 113.171 bis 115.549 | 136.839 bis 139.486 | 142.882 bis 159.965 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 52.444 bis 76.778 | 113.504 bis 114.451 | 132.790 bis 137.693 | 154.865 bis 157.531 |

Was die Zahlen sagen:

- **Ein frischer Analyseprozess braucht 86 bis 94 ms für seine erste Vorbereitung dieses Programms,
  statt 156 bis 158 ms.** Er übersetzt nicht mehr zuerst die Bibliotheksfunktionen einer Panic. Jede
  spätere Vorbereitung dauert 41 bis 42 ms, wie in 0.1.0.
- **Vier Clients bremsen einander nicht.** Jeder hat einen eigenen Analyseprozess, und der Median
  beträgt 41.6 bis 41.8 ms gegenüber 40.8 bis 41.6 ms mit einem Client.
- **Auf einer ausgelasteten Maschine dauert eine Vorbereitung 2.7- bis 2.8-mal so lange,** 113 bis
  116 ms, und die langsamste der 4,500 dauerte 160 ms.
- **Die langsamste Vorbereitung überhaupt dauerte 1.00 Sekunden.** Es ist die erste eines Laufs,
  wenn die Bibliothek nicht im Page Cache liegt und von der Festplatte gelesen wird. Die Frist einer
  Analyse, 30 Sekunden, ist das 30-Fache davon.

### Speicher über 25,005 Vorbereitungen

Dieselben drei Läufe von `endurance` lasen die residente Größe jedes Prozesses und seinen anonymen
Speicher aus `/proc/<pid>/smaps_rollup`: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.4 bis 27.5 | 1 | 29.9 bis 30.0 | 57.3 bis 57.5 | 12.4 |
| 1 | 1 | 31.1 | 1 | 98.1 bis 98.2 | 129.2 bis 129.3 | 36.8 |
| 1,001 | 1 | 34.5 | 1 | 122.6 bis 142.0 | 157.1 bis 176.6 | 64.3 bis 83.7 |
| 3,001 | 1 | 34.5 | 1 | 121.7 bis 142.0 | 156.2 bis 176.5 | 63.5 bis 83.7 |
| 5,001 | 1 | 34.5 | 1 | 122.7 bis 141.5 | 157.2 bis 176.0 | 64.4 bis 83.1 |
| 4 | 4 | 40.8 bis 40.9 | 4 | 98.0 bis 98.4 | 433.5 bis 433.6 | 135.9 bis 136.1 |
| 4,004 | 4 | 46.1 bis 53.0 | 4 | 129.3 bis 153.5 | 592.3 bis 615.7 | 293.4 bis 317.2 |
| 12,004 | 4 | 48.2 bis 53.9 | 4 | 129.4 bis 153.0 | 611.6 bis 637.4 | 312.4 bis 338.4 |
| 20,004 | 4 | 48.4 bis 52.4 | 4 | 131.4 bis 153.5 | 618.4 bis 643.9 | 319.9 bis 344.7 |

Was die Zahlen sagen:

- **Ein Analyseprozess, der noch keine Seite vorbereitet hat, belegt 30 MiB statt 123 bis 124 MiB.**
  Er hat die Bibliotheksfunktionen einer Panic aus einer Datei gelesen und den Compiler noch nicht
  laufen lassen. Der Server und dieser Prozess belegen vor der ersten Anfrage zusammen 57 MiB, statt
  151 bis 152 MiB.
- **Eine Seite, 5,000-mal geändert, kostet keinen Speicher.** Nach den ersten tausend Vorbereitungen
  bleibt der Server bei 34.5 MiB. Sein Analyseprozess wächst ebenfalls nicht, bleibt aber nicht mehr
  bei einer Größe: Bei den fünf Ablesungen jedes Laufs, von denen die Tabelle drei zeigt, hatte er
  121.4 bis 142.0 MiB, entweder etwa 122 MiB oder etwa 140 MiB, in einem Lauf beides. In 0.1.0 war
  er bei 126.3 bis 126.5 MiB geblieben. Warum er jetzt zwei Größen hat, wurde nicht untersucht.
- **Mit vier Clients belegten alle Prozesse zusammen 592 bis 644 MiB,** gegenüber 587 bis 658 MiB in
  0.1.0, und jeder Analyseprozess 129 bis 154 MiB.
- **Für 0.1.1 nicht gemessen:** der Speicher über 100,000 Vorbereitungen und mit 24 Seiten. 0.1.1
  ändert nichts daran, was der Server oder ein Analyseprozess zwischen Vorbereitungen behält.

## 0.1.0

Gemessen am 2026-11-29 zwischen 00:27 und 02:03 auf der unter 0.0.3 beschriebenen Linux-Maschine, mit
derselben Toolchain und nach demselben Start der Maschine wie die Messungen von 0.0.3. 0.1.0 wickelt
nach einer Panic den Stack ab, behält übersetzte Bibliotheksfunktionen zwischen Vorbereitungen und
begrenzt die Zeit einer Analyse (siehe [`CHANGELOG.md`](CHANGELOG.md)).

| Umgebung | Wert |
| --- | --- |
| Maschine | AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Arbeitsspeicher |
| System | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, läuft seit dem Neustart vom 2026-11-28 um 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Build | Profil `release` mit den Standardwerten von cargo, Binärdatei von 902,376 Bytes |
| Verglichen mit | `rusterpret` 0.0.3, wie von crates.io installiert, 758,008 Bytes |
| Limits | 100,000,000 Schritte, 1,000 verschachtelte Aufrufe, ein Stack von 4 MiB und ein Heap von 64 MiB pro Anfrage |
| Last | ruhig. Der Load Average der letzten Minute betrug 0.83 bis 0.88 am Anfang der sechs Läufe des Vergleichs und 1.05 bis 1.23 an ihrem Ende, und das ist der Benchmark selbst. Andere Prozesse verbrauchten während der Läufe 0.03 bis 0.04 Prozessoren |
| Prozessortakt | Governor `schedutil` mit `acpi-cpufreq`: Der Prozessor senkt seinen Takt, wenn er nichts zu tun hat |

Jede Tabelle nennt den niedrigsten und den höchsten Wert von drei Läufen, in Millisekunden, sofern eine
Spalte nichts anderes angibt.

### Wie 0.1.0 verglichen wurde

Derselbe Benchmark, der des Checkouts von 0.1.0, lief abwechselnd gegen das installierte 0.0.3 und
gegen den neuen Build: 0.0.3, 0.1.0, 0.0.3, 0.1.0, 0.0.3, 0.1.0. Mit `RUSTERPRET_BINARY=<program>`
starten die Tests dieses Programm statt des von cargo gebauten. Ein Skript startete jeden Lauf, und
es tat drei Dinge, die die früheren Messungen nicht taten:

- Es wartete, bis der Load Average der letzten Minute unter 0.9 lag.
- Es verdrängte vor jedem Lauf die vorbereiteten Standardbibliotheken beider Versionen aus dem Page
  Cache, aus dem Grund, den der nächste Abschnitt nennt.
- Es zählte die Prozessorzeit jedes Prozesses der Maschine zusammen, der nicht zum Lauf gehörte, und
  teilte sie durch die Dauer des Laufs. In den sechs Läufen des Vergleichs verbrauchten andere
  Prozesse 0.03 bis 0.04 Prozessoren.

### Der Page Cache verändert jede Vorbereitung

Der Analyseprozess blendet die vorbereitete Standardbibliothek für jede Vorbereitung ein. Wie lange
eine Vorbereitung dauert, hängt davon ab, wie die Dateien der Bibliothek in den Page Cache des Systems
gekommen sind. Drei Zustände wurden mit demselben Benchmark gemessen, drei Läufe pro Version und
Zustand, insgesamt 15 Läufe. 0.0.3 wurde im dritten Zustand nicht gemessen.

- **Verdrängt:** Die Bibliothek wird vor dem Lauf aus dem Page Cache verdrängt (`posix_fadvise` mit
  `POSIX_FADV_DONTNEED`), die Analyseprozesse berühren sie also als Erste, Speicherseite für
  Speicherseite.
- **Geschrieben:** Der Ordner der Bibliothek wird vor dem Lauf gelöscht und der Server einmal
  gestartet, die Bibliothek wurde also wenige Sekunden zuvor geschrieben und nie verdrängt.
- **Verdrängt und gelesen:** Die Bibliothek wird vor dem Lauf verdrängt und dann einmal gelesen, jede
  Datei von Anfang bis Ende.

„Verdrängt“ sind die sechs Läufe des Vergleichs, zwischen 00:27 und 00:42. „Geschrieben“ wurde
zwischen 00:42 und 00:49 für 0.1.0 und zwischen 01:26 und 01:34 für 0.0.3 gemessen, „verdrängt und
gelesen“ zwischen 01:34 und 01:41. Die ersten Starts, die erste Anfrage nach einer Pause und die
Messung `endurance` liefen dazwischen, die beiden Skripte für den Speicher danach. Nie liefen zwei
Messungen gleichzeitig.

Die Mediane:

| Messung | 0.0.3, verdrängt | 0.0.3, geschrieben | 0.1.0, verdrängt | 0.1.0, geschrieben | 0.1.0, verdrängt und gelesen |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Anfrage eines frischen Prozesses | 34.345 bis 35.123 | 31.823 bis 32.057 | 112.112 bis 116.265 | 106.361 bis 107.288 | 107.240 bis 109.969 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 0.151 bis 0.160 | 0.141 bis 0.171 | 0.152 bis 0.165 | 0.139 bis 0.152 | 0.131 bis 0.180 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 19.050 bis 19.446 | 16.686 bis 16.842 | 9.760 bis 9.955 | 9.123 bis 9.255 | 8.935 bis 9.399 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 20.713 bis 21.106 | 18.317 bis 18.573 | 11.534 bis 11.820 | 10.800 bis 11.021 | 10.726 bis 11.107 |
| Anfrage nach einer Änderung, Typfehler | 10.234 bis 10.311 | 8.424 bis 8.598 | 10.222 bis 10.521 | 8.567 bis 8.689 | 8.705 bis 9.109 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen | 56.634 bis 56.786 | 53.418 bis 53.534 | 40.838 bis 41.671 | 37.972 bis 38.359 | 38.160 bis 39.260 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen | 33.656 bis 33.832 | 30.669 bis 31.028 | 29.555 bis 30.086 | 26.539 bis 27.250 | 27.019 bis 27.348 |
| Anfrage `fib(27)`, interpretiert | 33.653 bis 34.076 | 33.288 bis 34.284 | 32.672 bis 33.978 | 33.192 bis 33.874 | 33.460 bis 33.512 |

Was die Zahlen sagen:

- **Eine Vorbereitung ist 0.5 bis 3.7 ms langsamer, wenn die Analyseprozesse die Bibliothek als Erste
  berührt haben.** In 0.1.0 sind das 0.5 bis 0.8 ms bei der Seite mit 7 Zeilen und 2.5 bis 3.7 ms beim
  Programm mit 196 Zeilen, in 0.0.3 2.2 bis 2.8 ms und 3.1 bis 3.4 ms. Die erste Anfrage eines
  frischen Prozesses ist in 0.1.0 5 bis 10 ms langsamer. Eine Anfrage, die nichts vorbereitet,
  verändert sich nicht.
- **Die Bibliothek einmal zu lesen, bringt die Zeit zurück.** Der Zustand „verdrängt und gelesen“ ist
  so schnell wie „geschrieben“. Es hilft also nicht das Schreiben, sondern dass die Dateien als
  Ganzes in den Page Cache gekommen sind. Warum Speicherseiten, die zuerst über die Einblendung
  berührt wurden, langsamer bleiben, wurde nicht untersucht.
- **Die Tabellen von 0.1.0 weiter unten zeigen den langsamsten Zustand,** für beide Versionen, damit
  die beiden im selben Zustand verglichen werden.
- **Im schnellsten Zustand ist das Ergebnis dasselbe:** 9.1 bis 9.3 ms statt 16.7 bis 16.8 ms bei der
  Seite mit 7 Zeilen, 38.0 bis 38.4 ms statt 53.4 bis 53.5 ms beim Programm mit 196 Zeilen und 26.5
  bis 27.3 ms statt 30.7 bis 31.0 ms bei der Seite mit einem Modul.
- **Die Zahlen im Abschnitt von 0.0.3 liegen zwischen den beiden Zuständen.** Er nennt 18.0 bis
  18.3 ms für die Seite mit 7 Zeilen, und heute Nacht brauchte dieselbe Version 16.7 bis 16.8 ms und
  19.1 bis 19.4 ms. Ihre Bibliothek war 70 Minuten vor dem Neustart der Maschine geschrieben worden
  und wurde nach dem Neustart wieder eingelesen, im Lauf einer Stunde voller Tests. Die frühere
  Prüfung weiter unten fand eine andere Bibliothek mit derselben Vorgeschichte im langsamen Zustand,
  bei 19.1 bis 19.2 ms. Nach einem Neustart der Maschine liegt eine Bibliothek also irgendwo zwischen
  den beiden Zuständen, je nachdem, wie ihre Dateien zuerst gelesen werden. Sie ist weder besser als
  „geschrieben“ noch schlechter als „verdrängt“.
- **Rusterpret liest die Bibliothek noch nicht selbst.** Das beim Start des Servers zu tun, brächte
  jede Installation in den schnellen Zustand. Es steht bei den offenen Arbeiten.

**Eine frühere Prüfung desselben Effekts.** Die Sitzung, die die Basis gehärtet hat, stieß zuerst auf
diesen Effekt, am Abend des 2026-11-28, bevor die beiden Branches zusammengeführt wurden. Ihr Build
war 0.0.3 mit der Frist einer Analyse und sonst nichts, was eine Vorbereitung berührt, und er lag
zwei Millisekunden vor 0.0.3. Ein kleiner Client prüfte, warum, mit 200 Änderungen der Seite mit 7
Zeilen je Block und den Programmen im Wechsel. Die Tabelle nennt den niedrigsten und den höchsten
Median der Blöcke, in Millisekunden.

| Programm und Zustand seiner Bibliothek | Blöcke | Median |
| --- | ---: | ---: |
| 0.0.3, wie von crates.io installiert, Bibliothek nach dem Neustart wieder eingelesen | 3 | 19.07 bis 19.22 |
| 0.0.3, im Checkout gebaut, dieselbe Bibliothek | 3 | 19.02 bis 19.28 |
| Der Härtungs-Branch, Bibliothek Minuten zuvor geschrieben | 3 | 16.87 bis 17.36 |
| Der Härtungs-Branch mit dem Austausch im Thread der Anfrage statt in einem eigenen Thread | 3 | 16.84 bis 17.16 |
| 0.0.3 mit einer frischen Kopie der Bibliothek des Branches | 2 | 16.78 bis 16.86 |
| Der Härtungs-Branch mit einer frischen Kopie der Bibliothek von 0.0.3 | 2 | 16.91 bis 16.99 |
| Der Härtungs-Branch, nachdem seine Bibliothek aus dem Page Cache verdrängt wurde | 2 | 19.20 bis 19.51 |

Keiner der beiden Builds war die Ursache: Im selben Zustand der Bibliothek sind beide gleich schnell.
Und der Thread, der auf eine Analyse wartet und den die Frist braucht, kostet nichts, was diese
Prüfung sehen kann.

In jedem der sechs Läufe mit frisch geschriebener Bibliothek brauchte eine einzelne Anfrage nach einer
Änderung 326 bis 467 ms, in einer der beiden Messungen, die zuletzt laufen. In den neun Läufen mit
verdrängter Bibliothek brauchte die langsamste Anfrage nach einer Änderung 135 ms, in einem Lauf von
0.0.3. Nach der Ursache wurde nicht gesucht.

### Anfragen in 0.1.0

| Messung | Messwerte pro Lauf | 0.0.3 Median | 0.0.3 p95 | 0.1.0 Median | 0.1.0 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prozessstart, bis der Port offen ist | 20 | 6.373 bis 6.915 | 8.896 bis 9.536 | 6.033 bis 6.191 | 6.758 bis 7.456 |
| Erste Anfrage eines frischen Prozesses (einschließlich der ersten Vorbereitung) | 20 | 34.345 bis 35.123 | 48.223 bis 51.887 | 112.112 bis 116.265 | 124.707 bis 132.380 |
| Anfrage auf eine wiederverwendete Version, Programm mit 7 Zeilen, `x=7` | 5000 | 0.151 bis 0.160 | 0.191 bis 0.209 | 0.152 bis 0.165 | 0.180 bis 0.204 |
| Anfrage nach einer Änderung, Programm mit 7 Zeilen | 300 | 19.050 bis 19.446 | 20.402 bis 21.199 | 9.760 bis 9.955 | 10.521 bis 11.061 |
| Anfrage nach einer Änderung, Programm mit 59 Zeilen | 300 | 20.713 bis 21.106 | 21.882 bis 22.813 | 11.534 bis 11.820 | 12.646 bis 13.742 |
| Anfrage nach einer Änderung, Typfehler (die Antwort ist die Diagnose) | 300 | 10.234 bis 10.311 | 10.911 bis 14.772 | 10.222 bis 10.521 | 10.977 bis 18.156 |
| Anfrage nach einer Änderung, Programm mit 196 Zeilen (`abstractions.rs`) | 300 | 56.634 bis 56.786 | 61.743 bis 62.459 | 40.838 bis 41.671 | 46.684 bis 50.298 |
| Anfrage nach einer Änderung an einem Modul, Seite und Modul mit 101 Zeilen (`examples/vorgaenge`) | 300 | 33.656 bis 33.832 | 38.195 bis 39.180 | 29.555 bis 30.086 | 31.222 bis 36.703 |
| Anfrage `fib(27)`, interpretiert | 30 | 33.653 bis 34.076 | 34.855 bis 35.668 | 32.672 bis 33.978 | 34.963 bis 35.855 |
| `fib(27)` in nativem Rust, dieselbe Datei, im Testprozess, nach 300 ms Aufwärmen | 300 | 0.610 bis 0.638 | 0.627 bis 0.645 | 0.614 bis 0.647 | 0.622 bis 0.651 |
| Anfrage, vom Schrittlimit gestoppt | 10 | 517.535 bis 536.338 | 531.864 bis 565.359 | 505.310 bis 519.387 | 519.959 bis 555.912 |

Die langsamste Einzelanfrage nach einer Änderung brauchte 23 bis 26 ms beim Programm mit 7 Zeilen, 24
bis 55 ms beim Programm mit 59 Zeilen, 43 ms bei der Seite mit ihrem Modul und 58 bis 63 ms beim
Programm mit 196 Zeilen. Der erste der 20 frischen Prozesse jedes Laufs startete mit einer aus dem
Page Cache verdrängten Bibliothek, und seine erste Anfrage brauchte in beiden Versionen 0.83 bis 0.92
Sekunden. Die Mediane und die 95. Perzentile dieser Zeile enthalten sie nicht.

Was die Zahlen sagen:

- **Die erste Anfrage nach einer Änderung an einer kleinen Seite dauert halb so lange.** 9.8 bis
  10.0 ms statt 19.1 bis 19.4 ms bei der Seite mit 7 Zeilen und 11.5 bis 11.8 ms statt 20.7 bis
  21.1 ms bei 59 Zeilen. Die Bibliotheksfunktionen, die diese Seiten erreichen, werden nicht mehr
  erneut übersetzt.
- **Das erste Ziel der Roadmap wird für kleine Seiten erreicht und für größere verfehlt.** Das Ziel
  ist ein 95. Perzentil von höchstens 15 ms für die Änderung eines kleinen Programms in einer Datei.
  Es beträgt 10.5 bis 11.1 ms bei 7 Zeilen und 12.6 bis 13.7 ms bei 59 Zeilen. Beim Programm mit 196
  Zeilen sind es 46.7 bis 50.3 ms und bei der Seite mit einem Modul 31.2 bis 36.7 ms.
- **Eine größere Seite gewinnt weniger.** Das Programm mit 196 Zeilen braucht 40.8 bis 41.7 ms statt
  56.6 bis 56.8 ms, 26 bis 28 Prozent weniger, und die Seite mit einem Modul 11 bis 13 Prozent
  weniger. Was bleibt, ist die eigene Analyse des Compilers für die Seite und die Übersetzung der
  Funktionen, die einen Typ der Seite tragen und sich über eine Änderung hinweg nicht behalten lassen.
  Das Changelog sagt, dass 0.0.3 bei einer solchen Vorbereitung 24 ms für Bibliotheksfunktionen
  brauchte. Die Anfrage wurde 15 bis 16 ms schneller, nicht 24: Die behaltenen Funktionen zu finden
  und dem Programm zu übergeben, kostet einen Teil dessen, was gespart wird. Dieser Teil wurde nicht
  für sich gemessen.
- **Die erste Anfrage eines frischen Prozesses dauert 77 bis 82 ms länger.** Mit dem Unwinding braucht
  jede Seite etwa 900 Bibliotheksfunktionen für eine Panic, und ein Analyseprozess übersetzt sie
  einmal, bei seinem Start. Der Benchmark sendet seine Anfrage in dem Moment, in dem der Port offen
  ist, diese Anfrage wartet also. Die Tabelle weiter unten zeigt, dass eine Anfrage, die 0.2 Sekunden
  später kommt, nicht wartet und dann früher beantwortet wird als in 0.0.3. Jeder weitere
  Analyseprozess, von denen es höchstens vier gibt, zahlt dasselbe einmal.
- **Das Interpretieren hat sich nicht verändert.** `fib(27)` braucht 32.7 bis 34.0 ms gegenüber 33.7
  bis 34.1 ms, das sind 187.9 bis 195.5 Millionen Schritte pro Sekunde gegenüber 187.4 bis 189.7, und
  das 50- bis 55-Fache der nativen Funktion gegenüber dem 53- bis 55-Fachen. Die Bereiche überlappen
  sich. Das Unwinding hat keine Art von Instruktion hinzugefügt. Der Abschnitt von 0.0.3 nennt für
  dasselbe 0.0.3 das 57- bis 66-Fache. Dort brauchte die native Funktion 0.54 bis 0.60 ms und die
  interpretierte 34.1 bis 35.9 ms, hier 0.61 bis 0.64 ms und 33.7 bis 34.1 ms. Der Faktor bewegt sich
  mit beiden.
- **Eine vorbereitete Seite, ein Typfehler und der Start des Prozesses dauern so lange wie zuvor.**

Die erste Anfrage, eine Weile nach der Ausgabe der Adresse gesendet. Jede Zeile sind 15 Starts des
Servers mit `examples/calculator.rs`, gemessen zwischen 00:52 und 00:54. Die Bibliothek von 0.1.0 war
im Zustand „geschrieben“ und die von 0.0.3 im Zustand „verdrängt“, die beiden Versionen sind hier
also nicht im selben Zustand. Die Tabelle ist für den Unterschied zwischen den Zeilen einer Version
da:

| Pause vor der ersten Anfrage | 0.0.3 Median | 0.0.3 niedrigster und höchster Wert | 0.1.0 Median | 0.1.0 niedrigster und höchster Wert |
| --- | ---: | ---: | ---: | ---: |
| keine | 34.6 | 33.2 bis 789.4 | 107.5 | 103.7 bis 110.7 |
| 0.2 Sekunden | 30.7 | 29.3 bis 32.6 | 21.6 | 19.8 bis 23.4 |
| 0.5 Sekunden | 30.7 | 28.5 bis 31.1 | 22.5 | 20.1 bis 31.6 |
| 1.0 Sekunden | 30.3 | 29.3 bis 32.3 | 23.1 | 20.6 bis 35.4 |

### Gewöhnliche Seiten in 0.1.0

Die Testprogramme des Projekts und das Abnahmebeispiel, jeweils als vorbereitete Seite mit `x=39` und
als dieselbe Funktion, nativ in den Testprozess kompiliert, pro Lauf 2,000-mal gemessen, nach 300 ms
Aufwärmen. Die nativen Zeiten sind in Mikrosekunden angegeben.

| Programm | Zeilen | Schritte pro Anfrage, 0.0.3 | Schritte pro Anfrage, 0.1.0 | 0.0.3 Median | 0.1.0 Median | 0.1.0 p95 | Nativer Median, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, die kleinste Seite | 7 | 8 | 8 | 0.127 bis 0.174 | 0.131 bis 0.156 | 0.145 bis 0.196 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 4,541 | 0.192 bis 0.206 | 0.211 bis 0.215 | 0.230 bis 0.304 | 0.32 bis 0.35 |
| `examples/vorgaenge`, Seite und Modul | 101 | 9,354 | 9,518 | 0.291 bis 0.330 | 0.285 bis 0.312 | 0.310 bis 0.468 | 0.49 bis 0.53 |
| `abstractions.rs` | 196 | 24,777 | 25,233 | 0.347 bis 0.353 | 0.353 bis 0.356 | 0.392 bis 0.584 | 1.27 bis 1.33 |
| `shapes.rs` | 169 | 25,689 | 26,086 | 0.338 bis 0.339 | 0.342 bis 0.353 | 0.542 bis 0.570 | 1.64 bis 1.72 |
| `numbers.rs` | 72 | 34,769 | 35,254 | 0.422 bis 0.432 | 0.425 bis 0.441 | 0.467 bis 0.495 | 1.82 bis 1.93 |
| `system.rs` | 101 | 38,685 bis 38,691 | 39,225 bis 39,413 | 0.449 bis 0.500 | 0.458 bis 0.485 | 0.519 bis 0.540 | 1.26 bis 1.31 |
| `details.rs` | 212 | 81,428 | 82,898 | 0.775 bis 0.791 | 0.785 bis 0.800 | 0.913 bis 0.952 | 4.27 bis 4.56 |
| `collections.rs` | 127 | 128,270 | 130,466 | 0.999 bis 1.038 | 0.980 bis 1.030 | 1.022 bis 1.152 | 5.07 bis 5.25 |
| `math.rs` | 189 | 387,589 | 392,109 | 3.170 bis 3.236 | 3.200 bis 3.235 | 4.091 bis 4.375 | 23.94 bis 25.52 |
| `integers.rs` | 214 | 1,128,705 | 1,148,522 | 8.534 bis 8.668 | 8.452 bis 8.633 | 9.606 bis 9.875 | 81.23 bis 85.45 |

Was die Zahlen sagen:

- **Eine vorbereitete Seite antwortet so schnell wie in 0.0.3.** Bei jedem Programm überlappen sich
  die beiden Bereiche oder liegen höchstens 0.01 ms auseinander.
- **Jedes Programm außer dem kleinsten führt 1.2 bis 1.9 Prozent mehr Schritte aus.** Auf einen
  Aufruf, nach dem etwas aufzuräumen ist, wenn eine Panic durchläuft, folgt ein weiterer Schritt, der
  Sprung über seine Landestelle hinweg. Das Schrittlimit zählt ihn mit. `fib(27)` und die kleinste
  Seite haben keinen solchen Aufruf und führen wie zuvor 6,356,207 und 8 Schritte aus.
- **Gegenüber nativem Rust hat sich nichts geändert.** Nach Abzug der kleinsten Seite desselben Laufs
  sind acht der Programme 99- bis 263-mal langsamer als ihre nativen Funktionen. 0.0.3 war in
  denselben Läufen 96- bis 267-mal langsamer. Bei den beiden kleinsten Programmen beträgt die
  Differenz zweier Anfragen 0.06 bis 0.18 ms und ist zu klein, um sie gut zu messen.

### Der erste Start und die Größe

| Messung | 0.0.3 | 0.1.0 |
| --- | ---: | ---: |
| Erster Start mit leerem Cache-Ordner, bis die Adresse ausgegeben wird, je drei Starts, abwechselnd | 14.30 bis 14.47 s | 14.26 bis 14.48 s |
| Vorbereitete Standardbibliothek im Cache-Ordner | 101,631,104 Bytes, 98 MB, wie `du` sie zählt | 104,683,038 Bytes, 100 MB, wie `du` sie zählt |
| Release-Binärdatei | 757,920 Bytes im Checkout, 758,008 Bytes wie installiert | 902,376 Bytes |
| `cargo build --release` bei leerem Target-Verzeichnis | 3.41 s | 3.89 s |
| `cargo test` mit bereits vorbereiteter Standardbibliothek | 38 Tests, etwa 26 s | 45 Tests, etwa 26 s |
| Residenter Speicher des Servers vor 2,000 weiteren Vorbereitungen | 30.8 bis 31.0 MiB | 34.3 bis 36.2 MiB |
| Residenter Speicher des Servers danach | 28.8 bis 28.9 MiB | 34.4 bis 36.3 MiB |

Der erste Start dauert so lange wie zuvor, obwohl die Bibliothek jetzt das Crate `test` enthält. Die
Binärdatei ist 19 Prozent größer. Der residente Speicher des Servers ist 3 bis 8 MiB höher. Ein
vorbereitetes Programm ist größer als zuvor, weil es die Bibliotheksfunktionen einer Panic mitträgt,
etwa 900 davon. Wie viel des Unterschieds das erklärt, wurde nicht gemessen. Über die 2,000
Vorbereitungen wuchs der Server in jedem der drei Läufe um 0.05 KiB pro Vorbereitung, das sind
insgesamt 0.1 MiB. Die Build-Zeit und die Testzeit von 0.0.3 sind die für seinen eigenen Abschnitt
gemessenen.

### Vorbereitungen mit vier Clients und auf einer ausgelasteten Maschine

```console
$ cargo test --release --test acceptance endurance -- --ignored --nocapture
```

Der ignorierte Test `endurance` ändert ein Programm mit 196 Zeilen (`abstractions.rs`) immer wieder
und fragt es an, jede Anfrage ist also eine Vorbereitung. Er lief dreimal, zwischen 00:54 und 01:25,
und vor jedem Lauf wurde die Bibliothek aus dem Page Cache verdrängt. „Ausgelastet“ heißt, dass
während der Messung ein Prozess pro Prozessor, 32 insgesamt, eine Endlosschleife ausführte.

| Messung | Messwerte pro Lauf | Niedrigster Wert | Median | p95 | Höchster Wert |
| --- | ---: | ---: | ---: | ---: | ---: |
| Erste Vorbereitung eines frischen Analyseprozesses | 20 | 149.653 bis 151.417 | 155.689 bis 158.294 | 167.526 bis 175.560 | 984.345 bis 1041.829 |
| Vorbereitung, ein Client, ruhige Maschine | 300 | 38.540 bis 39.454 | 41.735 bis 41.832 | 48.052 bis 48.460 | 61.470 bis 63.125 |
| Vorbereitung, vier Clients auf vier Seiten, ruhige Maschine | 1200 | 35.846 bis 36.514 | 42.156 bis 42.624 | 50.879 bis 52.665 | 62.538 bis 70.219 |
| Vorbereitung, ein Client, jeder Prozessor ausgelastet | 300 | 63.875 bis 86.790 | 113.953 bis 114.878 | 138.090 bis 139.015 | 151.893 bis 157.964 |
| Vorbereitung, vier Clients auf vier Seiten, jeder Prozessor ausgelastet | 1200 | 57.642 bis 69.433 | 114.128 bis 115.124 | 136.979 bis 138.857 | 153.679 bis 158.295 |

Was die Zahlen sagen:

- **Vier Clients bremsen einander nicht.** Jeder hat einen eigenen Analyseprozess, und der Median
  beträgt 42.2 bis 42.6 ms gegenüber 41.7 bis 41.8 ms mit einem Client.
- **Auf einer ausgelasteten Maschine dauert eine Vorbereitung 2.7- bis 2.8-mal so lange,** 114 bis
  115 ms, und die langsamste der 4,500 dauerte 158 ms.
- **Die langsamste Vorbereitung überhaupt dauerte 1.04 Sekunden.** Es ist die erste jedes Laufs, wenn
  die Bibliothek nicht im Page Cache liegt und von der Festplatte gelesen wird.
- **Daran wird die Frist einer Analyse gemessen.** Der Standardwert von 30 Sekunden ist mehr als das
  28-Fache der langsamsten Vorbereitung dieser Messung und mehr als das 180-Fache der langsamsten auf
  einer ausgelasteten Maschine.
- **Ein frischer Analyseprozess braucht 156 bis 158 ms für seine erste Vorbereitung dieses
  Programms,** gegenüber 42 ms für jede spätere. Er übersetzt zuerst die Bibliotheksfunktionen einer
  Panic und dann, zum ersten Mal, die, die das Programm erreicht.

### Speicher über viele Vorbereitungen

Die Roadmap verlangte den Speicher des Servers und aller Analyseprozesse über viele Änderungen. Drei
Messungen beantworten das. Alle lesen die residente Größe jedes Prozesses und seinen anonymen Speicher
aus `/proc/<pid>/smaps_rollup`, das ist der Speicher, den ein Prozess weder mit Dateien noch mit
anderen Prozessen teilt.

**Die Messung `endurance`,** drei Läufe: 5,001 Vorbereitungen einer Seite mit einem Client, dann
20,004 Vorbereitungen von vier Seiten mit vier Clients. In MiB:

| Vorbereitungen | Clients | Server | Analyseprozesse | Jeder Analyseprozess | Alle Prozesse zusammen | Anonymer Speicher aller Prozesse |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.5 bis 27.6 | 1 | 122.9 bis 124.1 | 150.5 bis 151.6 | 26.9 bis 27.2 |
| 1 | 1 | 31.1 | 1 | 117.2 bis 117.4 | 148.2 bis 148.5 | 55.4 bis 55.8 |
| 1,001 | 1 | 34.5 | 1 | 126.3 bis 126.4 | 160.8 bis 160.9 | 67.8 bis 67.9 |
| 3,001 | 1 | 34.5 | 1 | 126.4 bis 126.5 | 160.9 bis 161.0 | 67.9 bis 68.0 |
| 5,001 | 1 | 34.5 | 1 | 126.5 | 161.0 | 67.9 bis 68.0 |
| 4 | 4 | 40.8 bis 40.9 | 4 | 106.1 bis 117.4 | 477.0 bis 487.9 | 178.2 bis 189.5 |
| 4,004 | 4 | 46.2 bis 49.5 | 4 | 120.3 bis 156.9 | 586.7 bis 618.3 | 286.9 bis 318.8 |
| 12,004 | 4 | 49.2 bis 50.5 | 4 | 132.4 bis 157.1 | 617.3 bis 641.3 | 317.4 bis 341.8 |
| 20,004 | 4 | 45.3 bis 52.7 | 4 | 131.5 bis 157.1 | 613.2 bis 658.3 | 313.2 bis 358.3 |

**Ein längerer Lauf,** weil der dritte Lauf von `endurance` von Block zu Block stieg (587, 611, 630,
644 und 658 MiB) und 20,004 Vorbereitungen nicht zeigen konnten, wo das endet. Ein Skript machte
dieselben Änderungen mit vier Clients auf vier Seiten über 100,000 Vorbereitungen, in 1,010 Sekunden,
und las den Speicher nach jeweils 4,000. 0.0.3 lief genauso über 20,000 Vorbereitungen. In MiB:

| Vorbereitungen | 0.0.3, alle Prozesse zusammen | 0.1.0, Server | 0.1.0, jeder Analyseprozess | 0.1.0, alle Prozesse zusammen | 0.1.0, anonymer Speicher |
| ---: | ---: | ---: | --- | ---: | ---: |
| 4,000 | 526.7 | 50.1 | 132.3 bis 151.7 | 612.6 | 312.7 |
| 20,000 | 610.3 | 52.6 | 132.6 bis 152.0 | 637.7 | 337.8 |
| 40,000 | nicht gelaufen | 53.9 | 135.9 bis 152.8 | 645.2 | 345.1 |
| 60,000 | nicht gelaufen | 52.4 | 132.6 bis 153.5 | 623.1 | 323.1 |
| 80,000 | nicht gelaufen | 50.1 | 149.9 bis 153.6 | 658.1 | 358.0 |
| 100,000 | nicht gelaufen | 51.6 | 144.4 bis 151.9 | 644.4 | 344.3 |
| Niedrigster und höchster Wert aller 25 Ablesungen | | 47.5 bis 53.9 | 132.3 bis 153.7 | 612.6 bis 660.1 | 312.7 bis 360.0 |

**Viele Seiten,** weil ein Analyseprozess übersetzte Bibliotheksfunktionen für jede der sechzehn
Seiten behält, die er zuletzt vorbereitet hat, und der Server das vorbereitete Programm jeder Seite
behält. Ein Skript lieferte einen Ordner mit 24 Seiten aus, gebaut aus neun der Testprogramme, fragte
jede Seite einmal an und änderte und fragte dann jede Seite noch zweimal an, alles mit einem Client
und damit mit einem Analyseprozess. Anonymer Speicher in MiB:

| Vorbereitete Seiten | 0.0.3, Analyseprozess | 0.0.3, Server | 0.1.0, Analyseprozess | 0.1.0, Server |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 20.8 | 5.4 | 45.1 | 6.9 |
| 4 | 35.4 | 8.8 | 62.3 | 15.2 |
| 8 | 40.5 | 13.9 | 74.3 | 26.1 |
| 16 | 71.4 | 24.2 | 99.3 | 49.2 |
| 24 | 74.6 | 33.6 | 108.0 | 71.3 |
| 24, nachdem jede Seite einmal geändert wurde | 74.6 | 37.7 | 127.9 | 78.5 |
| 24, nachdem jede Seite zweimal geändert wurde | 70.9 | 38.0 | 130.4 | 79.3 |

Was die Zahlen sagen:

- **Eine Seite, 5,000-mal geändert, kostet keinen Speicher.** Nach den ersten tausend Vorbereitungen
  bleibt der Server bei 34.5 MiB und der Analyseprozess bei 126.3 bis 126.5 MiB.
- **Mit vier Clients bewegt sich der Speicher in einem Band und verlässt es nicht.** Über 100,000
  Vorbereitungen hatten alle Prozesse zusammen zwischen 613 und 660 MiB, und die letzte Ablesung,
  644 MiB, ist niedriger als die nach 36,000. Jeder Analyseprozess bewegt sich zwischen 132 und
  154 MiB, in den drei Läufen von `endurance` bis 157 MiB. Der Anstieg im dritten Lauf von `endurance`
  war der Weg in dieses Band.
- **Der größte Teil dieses Speichers gehört dem Compiler, nicht Rusterpret.** 0.0.3, das zwischen
  Vorbereitungen nichts behält, hatte im selben Lauf 527 bis 610 MiB und stieg nach 20,000
  Vorbereitungen noch. 0.1.0 braucht 27 bis 86 MiB mehr.
- **Ein Analyseprozess von 0.1.0 hält etwa 25 bis 60 MiB mehr eigenen Speicher als einer von 0.0.3,**
  je nach Zahl der Seiten: 45 MiB gegenüber 21 MiB mit einer Seite, 130 MiB gegenüber 71 MiB mit 24
  Seiten, die alle zweimal geändert wurden. Mit 24 Seiten erreichte er 128 MiB, nachdem jede Seite
  einmal geändert worden war, und 130 MiB nach dem zweiten Mal, er pendelt sich also ein: Er behält
  die Bibliotheksfunktionen von höchstens sechzehn Seiten.
- **Der Server braucht 2.8 MiB für jede vorbereitete Seite, gegenüber 1.2 MiB in 0.0.3.** Mit 24
  Seiten sind das 71 MiB statt 34 MiB. Ein vorbereitetes Programm trägt jetzt die
  Bibliotheksfunktionen einer Panic mit, etwa 900 davon, und jede Seite hat ein eigenes Programm. Eine
  Website mit hundert Seiten, die alle geöffnet wurden, bräuchte etwa 280 MiB im Server. Das ist
  gerechnet, nicht gemessen.
- **Nicht gemessen:** mehr als vier Clients, mehr als 24 Seiten und ein Lauf über mehrere Stunden.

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
