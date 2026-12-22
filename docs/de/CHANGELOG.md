# Changelog

[English](../../CHANGELOG.md) · **Deutsch** · [Español](../es/CHANGELOG.md) · [Français](../fr/CHANGELOG.md) · [Türkçe](../tr/CHANGELOG.md) · [العربية](../ar/CHANGELOG.md)

Das Entwicklungsgedächtnis von Rusterpret. Es hält fest, was jede Version enthält und auch, warum sie so
gebaut ist, wie sie ist: Entscheidungen mit ihren Gründen, Sicherheitsmaßnahmen, Fehler auf dem Weg und
was daraus gelernt wurde. Neueste Version zuerst. Datumsangaben haben das Format `YYYY-MM-DD`.

Messwerte gehören in [`BENCHMARKS.md`](BENCHMARKS.md).

---

## 0.1.30 (2026-12-22)

0.1.30 beginnt den Abschluss der Härtung von 0.1.x. Eine Bestandsaufnahme von allem, was 0.1.x noch offen lässt, steht in `CONTRIBUTING.md`, 82 Punkte nach Art, und diese Version schließt die zwei stillen falschen Ergebnisse darin, die sich schließen ließen: Eine Nutzlast, die mit `panic_any` innerhalb eines Crates geworfen wird, hat jetzt ihren Ort, und ein Item in `.ctors` oder `.dtors` wird abgelehnt, statt still nicht ausgeführt zu werden. Die unabhängige Prüfung fand ein drittes derselben Art, in Versionen seit 0.1.23: Eine Nutzlast, die in einer Funktion geworfen wird, die ihren Aufrufer verfolgt, nannte den falschen Ort. Eine Seite, die mit 0.1.29 antwortete, antwortet genauso, außer in diesen drei Fällen.

### Korrektheit: der Ort einer Nutzlast, die innerhalb eines Crates geworfen wird

`std::panic::panic_any(7u8)` innerhalb eines Crates oder der Standardbibliothek: Natives Rust druckt `panicked at <file>:<line>:<column>:` und darunter `Box<dyn Any>`. Seit 0.1.23 antwortete Rusterpret `a panic without a message left the page`, und die Daten des Fehlers hatten keine `location`, weil der Ort aus der Aufrufkette genommen wurde, die nur für eine Seite und eine lokale Bibliothek Zeilen hat. Jetzt ist der Ort der, den die Bibliothek ihrem Hook übergibt: Der Interpreter liest die `Location`, mit der die Funktion `std::panicking::panic_with_hook` aufgerufen wurde, und lässt die Bibliothek sie schreiben. Der Body ist `panicked at <cargo-home>/vendor/…/src/lib.rs:14:5:` mit `Box<dyn Any>` darunter, `error.location` nennt diesen Ort, und Zeile und Spalte sind die von `cargo run`. Eine Nutzlast, die mit `resume_unwind` weitergegeben wird, hat nativ keinen Ort und hat hier keinen. Ein Panic mit einem Text und eine in einer Seite geworfene Nutzlast antworten wie bisher, Byte für Byte.

### Korrigiert, in Versionen seit 0.1.23: eine Nutzlast, die geworfen wird, wo der Aufrufer verfolgt wird

Gefunden von der unabhängigen Prüfung (F8) und auf einem Mac bestätigt, auch in 0.1.29 wie veröffentlicht. Eine mit `#[track_caller]` markierte Funktion, die mit `panic_any` eine Nutzlast wirft, in einer Seite oder einer lokalen Bibliothek: Natives Rust nennt die Zeile des Aufrufers, und Rusterpret nannte in seiner eigenen Antwort die Zeile des `panic_any`, im Body und in `error.location`. Für eine lokale Bibliothek mit `#[track_caller] pub fn tracked() -> i32 { panic_any(1i32) }`, aufgerufen aus der Seite, sagt `cargo run` `index.rs:26:14`, und Rusterpret sagte `mylib/src/lib.rs:3:5`. Der Ort kam aus der Aufrufkette, die festhält, wo die Funktion stand, und nicht, was der Aufrufer weitergab. Was der Hook der Standardbibliothek und ein Hook der Seite bekamen, war die ganze Zeit richtig; falsch war nur die Antwort von Rusterpret. Jetzt ist der Ort jeder geworfenen Nutzlast die `Location`, die die Bibliothek ihrem Hook übergibt, in einer Seite, einer lokalen Bibliothek und einem Crate gleichermaßen. Über einen Funktionszeiger aufgerufen, nennt eine solche Funktion ihre eigene erste Zeile, wie nativ. Eine Nutzlast, die in einer Funktion geworfen wird, die ihren Aufrufer nicht verfolgt, und jeder Panic mit einem Text antworten wie bisher, Byte für Byte; ein Text, der in einer Funktion geworfen wird, die ihren Aufrufer verfolgt, war schon vorher richtig und wird jetzt vom selben Test gehalten.

### Ein absichtlich geändertes Verhalten: Ein Item in `.ctors` oder `.dtors` wird abgelehnt

Eine Funktion in der Sektion `.ctors` oder `.dtors` läuft vor oder nach `main` unter Linkern, die diese alten Sektionen in `.init_array` und `.fini_array` übernehmen, wie GNU ld, und läuft unter dem Linker der Toolchain nicht. Nativ mit der festgelegten Toolchain gemessen (`research/2026-12-22-0.1.30/linkers/`): Ein Programm, das in einer Funktion von `.ctors` zählt, druckt `0` mit dem Linker der Toolchain und `1` mit `-Clink-arg=-fuse-ld=bfd`. Rusterpret linkt nichts und verwirft `linker`, `linker-flavor` und `link-arg`, sodass bis 0.1.29 eine Seite mit einem solchen Item wie unter dem Linker der Toolchain antwortete, auch für ein Projekt, das einen anderen Linker nennt, ohne ein Wort. Jetzt wird ein solches Item mit 501 abgelehnt, wie ein Item in `.init_array` seit 0.1.17, in einer Seite, einer lokalen Bibliothek und einem Crate. Der Preis: Eine Seite, deren Item in `.ctors` nativ unter dem Linker der Toolchain nichts tut, antwortete mit 200 und antwortet jetzt mit 501.

### Die Bestandsaufnahme dessen, was 0.1.x offen lässt

`CONTRIBUTING.md` beginnt seine offene Arbeit mit „What 0.1.x still leaves open (inventory of 2026-12-22)“: 82 Punkte aus jedem „Left open by“, jedem „stays open“, jedem „not checked“ einer Überprüfung und den bekannten Grenzen, jeder mit seiner Herkunft, seiner Art (10 falsche Ergebnisse, 6 Lecks hinter der Schnittstelle, 6 Hänger, 27 fehlende Belege, 22 der Bequemlichkeit, 11 Lücken in der Messung), dem Test, der seinen offenen Stand hält, oder dem Hinweis, dass keiner es tut, und einem Vorschlag. Eine zweite Lesung prüfte sie gegen ihre Quellen. Die Roadmap nennt die Reihenfolge, die daraus folgt.

### Gemessen und weggelassen

- **Eine Hash-Tabelle wie im nativen Programm.** Die Standardbibliothek wird mit `--cfg miri` vorbereitet, unter dem `hashbrown` seine Gruppe von 8 Bytes statt der SSE2-Gruppe von 16 nimmt; deshalb hat eine Menge von 1 bis 7 Elementen eine Kapazität von 7, wo die native 14 hat, und deshalb weicht der Durchlauf einer Map mit einem festen Hasher ab 100 Einträgen ab. Eine Variante, die `hashbrown` ohne diese Markierung vorbereitet, ergibt die native Tabelle und macht eine Seite, die Hash-Tabellen füllt, um 42 bis 45 Prozent langsamer (12.3 bis 12.6 ms neben 17.9 ms für die Seite der Variante mit x = 1,000). Nicht übernommen: Rust verspricht `capacity()` als untere Schranke und die Reihenfolge einer `HashMap` als beliebig.
- **Die vierte Arena des Allokators,** siehe die Benchmarks von 0.1.29: Ein Analyseprozess, der auf die Threads seiner letzten Analyse wartet, nimmt keine vierte Arena und hält trotzdem mehr als 0.1.26; nicht übernommen.

### Der Preis, und was offen bleibt

- Eine Seite mit einem Item in `.ctors` oder `.dtors` bekommt 501, wo sie vorher antwortete.
- **`module_path!` und `type_name` nennen das Crate einer Seite `rusterpret_source`,** auch für eine Seite eines Projekts, dessen Manifest sein Crate benennt. Das bekommt nach 0.1.32 eine eigene Version: Mit einem anderen Namen übersetzt die erste Vorbereitung einer Seite 67 statt 30 Funktionen der Bibliothek, weil generische Instanzen, die in der Seite entstehen, diesen Namen im Schlüssel tragen, unter dem sie aufbewahrt werden.
- Was die Bestandsaufnahme aufführt.

### In 0.1.30 noch nicht unterstützt

- Ein Item in der Sektion `.ctors` oder `.dtors`.
- Was 0.1.29 aufführt.

### Tests

- Die Suite hat 423 Tests, wo 0.1.29 418 hatte: 416 laufen in `quick`, und sieben werden dort wie bisher ignoriert. Neu: Ein Link, der ins Leere führt, als Modul und als eingebundener Text, mit und ohne die Schnittstelle, ist die Diagnose des Compilers und antwortet, nachdem seine Datei da ist; ohne die Schnittstelle bekommt ein Crate, das eine benannte Pipe einbindet, 503 bei `--cargo-limit`, und derselbe Server antwortet, nachdem die Pipe nicht mehr eingebunden wird. Geändert: Der Test einer Nutzlast, die innerhalb eines Crates geworfen wird, erwartet den Ort von `cargo run` im Body und in den Daten, wo er den fehlenden Ort hielt; der Test der Sektionen, die der Lader ausführt, erwartet 501 für `.ctors` und `.dtors`, wo er hielt, dass `.ctors` erlaubt bleibt. Neu nach der Prüfung: eine Nutzlast und ein Text, geworfen, wo der Aufrufer verfolgt wird, in der Seite und in einer lokalen Bibliothek, direkt, über eine zweite Funktion und über einen Funktionszeiger, und mit einem Hook der Seite, jeweils neben `cargo run`, mit und ohne die Schnittstelle; im selben Test eine Funktion der Seite mit dem Namen `std::panicking::panic_with_hook`, die ein Crate aufruft und die eine Lesung des äußersten solchen Rahmens für den der Bibliothek hält (diese Mutation ist jetzt rot). Eine Nutzlast, die an der Grenze der Schritte und an der Grenze des Speichers geworfen wird, ist in jedem versuchten Fall ein Fehler der Seite: der Ort und `Box<dyn Any>`, dann für etwa 20 Zählungen einer Schleife `a panic without a message left the page`, weil die Schritte enden, während der Text der Nutzlast gelesen wird, dann die Grenze der Schritte; an der Grenze des Speichers geht die Antwort vom Ort direkt zur Grenze. Und ein Test liest, was `git ls-files` aufführt: keinen Build-Ordner, keine zwei Namen, die sich nur in Groß- und Kleinschreibung unterscheiden, keine Datei über 1 MiB außer den Changelogs, den Benchmarks, den Tests und dem Programm.
- Mutationen (`research/2026-12-22-0.1.30/mutations.txt`): Ein Link, der als Spezialdatei gezählt wird, bleibt auch mit dem neuen Test grün; er ist bis auf einen Wettlauf äquivalent, weil ein Link aufgelöst wird, bevor nach seinem Typ gefragt wird.

### Gemessen

Auf der Linux-Maschine, jede Phase von `measure.py` außer `install` gegen 0.1.29, wie von crates.io installiert, am 2026-12-22 von 02:44 bis 04:26 (`BENCHMARKS.md`, `research/2026-12-22-0.1.30/measurement/`); alle 35 Wartezeiten auf eine ruhige Maschine erreichten ihre Schwelle, und ein Lauf, der 0.65 von anderen genutzte Prozessoren sah, wurde wiederholt.

- **Keine Anfrage ist langsamer als mit 0.1.29:** die Anfrage nach einer Änderung von 7 Zeilen im Median 6.151 bis 6.162 ms neben 6.187 bis 6.284 ms, von 196 Zeilen 35.295 bis 36.017 ms neben 35.294 bis 35.997 ms, eine unveränderte Anfrage 0.147 bis 0.171 ms neben 0.145 bis 0.171 ms. Zehn der elf Beispielprogramme brauchen dieselbe Zahl von Schritten, und die Zahl von `system.rs` schwankt bei beiden von Lauf zu Lauf.
- **Speicher:** Nach 100,000 Vorbereitungen von vier Clients auf vier Seiten halten die Analyseprozesse 361.6 MiB anonymen Speicher (0.1.29 in seiner eigenen Messung: 379.1 MiB); nach 20,000 halten sie 339.5 MiB, wo 0.1.29 im selben Lauf 308.3 MiB hält und in seiner eigenen 335.9 MiB hielt. Was sie seit 0.1.27 mehr halten, ist unverändert.
- **Der gemessene Build** ist der des Commits `9a0ad0c`, 2,687,080 Bytes neben 2,682,048 Bytes von 0.1.29; das veröffentlichte Programm unterscheidet sich davon im Ort einer Nutzlast, die geworfen wird, wo der Aufrufer verfolgt wird, den keine gemessene Anfrage nimmt, und in einem Satz der Beschreibung des Ausgabeschemas.
- **Auf dem endgültigen Code** lief die Phase `benchmarks` noch zweimal im Wechsel mit 0.1.29, einmal unter Last auf der Platte und einmal auf einer ruhigen Maschine, und die Anfrage nach einer Änderung von 59 Zeilen lag in beiden Läufen 0.003 bis 0.2 ms höher; drei Programme im Wechsel nur auf dieser Zeile, 0.1.29, der Build von `9a0ad0c` und der von `dba962d`, ergaben Mediane, die überlappen (6.823 bis 6.968 ms). Es ist die Streuung zwischen den Läufen, kein Preis (`BENCHMARKS.md`).

### Überprüfung von 0.1.30

`testctl.py full` lief auf `2415a1ff` durch, auf einer isolierten Kopie. Ausgeführt: Format und Lint des Programms, des Fuzz-Pakets und des Gasts, die 416 Tests mit 7 ignorierten, die Seite des Playgrounds, der Referenzclient mit dem TypeScript SDK 1.32.2 über beide Transporte, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen wie bisher zwei ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797921177 über 20,000 Runden, 181 s Fuzzing für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart und das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: zwei Teile zweier Tests der Art `case-folding` in den Tests und in denen mit der Standardbibliothek von macOS, weil das Dateisystem dieser Maschine Groß- und Kleinschreibung unterscheidet; und Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts. Ein Lauf von `full` auf `8a106c97` scheiterte in den Tests mit der Standardbibliothek von macOS, weil der neue Test einer Nutzlast an der Schrittgrenze eine Zahl von Schleifendurchläufen festhielt, die nur mit der Bibliothek von x86_64 stimmt; der Test sucht die Grenze seither selbst und lief mit beiden Bibliotheken durch. Die Befehle der README wurden für diese Version nicht erneut ausgeführt.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte den Kandidaten und ein Delta neben nativem Rust (Zweig `review-0.1.30`). Auf `45bba70` fand er nichts in dem, was 0.1.30 ändert, und riet zu veröffentlichen, sobald der Test der Dokumente grün ist; seine Suite hatte 412 bestandene, 7 ignorierte und 1 fehlgeschlagenen, den Test der Dokumente, der auf die Übersetzungen wartete. Er fand F8, das älter ist als diese Version, und zwei Mutationen, die die Tests nicht rot machten: eine, die den äußersten Rahmen mit dem Namen der Funktion der Bibliothek liest, und eine, die einen Ort auch für eine mit `resume_unwind` weitergegebene Nutzlast liest. Auf dem Delta `dba962d` riet er zu veröffentlichen: F8 ist in jeder Form korrigiert, die er versuchte, 28 Fälle antworten wie `cargo run`, seine 61 und 95 Seiten antworten wie mit 0.1.29 außer in der Zahl der aus der Bibliothek behaltenen Funktionen, 975, wo 0.1.29 973 behält, und die Suite hatte 415 bestandene, 7 ignorierte und denselben 1 fehlgeschlagenen. Die erste Mutation und eine, die den Ort aus der Aufrufkette nimmt, sind jetzt rot; die zweite ist äquivalent, die Bibliothek übergibt dort keinen Ort. Vom Prüfer nur über die Suite geprüft: ein Mitglied eines Workspace, der Link, der ins Leere führt, die Pipe in einem Crate ohne die Schnittstelle, `.ctors` in einem Crate und einer lokalen Bibliothek, und die Grenzen der Schritte und des Speichers. Von ihm nicht erneut ausgeführt: 20 Seiten und mehr, der Ersatz eines Analyseprozesses und ein erneut kompiliertes Crate.

Auf einem Mac mit Apple M5 Max (macOS 27.3) ließ der Agent „Rusterpret Debugger“ den Kandidaten zweimal laufen (`research/2026-12-22-0.1.30/mac-45bba70e/`, `mac-f8-45bba70e/`, `mac-dba962d8/`). Auf `45bba70`: Von 420 Tests bestanden 301 vollständig und 10 teilweise, 80 wurden nach ihren Arten ausgelassen, 28 sind dort ignoriert, und 1 schlug fehl, der Test der Dokumente, wie unter Linux; der Test des Links wurde nach der Art `fs-links` ganz ausgelassen und der der Pipe in einem Crate nach `fifo`. Sechs Läufe von `cargo run` neben zwölf Antworten, ein Text, ein `u8` und ein eigener Typ, geworfen in einer lokalen Bibliothek und in einem Crate, mit und ohne die Schnittstelle: Meldung, Datei, Zeile und Spalte stimmten in allen zwölf überein. `.ctors` allein ist auf macOS kein Name einer Sektion, und cargo und beide Wege des Servers antworten mit demselben Fehler des Compilers; `__DATA,.ctors` antwortet mit cargo und auf beiden Wegen mit 200, wie bisher. Speicher im Wechsel mit 0.1.29, wie von crates.io installiert, drei Paare, 24 Seiten, 6,000 Änderungen: Der Server hält 34.59 bis 34.67 MiB resident mit 0.1.29 und 34.64 bis 34.69 MiB mit 0.1.30, der Analyseprozess 129.78 bis 130.38 MiB und 128.34 bis 130.34 MiB, und das p95 der Anfrage nach einem Speichern ist 7.16 bis 7.21 ms und 7.16 bis 7.26 ms. Er bestätigte F8 auf `45bba70` und auf 0.1.29 wie veröffentlicht und fand den Build-Ordner im Kandidaten. Auf `dba962d`, aus einem frischen Checkout auf einem Dateisystem, das Groß- und Kleinschreibung nicht unterscheidet, mit 7,065 Dateien und nichts danach geändert: 15 Fälle von `cargo run` neben 30 Antworten, mit und ohne die Schnittstelle, stimmten in der Ausgabe des Hooks, der Meldung, der Datei, der Zeile und der Spalte überein, im Body und in `error.location`; von 423 Tests bestanden 302 vollständig und 10 teilweise, 82 wurden nach ihren Arten ausgelassen, 28 sind dort ignoriert, und 1 schlug fehl, der Test der Dokumente.

### Fehler in 0.1.30 und was sie gelehrt haben

- **Build-Ordner im Repository.** Die Tags `v0.1.28` und `v0.1.29` tragen 27 und 54 Dateien zweier Build-Ordner, `target-arm` und `target-b01534`, 11.8 MB in `v0.1.29`: vier Programme von je etwa 2.68 MB und die Dateien, die cargo daneben hält, darunter Pfade der Maschine, die sie gebaut hat (der Ordner der Toolchain und ein temporärer Ordner), und keine Zugangsdaten. Ein Build mit einem Zielordner mit einem anderen Namen als `target` war nicht von `.gitignore` erfasst, und `git add -A` nahm ihn auf. Der Kandidat von 0.1.30 trug einen dritten, `target-lab`, mit 25,138 Dateien; die Prüfung auf dem Mac fand ihn, weil Namen darin auf einem Dateisystem, das Groß- und Kleinschreibung nicht unterscheidet, zusammenfallen: 19 Dateien wichen nach einem frischen Checkout ab. Das Paket auf crates.io enthielt nie einen von ihnen: Es wird aus einer Liste dessen gebaut, was es aufnimmt, und die Pakete von 0.1.28 und 0.1.29 haben je 356 Dateien. Alle drei Ordner sind entfernt, `.gitignore` nennt `/target-*/`, die Tags werden nicht umgeschrieben, und ein Test liest `git ls-files`. Die Regel: Vor einem Commit wird `git status --short` gelesen, nichts wird mit `git add -A` aufgenommen, was dort nicht gelesen wurde, und ein Build mit einem eigenen Ordner liegt außerhalb des Arbeitsbaums.
- **Ein Test, der einen stillen Unterschied als erlaubt hielt.** Seit 0.1.17 sagte ein Test, dass `.ctors` „erlaubt bleibt“, und verglich mit dem nativen Programm unter einem Linker. Das native Programm unter einem anderen Linker führte die Funktion aus. Die Regel: Ein Vergleich mit dem nativen Programm nennt die Einstellung, in der er gemacht wurde, und wo eine Einstellung des Projekts das native Ergebnis ändert und hier verworfen wird, wird der Fall abgelehnt.

## 0.1.29 (2026-12-21)

0.1.29 nennt die Standardbibliothek hinter der Schnittstelle für Programme bei einem Platzhalter. Die Bibliothek, die die Analyse dort verwendet, ist so vorbereitet, dass der Compiler selbst `<toolchain>/…` für ihre Dateien schreibt, und kein Text einer Diagnose wird dafür mehr ersetzt; eine Seite erreicht ihre Quellen allein über diesen Platzhalter. Ohne die Schnittstelle ändert sich nichts: Der Server verwendet eine Bibliothek, die wie in 0.1.28 vorbereitet ist, dieselben Bytes, und jede Antwort ist die von 0.1.28.

### Hinter der Schnittstelle wird die Standardbibliothek bei ihrem Platzhalter genannt

Bis 0.1.28 trug die vorbereitete Standardbibliothek den echten Pfad der Toolchain in den Namen ihrer Dateien, und hinter der Schnittstelle wurde der Text einer Diagnose nachträglich ersetzt: Jede Schreibweise dieses Pfads wurde zu `<toolchain>`. Das ergab zwei Wege, einen geratenen Pfad der Toolchain zu bestätigen, beide in 0.1.26 gefunden: Eine Seite, die eine Vermutung in ein `compile_error!` schrieb, bekam den Platzhalter zurück, wo sie stimmte, und `include!` oder `#[path]` mit einem geratenen Pfad in die Quellen der Bibliothek kompilierte nur, wenn die Vermutung stimmte, weil der Compiler diese Quellen über diesen Pfad las.

- **Zwei vorbereitete Bibliotheken.** Ohne die Schnittstelle wird die Bibliothek wie in 0.1.28 vorbereitet, mit denselben Flags und demselben Rezept; ein frischer Ordner von 0.1.29 enthält dieselben 50 Dateien, Byte für Byte, wie der Ordner von 0.1.28 wie installiert. Hinter der Schnittstelle, mit `--api`, `rusterpret mcp` und in jeder Sitzung des Playgrounds, wird ein zweiter Ordner mit `--remap-path-prefix` für jede Schreibweise des Pfads der Toolchain vorbereitet, sodass der Compiler die Dateien der Bibliothek `<toolchain>/…` nennt, in Diagnosen, in Orten eines Panics und in `file!()` der Bibliothek. Keine Datei dieses Ordners enthält den echten Pfad.
- **Für die Toolchain wird kein Text ersetzt.** Hinter der Schnittstelle kommen der Text einer Diagnose und die Orte in Werten so vom Compiler, wie sie sind. Eine Seite, die `<toolchain>/…` in ihren eigenen Text schreibt, in eine Konstante, in eine Datei, die sie einbindet, in einen Panic oder in ein `compile_error!`, bekommt es so zurück, wie sie es geschrieben hat, mit und ohne die Schnittstelle.
- **Die Quellen der Bibliothek werden über den Platzhalter erreicht.** Der Lader führt `<toolchain>/…` zu den Quellen der Bibliothek der Toolchain und nirgendwo sonst hin, sodass der Compiler weiter die Zeilen der Bibliothek zeigt, die er zitiert, für eine Seite, eine lokale Bibliothek und ein Crate hinter der Schnittstelle. Eine Seite, die diese Quellen beim Platzhalter nennt, liest sie, wie es der Compiler tut. Der echte Pfad der Toolchain wird abgelehnt, wie jeder absolute Pfad, mit `include!`, `#[path]`, `include_str!` und `include_bytes!`, sodass eine richtige Vermutung wie eine falsche beantwortet wird.
- **Markierungen der Bibliothek für Miri werden über den Platzhalter gelesen.** Rusterpret behält `#[track_caller]`, wo die Bibliothek es als eines nur für Miri markiert; es fand diese Markierungen über den Pfad der Datei, den eine bei ihrem Platzhalter genannte Bibliothek nicht mehr liefert, und führt jetzt den Platzhalter zur Datei.
- **Der Preis:** Eine Maschine, die beide Wege nutzt, behält zwei vorbereitete Bibliotheken von je etwa 101 MB, und der erste Start auf dem zweiten Weg bereitet die zweite vor: 14.6 bis 15.0 Sekunden einmalig, wo 0.1.28 0.01 Sekunden brauchte, und 211 MB im Cache-Ordner, wo 0.1.28 106 MB hielt. Der erste Start nach einem Update von 0.1.28 bereitet die Bibliothek von 0.1.29 auf jedem genutzten Weg neu vor: 14.2 bis 14.8 Sekunden ohne und 14.3 bis 14.9 Sekunden mit der Schnittstelle.

### Die Tests auf dem Mac ohne Liste von Hand

Der Lauf des veröffentlichten 0.1.28 auf dem Mac ließ 66 Tests nach eigener Wahl aus; 55 davon trugen schon eine Art. Die anderen 11 tragen jetzt eine: 10 die Art `isolation-probe`, und einer, dessen Seite einen Netzaufruf im Gast macht, die neue Art `guest-network`. Der nächste Lauf auf dem Mac schaltet Arten allein mit `RUSTERPRET_TEST_SKIP` ab.

### Der Preis, und was offen bleibt

- **Zwei vorbereitete Bibliotheken,** wenn beide Wege genutzt werden, siehe oben. Die Ordner früherer Versionen bleiben im Cache-Ordner: nach einem Update einer oder zwei von je etwa 101 MB pro Version. Rusterpret löscht keinen von ihnen; welche es selbst löschen darf, ist offen.
- **Das Cargo-Home und der Cache-Ordner** werden hinter der Schnittstelle weiter durch eine Ersetzung von Text bei Platzhaltern genannt, und ein geratener Pfad davon lässt sich über den Text einer Diagnose bestätigen.
- Was 0.1.28 aufführt.

### In 0.1.29 noch nicht unterstützt

- Was 0.1.28 aufführt.

### Tests

- Die Suite hat 418 Tests, wo 0.1.28 411 hatte: 411 laufen in `quick`, und sieben werden dort wie bisher ignoriert. Neu: eine Seite, die Text schreibt, der wie ein Ort der Bibliothek aussieht, in einer Konstante, einer eingebundenen Datei, einem Panic und einem `compile_error!`, neben einem Panic in `alloc` und einem Typfehler bei `unwrap_or`, mit und ohne die Schnittstelle, die Orte verglichen mit dem nativen Programm; die vorbereitete Bibliothek hinter der Schnittstelle enthält keine Schreibweise des Pfads der Toolchain; eine lokale Bibliothek und ein Crate nennen die Bibliothek wie die Seite, mit und ohne die Schnittstelle; jeder Weg mit der Schnittstelle, MCP über die Standardeingabe, `run` und `evaluate` über die Schnittstelle, eine Seite eines solchen Servers und eine Sitzung des Playgrounds, nennt die Bibliothek bei ihrem Platzhalter, und ein Server ohne sie beim echten Pfad; ein geratener echter Pfad der Toolchain in `include!`, `#[path]`, `include_str!` und `include_bytes!` wird wie ein falscher beantwortet, was mit 0.1.28 scheitert; ein Ordner des ausgelieferten Ordners namens `<toolchain>` bleibt der eigene der Seite, mit und ohne die Schnittstelle, und ein Ordner dieses Namens außerhalb des ausgelieferten Ordners ändert keine Antwort; der Playground, seine Sitzungen und `rusterpret mcp` bereiten die Bibliothek allein mit dem Platzhalter vor und nehmen sie so. Geändert: Ein geratener Pfad der Toolchain in einem `compile_error!` wird wie ein falscher beantwortet, wo der Test den offenen Stand von 0.1.26 hielt; eine Seite erreicht die Quellen der Bibliothek über den Platzhalter; ein Modul, das beim echten Pfad einer Datei der Bibliothek genannt ist, wird abgelehnt.
- Mutationen (`research/2026-12-21-0.1.29/mutations.txt`): die Analyse hinter der Schnittstelle mit dem Ordner ohne den Platzhalter, der Lader ohne den Weg vom Platzhalter zu den Quellen, und der echte Pfad der Toolchain durchgelassen für einen erneut gelesenen Text: Jede macht einen Test rot. Der Server, der hinter der Schnittstelle den Ordner ohne den Platzhalter vorbereitet, zeigt sich nur mit einem frischen Cache-Ordner, wo jede Seite antwortet, dass sie kein `std` findet. Zwei Mutationen des Prüfers, `rusterpret mcp` und der Playground ohne den Platzhalter, blieben auf dem Kandidaten grün, weil die Werte danach noch verhüllt wurden; die Verhüllung erfasst die Toolchain nicht mehr, und beide sind jetzt rot.

### Gemessen

Jede Phase von `measure.py` außer `install` lief gegen 0.1.28, wie von crates.io installiert, auf einem AMD Ryzen 9 3950X, und jede Wartezeit auf eine ruhige Maschine erreichte ihre Schwelle; die Kosten der zweiten Bibliothek und die Anfragen hinter der Schnittstelle wurden davor im Wechsel gemessen. Die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Die Anfrage nach einer Änderung ist so schnell wie mit 0.1.28,** ohne die Schnittstelle im Median 6.245 bis 6.309 ms für 7 Zeilen neben 6.200 bis 6.276 ms, und dahinter 6.079 ms neben 6.070 ms für 8 Zeilen, 1,800 Anfragen im Wechsel; ein Typfehler, der eine Zeile der Bibliothek zitiert, 12.25 bis 12.43 ms neben 12.26 bis 12.76 ms.
- **Der zweite Weg kostet eine Vorbereitung:** einmalig 14.6 bis 15.0 Sekunden und etwa 105 MB mehr im Cache-Ordner.
- **Zwei Anfragen, die nur interpretieren, waren in diesem Lauf langsamer,** fib(27) um etwa 1 ms und die vom Schrittlimit gestoppte Anfrage um etwa 10 ms, ohne Änderung des Interpreters; in der Messung von 0.1.28 war die vom Schrittlimit gestoppte Anfrage für 0.1.28 neben 0.1.27 auf dieselbe Weise langsamer, und fib(27) überlappte.
- **Das Programm ist 4,928 Bytes größer:** 2,679,920 Bytes neben 2,674,992 für 0.1.28, wie installiert.

### Was die Prüfung in den Kandidaten von 0.1.29 fand

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte `ff1499e` und dessen Deltas `01534a7`, `7ed0198` und `5640826` (Zweig `review-0.1.29`):

- **F5, ein Ordner des ausgelieferten Ordners namens `<toolchain>` war hinter der Schnittstelle nicht erreichbar:** Der Lader führte den Platzhalter vor allem anderen zur Toolchain, und `include_str!("<toolchain>/own.txt")` oder ein Modul dort antwortete mit 500, wo sie nativ und ohne die Schnittstelle antworten. Geschlossen in `01534a7`: Ein Pfad, der etwas des ausgelieferten Ordners nennt, bleibt der eigene der Seite.
- **Der Einwand des Koordinators gegen diese Korrektur:** Sie fragte das Dateisystem nach jedem Pfad, auch nach einem absoluten und nach einem, der den ausgelieferten Ordner mit `..` verlässt, sodass die Antwort davon abhängen konnte, was außerhalb liegt. Korrigiert in `01534a7`: Gefragt wird nur nach einem relativen Pfad, der seiner Form nach innen bleibt.
- **F6, ein Link aus dem ausgelieferten Ordner hinaus:** Die Frage folgte noch einem Link des Besitzers aus dem Ordner hinaus, und `la/<toolchain>/…` antwortete anders, je nachdem, ob das Ziel des Links einen Ordner dieses Namens enthielt oder nicht. Geschlossen in `7ed0198`: Die Frage geht durch den gebundenen Durchgang, der keinem Link hinaus folgt.
- **F7, der gebundene Durchgang lief für jedes relative Lesen:** In `7ed0198` ging jedes Lesen hinter der Schnittstelle den Pfad zweimal durch und wurde am Gate der Tests zweimal angemeldet, und der Test eines gegen einen Link getauschten Ordners wurde rot. Geschlossen in `5640826`: Der Durchgang läuft nur für einen Pfad, der den Platzhalter enthält; ein relatives Lesen ist so schnell wie zuvor, vier Runden zu 300 im Wechsel.
- **Zwei Mutationen blieben auf dem Kandidaten grün,** `rusterpret mcp` und der Playground ohne den Platzhalter, weil die Verhüllung der Werte den echten Pfad noch in den Platzhalter verwandelte. Die Verhüllung erfasst die Toolchain nicht mehr, und ein Test hält den Playground und `rusterpret mcp` an ihren Ordner; beide Mutationen sind jetzt rot.
- Im Code gelesen und belassen: Eine Datei des ausgelieferten Ordners namens `<toolchain>/lib/rustlib/src/rust/library/…` würde vom Compiler als Zeile der Bibliothek zitiert; das ändert die zitierte Zeile, nie einen Wert.

### Überprüfung von 0.1.29

`testctl.py full` lief auf `5640826` durch, auf einer isolierten Kopie. Ausgeführt: Format und Lint des Programms, des Fuzz-Pakets und des Gasts, die 411 Tests mit 7 ignorierten, die Seite des Playgrounds, der Referenzclient mit dem TypeScript SDK 1.32.2 über beide Transporte, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen wie bisher zwei ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797887994 über 20,000 Runden, 181 s Fuzzing für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart und das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: zwei Teile zweier Tests der Art `case-folding` in den Tests und in denen mit der Standardbibliothek von macOS, weil das Dateisystem dieser Maschine Groß- und Kleinschreibung unterscheidet; und Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts. Ein Lauf von `full` auf `01534a7` scheiterte in den Tests mit der Standardbibliothek von macOS, weil der Test der vorbereiteten Bibliothek den Ordner für dieses Ziel neben dem des Hosts fand; der Test sieht seither in jeden Ordner mit dem Platzhalter. Die Befehle der README wurden für diese Version nicht erneut ausgeführt.

Der Prüfer riet, `5640826` zu veröffentlichen; seine Befunde stehen oben. Er ließ dort die Suite mit 411 bestandenen und 7 ignorierten laufen, den Test eines gegen einen Link getauschten Ordners dreimal von dreimal, die Fälle von F6 gleich in allen vier Zuständen, und machte die Mutation rot, die für jedes relative Lesen den Durchgang macht; 80 relative Module hinter der Schnittstelle brauchten 21 ms, wo `01534a7` 22 ms brauchte, und 24 ms mit dieser Mutation, sodass F6 bis zum Schließen von F7 2 bis 3 ms für jedes Speichern mit vielen Modulen kostete. Ein Mitglied eines Workspace, Crates hinter der Schnittstelle und die Meldungen von cargo prüfte der Prüfer nur über die Tests.

Auf einem Mac mit Apple M5 Max (macOS 27.3) ließ der Agent „Rusterpret Debugger“ den Kandidaten viermal laufen (`research/2026-12-21-0.1.29/mac-ff1499e/`, `mac-01534a7/`, `mac-7ed0198/`, `mac-5640826/`). Auf `ff1499e`: Ohne die Schnittstelle waren zehn Antworten dieselben Bytes wie die von 0.1.28, wie installiert, eine Seite, eine lokale Bibliothek und ein Crate antworteten nach einer Änderung im selben Prozess wie cargo, und ein Text `<toolchain>/…` einer Seite kam so zurück, wie er geschrieben war; hinter der Schnittstelle nannten eine Diagnose mit einer Zeile der Bibliothek und ein Panic in `core` und `alloc` `<toolchain>/…`, auch mit dem Cache unter `/tmp` gegenüber `/private/tmp` und mit einem zweiten Namen der Toolchain, und keine der 60 Dateien des Ordners mit dem Platzhalter nannte die echte Toolchain. Auf `5640826`, zum ersten Mal ohne einen von Hand ausgelassenen Test, allein mit `RUSTERPRET_TEST_SKIP`: Von 418 Tests bestanden 303 vollständig, 9 mit einem ausgelassenen Teil, 78 wurden nach ihren Arten ausgelassen, 28 ignoriert, keiner schlug fehl; alle 807 Listener blieben innerhalb des dieser Maschine zugewiesenen Bereichs. Auf macOS nicht geprüft: ein Link aus dem ausgelieferten Ordner hinaus, hinter dem ein Ordner namens `<toolchain>` liegt oder nicht liegt (F6); unter Linux prüfen es der Prüfer und ein Test. Eine Toolchain hinter einem Link wurde unter Linux nicht ausgeführt; der Mac prüfte einen zweiten Namen von ihr.

### Veröffentlichung von 0.1.29

Veröffentlicht am 2026-12-21: der Commit `04e5c9d` mit dem Tag `v0.1.29` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.29 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht, jeder Schritt des Verfahrens als eigener Befehl: `main` und der Tag wurden gepusht und vom Server zurückgelesen, bevor das Crate veröffentlicht wurde. Der Eintrag der MCP Registry ist der Schritt des Koordinators.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-21-0.1.29/publication/`). Einzelne Läufe, keine Messung:

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.29 von crates.io in ein leeres Verzeichnis (`--root`) in 18.2 Sekunden, der Build 16.4 Sekunden. Der erste Start des installierten Befehls dauerte 16.5 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48` nach einer Änderung.
- Ein Update: Dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.28 enthielt, ersetzte es in 15.6 Sekunden durch 0.1.29. Vorher lieferte 0.1.28 `hello.rs` mit `42` aus; danach bereitete der erste Start die Standardbibliothek von 0.1.29 vor und gab seine Adresse nach 14.8 Sekunden aus, und 0.1.29 lieferte `42` aus. Der Ordner von 0.1.28 blieb im Cache-Ordner neben dem neuen, mit jeweils 101 MB.
- Auf einer Maschine ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, die Toolchain mit den Quellen der Standardbibliothek (1.5 GB) und `rusterpret` 0.1.29 in 38.4 Sekunden, der Build 15.1 Sekunden. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 17.4 Sekunden dauerte; er lieferte `42` aus und `48` nach einer Änderung.
- Ein frischer Klon des Repositorys, auf `04e5c9d` mit dem Tag `v0.1.29`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 411 bestandenen und 7 ignorierten, in 179.2 Sekunden.
- Was in dieser Version neu ist, mit dem installierten Befehl: Eine Seite, die innerhalb von `alloc` einen Panic auslöst, nannte ohne die Schnittstelle den echten Pfad der Toolchain und mit ihr `<toolchain>/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:29:5`. Der erste Start mit der Schnittstelle bereitete die zweite Bibliothek in 14.4 Sekunden vor, neben der ohne die Schnittstelle im selben Cache-Ordner.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

- Nach der Veröffentlichung nachgetragen: Auf einem Mac mit Apple M5 Max (macOS 27.3) prüfte der Agent „Rusterpret Debugger“ das veröffentlichte 0.1.29, von crates.io mit `--locked` installiert, dessen Paket der Tag `04e5c9d` ist (`research/2026-12-21-0.1.29/mac-published/`). Die erste Seite und ihre Änderung antworteten im selben Prozess mit `41` und `42`. In einem leeren Cache-Ordner bereitete ein Start ohne die Schnittstelle `0.1.29-2-nightly-2026-11-14-aarch64-apple-darwin` vor, und ein Start mit ihr daneben denselben Namen mit `-placed`; dieser Start lieferte seine erste Seite nach 7.6 Sekunden aus, ein einzelner Start. Eine Seite mit einem Panic in `alloc` nannte ohne die Schnittstelle den echten Pfad der Toolchain und mit ihr `<toolchain>/…`. Ohne eine von Hand geführte Liste von Tests und allein mit `RUSTERPRET_TEST_SKIP`: Von den 418 Tests des Tags bestanden 303 vollständig, 9 mit einem ausgelassenen Teil, 78 wurden nach ihren Arten ausgelassen, 28 waren ignoriert, und keiner schlug fehl; alle 807 Listener blieben innerhalb des dieser Maschine zugewiesenen Bereichs.

### Fehler in 0.1.29 und was sie gelehrt haben

- **Ein Text, nach seinem Aussehen ersetzt.** Die erste Form von 0.1.29 setzte ohne die Schnittstelle den echten Pfad in jede Zeile einer Diagnose zurück, die wie ein Ort der Bibliothek begann. Ein `compile_error!` mit einer solchen Zeile in seiner Meldung bekam ebenfalls den echten Pfad. Die Regel: Ein Text wird nur dort geändert, wo seine Herkunft bekannt ist, nie danach, wie er aussieht; wo die Herkunft nicht bekannt ist, nichts ändern und stattdessen vorbereiten, was gebraucht wird.
- **Der Text von cargo hat keine Herkunft.** Die zweite Form setzte den Pfad anhand der Spans einer Diagnose zurück. Ein Crate, das der echte Compiler ohne die Schnittstelle über cargo kompiliert, meldet über cargo, als fertigen Text ohne Spans, sodass die Form dort nicht halten konnte; die zwei Ordner der Bibliothek haben sie ersetzt.
- **Ein Teil für das Ganze genommen.** Nach der Veröffentlichung las die Arbeit am Speicher die vierte Arena des Allokators als den Speicher, den die Analyseprozesse seit 0.1.27 mehr halten. Das Warten auf die Threads der letzten Analyse beseitigte die vierte Arena und 20 bis 24 MiB, von einem Unterschied von etwa 50 bis 80 MiB zu 0.1.26. Die Regel: Eine Ursache wird für den Teil benannt, den sie nach der Messung erklärt, und der Rest bleibt mit seiner Größe offen.

## 0.1.28 (2026-12-21)

0.1.28 ist die Stabilisierung nach der Version von Geschwindigkeit und Speicher. Sie korrigiert einen alten Fehler, durch den eine Seite mit dem alten Code eines Crates antwortete, schließt, was die Prüfung von 0.1.26 fand, und gibt den Tests Schalter nach Art anstelle einer Liste von Namen, die der Lauf auf dem Mac von Hand führte. Eine Seite, die mit 0.1.27 antwortete, antwortet genauso.

### Korrektheit: Ein neu kompiliertes Crate war nicht das Crate, mit dem die Seite antwortete, in Versionen wie veröffentlicht

Von 0.1.15, der ersten Version mit Crates, bis 0.1.27. Ein Analyseprozess behält die übersetzten Funktionen von Crates zwischen den Vorbereitungen einer Seite, unter dem Symbolnamen jeder Funktion. Dieser Name trägt den Namen des Crates und das, was cargo aus seinem Paket, seiner Quelle, seinen Features und seinem Profil macht, und nichts von seinem Inhalt. Wenn cargo ein Crate unter demselben Paket, denselben Features und demselben Profil neu kompilierte, antwortete die Seite weiter mit den vorher übersetzten Funktionen, bis der Server neu startete, und nichts sagte es: eine Funktion mit geändertem Rumpf, eine generische Funktion, die in der Seite instanziiert wird, eine `#[inline]`-Funktion, ein mit `env!` gelesener Wert und ein Crate hinter einem anderen Crate, das von ihm abhängt.

Gezeigt mit 0.1.15, 0.1.16, 0.1.17 und 0.1.27, gebaut aus ihren Commits, jede Antwort verglichen mit `cargo run` desselben Projekts, mit und ohne die Schnittstelle gleichermaßen (`research/2026-12-21-0.1.28/recompiled/`):

- **Alter Code:** ein Crate aus einer Verzeichnisquelle, an Ort und Stelle geändert und von cargo neu kompiliert. cargo kompiliert ein solches Crate nur neu, wenn sich etwas geändert hat, das es verfolgt, etwa eine Variable, die das Crate mit `env!` liest (die `description` seines Manifests); eine Änderung allein des Quelltexts bemerkt cargo weder nativ noch hier.
- **Neuer Code, nicht betroffen:** eine andere Version eines Crates über `Cargo.toml` und `Cargo.lock`; ein eingeschaltetes Feature eines Crates; `overflow-checks` und `debug-assertions` des Profils ausgeschaltet. Für `opt-level` zeigte die Seite in keiner Richtung einen Unterschied.
- **Nicht erreichbar:** Eine git-Abhängigkeit, `[patch]` und `paths` werden mit 501 abgelehnt, bevor etwas vorbereitet wird.
- **Eine lokale Bibliothek** war seit 0.1.17, mit der sie kam, richtig: Ihre Funktionen werden zwischen Vorbereitungen nicht behalten.

Jetzt merkt sich ein Analyseprozess für jedes Crate den Hash, den der Compiler seinem Inhalt gibt, und wenn ein Crate, das er kennt, einen anderen Hash hat, verwirft er, was er für diese Seite behalten hat, und übersetzt neu, wie er es schon an der Grenze seiner Größe tat. Der Grundstock trägt die Hashes der Crates der Standardbibliothek auf dieselbe Weise.

### Was die Prüfung von 0.1.26 fand, geschlossen

- **Eine benannte Pipe, ein Socket oder ein Gerät, das eine Seite einbindet, wird sofort mit 501 abgelehnt,** mit dem Namen der Datei, wo die Vorbereitung bis zu ihrem Limit wartete und jede andere Seite mit aufhielt. Das gilt für `include_str!` und `include_bytes!`, für eine Moduldatei und für eine Moduldatei, die ein Link auf eine solche Datei ist, in einer Seite, in einer lokalen Bibliothek und in einem Mitglied des Workspace, mit und ohne die Schnittstelle, und für ein Crate hinter der Schnittstelle. Der Typ wird am geöffneten Handle gelesen, sodass auch eine Datei abgelehnt wird, die nach der Prüfung ihres Pfads gegen eine Pipe getauscht wurde; eine Datei wird ohne Warten geöffnet (`O_NONBLOCK`), was für eine reguläre Datei nichts ändert, weil ein Lesen aus ihr nie auf einen Schreiber wartet. Lässt sich eine Datei nicht öffnen, kommt ihr Typ aus ihren Metadaten. Eine Pipe, die nur neben den Quellen liegt, ändert nichts, ein Ordner an der Stelle einer Datei behält die Diagnose des Compilers, und eine reguläre Datei, die nicht gelesen werden kann, behält ebenfalls ihre Diagnose.
- **Ein Crate mit `#![feature(…)]`** wird als das Crate genannt, das nach einem instabilen Feature des Compilers fragt, wo die Meldung von einem Manifest und einem instabilen Feature von cargo sprach.
- **Die Warnungen einer Seite, die einmal mehr nach allem gefragt wurde,** werden einmal ausgegeben.

### Die Tests: Schalter nach Art

Der Lauf auf dem Mac hatte 90 Tests über eine Liste von Namen ausgelassen, einige wegen der Plattform und viele nach der Wahl dessen, der ihn startete. Die Tests, die mehr als gewöhnliche Seiten, HTTP und MCP brauchen, tragen jetzt ihre Arten, 17 Arten über 73 Tests, und `RUSTERPRET_TEST_SKIP` schaltet Arten ab. Nur die Tests lesen diese Variable, nie das Programm. Ein Test, der abgeschaltet ist oder dessen Grundlage fehlt, schreibt eine Zeile mit seiner Art; `testctl.py` meldet diese als übersprungen, nach Art und insgesamt, übernimmt kein früheres Ergebnis in einen Lauf mit anderen Schaltern und startet nichts, wenn die Variable eine Art nennt, die es nicht gibt.

`measure.py` legt eine Marke seiner Messung in den Ordner, den `RUSTERPRET_MEASURE_MARKS` nennt, und wartet, solange die Marke einer anderen Messung einen Prozess nennt, der noch läuft; erbeten von einem anderen Projekt, das auf derselben Maschine misst.

### Der Preis, und was offen bleibt

- **Eine Seite wird nach einem neu kompilierten Crate neu übersetzt,** mit dem Grundstock, einmal: 93 bis 120 ms für die Vorbereitung der Seite nach der Änderung, wo 0.1.27 18 bis 23 ms mit dem alten Code brauchte, je fünf Starts, und bei beiden kommt die Zeit hinzu, die cargo für das Crate braucht..
- **Ohne die Schnittstelle kompiliert cargo selbst ein Crate,** und ein Crate, das eine benannte Pipe einbindet, wartet dort, wie nativ, bis `--cargo-limit` und wird mit 503 beantwortet.
- **Vier Clients auf vier Seiten halten mehr Speicher in ihren Analyseprozessen als mit 0.1.26, und nicht nur früher:** über je 100,000 Vorbereitungen, im Wechsel, 348.2 bis 359.2 MiB anonymen Speicher im Median der letzten 50,000, wo 0.1.26 287.9 bis 301.4 MiB hält, 19 bis 21 Prozent mehr. In zwei oder drei der vier Analyseprozesse von 0.1.27 behält der Allokator von glibc eine vierte Arena für Threads, die kein Prozess von 0.1.26 hat. 0.1.27 sagte, dass die Ursache nicht gefunden wurde, und nannte die 15 Prozent nach 20,000 Vorbereitungen; das Plateau ist höher. Ein Limit von zwei Arenen für den Analyseprozess (`MALLOC_ARENA_MAX=2`) wurde im Wechsel gegen den Kandidaten gemessen: 182.1 und 194.1 MiB, wo der Kandidat 320.5 und 295.7 MiB hielt und 0.1.26 308.4 und 264.9 MiB, über je 50,000 Vorbereitungen, und die Anfrage nach einem Speichern ohne Pause im Median 0.14 bis 0.20 ms langsamer, in jeder Runde; es wird nicht übernommen (`research/2026-12-21-0.1.28/arena/`). Ohne die Schnittstelle hat ein Analyseprozess die Umgebung des Servers, sodass ein Betreiber, der den Server mit `MALLOC_ARENA_MAX=2` startet, dort dieses Limit bekommt; hinter der Schnittstelle startet der Analyseprozess mit einer geleerten Umgebung und bekommt es nicht.
- Ein Link, der ins Leere führt, wird hinter der Schnittstelle mit der Diagnose des Compilers beantwortet (500), und kein Test fragt danach.

### In 0.1.28 noch nicht unterstützt

- Was 0.1.27 aufführt.

### Tests

- Die Suite hat 411 Tests, wo 0.1.27 402 hatte: 404 laufen in `quick`, und sieben werden dort wie bisher ignoriert. Neu: ein neu kompiliertes Crate, verglichen mit `cargo run` ohne die Schnittstelle, mit ihr und mit einem Mitglied des Workspace, das mit 0.1.27 mit dem alten Code antwortet; eine Seite, ein Modul, ein Link auf ein Modul, eine lokale Bibliothek und ein Mitglied, die eine benannte Pipe, einen Socket, `/dev/full`, `/dev/zero` oder eine Pipe ohne Leserecht einbinden, mit und ohne die Schnittstelle, jeweils innerhalb von 5 Sekunden; eine Datei, die nach der Prüfung ihres Pfads gegen eine Pipe getauscht wird; ein Crate hinter der Schnittstelle, das eine Pipe einbindet, und eines, das sie nur neben sich hat; der Name eines Crates mit `#![feature]`; die Warnungen einer Seite, die einmal mehr gefragt wurde; und der Wächter der Schalter nach Art.
- Mutationen: Ohne das Zurücksetzen des Vorrats wird der Test eines neu kompilierten Crates rot; ohne die Prüfung des Typs am Handle wird der Tausch-Test rot; ohne die Prüfung der Arten in `testctl.py` wird der Wächtertest rot. Die Mutationen des Prüfers am blockierenden Öffnen, an `told` und an `#![feature]` sind ebenfalls rot; eine des Prüfers, ein Link, der als Spezialdatei gezählt wird, bleibt grün, weil kein Test nach einem Link fragt, der hinter der Schnittstelle ins Leere führt.

### Gemessen

Jede Phase von `measure.py` lief gegen 0.1.27, wie von crates.io installiert, auf dem Programm von `d3e909d`, auf einem AMD Ryzen 9 3950X, und jede Wartezeit auf eine ruhige Maschine erreichte ihre Schwelle. Die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Die Anfrage nach einer Änderung ist so schnell wie mit 0.1.27:** im Median 6.110 bis 6.256 ms für 7 Zeilen neben 6.109 bis 6.205 ms, 35.573 bis 35.818 ms für 196 Zeilen neben 35.719 bis 35.914 ms, je drei Läufe; für ein Modul mit 101 Zeilen 0.1 bis 0.2 ms höher.
- **Eine Seite nach einem neu kompilierten Crate** wird in 93 bis 120 ms vorbereitet, wo 0.1.27 18 bis 23 ms brauchte und mit dem alten Code antwortete.
- **Der Speicher von vier Clients auf vier Seiten über 100,000 Vorbereitungen,** im Wechsel für 0.1.26 und 0.1.27 gemessen, ist mit 0.1.27 19 bis 21 Prozent höher; 0.1.28 hält etwa so viel wie 0.1.27.
- **Ein Limit von zwei Arenen** würde etwa 40 Prozent weniger halten und machte die Anfrage nach einem Speichern im Median 0.1 bis 0.2 ms langsamer; es wurde weggelassen.
- **Das Programm ist 22,280 Bytes größer:** 2,674,800 Bytes neben 2,652,520 für 0.1.27, wie installiert.

### Was die Prüfung in den Kandidaten von 0.1.28 fand

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte `8cb73fa` und dessen Delta `d3e909d` (Zweig `review-0.1.28`, dort `research/2026-12-21-0.1.28-review/`):

- **F4, eine Moduldatei, die eine benannte Pipe oder ein Gerät ist, wartete ohne die Schnittstelle** bis zum Limit, 503 nach 8 und 11.7 Sekunden, mit `#[path = "pipe"] mod inner;`, `mod link;` mit einem Link auf eine Pipe und einem Link auf `/dev/full`, den der Compiler ohne Ende las. Der Lader gab dem Compiler für eine solche Datei einen Fehler, und der Parser des Compilers las die Datei dann selbst mit `std::fs::read`, um seine Diagnose zu formulieren. So seit 0.1.27 und nicht neu; hinter der Schnittstelle gab der Lader schon einen Text mit `compile_error!`. Geschlossen in `d3e909d`: Der Lader gibt diesen Text auch ohne die Schnittstelle.
- **Eine Datei, die sich nicht öffnen ließ, wurde nach ihrer Fehlernummer beurteilt.** Unter Linux scheitert ein Socket mit `ENXIO`, was bekannt war; unter macOS mit `EOPNOTSUPP` (102), und ein Socket an der Stelle eines Moduls antwortete dort mit 500, gefunden vom Lauf auf dem Mac. Ein Gerät oder eine Pipe ohne Leserecht antwortete unter Linux mit 500. Geschlossen in `d3e909d`: Der Typ kommt aus den Metadaten desselben Pfads.
- Im Code gelesen und belassen: Der Wettlauf zwischen einem gescheiterten Öffnen und dem Lesen der Metadaten, in dem eine andere Datei den Platz einnehmen könnte, kann nur den Wortlaut der Ablehnung ändern.

### Überprüfung von 0.1.28

`testctl.py full` lief auf `3f7c208` durch, auf einer isolierten Kopie; dessen Programm ist das von `d3e909d` mit der Nummer 0.1.28. Ausgeführt: Format und Lint des Programms, des Fuzz-Pakets und des Gasts, die 404 Tests mit 7 ignorierten, die Seite des Playgrounds, der Referenzclient mit dem TypeScript SDK 1.32.2 über beide Transporte, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen wie bisher zwei ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797861943 über 20,000 Runden, 181 s Fuzzing für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart und das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: zwei Teile zweier Tests der Art `case-folding` in den Tests und in denen mit der Standardbibliothek von macOS, weil das Dateisystem dieser Maschine Groß- und Kleinschreibung unterscheidet; und Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts. `quick` lief auf `ad49497` und auf `d3e909d` durch. Die Befehle der README wurden für diese Version nicht erneut ausgeführt.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte `8cb73fa` und das Delta `d3e909d` (Zweig `review-0.1.28`) und riet, `d3e909d` zu veröffentlichen; seine Befunde stehen oben. Er ließ die Suite auf `d3e909d` mit 404 bestandenen und 7 ignorierten laufen, zeigte den alten Code von 0.1.27 in 12 von 12 Fällen eines neu kompilierten Crates und den Kandidaten richtig mit und ohne die Schnittstelle, und machte die Mutationen rot, die er verlangte: das Zurücksetzen des Vorrats entfernt, ein blockierendes Öffnen, die Prüfung des Typs, `told` und die Meldung zu `#![feature]`. Eine Mutation bleibt grün: ein Link, der als Spezialdatei gezählt wird, weil kein Test nach einem Link fragt, der hinter der Schnittstelle ins Leere führt; ein solcher Link wird dort mit 500 beantwortet. Seine Mutation, die die Hashes der Crates aus dem Grundstock weglässt, ist äquivalent. Offen laut seinem Bericht: Der Wettlauf zwischen Öffnen und stat ist nur im Code gelesen; der Name einer abgelehnten Datei wird einmal als `pipe` und einmal als `sub/../pipe` geschrieben.

Auf einem Mac mit Apple M5 Max (macOS 27.3) ließ der Agent „Rusterpret Debugger“ den Kandidaten zweimal laufen (`research/2026-12-21-0.1.28/mac-8cb73fa/`, `mac-d3e909d/`), zum ersten Mal ohne eine von Hand geführte Liste ausgelassener Tests und ohne `RUSTERPRET_TEST_SKIP`. Auf `8cb73fa`: Ein neu kompiliertes Crate antwortete wie cargo auf beiden Wegen und im Workspace, 340 von 410 aufgeführten bestanden vollständig, 7 von 8 Tests mit einer benannten Pipe, die sein Starter zuvor ausgelassen hatte, bestanden, und einer schlug fehl: Ein Socket an der Stelle eines Moduls antwortete mit 500, was `d3e909d` korrigiert. Auf `d3e909d`: Dieser Socket antwortete mit 501 in 3.76 ms ohne und in 3.72 ms mit der Schnittstelle, und mit 200 und dem neuen Wert, nachdem das Modul zurückkam, im selben Server; von 411 aufgeführten bestanden 313 vollständig, 2 mit einem ausgelassenen Teil zu `/proc`, keiner schlug fehl, 28 ignoriert, 68 von seiner Auswahl mit einem Grund ungeprüft gelassen, darunter der Test von Modulen, die Pipes, Sockets oder Geräte sind; alle 815 Listener blieben innerhalb des dieser Maschine zugewiesenen Bereichs. Eine Moduldatei, die eine benannte Pipe ist, ohne die Schnittstelle, wurde auf einem Mac nicht versucht.

### Veröffentlichung von 0.1.28

Veröffentlicht am 2026-12-21: der Commit `bbc9418` mit dem Tag `v0.1.28` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.28 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht, jeder Schritt des Verfahrens als eigener Befehl: `main` und der Tag wurden gepusht und vom Server zurückgelesen, bevor das Crate veröffentlicht wurde. Der Eintrag der MCP Registry ist der Schritt des Koordinators.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-21-0.1.28/publication/`). Einzelne Läufe, keine Messung:

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.28 von crates.io in ein leeres Verzeichnis (`--root`) in 19.4 Sekunden, der Build 17.2 Sekunden. Der erste Start des installierten Befehls dauerte 15.0 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48` nach einer Änderung.
- Ein Update: Dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.27 enthielt, ersetzte es in 15.0 Sekunden durch 0.1.28. Vorher lieferte 0.1.27 `hello.rs` mit `42` aus; danach bereitete der erste Start die Standardbibliothek erneut vor und gab seine Adresse nach 16.0 Sekunden aus, und 0.1.28 lieferte `42` aus. Der Ordner von 0.1.27 blieb im Cache-Ordner neben dem neuen, mit jeweils 101 MB.
- Auf einer Maschine ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, die Toolchain mit den Quellen der Standardbibliothek (1.5 GB) und `rusterpret` 0.1.28 in 36.9 Sekunden, der Build 15.0 Sekunden. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 17.6 Sekunden dauerte; er lieferte `42` aus und `48` nach einer Änderung.
- Ein frischer Klon des Repositorys, auf `bbc9418` mit dem Tag `v0.1.28`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 404 bestandenen und 7 ignorierten, in 164.1 Sekunden.
- Was in dieser Version neu ist, mit dem installierten Befehl: Eine Seite, die eine benannte Pipe mit `include_str!` einbindet, wurde ohne die Schnittstelle nach 0.024 Sekunden mit 501 und dem Namen der Datei beantwortet.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

- Nach der Veröffentlichung nachgetragen: Auf einem Mac mit Apple M5 Max (macOS 27.3) prüfte der Agent „Rusterpret Debugger“ das veröffentlichte 0.1.28, von crates.io mit `--locked` installiert, dessen Paket der Tag `bbc9418` ist (`research/2026-12-21-0.1.28/mac-published/`). Mit und ohne Schnittstelle antworteten die erste Seite, ihre Änderung und die Änderung eines lokalen Crates im selben Prozess mit `41`, `42` und `43`, wie cargo es tut. Der Test eines neu kompilierten Crates, der Test der Dokumente und der Test des Installers bestanden. Ohne `RUSTERPRET_TEST_SKIP` und ohne eine von Hand geführte Liste von Tests: Von den 411 Tests des Tags bestanden 315 vollständig, 2 bestanden mit einem ausgelassenen Teil zu `/proc`, 28 waren ignoriert, 66 wurden von der Auswahl der Prüfmaschine nach dem Lesen ihres Quelltexts ausgelassen, und keiner schlug fehl; alle 841 Listener blieben innerhalb des dieser Maschine zugewiesenen Bereichs. Unter macOS nicht geprüft: der Test von Modulen, die Pipes, Sockets oder Geräte sind, und eine Moduldatei, die eine benannte Pipe ist, ohne die Schnittstelle. Die 66 ausgelassenen sind der Gegenstand des nächsten Laufs: 55 von ihnen tragen bereits eine Art, und 0.1.29 gibt den anderen 11 eine.

### Fehler in 0.1.28 und was sie gelehrt haben

- **Eine Vermutung über Speicher, als Befund aufgeschrieben.** Nach einem Lauf von 20,000 Vorbereitungen sagte die Arbeit an 0.1.28, dass 0.1.27 dasselbe Plateau früher erreicht. 100,000 Vorbereitungen im Wechsel zeigen ein höheres Plateau, mit einer vierten Arena des Allokators. Die Regel: Eine Aussage darüber, wo Speicher endet, braucht einen Lauf, der lang genug ist, dass beide Versionen stillstehen, im Wechsel.
- **Die Fehlernummer einer Plattform als Prüfung für eine Art von Datei.** `ENXIO` ist, was Linux für einen Socket gibt; Darwin gibt eine andere Nummer. Die Regel: Die Art einer Datei wird aus der Datei gelesen, nicht aus der Weise, wie eine Operation an ihr scheiterte.

## 0.1.27 (2026-12-21)

0.1.27 ist die Version von Geschwindigkeit und Speicher auf der Roadmap. Jede Änderung darin wurde im Wechsel mit der Version davor gemessen, bevor sie übernommen wurde, und zwei Varianten, die die Messung nicht trug, wurden weggelassen. Drei Änderungen sind darin: Ein Analyseprozess antwortet, bevor der Compiler seine Sitzung abbaut, der Server behält die Bibliotheksfunktionen des Grundstocks einmal je Analyseprozess statt einmal je Seite, und das Warten auf den Abbau der letzten Analyse ist begrenzt. Mit ihnen kommt die Korrektur einer alten Schwäche: Eine Konfiguration von cargo konnte Einstellungen von Rusterpret an die Prozesse weitergeben, die es startet. Eine Seite antwortet wie mit 0.1.26, und die Ausgabe des Servers behält ihren Text und ihre Reihenfolge.

### Ein Analyseprozess antwortet, bevor der Compiler seine Sitzung abbaut

Nach einer sauberen Analyse schickt der Worker das vorbereitete Programm aus `after_analysis`, bevor der Compiler seinen globalen Kontext freigibt, seine Diagnosen abschließt und seinen Thread beendet, was 0.6 bis 0.9 ms jeder Vorbereitung kostete. Er antwortet nur dann früh, wenn die Seite nach keiner Variable der Umgebung gefragt hat, die Übersetzung gelang und der Compiler keine zurückgestellte Diagnose und keinen Fehler oder verzögerten Bug hält; sonst antwortet er wie bisher. Er gibt die Diagnosen mit ihrer abschließenden Zählung (`warning: 1 warning emitted`) aus, bevor er die Antwort schickt, sodass die Ausgabe des Servers den Text und die Reihenfolge von 0.1.26 hat; was der Compiler beim Abbau schreibt, kann nach seinem Quelltext nur diese Zählung ein zweites Mal sein und wird nicht ausgegeben. Nach dem Abbau schickt der Worker eine abschließende Antwort. Der Server gibt den Worker sofort zurück und liest diese abschließende Antwort, bevor er dem Worker seine nächste Seite gibt, die so lange wartet, wie die Seite in der Pipe gewartet hätte.

- **Ein Worker, der beim Abbau endet, kostet keine andere Seite einen Fehler.** Kommt die abschließende Antwort nicht oder sagt sie, dass der Worker aufgegeben hat, beendet der Server ihn, schreibt `the analysis process ended after its last answer (<status>)` in seine Ausgabe und nimmt oder startet einen anderen; die nächste Seite wird wie gewohnt bedient.
- **Das Warten auf den Abbau dauert höchstens eine Sekunde** (`Worker::TEARDOWN`). Ein Abbau, der nicht endet, kostet die nächste Seite nicht mehr ihr ganzes Limit mit der Meldung, dass kein Analyseprozess frei wurde; der Prozess wird gestoppt, die Ausgabe nennt den Abbau, und die Seite bekommt einen neuen Analyseprozess. Mit `--analysis-limit 1` kann die Seite nach diesem Warten weiterhin die 503 des Limits erreichen. Gefunden von der Prüfung des ersten Kandidaten.

### Der Server behält den Grundstock einmal je Analyseprozess

Ein Analyseprozess beginnt jede Seite mit seinem Grundstock, etwa 973 Funktionen der Standardbibliothek. Bis 0.1.26 schickte er alle mit jeder Seite, die für ihn neu war, und der Server behielt sie für jede Seite als eigene Funktionen, tief kopiert, etwa 2.2 MiB pro Seite; wenn eine Seite um eine Funktion der Bibliothek wuchs, kopierte der Server sie alle erneut. Ein Analyseprozess behält den Vorrat von 16 Seiten, sodass mit mehr Seiten im Wechsel jede Vorbereitung den Grundstock erneut schickte. Jetzt behält der Server den Grundstock jedes Analyseprozesses einmal, an diesen Prozess gebunden über seine Nummer und ein Siegel aus seiner Länge und einem Hash über die Namen, Frames, Parameter, Ergebnisse und Codelängen seiner Funktionen, das der Server selbst noch einmal berechnet, wenn er den Grundstock übernimmt. Eine Seite schickt nur, was über den Grundstock hinausgeht, auch wenn sie für den Prozess neu ist oder aus seinem Vorrat verdrängt wurde, und der Weg, auf dem ein Aufruf seine Funktion findet, hat sich nicht geändert. Ein Programm, das nicht zu dem passt, was der Server hält, wird nicht übernommen: Der Server vergisst es, schreibt `did not fit those the server holds` und fragt denselben Prozess einmal mehr nach allem; passt auch das nicht, bekommt die Seite eine 503, und der Prozess wird beendet. Hooks für die Tests entscheiden nach dem Muster des Gates, welchen Grundstock ein neuer Prozess nimmt und wie groß ein Vorrat werden darf; sie wirken nur, wenn der Server selbst mit ihnen gestartet wird.

### Sicherheit und Korrektheit: Einstellungen von Rusterpret aus der Konfiguration eines Projekts, in Versionen wie veröffentlicht

Gefunden, während die Hooks dieser Version getestet wurden, und mit 0.1.26 wie installiert belegt; nach dem Code seit 0.1.20, wo die Umgebung, die cargo einer Seite gibt, an den Analyseprozess weitergereicht wird. Ohne die Schnittstelle konnte eine Konfiguration von cargo, die für das Projekt gilt, etwa `.cargo/config.toml` im bedienten Ordner oder darüber, unter `[env]` Einstellungen von Rusterpret setzen: die Adresse des Gates der Tests mit einem seiner Schalter, und der Analyseprozess und der Compiler eines Crates verbanden sich mit dieser Adresse und warteten bei jeder Analyse bis zum Limit (503 nach 30 s); `RUSTERPRET_TARGET`, und die Seite wurde für ein anderes Ziel analysiert; die Schalter des Wrappers, den cargo aufruft, und er arbeitete wie hinter der Schnittstelle oder mit anderen eigenen Ordnern. Ein von anderswo geklontes Projekt bringt seine Konfiguration mit. Hinter der Schnittstelle wurde `[env]` schon abgelehnt. Jetzt wird eine Konfiguration von cargo, die unter `[env]` einen Namen setzt, der mit `RUSTERPRET_` beginnt, mit oder ohne `force = true`, mit 501 und dem Namen abgelehnt, `a name reserved for Rusterpret`, mit und ohne die Schnittstelle, bevor cargo das Projekt prüft. Darunter zählt jede Einstellung von Rusterpret nur, wenn sie nicht leer ist, der Server setzt sie für cargo selbst, mit seinem eigenen Wert oder einem leeren, und der Analyseprozess nimmt sie nur vom Server.

### Der Preis, und was offen bleibt

- **Der Analyseprozess einer Seite behält ab und zu einen Thread mit niedrigerem Takt.** Auf dem Ryzen 9 3950X der Messungen, mit dem Governor `schedutil`, landet der neue Thread, den der Compiler für eine Analyse startet, manchmal auf einem Kern mit 2.2 bis 2.4 GHz statt 4.3 GHz und bleibt dort, etwa 4.5 ms länger für eine Seite mit 190 Zeilen. Es geschieht häufiger, seit die Antwort vor dem Abbau hinausgeht; warum, wurde nicht gefunden.
- **Der erste Start mit einem Crate aus vielen Dateien** dauert für `base64` (21 Dateien) 12 bis 15 ms länger als mit 0.1.25, der Preis dafür, es seit 0.1.26 in einem eigenen Prozess von Rusterpret zu kompilieren. Ein anderer Allokator schließt die Hälfte davon und macht die Anfrage nach dem Speichern langsamer; es bleibt.
- **Ein Abbau, der nicht endet, kostet die nächste Seite etwa eine Sekunde** und einen neuen Analyseprozess.
- **Vier Clients auf vier Seiten halten mehr Speicher in ihren Analyseprozessen,** etwa 15 Prozent nach 20,000 Vorbereitungen, in Schritten von etwa 19 MiB, die teilweise wieder zurückgehen; die Ursache wurde nicht gefunden.
- **Auf dem Weg, einmal mehr nach allem zu fragen,** den kein Analyseprozess ohne Fehler erreicht, werden die Warnungen einer Seite zweimal ausgegeben.
- Was 0.1.26 offen ließ, bleibt offen: die benannte Pipe, die veraltete `description` eines Crates, die Meldung über `#![feature]`.

### Nach dem Messen weggelassen

- **Ein kanonischer Pfad je Analyse und keine Vermerke im Lader eines Crates:** kein messbarer Gewinn im Wechsel mit 0.1.26.
- **Ein anderer Allokator (jemalloc), gemessen in einer Laborkopie:** der Compiler eines Crates so schnell wie der echte für `strsim` und auf halbem Weg dorthin für `base64`, der Analyseprozess mit 47 Prozent weniger Speicher, und die Anfrage nach dem Speichern 1.5 bis 1.8 ms langsamer.
- **Ein neuer Analyseprozess nach einer Zahl von Analysen oder ab einer Größe:** Der Analyseprozess wächst über 3,000 Vorbereitungen nicht, er würde also etwa 11 MiB zurückgeben und die nächste Anfrage zu einer kalten machen.
- **Die Einstellungen des Allokators von glibc:** Jede, die Speicher spart, machte die Anfrage nach dem Speichern langsamer, um 1 bis 6 ms mit 24 Seiten.

### Was die Prüfung in den Kandidaten von 0.1.27 fand

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte `8301d98`, dessen Delta `6480c9c`, dann `6992aa6` und dessen Delta `3da49fa` (Zweig `review-0.1.27`, `research/2026-12-21-0.1.27-review/`):

- **F1, ein Abbau, der nicht endet, kostete eine andere Seite ihr ganzes Limit,** im ersten Kandidaten: Die nächste Anfrage wartete mit ihrer ganzen Zeit auf die abschließende Antwort und bekam dann `no analysis process became free`. Geschlossen in `6480c9c` mit dem Limit von einer Sekunde und einer Zeile, die den Abbau nennt.
- **Ein äquivalenter Mutant:** Die Prüfung in `Frontend::answer`, ob eine Seite nach einer Variable der Umgebung gefragt hat, konnte nie greifen, weil die Kompilierung vorher anhält. Sie wurde herausgenommen.
- **F2, der Grundstock eines lebenden Analyseprozesses wurde verdrängt,** im zweiten Kandidaten: Ein Prozess, der als tot erkannt wurde, wurde beendet, ohne seinen Grundstock zu verwerfen, die toten Einträge blieben, und der älteste, der eines noch lebenden Prozesses, wurde für sie verworfen. Seine nächste Seite wurde nach allem gefragt, mit einer Zeile in der Ausgabe, obwohl nichts Falsches geschickt worden war; die Antwort war richtig. Geschlossen in `3da49fa`: Der Grundstock geht überall mit, wo ein Prozess beendet wird.
- **F3, eine Seite, die einmal mehr gefragt wurde, bekam eine 503, wenn der Abbau ihrer ersten Antwort scheiterte,** im zweiten Kandidaten. Geschlossen in `3da49fa`: Dieser Weg wartet wie jede Anfrage, höchstens eine Sekunde, und nimmt dann einen neuen Prozess.
- Im Code gelesen und belassen: Auf diesem Weg, einmal mehr zu fragen, werden die Warnungen der Seite zweimal ausgegeben. Ohne einen Fehler in einem Analyseprozess wird er nicht erreicht.

### In 0.1.27 noch nicht unterstützt

- Eine Konfiguration von cargo, die unter `[env]` einen Namen setzt, der mit `RUSTERPRET_` beginnt, wird abgelehnt; solche Namen sind reserviert.
- Mit `--analysis-limit 1` kann eine Seite, die auf einen Abbau folgt, der nicht endet, die 503 des Limits erreichen.
- Was 0.1.26 aufführt.

### Tests

- Die Suite hat 402 Tests, wo 0.1.26 389 hatte: 395 laufen in `quick`, und sieben werden dort wie bisher ignoriert. Neu, für die Antwort vor dem Abbau: die ganze Ausgabe des Servers, Standardausgabe und Standardfehler in einer Pipe, für eine Seite mit einer Warnung und eine ohne, zwei Anfragen nacheinander, ein Speichern und zwei weitere, Zeile für Zeile die von 0.1.26, was mit 0.1.26 wie veröffentlicht besteht; ein Analyseprozess, den das Gate nach seiner Antwort beendet, durch `abort` und durch einen Panic, wonach die nächste Anfrage von einem neuen bedient wird; und ein Abbau, den das Gate nie enden lässt, wonach eine andere Seite innerhalb von etwa einer Sekunde antwortet und die Ausgabe den Abbau nennt.
- Neu, für den Grundstock: 20 Seiten in drei Runden, mehr als ein Analyseprozess behält, ohne und mit der Schnittstelle, jede Antwort verglichen mit derselben Datei nativ ausgeführt, und der Grundstock einmal geschickt; zwei Analyseprozesse mit verschiedenen Grundstöcken, jeder einmal geschickt und nie vermischt; ein Prozess, der gegen einen Grundstock schickt, den der Server für ihn nicht hält, und der einmal mehr nach allem gefragt wird; ein Prozess, der seinen Grundstock ändert und es sagt, und der nie erneut gefragt wird; ein Grundstock, dessen Siegel nicht zu seinen Funktionen passt, und der nie übernommen wird; ein Vorrat, der ohne den Grundstock neu beginnt; der Grundstock eines lebenden Prozesses, während fünf andere von außen beendet werden; und eine einmal mehr gefragte Seite, deren erster Abbau abbricht oder hängt. Der Test von 0.1.3, der „eine Seite, die für einen Analyseprozess neu ist, bekommt jede behaltene Funktion“ hielt, hält den neuen Vertrag unter einem neuen Namen.
- Neu, für die Einstellungen: ein Projekt, dessen Konfiguration unter `[env]` die Adresse des Gates und eine von neun Einstellungen von Rusterpret setzt, mit und ohne `force = true`, mit und ohne die Schnittstelle: 501 mit beiden Namen, die Abhängigkeiten nicht vorbereitet, kein Kontakt mit dem Gate; ein Name, der nur so beginnt wie die reservierten, bleibt der des Projekts. Mit 0.1.26 wie veröffentlicht wartet der erste Fall 30 s auf eine 503.
- Ein Test fragte `rustc` im Arbeitsordner nach dem Pfad der Toolchain und hing damit davon ab, wo er gestartet wurde; er fragt jetzt im Ordner des Repositorys.
- Mutationen des neuen Codes (`research/2026-12-21-0.1.27/seed/mutate-seed.py` und die des Prüfers in `research/2026-12-21-0.1.27-review/`): Von den sechs des Entwicklers machen fünf einen Test rot. Die sechste und zwei des Prüfers sind grün: Sie nehmen die zweite Schicht hinter der Ablehnung reservierter Namen heraus, die kein Test erreicht, seit es diese Ablehnung gibt. Die Schicht bleibt als Vorsichtsmaßnahme und ist von keinem Test abgedeckt.

### Gemessen

Jede Phase von `measure.py` lief gegen 0.1.26, wie von crates.io installiert, auf dem Programm von `3da49fa`, auf einem AMD Ryzen 9 3950X; jede Änderung wurde im Wechsel gemessen, bevor sie übernommen wurde. Die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Die Anfrage nach einer Änderung ist im Median 0.4 bis 1.3 ms schneller:** 6.123 bis 6.320 ms für 7 Zeilen, wo 0.1.26 6.515 bis 6.869 ms braucht, und 35.560 bis 35.962 ms für 196 Zeilen neben 36.825 bis 37.214 ms, je drei Läufe. Im Wechsel gemessen, mit einer Pause vor jedem Speichern, wie während ein Entwickler liest, fiel das p95 von 190 Zeilen von etwa 19.1 auf 12.7 ms.
- **Eine Seite, die für einen Analyseprozess neu ist,** wird im Median in 15.1 ms beantwortet, wo sie 19.0 ms dauerte, und mit 24 Seiten, im Wechsel gespeichert, dauert eine Vorbereitung 13.3 bis 15.3 ms neben 16.9 bis 17.9 ms; mit einer Seite ändert sich nichts.
- **Der Server hält bei vielen Seiten ein Achtel des Speichers:** 9.8 bis 13.0 MiB anonymen Speicher mit 24 Seiten, im Wechsel gespeichert, wo 0.1.26 60.4 bis 110.0 MiB hielt; 43.4 MiB neben 82.7 MiB nach 24 Seiten, jede zweimal geändert.
- **Vier Clients auf vier Seiten halten mehr Speicher in den Analyseprozessen:** 322.1 MiB anonymen Speicher nach 20,000 Vorbereitungen, wo 0.1.26 im selben Lauf 279.0 MiB hält, in Schritten von etwa 19 MiB in jeweils einem Prozess; über 100,000 zwischen 277.4 und 387.8 MiB. Die Ursache wurde nicht gefunden.
- **Eine Seite nach einem Abbau, der nicht endet,** antwortet nach 1,039 bis 1,056 ms.
- Auf einem Mac mit Apple M5 Max ist der Median in jeder Zeile der Messung im Wechsel niedriger, die erste Anfrage einer neuen Seite 8.06 → 6.68 ms und 24 Seiten im Wechsel 8.54 → 7.07 ms, und der Server hält 34.8 bis 34.9 MiB, wo 0.1.26 86.0 bis 87.2 MiB hielt. Das p95 von 190 Zeilen ohne Pause ist dort höher, 5.23 → 5.59 ms.
- **Einmal gesehen und nicht wieder:** eine Anfrage von 315 ms unter 1,800, nicht wiederholt in 3,600 weiteren.
- **Das Programm ist 41,688 Bytes größer:** 2,652,456 Bytes neben 2,610,768 für 0.1.26 wie installiert.

### Überprüfung von 0.1.27

`testctl.py full` bestand auf `18eaea5`, in einer abgetrennten Kopie. Ausgeführt: Format und Lint des Programms, des Fuzz-Pakets und des Gasts, die 395 Tests mit 7 ignorierten, die Seite des Playgrounds, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen wie bisher zwei ausgelassen sind, der tiefe Zufallslauf mit dem Seed 1797830907 über 20.000 Runden, 181 s Fuzzing für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart und das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: die Prüfung mit dem Referenzclient, der auf der Maschine nicht installiert ist, während sich die Schnittstelle für Programme nicht geändert hat; Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts. Ein früherer Lauf auf `dd65886`, vor der Ablehnung reservierter Namen, bestand ebenfalls. Die Commits nach `18eaea5` ändern Dokumente und Aufzeichnungen; das Programm ist das von `3da49fa`. Die Befehle der README liefen auf dem Release-Build von `786a9b9` (`research/2026-12-21-0.1.27/readme/`).

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte die Kandidaten in zwei Runden (Zweig `review-0.1.27`, `research/2026-12-21-0.1.27-review/`) und riet, `6480c9c` und dann `3da49fa` freizugeben; seine Funde stehen oben. Was hielt: die Antworten von 0.1.26 und des Kandidaten über HTTP und die Schnittstelle in den elf Fällen des Entwicklers und in seinen eigenen, gleich bis auf die Nummer eines Threads im Text eines Panics; die Ausgabe des Servers in Text und Reihenfolge; Signale an einen Analyseprozess zwischen seiner Antwort und dem Ende seines Abbaus, und ein Sturm von 360 Anfragen mit einem Abbruch nach jeder Antwort; in Runde 2 485 Antworten in sechs Varianten, darunter Vorräte, begrenzt auf 0, 150,000, 300,000 und 500,000 Bytes, ohne einen Unterschied zu 0.1.26; und die Ablehnung reservierter Namen in jeder Variante, die er ausprobierte. Er ließ die Suite auf `3da49fa` laufen, mit 395 bestandenen und 7 ignorierten. Offen nach seinem Bericht, in seinen Worten: „Keine Messung von Zeit oder Speicher. Ein scheiterndes oder langsames cargo config get wurde nicht ausprobiert. Die zweite Schicht hinter der 501 (M5, O5, O6) hat keinen Test. Auf dem Mixed-Weg werden die Warnungen einer Seite zweimal ausgegeben (gelesen, nicht ausgeführt; der Entwickler nennt es im Changelog). Der Mac ist Sache des Debuggers.“ Nach diesem Bericht probierte der Entwickler ein scheiterndes `cargo config get` aus (`research/2026-12-21-0.1.27/seed/config/`): Rusterpret startet das cargo der festgelegten Toolchain über seinen Pfad, sodass ein Ersatz im `PATH` nie läuft, und eine Konfigurationsdatei, die cargo nicht lesen kann, endet in einer 500, ohne dass etwas vorbereitet wurde; ein cargo, das dort hängt, wurde nicht ausgeführt. Die zweite Schicht hinter der Ablehnung reservierter Namen ist von keinem Test abgedeckt.

Eine Beobachtung des Prüfers wurde danach erklärt: Ein Test scheiterte in jedem seiner Mutanten-Builds, auch dort, wo die Mutation ihn nicht berühren konnte. Der Test fragte `rustc` im Arbeitsordner nach der Toolchain, und die Mutanten wurden außerhalb des Repositorys gestartet, wo `rustc` eine andere Toolchain ist; der unveränderte Build scheitert von dort genauso. Der Schlüssel der Datei, in der ein Analyseprozess seinen Grundstock behält, ist ein Hash über die Bytes des Programms, sodass zwei Programme mit einer Versionsnummer diese Datei nie teilen: Drei Programme, die sich alle 0.1.26 nennen, schrieben drei Dateien in einen Cache (`research/2026-12-21-0.1.27/seed/key.txt`).

Auf einem Mac mit Apple M5 Max (macOS 27.3) fuhr der Agent „Rusterpret Debugger“ drei Prüfungen (`research/2026-12-21-0.1.27/mac-6480c9c/`, `mac-6992aa6/`, `mac-3da49fa/`). Auf `6480c9c`: die beiden Tests der frühen Antwort, 56 Antworten, wie cargo und 0.1.26 sie gaben, eine Moduldatei, die fehlte und dann angelegt wurde, beantwortet mit 500 und dann 200 im selben Prozess, und die Suite mit 271 vollständig bestandenen von 392 aufgeführten. Auf `6992aa6`: 40 Antworten wie cargo, die neun neuen Tests einzeln, und die Messung im Wechsel gegen 0.1.26, wie von crates.io installiert, die in den Benchmarks steht; sein Lauf der Suite zählt nicht als Abnahme, weil der Starter, der die Ports der Tests innerhalb des dieser Maschine zugewiesenen Bereichs hält, auf dem Weg durch `/bin/bash` verloren ging und zwei Helfer außerhalb des Bereichs lauschten. Auf `3da49fa`: die Suite erneut, mit jedem von 780 Listenern innerhalb des Bereichs: 402 aufgeführt, 281 vollständig bestanden, 1 bestanden mit einem ausgelassenen Teil, 2 meldeten ok, wobei ihr Körper ausgelassen wurde, weil `mkfifo` ersetzt war, 28 ignoriert, 90 nach den Regeln der Prüfmaschine ausgelassen, keiner gescheitert; und die beiden Tests des Deltas bestanden. Der Endstand ändert nach `3da49fa` ein Orakel eines Tests und lief nicht auf einem Mac.

### Veröffentlichung von 0.1.27

Veröffentlicht am 2026-12-21: der Commit `355c065` mit dem Tag `v0.1.27` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.27 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht, jeder Schritt des Verfahrens als eigener Befehl: `main` und der Tag wurden gepusht und vom Server zurückgelesen, bevor das Crate veröffentlicht wurde. Der Baum des Release-Commits ist der von `c20f006`, auf dem `quick` vor dem Tag vollständig lief, mit 395 bestandenen und 7 ignorierten Tests; `full` lief auf `18eaea5`, das sich davon nur in Dokumenten unterscheidet.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-21-0.1.27/publication/`). Die tägliche Prüfung von AIDE las währenddessen die ganze Zeit die Platte, deshalb sind die Zeiten einzelne Läufe und keine Messung:

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.27 von crates.io in ein leeres Verzeichnis (`--root`) in 17.1 Sekunden, der Build 15.4 Sekunden, bei einer Last von 5.6 zu Beginn. Der erste Start des installierten Befehls dauerte 15.2 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48`, nachdem `6 * 7` in `6 * 8` geändert war. Der installierte Befehl hat 2,652,520 Bytes, 64 mehr als der Build im Checkout; das wurde nicht untersucht.
- Ein Update: Dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.26 enthielt, ersetzte es in 15.8 Sekunden durch 0.1.27, der Build 15.0 Sekunden. Vorher lieferte 0.1.26 `hello.rs` mit `42` aus; danach bereitete der erste Start die Standardbibliothek erneut vor und gab seine Adresse nach 15.6 Sekunden aus, und 0.1.27 lieferte `42` aus. Der Ordner von 0.1.26 blieb im Cache-Ordner neben dem neuen, mit jeweils 101 MB.
- Auf einer Maschine ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), dann `rusterpret` 0.1.27, in insgesamt 76.3 Sekunden, der Build 28.5 Sekunden. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 52.2 Sekunden dauerte, wo derselbe Schritt bei 0.1.26 18.0 Sekunden dauerte; die Toolchain war gerade auf die Platte geschrieben worden, die AIDE las, und die Ursache wurde nicht untersucht. `hello.rs` antwortete mit `42`, dann `48`. Der dort installierte Befehl hat 2,656,616 Bytes.
- Ein frischer Klon des Repositorys, auf `355c065` mit dem Tag `v0.1.27`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 395 bestandenen und 7 ignorierten, in 189.0 Sekunden.
- Was in dieser Version neu ist, mit dem installierten Befehl: Ein Projekt, dessen Konfiguration von cargo `RUSTERPRET_TARGET` unter `[env]` setzt, und eines, das `RUSTERPRET_GATE_STOCK` mit `force = true` setzt, wurden ohne die Schnittstelle mit 501 und dem reservierten Namen beantwortet; eines, das einen eigenen Namen setzt, wurde mit 200 beantwortet. Mit `--api` bekamen alle drei die 501 für `[env]`, die dort schon seit früher gilt. Zwanzig Seiten, die für den Analyseprozess neu waren, wurden nacheinander vorbereitet, und nur die erste schickte die Bibliotheksfunktionen des Grundstocks: 1,002 Funktionen, und 29 bei jeder der anderen.
- Nach der Veröffentlichung nachgetragen: Der Bereich `mcp-client`, den `full` übersprang, weil `RUSTERPRET_REFERENCE` für diesen Lauf nicht gesetzt war, lief am 2026-12-21 um 07:28 gegen das veröffentlichte 0.1.27 mit dem TypeScript SDK 1.32.2: 36 Prüfungen über jeden der beiden Transportwege, alle bestanden (`research/2026-12-21-0.1.27/publication/mcp-client.txt`). Das SDK war nicht verschwunden: Frühere Läufe nannten in dieser Variable einen Ordner eines anderen Threads, und dieser Lauf setzte sie nicht.
- Nach der Veröffentlichung nachgetragen: Die Installation auf einer Maschine ohne Rust lief am 2026-12-21 um 09:12 noch einmal, nachdem AIDE geendet hatte, ohne einen anderen Prozess über 16 Prozent eines Prozessors und bei einer Last von 4.0, die vom vorigen Lauf her fiel (`publication/bare-quiet.txt`). Sie dauerte 40.6 Sekunden, der Bau 15.9 Sekunden und der erste Start 18.2 Sekunden, wie bei 0.1.26 (18.0 Sekunden); die 52.2 Sekunden oben gehören zur Platte, die AIDE las. Der dort installierte Befehl hat 2,656,792 Bytes.
- Nach der Veröffentlichung nachgetragen: Auf einem Mac mit Apple M5 Max (macOS 27.3) prüfte der Agent „Rusterpret Debugger“ das veröffentlichte 0.1.27, von crates.io mit `--locked` installiert, dessen Paket der Tag `355c065` ist (`research/2026-12-21-0.1.27/mac-published/`). Mit jedem Listener der Tests im Bereich, der dieser Maschine zugewiesen ist: Von den 402 Tests des Tags bestanden 281 vollständig, darunter die 13 neuen einzeln und der Test der Dokumente, 1 bestand mit einem ausgelassenen Teil, 2 meldeten ok mit ausgelassenem Körper, weil `mkfifo` ersetzt war, 28 waren ignoriert und 90 nach den Regeln der Prüfmaschine ausgelassen, keiner schlug fehl. 36 Antworten stimmten mit und ohne Schnittstelle mit cargo überein, eine Seite antwortete `20` und nach einer Änderung im selben Prozess `31`, eine fehlende Moduldatei gab E0583, und die nächste Anfrage nach ihrem Anlegen antwortete, und die Warnungen kamen vollständig und in ihrer Reihenfolge.
- Die MCP Registry ist der Schritt des Koordinators: Am 2026-12-21 um 07:30 war 0.1.27 dort nicht eingetragen, und das wird festgehalten, sobald es eingetragen ist.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### Fehler in 0.1.27 und was sie gelehrt haben

- **Zehn Starts tragen keine Aussage über Ausreißer.** Die Benchmarks von 0.1.26 sagten über drei langsame Vorbereitungen nach einer Änderung von `Cargo.toml`, dass 0.1.25 „unter seinen zehn keinen solchen Start“ hat. Im Wechsel gemessen, haben beide Versionen sie; sie gehören zur Maschine. Die Regel: Ein Unterschied zwischen zwei Versionen wird nur aus einer Messung im Wechsel festgestellt.
- **Ein Test, der nie auslöste, was er testet.** Die erste Form des Tests für F3 markierte das Scheitern beim ersten Ereignis des Gates als erledigt, sodass der Abbruch nie geschickt wurde, und der Test bestand auf dem Code mit dem Fehler. Der Lauf gegen das Programm vor der Korrektur zeigte es. Die Regel: Ein neuer Test für einen Fehler läuft einmal gegen das Programm, das den Fehler hat, und muss dort mit der eigenen Meldung des Fehlers scheitern.
- **Eine Schicht, die niemand sehen konnte, wurde behalten, bis ein Test sie zeigte.** Zwei Prüfungen des Grundstocks blieben unter Mutation grün, weil hinter jeder eine andere Prüfung stand. Jede bekam einen Hook, der die andere Schicht abschaltet, und einen eigenen Test.

## 0.1.26 (2026-12-20)

0.1.26 schließt, was 0.1.24 und 0.1.25 als ihren ersten offenen Punkt nannten: Hinter der Schnittstelle wurde ein Crate vom echten Compiler kompiliert, der jede Datei liest, die der Nutzer lesen kann. Jetzt kompiliert Rusterpret ein Crate dort selbst, in einem eigenen Prozess, allein aus den Dateien des Ordners dieses Crates. Damit kommen drei kleinere Dinge hinter der Schnittstelle: Ein Crate wird nicht mehr bei jeder Vorbereitung neu kompiliert, der Text, den ein Programm zur Laufzeit schreibt, wird nicht mehr ersetzt, und eine Seite bindet keine Datei über einen absoluten Pfad ein. Ohne die Schnittstelle hat sich nichts geändert: Dort antwortet eine Seite Byte für Byte wie mit 0.1.25, und ein Crate wird vom echten Compiler kompiliert, wie cargo es tut.

### Hinter der Schnittstelle wird ein Crate innerhalb von Rusterpret kompiliert

- **Der Wrapper wird nicht mehr zum Compiler.** Für ein Crate, eine Einheit, die kein Mitglied des Projekts ist, startet der Wrapper, den cargo aufruft, Rusterpret selbst noch einmal, mit der geleerten Umgebung von 0.1.24 und keiner Variable mehr, und dieser Prozess führt den Compiler, den er enthält, mit den Argumenten von cargo und einem Lader aus, der an den Ordner des Crates gebunden ist. Der Lader gibt die Dateien unterhalb dieses Ordners heraus, durch einen Durchgang, der keinem Link aus ihm hinaus folgt, und die Quellen der Standardbibliothek; für jede andere Datei bekommt der Compiler die Ablehnung von 0.1.25. Was der Compiler schreibt, die Metadaten und die Vermerke für cargo, schreibt er dorthin, wo cargo es ihm gesagt hat, wie bisher.
- **Ein Crate, das eine Datei über den Pfad seines Manifests einbindet, kompiliert wieder:** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))`. Das Crate hält seit 0.1.24 einen Platzhalter für diesen Pfad, und der Lader findet jetzt die Datei dahinter, auch wo der Compiler den Ordner der einbindenden Datei vor den Platzhalter gesetzt hat. Für eine Seite und eine lokale Bibliothek hebt das die Grenze auf, die 0.1.24 nannte: Eine Datei unterhalb des bedienten Ordners erreicht ein Crate hinter seinem Platzhalter so, wie es eine Datei darin tut.
- **Ein Crate, das nach einer Variable fragt, die es nie bekommt, wird nicht neu kompiliert.** Mit `option_env!("HOME")`, `PATH`, `TMPDIR` oder `CARGO_HOME` in einem Crate kompilierten 0.1.24 und 0.1.25 dieses Crate und jedes Crate darüber hinter der Schnittstelle bei jeder Vorbereitung neu, weil der Compiler für cargo vermerkte, dass die Variable nicht gesetzt war, und cargo sie hat. Der Compiler innerhalb von Rusterpret nimmt einen solchen Vermerk heraus, wenn die Variable keine von denen ist, die er bekommt (`CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` und die beiden Pfade des Manifests); ein Vermerk mit einem Wert und ein Vermerk für einen dieser Namen bleiben, sodass ein Crate, dessen `description` sich geändert hat, neu kompiliert wird, wenn es nach `CARGO_PKG_DESCRIPTION` fragt. Die Seite antwortet mit dem alten Wert, bis der Server neu startet, mit und ohne die Schnittstelle und in 0.1.25 ebenso; das ist offene Arbeit.

### Sicherheit und Korrektheit: was ein Crate hinter der Schnittstelle las, in Versionen wie veröffentlicht

Gefunden von der unabhängigen Prüfung von 0.1.24 und dort mit 0.1.23 und 0.1.24 wie installiert belegt; also seit 0.1.15, und mit 0.1.25 wie installiert erneut belegt durch die Tests dieser Version. Hinter der Schnittstelle band ein Crate des Cargo-Home oder einer konfigurierten Quelle mit `include_str!` oder `include_bytes!` und einem absoluten Pfad oder `..` die Befehlszeile des Compilers mit den echten Pfaden ein, die Umgebung des Servers über `/proc` mit ihren Geheimnissen und dem Token der Schnittstelle, eine Datei mit Zugangsdaten im Cargo-Home und `/etc/hostname`, und die Seite gab den Wert jedem, der fragte. Es brauchte ein dafür geschriebenes Crate; kein Weg war bekannt, auf dem ein Programm hinter der Schnittstelle eines in die Quelle bringt. Jetzt kompiliert jedes davon nicht, die Seite antwortet mit 500, und kein Byte der Datei steht in einer Antwort oder im Log; die Antwort ist dieselbe, ob die Datei da ist oder nicht.

### Hinter der Schnittstelle wird der Text eines Programms zur Laufzeit nicht mehr ersetzt

Seit 0.1.23 lief die Ersetzung von Pfaden über das, was eine Seite ausgab, und über den Text eines Laufzeitfehlers, und eine Seite, die einen geratenen Pfad des Cargo-Home, der Toolchain oder des Cache-Ordners ausgab, bekam den Platzhalter zurück, wo die Vermutung stimmte. Seit 0.1.24 hält kein Wert eines Programms einen solchen Pfad, deshalb verbarg diese Ersetzung nichts und bestätigte nur eine Vermutung. Jetzt kommen das, was eine Seite ausgibt, der Text eines Laufzeitfehlers und sein `error.message` so zurück, wie das Programm sie geschrieben hat, auch bei einem abgelehnten Zugriff auf eine Datei, wo die Meldung den Pfad nennt: Eine richtige und eine falsche Vermutung ergeben dieselben Bytes über `run`, ein `GET` und das Log. Die 60 Fälle der Bestandsaufnahme von 0.1.24 enthalten hinter der Schnittstelle weiterhin keinen echten Pfad, und ihre 64 Zeilen sind Byte für Byte die von 0.1.25.

### Hinter der Schnittstelle bindet eine Seite keine Datei über einen absoluten Pfad ein

Eine absichtliche Änderung des Verhaltens, für eine Seite und eine lokale Bibliothek, solange die Schnittstelle eingeschaltet ist. Jeder dieser Fälle lief in 0.1.18 bis 0.1.25 und wird jetzt abgelehnt, mit einem Text, der den Ausweg nennt; der Test jedes Falls ist umgedreht:

- **Ein Modul oder ein `include!` über den absoluten Pfad einer Datei des bedienten Ordners,** `#[path = "/…/site/helper/part.rs"]`. Nenne es über einen relativen Pfad. Das schließt den Punkt, den 0.1.25 offen ließ: Der Compiler sucht ein nicht deklariertes Modul neben einer Datei unter dem Namen, den die Datei hat, und neben einer absolut genannten Datei folgte er einem Link des Besitzers aus dem bedienten Ordner hinaus, über einen Link auf einen Ordner und `..` zu jedem Namen zwei Ordner über seinem Ziel. Für eine relativ genannte Datei sucht er vom leeren Ordner von 0.1.25 aus und findet nichts.
- **Eine Datei eines Crates über ihren echten Pfad,** mit `include!`, `#[path]`, `include_str!` oder `include_bytes!`, auch in einer lokalen Bibliothek. Nenne sie über ihren Platzhalter, `<cargo-home>/…` oder `<outside>/…`, der die Crates erreicht, die das Projekt nutzt. Eine Seite, die einen echten Pfad des Cargo-Home ausprobierte, erfuhr aus der Antwort, ob die Vermutung stimmte; jetzt bekommen ein richtiger und ein falscher Pfad dieselbe Ablehnung.
- **Eine Datei außerhalb des bedienten Ordners über einen absoluten Pfad,** und `include_str!` oder `include_bytes!` einer Quelle der Standardbibliothek über ihren echten Pfad bekommen ebenfalls diese Ablehnung, dieselbe für eine Datei, die existiert, und eine, die nicht existiert.
- `include_str!` und `include_bytes!` über den absoluten Pfad einer Datei des bedienten Ordners laufen wie bisher.

Die Ablehnung wird aus dem Pfad entschieden, wie er geschrieben ist, bevor irgendein Blick ins Dateisystem fällt.

### Der Preis, und was offen bleibt

- **Der Text einer Diagnose wird weiterhin ersetzt, deshalb wird ein geratener Pfad darin bestätigt.** Eine Seite, die einen geratenen Pfad der Toolchain, des Cargo-Home oder des Cache-Ordners in ein `compile_error!` setzt oder auf eine Zeile, die der Compiler neben einem Fehler zitiert, bekommt den Platzhalter zurück, wo die Vermutung stimmte. Der Text muss ersetzt werden, weil die vorbereitete Standardbibliothek den echten Pfad der Toolchain als Namen ihrer Dateien trägt und der Compiler sie ausgibt. Ein Test hält den offenen Zustand.
- **Der Pfad der Toolchain lässt sich mit `include!` oder `#[path]` bestätigen,** über einen geratenen absoluten Pfad in die Quellen der Standardbibliothek, die der Compiler selbst über diesen Pfad liest, wenn eine Diagnose sie zitiert. Beide Punkte haben eine Wurzel und einen Weg, sie zu schließen: eine vorbereitete Standardbibliothek, deren Dateien mit dem Platzhalter benannt sind, mit dem echten Pfad wieder eingesetzt, wo die Schnittstelle ausgeschaltet ist. Das baut um, wie die Bibliothek vorbereitet wird, und braucht eine eigene Messung; es steht auf der Roadmap nach Geschwindigkeit und Speicher.
- **Die Nummer des Serverprozesses ist einem Programm bekannt,** wie nativ: `std::process::id()` gibt sie, und der Text eines Panics, den niemand fängt, nennt den Thread. Das wird nicht geändert. Da ein Crate `/proc` nicht mehr liest, ist hinter der Schnittstelle nichts bekannt, das über sie eine Datei liest.
- **Die Meldung von cargo über ein Crate, das nicht kompiliert, bleibt auf der Maschine des Servers,** wie bisher; sie nennt den echten Pfad einer Datei, nach der das Crate fragte.
- **Ein Crate aus einer Quelle, die kein Ordner von Dateien wie geschrieben ist,** aus git, und ein Build-Skript oder ein prozedurales Makro bleiben wie bisher abgelehnt.
- Der Pfad des bedienten Ordners ist nicht verborgen, wie 0.1.24 sagte.

### Was die Prüfung in den Kandidaten von 0.1.26 fand

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte `881fac0` und danach den Unterschied bis `5d5ea17` (Zweig `review-0.1.26`, `research/2026-12-20-0.1.26-review/`) und riet, den zweiten freizugeben und nicht den ersten:

- **Die Meldung eines Fehlers bestätigte weiterhin einen geratenen Pfad,** im ersten Kandidaten: Eine Seite, die zur Laufzeit `<guess>/q.txt` las, mit dem echten Cargo-Home als Vermutung, bekam in einer Antwort ihren eigenen Text im Body und `<cargo-home>/q.txt` in `error.message`. Die erste Form erkannte einen Laufzeitfehler an seiner Klasse, und ein abgelehnter Zugriff auf eine Datei hat eine andere Klasse. Geschlossen in `5d5ea17`, wo der Ursprung entscheidet; der Prüfer führte danach 96 Paare aus einer richtigen und einer falschen Vermutung über 12 Operationen aus und fand bis auf die Vermutung dieselben Bytes.
- **Ein Crate las `RUSTC_ICE`,** das der erste Kandidat seinem Compiler gab, und wurde deshalb bei jeder Vorbereitung neu kompiliert. Die Variable ist weg; die Datei, die sie verhindern sollte, schreibt ein Hook, den dieser Weg in den Compiler nicht installiert.
- **Eine Mutation blieb in den 53 Tests der Schnittstelle grün:** Ein absoluter Pfad mit einem Platzhalter darin, etwa `/etc/<cargo-home>/vendor/…`, erreicht die Datei des Crates, und kein Test sagte das. Jetzt tut es einer.
- Nicht aus dieser Version und deshalb auch in 0.1.25: Eine benannte Pipe im Ordner eines Crates oder im bedienten Ordner hält die Vorbereitung der Abhängigkeiten auf Dauer an; nachdem sich die `description` eines Crates geändert hat, antwortet die Seite mit der alten, bis der Server neu startet; ein Crate mit `#![feature]` wird als Manifest gemeldet, das nach einem instabilen Feature von cargo fragt. Sie sind offene Arbeit.

### In 0.1.26 noch nicht unterstützt

- Hinter der Schnittstelle binden eine Seite und eine lokale Bibliothek eine Datei über einen relativen Pfad oder über den Platzhalter eines Crates ein, nicht über einen absoluten Pfad.
- Hinter der Schnittstelle wird ein geratener Pfad der Toolchain, des Cargo-Home oder des Cache-Ordners durch den Text einer Diagnose bestätigt, und der Pfad der Toolchain durch `include!` oder `#[path]`.
- Was 0.1.25 aufführt, ohne seinen ersten Punkt.

### Tests

- Die Suite hat 389 Tests, wo 0.1.25 385 hatte: 382 laufen in `quick`, und sieben werden dort wie bisher ignoriert. Neu: ein Crate hinter der Schnittstelle, das einbindet, was außerhalb seines Ordners liegt, zehn Fälle (die Befehlszeile und die Umgebung des Compilers über `/proc`, in zwei Schreibweisen, eine Datei des Cargo-Home mit `..` und hinter dem Platzhalter, `/etc/hostname`, ein Crate, das keine Abhängigkeit ist, über seinen Pfad und hinter dem Platzhalter, ein Link im Crate, der hinausführt, und eine Datei, die kein Text für den Parser ist), jeder mit der Datei da und nicht da, verglichen über die ganze Antwort eines `GET`, von `describe` und von `run` und das Log; ein Crate, das eine Datei seines eigenen Ordners auf drei Arten einbindet, mit und ohne die Schnittstelle, neben `cargo run`; ein Crate, das nach `HOME`, `PATH` und `TMPDIR` fragt, unter einem Crate, das davon abhängt, über zwei Änderungen des Manifests der Seite nicht neu kompiliert, wobei gelesen wird, was der Compiler für cargo vermerkt; und eine richtige und eine falsche Vermutung des Cargo-Home, der Toolchain und des Cache-Ordners in dem, was eine Seite ausgibt, in einem Panic, in ihrer Antwort und im Pfad einer Datei, die sie liest, nach der sie fragt oder die sie anlegt, und des Pfads eines Crates in `include_str!`, `include_bytes!` und `include!`.
- Umgedreht, weil sich das Verhalten absichtlich geändert hat: das Crate, das eine Datei über den Pfad seines Manifests einbindet, das jetzt kompiliert; das Modul, das über den absoluten Pfad des bedienten Ordners genannt wird, die lokale Bibliothek, die eine Datei eines Crates über ihren absoluten Pfad einbindet, die Seite, die eine so einbindet, und `include_bytes!` einer Quelle der Standardbibliothek, die jetzt abgelehnt werden; und im Test von 0.1.25 das Modul, das über einen absoluten Pfad neben einem Link genannt wird, der den offenen Zustand hielt und jetzt den geschlossenen hält, ergänzt um den Fall über einen Link auf einen Ordner und `..`.
- Der Test der Grenze eines Crates wird außerhalb von Linux ignoriert, wie die beiden von 0.1.25.
- Der Test, der in 0.1.25 einmal unter Last scheiterte, wartet auf die Abhängigkeiten, bevor er fragt; mit einer Sperre, die 3 s gehalten wurde, scheiterte die alte Form wie damals, die neue besteht.
- Mutationen des neuen Codes, jede gebaut und gegen elf Tests ausgeführt (`research/2026-12-20-0.1.26/mutations.txt`): zehn, neun rot. Die grüne, der Compiler eines Crates in den leeren Ordner verlegt oder nicht, ändert nichts, was ein Fall erreichen kann, und ihr Code wurde herausgenommen.
- Die Bestandsaufnahme von 0.1.24 lief erneut (`research/2026-12-20-0.1.26/inventory.txt`): Hinter der Schnittstelle enthält keine Zeile das Cargo-Home, die Toolchain oder den Ordner des Caches, und alle 64 Zeilen sind dieselben Bytes wie mit 0.1.25, obwohl der Text eines Laufs nicht mehr ersetzt wird; ohne die Schnittstelle sind 61 von 62 Zeilen dieselben, und die eine, die abweicht, enthält die Nummer eines Prozesses. Eine Probe von 13 weiteren Werten zur Laufzeit, darunter der Ordner des Manifests und `file!()` einer Seite, einer lokalen Bibliothek und eines Crates, drei Panics innerhalb der Standardbibliothek, `current_dir`, `current_exe` und `temp_dir`, enthält ebenfalls keinen (`research/2026-12-20-0.1.26/probes/`).

### Gemessen

Gemessen mit `measure.py` in den beiden Phasen, die die Analyse hinter der Schnittstelle erreichen, und mit zwei Skripten für ein Projekt mit einem Crate, auf einem AMD Ryzen 9 3950X; die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md). Der Benchmark und die anderen Phasen liefen nicht.

- **Ein Crate, das Rusterpret selbst kompiliert, kostet etwa, was der echte Compiler kostete:** dasselbe innerhalb der Streuung für ein Crate, 12 bis 15 ms mehr an beiden Enden für ein größeres. Hinter der Schnittstelle, wenn nichts vom Projekt kompiliert ist, dauert die Vorbereitung der Abhängigkeiten eines Projekts mit `strsim` 0.11.1 246 bis 257 ms, wo 0.1.25 wie installiert 237 bis 266 ms braucht, und mit `base64` 0.22.1, 6,967 Zeilen, 264 bis 288 ms neben 252 bis 273 ms; fünf Starts je Programm im Wechsel. Nach einer Änderung von `Cargo.toml` dauert sie in zwölf von fünfzehn Fällen in jedem Projekt 98 bis 105 ms, wie mit 0.1.25 (98 bis 107 ms); drei hintereinander in einem Start jedes Projekts dauerten 135, 432 und 172 ms und 130, 163 und 133 ms, und was sie störte, wurde nicht gefunden.
- **Ein Crate, das nach `HOME` fragt, kostet nicht mehr bei jedem Start seine Prüfung:** 99 bis 114 ms bei den sieben Starts nach dem ersten hinter der Schnittstelle, wo 0.1.25 195 bis 416 ms braucht; ohne die Schnittstelle 101 bis 102 ms neben 99 bis 103 ms. Ein Durchgang.
- **Über die Schnittstelle** wurde 0.1.26 allein gemessen, drei Läufe, wie 0.1.25, dreieinhalb Stunden danach; kein Vergleich im Wechsel. Die Anfrage nach dem Speichern über die HTTP-API dauert für eine Seite mit 8 Zeilen 7.237 bis 7.622 ms, wo der Durchgang von 0.1.25 7.078 bis 7.168 ms hatte, und für 196 Zeilen 37.044 bis 37.541 ms, wo er 36.717 bis 37.361 ms hatte; der niedrigste Median jedes Wegs ist um 0.16 bis 0.65 ms höher. Ob das am Programm liegt, wurde nicht gemessen; es ist ein Thema von 0.1.27.
- **Speicher mit 24 Seiten, im Wechsel mit 0.1.25:** Der Server hält bei beiden 82.7 MiB nach der zweiten Änderung jeder Seite, der Analyseprozess 133.8 MiB neben 137.4 MiB.
- **Das Programm ist 14,944 Bytes größer** als 0.1.25 wie installiert: 2,610,600 Bytes neben 2,595,656.
- Nichts von 0.1.26 wurde auf einem Mac gemessen.

### Überprüfung von 0.1.26

`testctl.py full` bestand auf `f12c34e`, auf einer isolierten Kopie, mit dem Referenzclient (`research/2026-12-20-0.1.26/full-f12c34e.txt`). Ausgeführt, alle siebzehn Bereiche: Format und Lint des Programms, des Fuzz-Pakets und des Gasts, die 382 Tests mit 7 ignorierten, die Seite des Playgrounds, die Prüfung mit dem TypeScript-SDK 1.32.2, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen zwei wie bisher ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797802453 über 20,000 Runden, 181 s Fuzzing für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart mit 4 Tests in 530 s und das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts. Kein Zeitplan ist eingerichtet. Ein erster Lauf auf `c1611cb` scheiterte nur an einem Test, dem der Dokumente, in zwei Bereichen, weil die zweite Runde der Übersetzungen nach diesem Commit kam (`full-c1611cb.txt`); der Lauf oben ist der auf dem Stand mit ihnen. Die Befehle der README liefen auf dem Release-Build von `611725d` (`research/2026-12-20-0.1.26/readme/`). Das Programm ist in alldem das von `5d5ea17`: Die Commits danach ändern Tests, Dokumente und Aufzeichnungen.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte `881fac0` und danach den Unterschied bis `5d5ea17` (Zweig `review-0.1.26`, `research/2026-12-20-0.1.26-review/`) und riet, `5d5ea17` freizugeben; seine Funde stehen oben. Was hinter der Schnittstelle hielt: 172 Fälle dessen, was ein Crate liest, acht Wege mal sieben Schreibweisen mal vier Zustände des Ziels, ohne Inhalt und mit denselben Bytes in jedem Zustand, und die festen Ziele, darunter `/proc/self/environ`, `/proc/<server>/environ`, `/etc/hostname`, `credentials.toml` und ein anderes Crate, abgelehnt, während 0.1.25 in 30 der Fälle den Inhalt herausgab; jedes Programm, das der Server und seine Kinder starten, mit `strace` aufgezeichnet, mit dem Geheimnis und dem Token allein in der Umgebung des Servers; 90 Gruppen dessen, was eine Seite und eine lokale Bibliothek einbinden, mit denselben Bytes in jedem Zustand; 30 Panics und Orte und 25 Variablen zur Laufzeit ohne echten Pfad; kein Crate wegen einer Variable neu kompiliert, über drei Starts und zwei Änderungen; 76 Fälle eines Crates neben `cargo run` in drei Profilen; ohne die Schnittstelle 106 von 107 Antworten Byte für Byte die von 0.1.25, die andere abweichend in der Nummer der Version im Pfad des Caches. Von seinen 13 Mutationen auf `5d5ea17` machten zwölf einen Test rot; die dreizehnte hat jetzt einen Test. Es ließ die ganze Suite auf `cba37fd` laufen, mit 382 bestandenen und 7 ignorierten. Von diesem Agenten nicht geprüft: macOS und jede Toolchain außer der festgelegten; 0.1.25 wie von crates.io installiert, weil es mit einem Build des Tags verglich; ein Cargo-Home mit dem Aufbau einer Registry und Quellen aus git, da alle seine Proben Verzeichnisquellen verwenden; eine Toolchain hinter einem Link; ein echter interner Fehler des Compilers innerhalb von Rusterpret, nur im Quelltext gelesen; eine Datei, die ausgetauscht wird, während der Compiler läuft, harte Links, Pfade, die kein UTF-8 sind; `rusterpret mcp` über die Standardeingabe, der Playground und die Messungen.

Auf einem Mac mit Apple Silicon (macOS 27.3) fuhr der Agent „Rusterpret Debugger“ den ersten Kandidaten `38c378e` (`research/2026-12-20-0.1.26/mac/`), defensiv: Ein Crate einer Verzeichnisquelle, das eine Datei über den Pfad seines Manifests einbindet, antwortete `42` wie cargo, zuerst aus einem leeren Cache kompiliert und dann wiederverwendet; ein Panic darin wurde über HTTP und die Schnittstelle `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` genannt, mit dem Text von nativem Rust; eine Seite, ein Modul, ein über ein relatives `#[path]` benanntes Modul und eine lokale Bibliothek antworteten `42` und `43` nach einer Änderung im selben Prozess, mit und ohne die Schnittstelle; und ein über einen absoluten Pfad benanntes Modul wurde hinter der Schnittstelle abgelehnt und lief ohne sie, wie beabsichtigt. Von den 389 Tests bestanden 278 vollständig, 1 bestand ohne die Speicherspitze, 2 meldeten ok, wobei ihr Körper ausgelassen wurde, 28 wurden ignoriert und 79 nach den Regeln der Prüfmaschine ausgelassen; einer scheiterte, der Test der Dokumente, weil die Übersetzungen auf diesem Commit noch nicht waren. Auf einem Mac nicht gelaufen: das Delta von `5d5ea17`, eine Datei außerhalb des bedienten Ordners oder ein Crate in ihren Zuständen, und die Tests der Grenze, die dort ignoriert werden.

Nachtrag nach der Veröffentlichung: Derselbe Agent prüfte danach auf diesem Mac die veröffentlichte 0.1.26, von crates.io mit `--locked` installiert; das Paket ist der Tag `7470c3c` und enthält damit das Delta von `5d5ea17` (`research/2026-12-20-0.1.26/mac-published/`). Neun Paare einer Antwort vor und nach einer Änderung stimmten mit `cargo run` überein, mit der Schnittstelle `42` und `43` im selben Prozess. Ein Crate einer Verzeichnisquelle, das eine Datei über den Pfad seines Manifests einbindet, antwortete wie cargo, und ein Panic darin wurde wie nativ `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` genannt, mit Status 500 für ein `GET` und in der Antwort der Schnittstelle. Eine Seite, ein Modul, ein über ein relatives `#[path]` benanntes Modul und eine lokale Bibliothek bestanden mit und ohne die Schnittstelle, und ein über einen absoluten Pfad benanntes Modul wurde mit ihr abgelehnt und lief ohne sie. Von den 389 Tests des Tags bestanden 279 vollständig, 1 bestand ohne den Teil, der `/proc` liest, 2 meldeten ok, wobei ihr Körper ausgelassen wurde, weil `mkfifo` ersetzt war, keiner scheiterte, 28 wurden ignoriert und 79 nach den Regeln der Prüfmaschine ausgelassen; der Test der Dokumente bestand. Auf einem Mac weiterhin nicht geprüft: was ein Crate oder eine Seite über diesen defensiven Umfang hinaus liest.

### Veröffentlichung von 0.1.26

Veröffentlicht am 2026-12-20: der Commit `7470c3c` mit dem Tag `v0.1.26` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.26 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht, jeder Schritt des Verfahrens als eigener Befehl: Der Tag und `main` wurden gepusht und vom Server zurückgelesen, bevor das Crate veröffentlicht wurde.

Vor dem Tag lief `quick` auf dem endgültigen Stand, ohne etwas zu übernehmen: Format und Lint bestanden, und die 382 Tests bestanden bei 7 ignorierten, in 285 s bei einer Last von 12, während andere Agenten bauten. Das ließ vom Budget von 300 s 6 s für die Seite des Playgrounds übrig, und dieser Bereich wurde abgeschnitten. Ein zweiter Lauf übernahm die bestandenen Bereiche und führte die Seite des Playgrounds allein aus; sie bestand in 7.8 s.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-20-0.1.26/publication/`), während andere Agenten auf der Maschine bauten:

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.26 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf der Maschine. Der ganze Lauf dauerte 16.4 Sekunden, der Build 14.8 Sekunden, bei einer Last von 1.8 zu Beginn. Der erste Start des installierten Befehls dauerte 15.1 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48`, nachdem `6 * 7` in `6 * 8` geändert war. Der installierte Befehl hat 2,610,768 Bytes, 168 mehr als der Build im Checkout; das wurde nicht untersucht.
- Was in dieser Version neu ist, mit dem installierten Befehl, in einem Projekt mit einem Crate aus einer Verzeichnisquelle. Mit `--api`: Ein Crate, das eine Datei über den Pfad seines Manifests einbindet, antwortete mit 200 und der Datei; ein Crate, das `credentials.toml` des Cargo-Home mit `..` einbindet, und eines, das `/proc/self/environ` einbindet, antworteten mit 500, und weder die Zeile dieser Datei noch ein Geheimnis in der Umgebung des Servers stand in der Antwort oder in der Ausgabe des Servers. Dieselben drei ohne `--api`: jeweils 200, mit der Datei des Crates, mit der Zeile des Cargo-Home und mit dem Geheimnis des Servers, so wie der echte Compiler sie kompiliert. Und mit `--api` bekam eine Seite, die den richtigen Pfad des Cargo-Home ausgab und als Antwort lieferte, ihn so zurück, wie sie ihn geschrieben hatte, ebenso einen falschen.
- Ein Update: Dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.25 enthielt, ersetzte es in 15.5 Sekunden durch 0.1.26, der Build 14.2 Sekunden, bei einer Last von 22.8. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 15.0 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.25 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der installierte Befehl hat 2,610,768 Bytes.
- Auf einer Maschine ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.26. 38.2 Sekunden insgesamt, 14.9 Sekunden für den Build, bei einer Last von 12.3. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 18.0 Sekunden dauerte, und `hello.rs` antwortete mit `42`, dann `48`. Der dort installierte Befehl hat 2,614,896 Bytes, 4,128 mehr als der in ein leeres Verzeichnis installierte; das wurde nicht untersucht.
- Ein frischer Klon des Repositorys, auf `7470c3c` mit dem Tag `v0.1.26`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 382 bestandenen und 7 ignorierten, in 166.2 Sekunden. Es lief einmal.
- Der Koordinator las den veröffentlichten Stand: Der Tag ist `main`, das Crate ist 0.1.26, `server.json` nennt 0.1.26 oben und im Paket, und die README enthält `mcp-name: io.github.LEVOGNE/rusterpret`. Die MCP Registry ist nicht aktualisiert: Am 2026-12-20 um 23:30 führte sie 0.1.16 und 0.1.21, und 0.1.22 bis 0.1.26 sind dort nicht eingetragen. Der Eintrag ist der Schritt des Koordinators und wird festgehalten, wenn er da ist.
- Von der veröffentlichten 0.1.26 war, als dies geschrieben wurde, nichts auf einem Mac gelaufen; die Prüfung, die folgte, steht am Ende von „Überprüfung von 0.1.26“.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### Fehler in 0.1.26 und was sie gelehrt haben

- **Eine Ablehnung hatte zwei Wortlaute, und der Wortlaut verriet den Zustand.** Die erste Form der Regel für absolute Pfade beantwortete einen Pfad in den Ordner eines Crates mit einem Text und jeden anderen Pfad außerhalb mit einem anderen, sodass der Text eine richtige Vermutung von einer falschen unterschied. Der Test, der eine richtige und eine falsche Vermutung vergleicht, fand es beim ersten Lauf. Die Regel: Eine Ablehnung, die davon abhängt, wohin ein Pfad führt, wird aus dem Pfad entschieden, wie er geschrieben ist, und hat einen Text für jeden Pfad ihrer Art.
- **Eine Änderung, die nichts beobachten kann, wurde gebaut und wieder herausgenommen.** Der Compiler für ein Crate wurde zuerst in den leeren Ordner von 0.1.25 verlegt, wie die Analyse einer Seite. cargo nennt jede Datei eines Crates über ihren absoluten Pfad, deshalb sucht der Compiler dort nichts von seinem Arbeitsordner aus, und die Mutation ohne die Verlegung blieb grün. Die Verlegung wurde entfernt.
- **Eine Seite, die ihre Antwort behielt, wurde als ein Crate gelesen, das nicht neu kompiliert wurde.** Der Test des Crates, das nicht neu kompiliert wird, sollte auch festhalten, dass eine geänderte Variable, die das Crate bekommt, es neu kompiliert. Der Entwickler änderte die `description` eines Crates, sah die Seite mit der alten antworten, mit und ohne die Schnittstelle, und schrieb, dass cargo ein solches Crate nicht neu kompiliert. Der Prüfer sah sich die Dateien an: Das Crate wird neu kompiliert, und die Seite behält das Crate, das sie hatte, bis der Server neu startet. Der Test hält, was der Compiler für cargo vermerkt; die veraltete Antwort ist offene Arbeit. Die Regel: Was ein Test nicht angesehen hat, wird nicht aus dem geschlossen, was er sah.

## 0.1.25 (2026-12-20)

0.1.25 schließt einen Weg, den eine Seite hinter der Schnittstelle selbst öffnet, ohne ein Crate: Wenn der Lader eine Datei verweigerte, die eine Seite mit `include!` oder `#[path]` nennt, las der Parser des Compilers diese Datei selbst noch einmal und zitierte eine Zeile daraus in der Diagnose. Gefunden wurde das im Quelltext des Compilers, als die Arbeit an den Crates begann, die für diese Nummer vorgesehen waren; die Crates, eingeschlossen in einen Compiler innerhalb von Rusterpret, rücken auf 0.1.26, Geschwindigkeit und Speicher auf 0.1.27. Ohne die Schnittstelle hat sich nichts geändert: Dort antwortet eine Seite Byte für Byte wie mit 0.1.24.

### Sicherheit und Korrektheit: was der Compiler hinter der Schnittstelle selbst las, in Versionen wie veröffentlicht

Belegt mit 0.1.16, 0.1.20 und 0.1.24 wie installiert (`research/2026-12-20-0.1.25/probes/`); nach dem Code so seit 0.1.2, als der Lader kam, der eine Datei verweigert, mit älteren Versionen nicht ausgeführt.

- **Eine Zeile einer Datei außerhalb des bedienten Ordners.** Eine Seite, die eine Datei außerhalb über ihren absoluten Pfad nennt, `include!("/…/file")` oder `#[path = "/…/file"] mod x;`, bekam die Ablehnung des Laders, und danach las der Parser die Datei selbst (`std::fs::read` nach jedem Fehler des Laders) und zitierte, wenn die Datei kein UTF-8 war, ihre Zeile bis zum ersten Byte, das keines ist, mit der Nummer der Zeile und der Spalte, im Body, in `describe`, in `run` und in `evaluate`. Eine Zeile für jede solche Datei, und damit, ob eine solche Datei existiert. Nicht im Log.
- **Der Ordner, in dem der Server gestartet wurde.** Der Parser und ein Hinweis des Compilers lösen einen relativen Pfad von dem Ordner aus auf, in dem der Analyseprozess arbeitet, und das war der Ordner, in dem der Server gestartet wurde. Ein Server, der mit `rusterpret serve site --api` aus dem Ordner darüber gestartet wurde, zeigte für `include!("outside/bad.rs")` die Zeile dieser Datei des Ordners darüber, und für `include!("outside/names/statemenx.rs")` den Hinweis „you might have meant to open `outside/names/statement.rs`“, die Namen der Dateien eines Ordners, der nicht bedient wurde. Wer den Server im bedienten Ordner selbst startete, traf das nur für diesen Ordner.
- **Ein Link, den der Besitzer in den bedienten Ordner gelegt hat.** Ein Modul, das benutzt und nicht deklariert wird, bekommt den Hinweis „use `mod x`“, wenn der Compiler `x.rs` neben der Datei findet. Vom bedienten Ordner aus fand das einen Link, der hinausführt, sodass der Hinweis verriet, ob sein Ziel existiert. Belegt mit 0.1.24, im bedienten Ordner gestartet.
- **Der Ort einer Diagnose in den Daten.** Seit 0.1.16 nennen `diagnostics` und `error.location` die Datei einer Diagnose, und sie wurde mit `canonicalize` aufgelöst, das einem Link folgt. Eine Datei innerhalb des bedienten Ordners, genannt über einen Link auf einen Ordner außerhalb, wie in `#[path = "a/dl/../../present.rs"]`, wurde als `present.rs` oder als `<outside>` verortet, je nachdem, was außerhalb lag. Gefunden von der unabhängigen Prüfung, belegt mit 0.1.24.

Jetzt, hinter der Schnittstelle:

- antwortet der Lader dem Parser nie mit einem Fehler. Für eine Datei, die er nicht herausgibt, gibt er einen Quelltext, `compile_error! { "rusterpret: …" }`, denselben, ob die Datei existiert, fehlt, ein Ordner ist oder kein Text ist, sodass der Parser nie selbst liest. `include_str!` und `include_bytes!` haben kein solches zweites Lesen und antworten wie bisher;
- arbeitet die Analyse in einem leeren Ordner des Caches, `apart` neben `locals`, sodass der Compiler über einen relativen Pfad nichts findet. Ein Ordner, der sich nicht anlegen oder betreten lässt oder nicht leer ist, beendet die Vorbereitung mit 503 und ihrem Grund, der keinen Pfad nennt, und die nächste Anfrage versucht es erneut;
- wird der Ort einer Diagnose allein aus ihrem Namen gebildet, nie durch das Verfolgen eines Links;
- nennt die Schlusszeile einer Ablehnung, „It was not shown: …“, den Pfad so, wie die Seite ihn geschrieben hat, nicht den Ort, zu dem er sich auflöst.

Für ein Crate liest der Parser wie bisher, weil der echte Compiler ein Crate noch kompiliert; siehe „Der Preis, und was offen bleibt“.

### Der Preis, und was offen bleibt

- **Eine Diagnose über eine verweigerte Datei nennt diese Datei, Zeile 1, Spalte 1,** mit der Zeile des `compile_error!`, wo sie zuvor die Zeile der Seite nannte. Eine Datei des bedienten Ordners, die kein UTF-8 ist, wird mit dem Byte genannt, an dem sie bricht, ohne die Zeile, die der Compiler zitieren würde: Nativ und ohne die Schnittstelle zitiert der Compiler sie.
- **Der Hinweis „use `mod x`“ erscheint hinter der Schnittstelle nicht mehr** für ein Modul, das benutzt und nicht deklariert wird. Ohne die Schnittstelle erscheint er wie mit cargo.
- **Ein Modul, das über einen absoluten Pfad genannt wird, verrät, ob neben ihm eine Datei existiert.** Wenn eine Seite ein Modul über den absoluten Pfad einer Datei des bedienten Ordners nennt, `#[path = "/…/site/blog/part.rs"]`, und diese Datei `linked::x()` benutzt, ohne es zu deklarieren, sucht der Compiler selbst `linked.rs` und `linked/mod.rs` daneben. Über einen Link, den der Besitzer gelegt hat und der hinausführt, verrät der Hinweis, ob sein Ziel existiert; über einen Link auf einen Ordner und `..`, `#[path = "/…/site/a/dl/../../x/part.rs"]`, verrät er, ob `<two folders above the target of the link>/x/<name>.rs` existiert, für jeden Namen, den die Seite schreibt. Kein Inhalt und kein Name einer Datei. So auch in 0.1.24. Ein Test hält den offenen Zustand; er ist für 0.1.26 vorgesehen, mit dem geratenen Pfad von 0.1.24, als ein Thema: Quelltext über einen absoluten Pfad hinter der Schnittstelle.
- **Einem Crate wird weiterhin vertraut.** Alles, was 0.1.24 unter diesem Namen sagt, gilt: Ein Crate des Cargo-Home oder einer konfigurierten Quelle wird vom echten Compiler mit den Rechten des Nutzers kompiliert, und es kann jede Datei einbinden, die dieser Nutzer lesen kann. Es innerhalb von Rusterpret zu kompilieren, ist 0.1.26.
- `rusterpret serve --api <folder>` gibt die Verwendung aus und endet mit 2; der Ordner kommt zuerst, wie die Zeile der Verwendung sagt. So auch in 0.1.24, und kein Dokument zeigt die andere Reihenfolge.

### Was die Prüfung in den Kandidaten von 0.1.25 fand

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte `7ae7a8c` (Zweig `review-0.1.25`, `research/2026-12-20-0.1.25-review/`) und riet von der Freigabe ab, solange ein Fund offen war:

- **Die Datei einer Diagnose verriet, ob ein Pfad außerhalb existiert,** neu mit dem Kandidaten: Der Text der Ablehnung war in jedem Zustand derselbe, aber `diagnostics.items[].file` und `error.location.file` waren `"l.rs"`, solange das Ziel eines Links des Besitzers fehlte, und `"<outside>"`, sobald es existierte, und über einen Link auf einen Ordner und `..` fragte das nach jedem Pfad neben den Vorfahren des Ziels. Die Ursache war `canonicalize` des Orts, das der Ersatztext erreichbar machte; die engere Form oben war so in 0.1.24. Die Tests verglichen nur den Body, deshalb sahen sie es nicht. Geschlossen in `60769f1`; die Tests vergleichen jetzt die ganze Antwort.
- **Der offene Punkt ist weiter, als der Entwickler geschrieben hatte:** Ein Bit für jeden Link mit passendem Namen war das Wort des Entwicklers; mit einem Link auf einen Ordner ist es eine Datei beliebigen Namens, wie oben geschrieben.
- Ein Test scheiterte allein in einem frischen Arbeitsbaum, weil er nach dem Ordner des Caches fragte, bevor ein anderer Test ihn angelegt hatte; so auch in 0.1.24. Er legt den Ordner jetzt an.

Der Koordinator, der den Unterschied las, verwarf vor der Prüfung zwei Zeilen des ersten Kandidaten: Der Wechsel des Ordners verwarf seinen Fehler, und seine Bedingung war tot. Der zweite Kandidat wechselte in den bedienten Ordner, und seine eigene Probe eines Links dort wendete die Entscheidung zum leeren Ordner.

### In 0.1.25 noch nicht unterstützt

- Hinter der Schnittstelle wird ein Crate vom echten Compiler kompiliert, der jede Datei liest, die der Nutzer lesen kann.
- Hinter der Schnittstelle erscheint der Hinweis „use `mod x`“ für ein Modul, das nicht deklariert ist, nicht.
- Was 0.1.24 aufführt.

### Tests

- Die Suite hat 385 Tests, wo 0.1.24 382 hatte: 378 laufen in `quick`, und sieben werden dort wie bisher ignoriert. Neu ist, was der Compiler hinter der Schnittstelle selbst liest, mit 26 Fällen, jeder mit der Datei außerhalb in vier Zuständen (fehlend, eine gültige Datei, eine Datei, die kein UTF-8 ist, mit einem geheimen Wort, ein Ordner), verglichen über die ganze Antwort durch `evaluate`, MCP, ein `GET`, `describe`, `run` und das Log; gestartet aus dem Ordner darüber und im bedienten Ordner; Links einer Datei und eines Ordners, die hinausführen; dasselbe für eine lokale Bibliothek; und der leere Ordner der Analyse, abgelehnt mit einer Datei darin. Der Test eines Pfads in einer Meldung liest den neuen Ort.
- Die beiden Tests der Grenze werden außerhalb von Linux ignoriert, wie die fünfzehn von 0.1.23.
- Mutationen des neuen Codes, jede gebaut und gegen die neuen Tests ausgeführt: zehn, neun rot (`research/2026-12-20-0.1.25/mutations.txt`): kein Ersatztext; kein Wechsel des Ordners, in zwei Formen; der Ordner nicht auf Leere geprüft; der Wechsel in den bedienten Ordner statt in den leeren; der Fehler des Wechsels verworfen; die Schlusszeile mit dem aufgelösten Pfad; der Ort mit `canonicalize` aufgelöst, für eine Seite und, vom Prüfer gefunden, für eine lokale Bibliothek, die nicht kompiliert. Grün: die Ablehnung zusammen mit dem Fehler des Systems genannt, was nichts ändert, was ein Fall erreicht, weil der Text außerhalb so oder so in jedem Zustand derselbe ist. Der Prüfer baute acht weitere auf `7ae7a8c`, alle rot, und drei auf `60769f1`, von denen die für die lokale Bibliothek grün blieb, bis ihr Fall im Test stand.
- Die Bestandsaufnahme von 0.1.24, 60 Fälle, die nach einem Ort oder einer Variable fragen, und zwei Diagnosen, lief erneut am Kandidaten (`research/2026-12-20-0.1.25/inventory.txt`): Hinter der Schnittstelle enthält keine Zeile das Cargo-Home, die Toolchain oder den Ordner des Caches, wie bei 0.1.24; ohne die Schnittstelle sind 61 von 62 Zeilen dieselben Bytes wie bei 0.1.24, und die eine, die abweicht, enthält die Nummer eines Prozesses.

### Gemessen

Gemessen mit `measure.py` in den beiden Phasen, die die Analyse hinter der Schnittstelle erreichen, auf einem AMD Ryzen 9 3950X; die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md). Der Benchmark und die anderen Phasen liefen nicht, weil sich sonst nichts geändert hat.

- **Über die Schnittstelle,** wo der neue Code läuft, wurde 0.1.25 allein gemessen, drei Läufe, wie 0.1.24; die beiden Durchgänge liegen drei Stunden auseinander und sind kein Vergleich im Wechsel. Die Anfrage nach dem Speichern einer Seite mit 8 Zeilen über die HTTP-API dauert 7.078 bis 7.168 ms, wo der Durchgang von 0.1.24 7.005 bis 7.103 ms hatte, mit 196 Zeilen 36.717 bis 37.361 ms, wo er 36.090 bis 36.628 ms hatte, und über die Standardeingabe 36.230 bis 36.432 ms, wo er 37.389 bis 39.914 ms hatte. Was eine Vorbereitung mehr tut, ist ein Wechsel des Ordners und ein Blick in einen leeren Ordner; ob die Unterschiede daher kommen, wurde nicht gemessen.
- **Speicher mit 24 Seiten, im Wechsel mit 0.1.24:** Der Server hält bei beiden 82.7 MiB nach der zweiten Änderung jeder Seite, der Analyseprozess 136.3 MiB neben 134.4 MiB. Die Phase lief bei einer Last von 5.8 bis 6.4.
- **Das Programm ist 3,320 Bytes größer:** 2,595,336 Bytes neben 2,592,016.
- Nichts von 0.1.25 wurde auf einem Mac gemessen.

### Überprüfung von 0.1.25

`testctl.py full` bestand auf `1898f95`, auf einer isolierten Kopie, mit dem Referenzclient (`research/2026-12-20-0.1.25/full-1898f95.txt`). Ausgeführt, alle siebzehn Bereiche: Format und Lint des Programms, des Fuzz-Pakets und des Gasts, die 378 Tests mit 7 ignorierten, die Seite des Playgrounds, die Prüfung mit dem TypeScript-SDK 1.32.2, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen zwei wie bisher ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797787563 über 20,000 Runden, 181 s Fuzzing für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart mit 4 Tests in 560 s und das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts. Kein Zeitplan ist eingerichtet. Die Befehle der README liefen auf dem Release-Build von `55f4e1f` (`research/2026-12-20-0.1.25/readme/`). Das Programm ist in alldem das von `60769f1`: Die Commits danach ändern Tests, Dokumente und Aufzeichnungen.

Vor diesem Lauf scheiterte `quick` einmal auf dem zweiten Kandidaten, bei einer Last von 22, während andere Agenten bauten: `the_folder_of_the_local_libraries_of_a_stopped_analysis_process_is_removed`, ein Test ohne die Schnittstelle, wartete auf eine Analyse, die cargo nach 4.1 s noch nicht erreicht hatte (`research/2026-12-20-0.1.25/red/`). Allein bestand er dreimal, `quick` bestand danach, und ebenso `full`; der Test ist noch zu härten, siehe `CONTRIBUTING.md`. Nach `full` änderten sich nur Dokumente; `quick` bestand auf dem Endstand mit 378 Tests.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte die Kandidaten (Zweig `review-0.1.25`, `research/2026-12-20-0.1.25-review/`): `7ae7a8c` mit dem Urteil, nicht freizugeben, solange sein einer Fund offen war, dann den Unterschied bis `60769f1` mit dem Urteil, freizugeben. Was auf `7ae7a8c` hinter der Schnittstelle hielt, abgesehen von diesem Fund: 25 Formen, eine Datei einzulesen, von `include!` als Ausdruck, als Item, als Typ und als Muster über `include_str!`, `include_bytes!`, `#[path]`, `#[doc = include_str!]`, ein Makro, das das `include!` erzeugt, und `debugger_visualizer` bis `global_asm!`, mit fünf Schreibweisen eines Pfads nach außen und acht Zuständen der Datei, gaben dieselben Bytes über `evaluate`, ein `GET`, `describe` und MCP, und kein geheimes Wort in einer Antwort oder im Log; ebenso mit dem Server, gestartet aus dem Ordner darüber, im Ordner selbst, über einen absoluten Pfad und mit einem Link als bedientem Ordner; 19 Sonderfälle bei jedem Start; 13 Fälle einer lokalen Bibliothek; `rusterpret mcp` über die Standardeingabe; eine Sitzung des Playgrounds; der leere Ordner der Analyse ohne Rechte, als Datei, als Link und mit einer Datei darin, jeweils mit 503 und ohne Pfad beantwortet und mit 200, sobald die Ursache weg war; und ohne die Schnittstelle 1,771 Antworten Byte für Byte die von 0.1.24. Von seinen acht Mutationen machten alle einen Test rot, und von drei weiteren auf `60769f1` zwei; die dritte hat jetzt einen Test. Von diesem Agenten nicht geprüft: macOS, die ganze Suite, `full` und die Messungen, Crates hinter der Schnittstelle, eine Datei, die zwischen der Prüfung des leeren Ordners und seiner Verwendung hineingelegt wird, was nur der Besitzer kann, die Header der Antworten ohne die Schnittstelle außer dem Status, und die virtuelle Maschine des Playgrounds.

Auf einem Mac mit Apple Silicon (macOS 27.3) fuhr der Agent „Rusterpret Debugger“ drei Kandidaten, `b359673`, `7ae7a8c` und `60769f1` (`research/2026-12-20-0.1.25/mac/`). Auf jedem antworteten eine Seite, ein Modul, ein über `#[path]` innerhalb des Projekts benanntes Modul und eine lokale Bibliothek mit und ohne die Schnittstelle so wie `cargo run`, 16 Vergleiche, und aus `41` wurde `52` nach einer Änderung im selben Serverprozess. Auf `7ae7a8c` außerdem: Zwei Server mit der Schnittstelle an einem Cache störten einander nicht, ein aus dem Ordner darüber mit einem relativen Pfad gestarteter Server antwortete, und ein Modul, das benutzt und nicht deklariert ist, bekam ohne die Schnittstelle den Hinweis von cargo und mit ihr keinen. Auf `60769f1`: Der Ort eines Panics und einer Diagnose in `error.location` und `diagnostics` war `index.rs` mit der Zeile und Spalte von nativem Rust, und eine Seite, die ein Link auf eine Datei desselben Ordners ist, antwortete wie nativ. Von den 385 Tests auf `60769f1`, alle neu gelaufen, bestanden 288 vollständig, 1 bestand ohne die Speicherspitze, 6 meldeten ok, wobei ihr Körper ausgelassen wurde, weil `mkfifo` ersetzt war, keiner scheiterte, 27 wurden ignoriert und 63 nach den Regeln der Prüfmaschine ausgelassen. Auf einem Mac nicht gelaufen: eine Datei außerhalb des bedienten Ordners in ihren Zuständen, ein Link, der hinausführt, die beiden Tests der Grenze, die dort ignoriert werden, und der Test des leeren Ordners der Analyse, der ausgelassen wurde.

### Veröffentlichung von 0.1.25

Veröffentlicht am 2026-12-20: der Commit `9861189` mit dem Tag `v0.1.25` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.25 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht, jeder Schritt des Verfahrens als eigener Befehl: Der Tag und `main` wurden gepusht und vom Server zurückgelesen, bevor das Crate veröffentlicht wurde.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-20-0.1.25/publication/`), während andere Agenten auf der Maschine bauten:

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.25 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf der Maschine. Der ganze Lauf dauerte 16.9 Sekunden, der Build 14.9 Sekunden, bei einer Last von 4.3 zu Beginn. Der erste Start des installierten Befehls dauerte 14.6 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48`, nachdem `6 * 7` in `6 * 8` geändert war. Der installierte Befehl hat 2,595,656 Bytes, 320 mehr als der Build im Checkout; das wurde nicht untersucht.
- Was in dieser Version neu ist, mit dem installierten Befehl, ein Server, der im Ordner über dem bedienten gestartet wurde. Mit `--api`: `include!` einer Datei außerhalb, die kein UTF-8 ist, über ihren absoluten Pfad, antwortete mit dem einen Text der Ablehnung und der Datei in Zeile 1; `include!` über einen Pfad, der vom Ordner aus existiert, in dem der Server gestartet wurde, und neben einer Datei mit ähnlichem Namen dort, antwortete, dass die Datei nicht gelesen werden kann, ohne Zeile und ohne Namen einer Datei; ein Modul, das benutzt und nicht deklariert ist und in diesem Ordner liegt, bekam keinen Hinweis; und die Seite antwortete danach wieder mit `1`. Derselbe Server ohne `--api` zitierte die Zeile der Datei, nannte `outside/names/statement.rs` und gab den Hinweis „use `mod hidden`“, wie es der Compiler für cargo tut.
- Ein Update: Dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.24 enthielt, ersetzte es in 15.9 Sekunden durch 0.1.25, der Build 14.5 Sekunden, bei einer Last von 24.0. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 15.3 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.24 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der installierte Befehl hat 2,595,656 Bytes.
- Auf einer Maschine ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.25. 48.7 Sekunden insgesamt, 19.3 Sekunden für den Build, bei einer Last von 13.9. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 17.1 Sekunden dauerte, und `hello.rs` antwortete mit `42`, dann `48`. Der dort installierte Befehl hat 2,599,600 Bytes, 3,944 mehr als der in ein leeres Verzeichnis installierte; das wurde nicht untersucht.
- Ein frischer Klon des Repositorys, auf `9861189` mit dem Tag `v0.1.25`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 378 bestandenen und 7 ignorierten, in 191.1 Sekunden. Es lief einmal.
- Der Koordinator las die Seite des Crates auf crates.io: Die README, die sie für 0.1.25 darstellt, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal. Als dies geschrieben wurde, führte die MCP Registry 0.1.21 als neueste Version; 0.1.22 bis 0.1.25 sind dort nicht eingetragen. Der Eintrag ist der Schritt des Koordinators und wird festgehalten, wenn er da ist.
- Der Bericht der unabhängigen Prüfung, den der Release-Commit nicht enthielt, liegt seit dem Commit danach im Repository (`research/2026-12-20-0.1.25-review/`).
- Von der veröffentlichten 0.1.25 ist, als dies geschrieben wurde, nichts auf einem Mac gelaufen.
- Danach installierte der Agent „Rusterpret Debugger“ auf einem Mac mit Apple Silicon (macOS 27.3) 0.1.25 von crates.io mit `--locked`; das Paket ist der Tag `9861189`. Eine Seite, ein Modul, ein über `#[path]` innerhalb des Projekts benanntes Modul und eine lokale Bibliothek antworteten mit und ohne die Schnittstelle so wie `cargo run`, 16 Vergleiche, und aus `41` wurde `52` nach einer Änderung im selben Serverprozess, achtmal. Ein Panic nannte `index.rs:2:5` wie cargo, und ein nicht deklariertes Modul `index.rs:1:21`, auch in `error.location` und in `diagnostics`. Von den 385 Tests des Tags bestanden 288 vollständig, 1 bestand ohne die Speicherspitze, 6 meldeten ok, wobei ihr Körper ausgelassen wurde, weil `mkfifo` ersetzt war, keiner scheiterte, 27 wurden ignoriert und 63 nach den Regeln der Prüfmaschine ausgelassen. Dort nicht geprüft: ein Pfad außerhalb des bedienten Ordners.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### Fehler in 0.1.25 und was sie gelehrt haben

- **Ein Test verglich einen Teil der Antwort und übersah den Teil, der sich änderte.** Der Test der verweigerten Datei verglich den Body der Antwort in vier Zuständen der Datei; die Daten daneben, `diagnostics` und `error.location`, enthielten den Ort, und der Ort verriet den Zustand. Der Prüfer verglich die ganze Antwort. Die Regel: Ein Test, der „in jedem Zustand derselbe“ festhält, vergleicht alles, was ein Client liest, über jeden Weg.
- **Eine erste Probe stand dort, wo der Fall nicht ist.** Die erste Probe des Parsers startete den Server mit einem absoluten Pfad und sah keinen Hinweis, der eine Datei nannte; dieselbe Probe, aus dem Ordner darüber gestartet, zeigte die Namen. Eine Probe eines Pfads wird aus jedem Ordner ausgeführt, in dem der Server gestartet werden kann.
- **Eine Korrektur verschob die Reichweite und beendete sie nicht.** Der zweite Kandidat ließ die Analyse im bedienten Ordner arbeiten, und eine Frage des Koordinators zeigte dann, dass sie dort einem Link des Besitzers folgt. Ein Wechsel des Ordners, von dem aus der Compiler auflöst, wird auch gegen Links geprüft, nicht nur gegen den Ordner, den er verlässt.

## 0.1.24 (2026-12-20)

0.1.24 schließt, was 0.1.23 als ersten Punkt offen ließ: Hinter der Schnittstelle konnte ein Programm den Pfad des Cargo-Home und der Toolchain lesen, die den Namen des Nutzers enthalten. Jetzt hält das Programm selbst einen Platzhalter, wo ein solcher Pfad stand, und `option_env!` in einem Crate findet nichts aus der Umgebung des Servers. Das gilt für eine Seite, für die lokalen Bibliotheken und für die Crates, wie sie sind; ein Crate, das geschrieben ist, um mehr zu lesen, kann das weiterhin, siehe „Der Preis, und was offen bleibt“. Ohne die Schnittstelle hat sich nichts geändert: Dort antwortet eine Seite Byte für Byte wie mit 0.1.23 und wie `cargo run`. Geschwindigkeit und Speicher, die der Plan vom 2026-12-15 für diese Nummer nannte, rücken auf 0.1.26, weil ein Weg, der in veröffentlichten Versionen offen ist, nicht wartet, und 0.1.25 für die Crates vorgesehen ist, siehe unten.

### Hinter der Schnittstelle hält ein Programm keinen Ort außerhalb des bedienten Ordners

- **Der Ort eines Panics innerhalb der Standardbibliothek ist `<toolchain>/lib/rustlib/src/rust/library/…`** schon als Wert des Programms: Eine Seite, die den Panic mit einem eigenen Hook fängt und `Location::file()` liest, bekommt den Platzhalter, und ebenso jede Form, in der sie ihn ausgibt. Die Analyse schreibt den Platzhalter, wenn sie den Ort übersetzt.
- **Ein Crate wird so kompiliert, dass seine Orte den Platzhalter enthalten.** `file!()`, der Ort eines Panics im Crate, auch in einer generischen Funktion, `Location::caller()`, eine Konstante und ein Static, die daraus gebildet sind, beginnen mit `<cargo-home>/` für ein Crate unterhalb des Cargo-Home, in beiden Schreibweisen dieses Ordners, der angegebenen und der hinter einem Link. Ein Crate einer Quelle anderswo heißt `<outside>/` und der Name seines Ordners. Die Antwort sind dieselben Bytes, wo auch immer das Cargo-Home liegt, was ein Test mit zwei Homes hält, deren Namen sich in der Länge unterscheiden.
- **Den Ordner von cargo und die Datei der behaltenen Bibliotheksfunktionen gibt es einmal je Modus.** Ein Server mit der Schnittstelle und einer ohne sie am selben Cache lesen nicht die Ergebnisse des anderen, auch nicht zur selben Zeit; der erste Start nach einem Wechsel des Modus kompiliert die Crates des Projekts noch einmal.
- **Eine Diagnose behält ihre Zeilen Quelltext.** Der Compiler fragt nach der Quelle eines Crates unter dem Namen, den es jetzt hat, und die Analyse findet die Datei hinter `<cargo-home>` und `<outside>`, für die Ordner der Crates, die das Projekt nutzt, und für nichts sonst.

### Sicherheit und Korrektheit: was ein Crate und eine Diagnose hinter der Schnittstelle ausgaben, in Versionen wie veröffentlicht

- **Ein Crate las beim Kompilieren Variablen des Servers, mit `option_env!`.** Hinter der Schnittstelle bekommt eine Seite seit 0.1.15 keine Variable des Servers, aber der Compiler lief für ein Crate mit der Umgebung, in der cargo lief: `option_env!("HOME")`, `PATH`, `TMPDIR` und die Pfade, die cargo und Rusterpret setzen, etwa `CARGO_HOME` und der Ordner des Caches, waren Werte des Programms. Belegt mit 0.1.23 wie installiert (`research/2026-12-20-0.1.24/inventory/`); ab 0.1.15 nach dem Code, nicht ausgeführt. Keine andere Variable kam über `option_env!` durch: Ein Server, der mit einem Geheimnis in einer eigenen Variable und mit `RUSTERPRET_TOKEN` gestartet wurde, gab einem Crate für beide `None`, damals wie heute. Ein Geheimnis war nur lesbar, wenn es in einem dieser Werte stand. Jetzt bekommt der Compiler eines Crates `CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` und die beiden Pfade des Manifests als Platzhalter, und sonst nichts; auch die Variablen, über die Rusterpret den Aufruf umleitet, sind daraus verschwunden.
- **Der Text einer Diagnose nannte den Pfad der Toolchain und des Cargo-Home,** in `report` von `describe`, im Body von `run` und `evaluate` und in der Antwort an einen Browser, während die Daten daneben, `diagnostics`, die Platzhalter enthielten. Das war in 0.1.16 so gewollt, um den Text von 0.1.15 zu behalten. Ein Programm konnte den Pfad mit einem absichtlichen Typfehler lesen. Belegt mit 0.1.16, 0.1.20 und 0.1.23, jeweils wie installiert (`research/2026-12-20-0.1.24/text.txt`). Jetzt geht der Text, solange die Schnittstelle eingeschaltet ist, durch die Ersetzung von 0.1.23 und nennt `<toolchain>`, `<cargo-home>` und `<cache>`; der Text und die Daten nennen dieselbe Datei, Zeile und Spalte. Ohne die Schnittstelle ist der Text der des Compilers, Byte für Byte. Das ist eine absichtliche Änderung des Verhaltens: Ein Programm, das einen echten Pfad aus diesem Text gelesen hat, findet den Platzhalter.
- **Der Pfad eines Crates als Wert,** der Punkt, den 0.1.23 als offen nannte: geschlossen wie oben beschrieben. Der Test, der den offenen Zustand festhielt, ist umgedreht.

### Der Preis, und was offen bleibt

- **Einem Crate wird vertraut, und diese Version ändert daran nichts.** Gefunden von der unabhängigen Prüfung am Kandidaten, und so in jeder Version seit 0.1.15: Ein Crate des Cargo-Home oder einer konfigurierten Quelle wird vom echten Compiler kompiliert, mit den Rechten des Nutzers, der den Server betreibt, und nichts begrenzt die Dateien, die dieser Compiler liest. Ein dafür geschriebenes Crate bindet mit `include_str!` oder `include_bytes!` und einem absoluten Pfad oder `..` eine Datei des Cargo-Home ein, `/etc/hostname`, und über `/proc` die Befehlszeile des Compilers, mit den echten Pfaden, und die Umgebung des Servers, mit ihren Geheimnissen und dem Token der Schnittstelle; der Wert erreicht jeden, der die Seite abfragt. Die Nummer des Serverprozesses muss dafür nicht geraten werden: Der Text eines Panics, den niemand fängt, nennt sie, wie nativ. Die geleerte Umgebung dieser Version schließt `option_env!` und nicht mehr. Abgeschlossen ist hinter der Schnittstelle die Seite mit den lokalen Bibliotheken. Es ist kein Weg bekannt, auf dem ein Programm hinter der Schnittstelle ein eigenes Crate in die Quelle bringt; die Prüfung hat nach einem gesucht. Die Schnittstelle einem Programm zu geben, dem du nicht vertraust, heißt, jedem Crate in deiner Quelle zu vertrauen. Ein Crate innerhalb von Rusterpret zu kompilieren, mit einem Lader, der nur seinen Ordner erreicht, ist 0.1.25, eine Version allein dafür.
- **Ein Crate, das eine Datei über den Pfad seines Manifests einbindet, kompiliert hinter der Schnittstelle nicht:** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))` sucht die Datei unterhalb des Platzhalters. Die Seite antwortet mit 500, und die Meldung von cargo, auf der Maschine des Servers, nennt die Datei. Ohne die Schnittstelle läuft es wie mit `cargo run`. Ein Test hält beides.
- **Der Pfad des bedienten Ordners ist nicht verborgen** vor einem Programm hinter der Schnittstelle: `env!("CARGO_MANIFEST_DIR")` der Seite, `current_dir`, `canonicalize` und `path::absolute` geben ihn. Entschieden, und in der README gesagt.
- **Ein geratener Pfad lässt sich bestätigen.** Der Compiler darf die Ordner der Crates, die ein Projekt nutzt, und die Quellen der Standardbibliothek auch über ihren echten Pfad lesen, sodass eine Seite, die dort eine Datei über einen geratenen absoluten Pfad einbindet, nur kompiliert, wenn die Vermutung stimmt. Sie erreicht keinen Inhalt außerhalb dieser Ordner. Auch die Ersetzung selbst bestätigt eine Vermutung, gefunden von der unabhängigen Prüfung: Eine Seite, die einen geratenen Pfad des Cargo-Home, der Toolchain oder des Cache-Ordners ausgibt oder in ein `compile_error!` setzt, bekommt den Platzhalter zurück, wo die Vermutung stimmte, und ihren eigenen Text, wo sie falsch war, viele Vermutungen in einer Anfrage. In dem, was eine Seite gedruckt hat, im Log und in den Daten einer Diagnose ist das seit 0.1.23 so; im Text einer Diagnose ist es neu, wo zuvor der echte Pfad stand. Beides war vor 0.1.24 so oder ist schwächer als das, was dort stand, und beides sind offene Punkte danach; `CONTRIBUTING.md` sagt, was das Schließen verlangt und was es zerbrechen würde.
- **Ein Crate, das nach `HOME`, `PATH`, `TMPDIR` oder `CARGO_HOME` fragt, wird hinter der Schnittstelle bei jeder Vorbereitung der Abhängigkeiten neu kompiliert,** und ebenso jedes Crate, das davon abhängt, weil cargo die Variable hat und der Compiler sie nicht bekam. Mit drei kleinen Crates, die nicht voneinander abhängen, dauert eine Vorbereitung 139 bis 150 ms, mit und ohne das (`research/2026-12-20-0.1.24/recompiled.txt`); die unabhängige Prüfung sah mit winzigen Crates, die von dem fragenden abhängen, 200 ms, wo es sonst 140 ms sind, in drei von drei Läufen. Für ein Crate tief in einem Baum ist es der ganze Baum darüber. Aufzuheben in 0.1.25.

### Was die Prüfung im Kandidaten von 0.1.24 fand

Auf dem Stand `50f6ad9`, dessen Programm das veröffentlichte ist. Der Prüfer schrieb nichts vom Code, legte 42 Quellen eines Orts in einem Crate, einer Seite und einer lokalen Bibliothek neben neun Schreibweisen des Cargo-Home und riet zur Freigabe. Drei Funde, keiner davon ein Hindernis, alle jetzt in den Dokumenten, und eine Mutation, die grün blieb:

- **Ein Crate liest jede Datei,** der erste Punkt unter „Der Preis, und was offen bleibt“. Über `run` bekam der Prüfer die Befehlszeile des Compilers, die Umgebung des Servers mit einem Geheimnis und dem Token, eine Datei des Cargo-Home und `/etc/hostname`, jeweils mit Status 200, und dasselbe mit 0.1.23. Kein Weg wurde gefunden, auf dem ein Programm hinter der Schnittstelle ein eigenes Crate in die Quelle bringt: Eine Verzeichnisquelle im bedienten Ordner, eine Pfadabhängigkeit zu einem Ordner außerhalb und eine Datei mit einem Punkt über die Schnittstelle wurden abgelehnt.
- **Das neu kompilierte Crate nimmt jedes Crate darüber mit,** was der Entwickler nur für das eine Crate gesehen hatte.
- **Die Ersetzung bestätigt eine Vermutung,** siehe oben.
- **Eine Mutation blieb in der ganzen Suite grün:** Ohne die Zeile, die den bedienten Ordner unter den Orten nennt, scheiterte kein Test. Die Zeile wird von einem Modul erreicht, das eine Seite über den absoluten Pfad einer Datei des bedienten Ordners einbindet; ein Test hält sie jetzt.

### In 0.1.24 noch nicht unterstützt

- Eine Toolchain oder ein Cargo-Home, das im bedienten Ordner liegt, wurde mit der Schnittstelle nicht ausprobiert.
- Hinter der Schnittstelle wird ein Crate, das `option_env!` nach `HOME`, `PATH`, `TMPDIR` oder `CARGO_HOME` fragt, und jedes Crate, das davon abhängt, bei jeder Vorbereitung der Abhängigkeiten neu kompiliert.
- Ein Platzhalter in einem Pfad, den eine Seite selbst schreibt, wird nur in einer Datei im Ordner der Seite aufgelöst; darunter ist `<outside>` der Name eines Ordners.
- Was 0.1.23 aufführt.

### Tests

- Die Suite hat 382 Tests, wo 0.1.23 372 hatte: 375 laufen in `quick`, und sieben werden dort wie bisher ignoriert. Neu sind die Orte und die Variablen, die ein Crate lesen kann, 19 Fälle über `run` mit zwei Cargo-Homes, in vier Schreibweisen im Body, in dem, was die Seite gedruckt hat, und im Log; dasselbe Projekt ohne die Schnittstelle neben `cargo run` und neben einem Server mit der Schnittstelle am selben Cache; eine Quelle von Crates außerhalb des Cargo-Home; ein Cargo-Home, das über einen Link genannt wird; die eine Datei der behaltenen Funktionen je Modus; ein Ort in der Standardbibliothek für eine Seite mit einem eigenen Allokator und nachdem die behaltenen Funktionen einer Seite über ihre Grenze gingen; der Text einer Diagnose über den Weg des Browsers, `describe`, `evaluate`, das Log und eine lokale Bibliothek; ein Platzhalter in neun Pfaden, die eine Seite oder eine lokale Bibliothek selbst schreibt; ein Modul, das eine Seite über den absoluten Pfad des bedienten Ordners nennt; und das Crate, das eine Datei über den Pfad seines Manifests einbindet. Drei Tests von 0.1.16, die im Text einer Diagnose nach dem echten Pfad fragten, fragen jetzt nach dem Platzhalter.
- Zwei neue Crates für die Tests: `rusterpret-test-places`, das jeden Ort und jede Variable ausgibt, und `rusterpret-test-carried`, das eine Datei über den Pfad seines Manifests einbindet.
- 25 Mutationen des neuen Codes wurden gebaut (`research/2026-12-20-0.1.24/mutations.txt`): 22 machen ihre Tests rot. Drei bleiben grün, jede aus einem Grund, der in `CONTRIBUTING.md` aufgeschrieben ist: ein Platzhalter für eine Datei, die niemand kennt, den nichts erreicht; die Reihenfolge der Platzhalter, die nur bei einer Toolchain im bedienten Ordner zählt; und der Wrapper, der ein Mitglied in Ruhe lässt, was nichts ändert. Zwei weitere waren zuerst grün und sind rot, seit ihre Tests geschärft wurden: ein Ordner von cargo für beide Modi, den der Test nicht sah, weil sein Crate ohnehin neu kompiliert wurde, und die behaltenen Funktionen, die an ihrer Grenze verworfen werden, was der Test nicht erreichte.
- Die Bestandsaufnahme von 0.1.23 lief erneut am Kandidaten (`research/2026-12-20-0.1.24/inventory/`): 60 Fälle, die auf jedem gefundenen Weg nach einem Ort oder einer Variable fragen, und zwei Diagnosen. Hinter der Schnittstelle enthält 0.1.23 wie installiert das Cargo-Home in 12 Zeilen seiner Antworten, die Toolchain in 6 und den Ordner des Caches in 1; der Kandidat enthält keinen davon, weder roh noch hexadezimal, rückwärts oder mit einem anderen Zeichen zwischen den Teilen. Ohne die Schnittstelle sind 61 von 62 Zeilen bei beiden Programmen dieselben Bytes; die eine, die abweicht, enthält die Nummer eines Prozesses im Namen eines Ordners.

### Gemessen

Gemessen gegen 0.1.23, wie von crates.io installiert, mit beiden Programmen im Wechsel, auf einem AMD Ryzen 9 3950X, während ein Prozess eines anderen Nutzers einen Prozessor belegte; die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Ohne die Schnittstelle kostet eine Anfrage, was sie gekostet hat.** Die erste Anfrage nach einer Änderung einer Seite mit 7 Zeilen dauert 6.484 bis 6.771 ms neben 6.550 bis 6.671 ms mit 0.1.23, mit 196 Zeilen 37.075 bis 39.309 ms neben 36.644 bis 38.472 ms, eine unveränderte Anfrage der kleinsten Seite 0.153 bis 0.203 ms neben 0.164 bis 0.203 ms. Keine Zeile des Benchmarks ist langsamer, als die Streuung ihrer Läufe reicht.
- **Acht Zeilen sind schneller und wurden nicht untersucht:** die Diagnose eines Typfehlers 10.365 bis 10.398 ms neben 10.459 bis 10.558 ms, `fib(27)` 31.268 bis 31.491 ms neben 31.796 bis 32.547 ms, eine von der Schrittgrenze gestoppte Anfrage 483.3 bis 484.5 ms neben 490.6 bis 497.6 ms, und von den gewöhnlichen Seiten `collections.rs` 0.987 bis 1.007 ms neben 1.024 bis 1.040 ms, `abstractions.rs` 0.365 bis 0.378 ms neben 0.384 bis 0.417 ms, `details.rs` 0.788 bis 0.817 ms neben 0.827 bis 0.839 ms, `math.rs` 3.117 bis 3.214 ms neben 3.221 bis 3.346 ms und `integers.rs` 8.373 bis 8.431 ms neben 8.646 bis 8.713 ms. Nichts in dieser Version wurde für Geschwindigkeit geschrieben.
- **Über die Schnittstelle,** wo der neue Code läuft, wurde 0.1.24 allein gemessen; die Tabelle von 0.1.23 stammt aus dessen eigenem Durchgang, die beiden sind also kein Vergleich im Wechsel. Die erste Anfrage nach einer Änderung einer Seite mit 8 Zeilen über die HTTP-API dauert 7.005 bis 7.103 ms, wo der Durchgang von 0.1.23 7.043 bis 7.117 ms hatte, mit 196 Zeilen 36.090 bis 36.628 ms, wo er 36.424 bis 36.673 ms hatte.
- **Ein Crate, das neu kompiliert wird, kostet bei jedem Start seine Prüfung.** Mit einem Crate von 1,311 Zeilen über einem, das nach `HOME` fragt, dauert die Vorbereitung der Abhängigkeiten bei jedem von sieben Starts hinter der Schnittstelle 197 bis 213 ms und ohne sie 100 bis 108 ms; 0.1.23 braucht in beiden Modi 99 bis 103 ms. Ein Durchgang.
- **Der erste Start nach einem Wechsel des Modus kompiliert die Crates noch einmal:** 279 ms für die Vorbereitung dieses Projekts, wo 0.1.23, das einen Ordner von cargo für beide Modi hat, 101 ms braucht.
- **Speicher mit 24 Seiten:** Der Server hält 82.7 MiB neben 82.8 MiB nach der zweiten Änderung jeder Seite, der Analyseprozess 135.4 MiB neben 138.2 MiB.
- **Das Programm ist 2.5 Prozent größer:** 2,592,016 Bytes neben 2,528,600.
- Nichts von 0.1.24 wurde auf einem Mac gemessen.

### Überprüfung von 0.1.24

`testctl.py full` bestand auf `fceca18`, auf einer isolierten Kopie, mit dem Referenzclient. Ausgeführt, alle siebzehn Bereiche: Format und Lint des Programms, des Fuzz-Pakets und des Gasts, die 375 Tests mit 7 ignorierten, die Seite des Playgrounds, die Prüfung mit dem TypeScript-SDK 1.32.2, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen zwei wie bisher ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797776577 über 20,000 Runden, 181 s Fuzzing für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart mit 4 Tests in 552 s und das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts. Kein Zeitplan ist eingerichtet. Die Befehle der README liefen auf dem Release-Build von `d25421b`. Das Programm ist in alldem das von `d25421b`: Die Commits danach ändern Dokumente und Aufzeichnungen.

Nach diesem Lauf änderten sich nur Dokumente; `quick` bestand auf dem Endstand mit 375 Tests.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte den Kandidaten `50f6ad9` neben 0.1.23 (Zweig `review-0.1.24`, `research/2026-12-20-0.1.24-review/`) und riet zur Freigabe. Was hielt: 42 Quellen eines Orts in einem Crate, einer Seite und einer lokalen Bibliothek, mit neun Schreibweisen des Cargo-Home, gaben kein echtes Cargo-Home, keine Toolchain, keinen Cache-Ordner und kein Geheimnis in den Antworten, in dem, was eine Seite gedruckt hat, in `describe`, im Log oder in der Ausgabe des Servers, weder roh noch hexadezimal, rückwärts oder maskiert; 30 Fälle eines Pfads hinter einem Platzhalter erreichten die Dateien eines Crates, das das Projekt nutzt, und sonst nichts, und eine Datei außerhalb bekam dieselbe Ablehnung, ob es sie gibt oder nicht; ohne die Schnittstelle waren 41 Fälle Byte für Byte die von 0.1.23, bis auf die Nummer eines Prozesses und den Namen des Programms; und die Wege, auf denen er ein eigenes Crate in die Quelle zu bringen versuchte, wurden abgelehnt. Von seinen elf Mutationen machten neun einen Test rot; von den zwei, die grün blieben, hat eine jetzt einen Test, und die andere ändert nichts, was ein Fall erreicht. Seine drei Funde stehen oben. Er ließ die ganze Suite auf `50f6ad9` laufen, mit 374 bestandenen und 7 ignorierten, und las den Unterschied bis `e5fca67`. Von diesem Agenten nicht geprüft: macOS, ein Cargo-Home mit dem Aufbau der Registry von crates.io, eine Toolchain oder ein Cargo-Home im bedienten Ordner, Pfade, die kein UTF-8 sind, `rusterpret mcp` über die Standardeingabe, der Playground, Crates aus git und die Zeit als Weg, eine richtige von einer falschen Vermutung zu unterscheiden. Den Aufbau der Registry ließ danach der Entwickler einmal laufen, mit `adler2` 2.0.1 aus dem echten Cargo-Home der Maschine: Die Diagnose nennt `<cargo-home>/registry/src/…/adler2-2.0.1/src/lib.rs` mit ihrer Zeile Quelltext, und keine Antwort enthält den echten Pfad (`research/2026-12-20-0.1.24/registry.txt`).

Auf einem Mac mit Apple Silicon (macOS 27.3, APFS) fuhr der Agent „Rusterpret Debugger“ `50f6ad9` (`research/2026-12-20-0.1.24/mac-50f6ad9/`). Hinter der Schnittstelle wurde ein Crate einer Verzeichnisquelle vom Compiler mit der geleerten Umgebung kompiliert, ohne `PATH` und ohne `DYLD_…`, aus einem leeren Cache, und die Seite antwortete `42`, wie das native Programm, zuerst vorbereitet und dann wiederverwendet. Ein Panic innerhalb dieses Crates war `index` bei `<cargo-home>/vendor/rusterpret-test-faulty-0.1.0/src/lib.rs:2:5` in der Antwort, in den Daten, im Log und in der Ausgabe des Servers, mit dem Cargo-Home des Servers über `/tmp` genannt und der Quelle über `/private/tmp`; keine der beiden Schreibweisen stand irgendwo. Von 381 Tests bestanden 290 vollständig, 1 bestand ohne die Speicherspitze, 8 meldeten ok, wobei ihr ganzer Körper ausgelassen wurde, weil der Agent `mkfifo` ersetzt hatte, keiner scheiterte, 25 wurden ignoriert und 57 nach den Regeln der Prüfmaschine ausgelassen. Unter den ausgelassenen sind acht der zehn neuen Tests der Orte, weil ihre Seiten absichtlich einen Ort oder einen Pfad lesen; der Test des Texts einer Diagnose und der des Crates, das eine Datei über den Pfad seines Manifests einbindet, liefen und bestanden. Auf einem Mac nicht gelaufen: die Bestätigung eines geratenen Pfads und der Test, der nach diesem Stand hinzukam.

### Veröffentlichung von 0.1.24

Veröffentlicht am 2026-12-20: der Commit `79e0bb7` mit dem Tag `v0.1.24` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.24 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht, jeder Schritt des Verfahrens als eigener Befehl: Der Tag und `main` wurden gepusht und vom Server zurückgelesen, bevor das Crate veröffentlicht wurde.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-20-0.1.24/publication/`), während andere Agenten auf der Maschine bauten:

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.24 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf der Maschine. Der ganze Lauf dauerte 20.7 Sekunden, der Build 16.9 Sekunden, bei einer Last von 9.8 zu Beginn. Der erste Start des installierten Befehls dauerte 15.4 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48`, nachdem `6 * 7` in `6 * 8` geändert war. Der installierte Befehl hat 2,592,232 Bytes, 216 mehr als der Build im Checkout; das wurde nicht untersucht.
- Was in dieser Version neu ist, mit dem installierten Befehl. Mit `--api` nannte eine Seite mit einem Typfehler, dessen Hinweis in die Standardbibliothek zeigt, `<toolchain>/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:965:12` in `report` von `describe`, im Body von `run` und in der Antwort an einen Browser; dieselbe Seite ohne `--api` nannte den echten Pfad der Toolchain. Ein Projekt, das `adler2` 2.0.1 aus dem Registry-Ordner des Cargo-Home der Maschine benutzt, mit `--api`: Die Diagnose eines falschen Aufrufs nannte `<cargo-home>/registry/src/index.crates.io-1949cf8c6b5b557f/adler2-2.0.1/src/lib.rs:170:8`, die korrigierte Seite antwortete mit 200 und `38600999`, und keine Zeile des Logs enthielt das echte Cargo-Home.
- Ein Update: Dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.23 enthielt, ersetzte es in 15.3 Sekunden durch 0.1.24, der Build 14.7 Sekunden. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 15.0 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.23 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der installierte Befehl hat 2,592,232 Bytes.
- Auf einer Maschine ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.24. 45.9 Sekunden insgesamt, 19.9 Sekunden für den Build, bei einer Last von 7.4. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 14.8 Sekunden dauerte, und `hello.rs` antwortete mit `42`, dann `48`. Der dort installierte Befehl hat 2,596,272 Bytes, 4,040 mehr als der in ein leeres Verzeichnis installierte; das wurde nicht untersucht.
- Ein frischer Klon des Repositorys, auf `79e0bb7` mit dem Tag `v0.1.24`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 375 bestandenen und 7 ignorierten, in 188.7 Sekunden. Es lief einmal.
- Die README, die crates.io für 0.1.24 darstellt, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal. Als dies geschrieben wurde, führte die MCP Registry 0.1.21 als neueste Version; 0.1.22, 0.1.23 und 0.1.24 sind dort nicht eingetragen. Der Eintrag ist der Schritt des Koordinators und wird festgehalten, wenn er da ist.
- Von der veröffentlichten 0.1.24 ist, als dies geschrieben wurde, nichts auf einem Mac gelaufen.
- Danach installierte der Agent „Rusterpret Debugger“ auf einem Mac mit Apple Silicon (macOS 27.3) 0.1.24 von crates.io mit `--locked`; das Paket ist der Tag `79e0bb7` (`research/2026-12-20-0.1.24/mac-published/`). Hinter der Schnittstelle antwortete ein lokales Crate zweimal aus einem leeren Cache mit `42` und nach einer Änderung der Seite im selben Prozess mit `43`, wie nativ. Ein Panic darin nannte `<cargo-home>` im Body der Antwort, in `body` und `printed` von `run`, im Log der Schnittstelle und in der Ausgabe des Servers; `/tmp` und `/private/tmp`, die beiden Schreibweisen seines Cargo-Home, standen nirgends. Von den 382 Tests des Tags, ohne genanntes Ziel ausgeführt, bestanden 290 vollständig, 1 bestand ohne die Speicherspitze, 8 meldeten ok, wobei ihr Körper ausgelassen wurde, weil `mkfifo` ersetzt war, keiner scheiterte, 25 wurden ignoriert und 58 nach den Regeln der Prüfmaschine ausgelassen.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### Fehler in 0.1.24 und was sie gelehrt haben

- **Die Version stand 18 Stunden still, weil ein Durchgang endete, während sein eigener Lauf im Hintergrund lief.** Der Thread, der 0.1.24 begann, startete `quick`, schrieb, dass ihn das Ende des Laufs wecken werde, und beendete seinen Durchgang. Nichts weckte ihn. Es war das dritte Mal, dass ein Thread so stehen blieb. Die Regel, jetzt im Release-Verfahren: Ein Durchgang endet nicht, während ein eigener Lauf im Hintergrund läuft; wer wartet, wartet innerhalb des Durchgangs. Und der Stand wird gepusht, bevor ein Durchgang endet, auch unfertig: Die Arbeit dieses Threads lag nur in seinem Arbeitsbaum.
- **Ein Befehl las den Home-Ordner des Besitzers der Maschine, weil eine Variable leer war.** Während 0.1.23 lief ein Befehl der Form `cd $R && grep -rL …` mit leerem `R`; `cd` ohne Argument ging nach Hause, und `grep` las dort rekursiv. Er wurde gestoppt, und nichts wurde geändert. Die Regel: Eine Variable in einem Befehl, der rekursiv liest oder schreibt, wird `${name:?}` geschrieben, oder der Pfad wird ausgeschrieben.
- **Ein Test bestand aus einem anderen Grund als dem, für den er geschrieben war.** Der Test, dass ein Server ohne die Schnittstelle nicht die Ergebnisse eines Servers mit ihr nimmt, nutzte ein Crate, das cargo ohnehin bei jedem Start neu kompiliert; mit einem Ordner für beide Modi blieb er grün. Eine Mutation fand es. Das Projekt dieses Tests hat jetzt ein zweites Crate, das nach nichts fragt.
- **Der Quelltext wurde bearbeitet, während ein langer Test darauf lief.** Der erste Lauf des Kaltstarts scheiterte nach acht Minuten in drei seiner vier Tests: Sie starten das Programm, das cargo gebaut hat, und lehnen eines ab, das älter ist als `src/main.rs`, und der Entwickler hatte weitergeschrieben. Die Schutzprüfung hatte recht. Der Lauf wurde auf dem fertigen Stand wiederholt.
- **Der erste Durchgang der Messung verglich zwei Programme mit einer Nummer.** Der Kandidat sagte noch 0.1.23, wie das installierte ältere Programm, und die beiden hätten sich einen Cache-Ordner geteilt, den die Messung nach der Version trennt. Das Log des Durchgangs zeigte es in seiner zweiten Zeile, vor dem ersten Lauf, und der Durchgang wurde gestoppt; zuerst wurde die Nummer erhöht, wie es das Release-Verfahren ohnehin tut, und der Durchgang lief erneut.
- **Eine Datei behaltener Ergebnisse hing von etwas ab, das für sie keine Rolle spielt.** Die behaltenen Bibliotheksfunktionen hinter der Schnittstelle waren zuerst eine Datei je Cargo-Home, obwohl sie nur Orte der Standardbibliothek enthalten, und die Datei enthielt die Tabelle der echten Pfade. Die Tests wurden 80 Sekunden langsamer, was das Zeichen war. Jetzt gibt es die Datei einmal je Modus, sie enthält keinen Pfad, und ein Test liest sie auf den Pfad der Toolchain hin.

## 0.1.23 (2026-12-19)

In 0.1.23 geht es um die Fehler einer Seite, für ein Programm, das Rusterpret steuert. Bisher kamen ein Panic, eine erreichte Grenze und eine Ablehnung als ein Text im Body, und die einzigen Daten waren der Header `X-Rusterpret-Error` mit vier Werten. Jetzt sagt dieselbe Antwort auch als Daten, was geschehen ist, wo und über welche Aufrufe, über die HTTP-API und beide Wege von MCP. Nichts Bestehendes hat sich geändert: Ein Programm, das den Text von 0.1.22 gelesen hat, liest denselben Text. Außerdem sind die Tests so eingerichtet, dass ein Mac sie ohne von Hand geführte Liste ausführen kann.

### Ein Fehler einer Seite als Daten

- **Ein neues Glied `error`** in den Antworten von `run`, `get` und `evaluate`, in `describe` für eine abgelehnte Seite und an der Zeile der Anfrage in `log`: `class`, das ist der Wert von `X-Rusterpret-Error`, `kind`, `status`, `message`, `function`, `location` mit Datei, Zeile und Spalte und `trace`, die Aufrufkette. Der Weg des Browsers bekommt einen Header mehr, `X-Rusterpret-Error-Kind`. Die README beschreibt jeden Teil unter „Die Operationen“.
- **Zwanzig Arten, jede von einem Test erzeugt:** `panic`, `overflow`, `division`, `index`, `unwrap_none`, `expect_none` und `unwrap_err` für einen Panic; `stack`, `steps`, `memory` und `lock` für eine Grenze; `abort`, `exit` und `access`; `unsupported`, `outside` und `hidden`; `response`; `diagnostic` und `compiler`. Die Art eines Panics kommt aus der Funktion der Standardbibliothek, durch die der Panic lief, wie im Quelltext der festgelegten Toolchain gelesen, und nicht aus dem Text der Meldung. Ein Weg, den die Liste nicht enthält, ist `panic`, nie eine andere Art.
- **Die Meldung und der Ort sind die von nativem Rust.** Eine Datei mit 54 Wegen zu scheitern oder zu enden, `tests/programs/errors.rs`, wird nativ kompiliert und ausgeliefert. Für die 46, die nativ einen Panic auslösen, sind die Meldung, die Datei, die Zeile und die Spalte von `error` die der nativen Ausgabe, über die HTTP-API, MCP über HTTP und MCP über die Standardeingabe, und die drei Wege geben dieselben Daten. Darunter sind ein Panic in einer Closure, in einer generischen Funktion, in einer Funktion der Standardbibliothek, die ihren eigenen Ort nennt (angegeben mit `<toolchain>` für ihren Ordner), einer, den `catch_unwind` fängt, was kein Fehler ist, `resume_unwind`, ein Panic in einem Destruktor, während ein anderer abgewickelt wird, was `abort` ist, und `std::process::exit`.
- **Eine lokale Bibliothek und ein Crate einer Registry.** Ein Panic in einer Pfadabhängigkeit nennt `mylib/src/lib.rs` mit der Zeile und der Spalte, die `cargo run` nennt, und die Aufrufkette nennt die Funktionen der Bibliothek mit ihren Orten. Ein Panic in einem Crate im Cargo-Home nennt `<cargo-home>` und den Rest des Pfads, mit der Zeile und der Spalte von `cargo run`.
- **Die Aufrufkette hat höchstens 32 Einträge,** der innerste zuerst. Eine Funktion der Seite oder einer lokalen Bibliothek kommt mit der Datei, der Zeile und der Spalte des Aufrufs, in dem sie stand, eine Funktion der Standardbibliothek oder einer Abhängigkeit mit ihrem Namen. Von einer längeren Kette bleiben die 24 innersten und die 8 äußersten, sodass der Einstiegspunkt immer dabei ist: Eine Rekursion, die die Grenze von 1,000 Aufrufen erreicht, antwortet mit 32 Einträgen und `omitted` 968.
- **Grenzen, und was den Ordner nicht verlässt:** eine Meldung von höchstens 4,096 Bytes JSON und ein Name von höchstens 256 Bytes; eine Datei außerhalb des bedienten Ordners nur als Platzhalter; bei einer Ablehnung, die absichtlich nichts nennt, nennt auch `error` nichts, was der Test von `[env]` hinter der Schnittstelle für das neue Glied hält. Die Seite des Playgrounds setzt, was ein Server antwortet, nur als Text, was ein Test hält.

### Die Tests auf einem Mac ohne von Hand geführte Liste

Der prüfende Agent auf dem Mac hat 50 Tests von 0.1.22 über eine Namensliste ausgelassen. Nach seiner Liste vom 2026-12-17 entscheiden die Tests jetzt selbst:

- **Eine Fähigkeit wird gezeigt, bevor ein Test sie benutzt.** `Ground` in den Tests legt einen symbolischen Link, einen Hardlink und einen Hardlink eines Links an, eine benannte Pipe und einen Ordner, der gegen einen Link getauscht wird, während er offen ist, und sieht nach, ob die Standardbibliothek eines anderen Ziels installiert ist. 24 Tests fragen es zuerst und drucken `not run on this platform` mit dem, was fehlt; ein Test druckt, was gezeigt wurde.
- **Die Prozesse, die ein Server hinterlässt, werden über `ps` gefunden, wo es kein `/proc` gibt:** die unter dem Server nach ihren Elternprozessen, aufgenommen, während er läuft, und die der Prozessgruppen, die sie führen, jeder bekannt durch seine Nummer und den Zeitpunkt seines Starts. Eine erste Fassung fragte `ps` allein nach der Umgebung und fand auf dem Mac der Prüfung nichts, wo `ps` die Umgebung eines Systemprogramms wie `/bin/sleep` nicht zeigt; eine leere Liste hätte jede Prüfung bestanden, dass nichts übrig ist. Deshalb beendet eine Zeile von `ps`, die sich nicht lesen lässt, den Test, jeder Test nennt die Art von Prozess, die er unter dem laufenden Server angetroffen haben muss, bevor er prüft, dass keiner übrig ist, der Kontrollprozess ist das Programm der Tests selbst, und ein Test hält, dass Kinder ohne Marke unter ihrem Elternprozess und nach ihm gefunden werden. Die drei Tests, die außerhalb von Linux wegen `/proc` ignoriert waren, laufen, wo sich eine benannte Pipe anlegen lässt. Mit gesetztem `RUSTERPRET_TEST_PS` nimmt auch die Linux-Maschine den Weg über `ps`, und die Tests der Prozesse bestehen damit.
- **Ein Teil eines Tests, der nicht läuft, wird aufgeschrieben.** Ein Test, der besteht, druckt nichts, sodass eine Zeile `not run on this platform` verloren ging. Jeder solche Teil fügt jetzt einer Datei eine Zeile mit dem Test und dem Grund hinzu, eine Datei je Lauf, und `testctl.py` berichtet ihre Zahl: zwei auf der Linux-Maschine, die zwei Fälle eines Namens in einer anderen Form auf einem Dateisystem, das die Formen unterscheidet.
- **Fünfzehn Tests werden außerhalb von Linux ignoriert, jeder mit seinem Grund im Attribut:** Sie gehen absichtlich die Grenze des bedienten Ordners oder einer Sitzung an, lenken den Lauf des Compilers um oder tauschen ein Manifest, während cargo wartet, was die Prüfmaschine nicht erlaubt. `CONTRIBUTING.md` listet sie auf. `cargo test -- --ignored` führt sie aus.
- **Nichts davon war auf einem Mac gelaufen, als es geschrieben wurde.** Was der prüfende Agent dort fand, steht unter „Überprüfung von 0.1.23“.

### Sicherheit und Korrektheit: ein Ort außerhalb des bedienten Ordners hinter der Schnittstelle, in 0.1.15 bis 0.1.22 wie veröffentlicht

- **Hinter der Schnittstelle nannten der Body eines Laufzeitfehlers, die Ausgabe einer Seite und das Log den absoluten Pfad des Cargo-Home,** wenn ein Crate dort einen Panic auslöste: `panicked at` und der ganze Pfad seiner Quelle, ein Ort außerhalb des bedienten Ordners, der den Namen des Nutzers enthält. Die unabhängige Prüfung fand es, als sie das neue Glied, das den Pfad maskierte, neben den Body legte, der es nicht tat. Belegt wurde es mit jeder Version von 0.1.15, der ersten, die ein Crate ausführte, bis 0.1.22, jeweils wie installiert (`research/2026-12-19-0.1.23/place.txt`); ein Pfad der Toolchain kam auf demselben Weg.
- **Jetzt tragen diese drei, solange die Schnittstelle eingeschaltet ist, die Platzhalter der Diagnosen:** `<cargo-home>`, `<toolchain>` und `<cache>`. Ohne die Schnittstelle bleibt der Pfad, wie `cargo run` ihn druckt. Was eine Seite ausgibt, ist Text des Programms, und die Ersetzung trifft dort jeden Text, der einen solchen Pfad enthält, auch einen, den die Seite selbst druckt. Der Body einer Seite, die antwortet, wird nicht angefasst.
- **Offen: Ein Programm hinter der Schnittstelle kann den Pfad weiterhin lesen und ausgeben.** Die Ersetzung schließt, was Rusterpret selbst geschrieben hat: den Text eines Fehlers, die Ausgabe und das Log, wo der Pfad so steht, wie cargo und der Compiler ihn schreiben. Eine Seite kann denselben Pfad als Daten lesen, als Ort eines Panics, den sie gefangen hat, oder als `file!()` eines Crates, und ihn zurückgeben oder in einer Form drucken, die die Ersetzung nicht kennt; der Prüfer tat es hexadezimal und rückwärts. Der Test `left_open_by_0_1_23_a_page_behind_the_interface_reads_the_place_of_a_crate_and_gives_it_out` hält diesen Zustand fest. Es an der Quelle zu schließen ist der erste Punkt von 0.1.24.
- **Nach einem gefangenen Panic nannte ein Abbruch die Funktion des gefangenen Panics.** `catch_unwind` um einen Überlauf in `nested`, dann `std::process::abort()` in `run`, antwortete in 0.1.22 mit ``runtime error in `nested`: the program aborted``. Die Maschine behielt den letzten Panic auch, nachdem er gefangen war. Jetzt wird ein gefangener Panic vergessen, und der Body sagt `run`.

### Was die Prüfung im Kandidaten von 0.1.23 fand

Auf dem Stand `acdd58b`, nichts davon veröffentlicht. Der Prüfer legte 71 eigene Fälle neben das native Programm, von denen 61 übereinstimmten:

- **Ein Abbruch oder ein Ende nach einem gefangenen Panic nahm den Ort und die Kette des gefangenen,** aus derselben Ursache wie der Body oben.
- **`std::panic::panic_any` gab keine Meldung, keinen Ort und keine Kette,** weil es nicht durch den Handler läuft, aus dem das Glied gelesen wurde. Jetzt ist die Meldung, was die Standardbibliothek selbst aus der Nutzlast macht, `Box<dyn Any>` oder der Text eines `&str` oder eines `String`, und der Ort und die Kette sind die des Aufrufs, wie natives Rust sie druckt; der Body trägt jetzt dieselbe Zeile, wo er `a panic without a message left the page` sagte. `resume_unwind` druckt nativ nichts und trägt hier keinen Ort.
- **Der Überlauf von `pow` und der `strict_`-Methoden war `panic`,** weil sie über eigene Funktionen einen Panic auslösen. Sie sind jetzt `overflow`, jede mit einem Fall neben dem nativen Programm; `strict_div` läuft über die gewöhnliche Division, durch null `division` und sonst `overflow`.
- **Die erste Korrektur ließ zwei Lücken, die der Koordinator und der Prüfer an ihr fanden.** Die Ersetzung eines Orts hinter der Schnittstelle nahm die Ausgabe einer Seite nur, wenn alles daran Text war: ein Byte, das kein UTF-8 ist, vor dem Panic, und der Pfad war wieder da. Sie arbeitet jetzt auf den Bytes. Und eine Nutzlast, die in einem Crate geworfen wurde, bekam den Ort des Aufrufs in der Seite, wo natives Rust den Ort im Crate nennt; jetzt bekommt sie keinen Ort.
- **Auf dem Mac fand der erste Weg über `ps` nichts, und die Zeilen der Teile, die nicht liefen, wurden verschluckt,** siehe den Abschnitt über die Tests auf einem Mac.

### In 0.1.23 noch nicht unterstützt

- Ein Fehler des Interpreters selbst trägt kein `error`; sein Status, sein Header und sein Body sagen es.
- Eine Nutzlast, die mit `panic_any` innerhalb eines Crates oder der Standardbibliothek geworfen wird, kommt mit ihrer Meldung und ihrer Aufrufkette und ohne Ort: Nativ ist der Ort der im Crate, den `printed` trägt. Der Body sagt dafür `a panic without a message left the page`, wie in 0.1.22.
- Ein Lese- oder Schreibzugriff außerhalb des Speichers einer Anfrage (`access`) und eine Grenze der Schritte oder des Speichers, die innerhalb einer Funktion der Seite erreicht wird, kommen mit der Funktion und ohne Zeile.
- Ein Name eines Mitglieds oder einer Pfadabhängigkeit in einer anderen Unicode-Form als der seines Ordners, auf einem Dateisystem, das die beiden für einen nimmt, bleibt 501. Um denselben Ordner für denselben Namen zu nehmen, müsste jede Prüfung eines Mitglieds mit dem Namen arbeiten, den der Ordner hat, während die Kopie für cargo den geschriebenen behält, und kein Dateisystem der Linux-Maschine kann den Fall zeigen; er bleibt einer Runde auf einem Mac vorbehalten.
- Was 0.1.22 aufführt: Workspaces ohne Paket an ihrer Wurzel, `default-members` neben der Seite, Muster hinter der Schnittstelle, Build-Skripte und prozedurale Makros.

### Tests

- Die Suite hat 372 Tests, wo 0.1.22 362 hatte: 365 laufen in `quick`, und sieben werden dort ignoriert, nämlich der Benchmark, der Dauerlauf, die vier des Kaltstarts und ein Helfer, den die Tests als eigenen Prozess starten. Ein Test hält, dass das Beispiel von `error` in der README das ist, was der Server für die Seite der README gibt. Neu sind der Katalog der Fehler neben dem nativen Programm über die drei Wege, die Grenzen und die Ränder einer Anfrage als Arten mit einer Kette von 1,000 und von 100 Aufrufen, das Log und `evaluate`, die lokale Bibliothek und das Crate neben `cargo run`, der Weg über `ps` neben `/proc` und die gezeigten Fähigkeiten. Sechs Tests früherer Versionen sehen auch auf den neuen Header oder das neue Glied: die Sperre, die ihre Grenze erreicht, die Analyse, die ausfällt, `panic = "abort"`, `[env]` hinter der Schnittstelle, die Diagnose im Playground und der Referenzclient, der drei Prüfungen mehr macht.
- Ein neues Crate für die Tests, `rusterpret-test-faulty`, löst in seinem eigenen Code einen Panic aus.
- 25 Mutationen des neuen Codes und der Prozesskontrolle in den Tests wurden gebaut (`research/2026-12-19-0.1.23/mutations.txt`): alle 25 machen ihre Tests rot. Die Prüfung baute 14 eigene am Kandidaten, von denen zwei grün blieben, und drei an der Prozesskontrolle, die alle grün blieben; für jede der fünf wurden Tests geschrieben.

### Gemessen

Gemessen gegen 0.1.22, wie von crates.io installiert, mit beiden Programmen im Wechsel, auf einem AMD Ryzen 9 3950X, während ein Prozess eines anderen Nutzers einen Prozessor belegte; die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine Anfrage, die antwortet, kostet, was sie gekostet hat.** Die erste Anfrage nach einer Änderung einer Seite mit 7 Zeilen dauert 6.52 bis 6.65 ms neben 6.44 bis 6.69 ms mit 0.1.22, mit 196 Zeilen 36.38 bis 36.72 ms neben 37.49 bis 39.03 ms, und jede andere Zeile des Benchmarks überlappt bis auf eine: Eine unveränderte Anfrage der kleinsten Seite liegt in zwei Lagen, 0.145 bis 0.158 ms und 0.168 bis 0.196 ms, in den Läufen beider Programme gleichermaßen über zwei Durchgänge. Die Ursache wurde nicht bestimmt.
- **Eine Anfrage, die scheitert, trägt über die Schnittstelle mehr.** Die Antwort von `run` für einen Überlauf einen Aufruf unter `run` hat 873 Bytes neben 496 und dauert 0.444 bis 0.501 ms neben 0.372 bis 0.431 ms; unter 100 Aufrufen 2,697 Bytes neben 501 und 0.435 bis 0.552 ms neben 0.434 bis 0.503 ms; eine Rekursion bis zur Grenze von 1,000 Aufrufen 2,468 Bytes neben 388 und 0.358 bis 0.461 ms neben 0.334 bis 0.397 ms. Über den Weg des Browsers sind die Bytes gleich, und die Zeiten überlappen. Diese drei Durchgänge liefen einmal, während ein anderer Agent auf der Maschine baute.
- **Speicher mit 24 Seiten:** Der Server hält 82.8 MiB neben 82.3 MiB nach der zweiten Änderung jeder Seite, der Analyseprozess 135.0 MiB neben 134.1 MiB. Die Orte der Befehle werden nur für die Funktionen einer Seite und einer lokalen Bibliothek gehalten.
- **Von dieser Messung gefunden und behoben, bevor sie wiederholt wurde:** Jede Vorbereitung einer Seite dauerte 2.6 ms länger als mit 0.1.22, siehe die Fehler unten.
- **Drei Zeilen sind schneller und wurden nicht untersucht:** `math.rs` 3.115 bis 3.198 ms neben 3.374 bis 3.404 ms, `integers.rs` 8.305 bis 8.394 ms neben 8.911 bis 9.426 ms, und eine von der Schrittgrenze gestoppte Anfrage 488.8 bis 491.4 ms neben 517.1 bis 524.4 ms.
- **Das Programm ist 2.3 Prozent größer:** 2,528,600 Bytes neben 2,471,544.
- Nichts von 0.1.23 wurde auf einem Mac gemessen.

### Überprüfung von 0.1.23

`testctl.py full` bestand auf `bdcfc51`, auf einer isolierten Kopie, mit dem Referenzclient. Ausgeführt, alle siebzehn Bereiche: Format und Lint des Programms, des Fuzz-Pakets und des Gasts, die 365 Tests mit 7 ignorierten, die Seite des Playgrounds, die Prüfung mit dem TypeScript-SDK 1.32.2, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen zwei wie bisher ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797694880 über 20,000 Runden, 181 s Fuzzing für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart mit 4 Tests in 540 s und das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts. Kein Zeitplan ist eingerichtet. Ein Lauf davor, auf `bfd29dd`, scheiterte im tiefen Zufallslauf mit dem Seed 1797690842 und bestand in den anderen sechzehn Bereichen (`research/2026-12-19-0.1.23/full/`); was er fand, steht unten bei den Fehlern. Die Befehle der README liefen auf dem Release-Build von `873a999`. Das Programm ist in alldem das von `873a999`: Die Commits danach ändern Tests, Dokumente und Aufzeichnungen.

Nach diesem Lauf änderten sich nur Dokumente; `quick` bestand auf dem Endstand mit 365 Tests.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte den Kandidaten in drei Runden neben nativem Rust (Zweig `review-0.1.23`, `research/2026-12-19-0.1.23-review/`). Auf `acdd58b` fand er mit 71 eigenen Fällen die drei oben genannten Fehler (den Abbruch nach einem gefangenen Panic, `panic_any`, den Überlauf von `pow`) und riet von der Freigabe ab. Auf `a916e90` waren sie behoben, und er fand die Ausgabe, die kein UTF-8 ist, und die in einem Crate geworfene Nutzlast. Auf `0fd5a12` fand er alle fünf behoben, und dass eine Seite den Pfad eines Crates selbst lesen kann, was nach der Entscheidung des Koordinators offen und dokumentiert ist. Den Unterschied zu `873a999` und die drei Zeilen von `bdcfc51` in den Tests hat er gelesen und nicht ausgeführt. Ohne die Schnittstelle waren 106 Antworten und die Ausgabe des Servers Byte für Byte die von 0.1.22, außer den oben genannten Bodys und dem neuen Feld einer Zeile des Logs. Seine 11 Mutationen des Produkts machten am Ende alle einen Test rot. Von diesem Agenten nicht geprüft: macOS, `quick` und `full` als Ganzes und der Playground in einem Browser.

Auf einem Mac mit Apple Silicon (macOS 27.3, APFS) fuhr der Agent „Rusterpret Debugger“ `a07c2e6`, `4fb184c` und `a916e90` (`research/2026-12-19-0.1.23/mac-a07c2e6/`, `mac-4fb184c/`, `mac-a916e90/`). Auf `a07c2e6`: Ein Überlauf und ein Panic in der Standardbibliothek gaben über die HTTP-API und MCP die Meldung, die Datei, die Zeile und die Spalte von nativem Rust, und der Weg über `ps` fand für `/bin/sleep` nichts, was geändert hat, wie die Prozesse gefunden werden. Von 368 Tests liefen und bestanden 283, 8 weitere kehrten an der Probe einer benannten Pipe um, die er abgeschaltet hatte, 1 scheiterte, 24 waren per Attribut ignoriert und 52 nach den Regeln seiner Maschine ausgelassen. Auf `4fb184c`: Zwei Kinder ohne Marke wurden unter ihrer Shell und nach ihr gefunden, nach Nummer, Start und Gruppe; der Test dazu scheiterte noch einmal an einem Teil, der noch die Marke von `/bin/sleep` verlangte und den `a916e90` durch den Helfer der Tests ersetzt hat. `cargo test` ohne von Hand geführte Liste lief dort für 0.1.23 nicht. Auf `a916e90` scheiterte nichts: Von 371 Tests bestanden 292 vollständig, 2 bestanden ohne ihren Vergleich mit `/proc`, 8 kehrten an der Probe einer benannten Pipe um, 25 waren per Attribut ignoriert und 44 nach den Regeln seiner Maschine ausgelassen; beide Tests der Prozesse bestanden, und über MCP antworteten `panic_any`, der Überlauf von `pow` und der Abbruch nach einem gefangenen Panic so, wie die Prüfung es verlangt hatte. Auf `0fd5a12`, dessen Programm sich vom veröffentlichten nur in der in `873a999` berichtigten Länge unterscheidet, scheiterte ebenfalls nichts: Mit einem Cargo-Home, das in anderer Groß- und Kleinschreibung geschrieben war als sein Ordner, nannten Body, `printed` und Log ein Crate dort durchgehend als `<cargo-home>/vendor/…`; von 371 Tests bestanden 290 vollständig, 2 teilweise, 8 kehrten an der Probe einer benannten Pipe um, 25 waren ignoriert und 46 ausgelassen. Auf einem Mac nicht gelaufen, als dies geschrieben wurde: die Tests der Prozesse, die eine benannte Pipe brauchen, der Playground in einem Browser, der nur in seiner Quelle gelesen wurde, und eine Seite, die einen Pfad selbst liest.

### Veröffentlichung von 0.1.23

Veröffentlicht am 2026-12-19: der Commit `aa8f23b` mit dem Tag `v0.1.23` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.23 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht. Das Crate wurde etwa eine Minute vor dem Push des Tags veröffentlicht, gegen die Reihenfolge des Release-Verfahrens: Der erste Push scheiterte, und sein Scheitern hielt den nächsten Befehl nicht auf. Beide stammen aus demselben Commit; siehe die Fehler unten.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-19-0.1.23/publication/`), während ein anderer Agent auf der Maschine baute:

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.23 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf der Maschine. Der ganze Lauf dauerte 16.9 Sekunden, der Build 14.6 Sekunden, bei einer Last von 7.1 zu Beginn. Der erste Start des installierten Befehls dauerte 14.9 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48`, nachdem `6 * 7` in `6 * 8` geändert war. Der installierte Befehl hat 2,528,664 Bytes, 64 mehr als der Build im Checkout; das wurde nicht untersucht.
- Was in dieser Version neu ist, mit dem installierten Befehl und `--api`. Die Seite der README mit `x=2000000000` antwortete dem Browser mit 500, `X-Rusterpret-Error: runtime`, `X-Rusterpret-Error-Kind: overflow` und dem Text von 0.1.22, und `run` mit dem Glied `error`, das die README zeigt: `overflow`, `attempt to multiply with overflow`, `hello.rs` Zeile 2 Spalte 5 und die zwei Aufrufe. Mit `x=7` antwortete sie mit 200 ohne `error`. Eine Rekursion ohne Ende antwortete mit `stack`, mit 32 Aufrufen von 1,000, `truncated` und `omitted` 968, dem innersten `down` und dem äußersten `run`. `describe` einer Seite mit einem Typfehler trug `diagnostic` mit `mismatched types` und seinem Ort. `log` trug den Fehler an den Zeilen der drei gescheiterten Anfragen.
- Ein Update: Dieselbe Zeile, für ein Verzeichnis ausgeführt, in das der Installer `rusterpret` 0.1.22 gelegt hatte, ersetzte es in 15.0 Sekunden durch 0.1.23, der Build 14.3 Sekunden. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 16.2 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.22 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der installierte Befehl hat 2,528,664 Bytes.
- Auf einer Maschine ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.23. 64.7 Sekunden insgesamt, 21.7 Sekunden für den Build, bei einer Last von 7.7. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start bei einer Last über 20 32.9 Sekunden dauerte, und `hello.rs` antwortete mit `42`, dann `48`. Dieser Start lief einige Minuten nach der Installation, weil beim ersten Aufruf ein Skript der Prüfung fehlte. Der dort installierte Befehl hat 2,532,928 Bytes, 4,264 mehr als der in ein leeres Verzeichnis installierte; das wurde nicht untersucht.
- Ein frischer Klon des Repositorys, auf `aa8f23b` mit dem Tag `v0.1.23`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 365 bestandenen und 7 ignorierten, in 188.5 Sekunden. Es lief einmal.
- Auf einem Mac mit Apple Silicon (macOS 27.3, arm64) installierte der Agent „Rusterpret Debugger“ 0.1.23 von crates.io mit `--locked` in ein frisches Cargo-Home (`research/2026-12-19-0.1.23/mac-published/`). Das Paket nennt den Commit des Tags, `aa8f23b`. Ein Serverprozess beantwortete eine Seite mit 200 und `113` und, nachdem die Seite überschrieben war, mit 200 und `227`. Über MCP gab der installierte Befehl für drei Fälle aus `tests/programs/errors.rs`, was natives Rust dort gab: `Box<dyn Any>` bei `errors.rs:101:15` für einen mit `panic_any` geworfenen Wert, `attempt to exponentiate with overflow` bei `<toolchain>/lib/rustlib/src/rust/library/core/src/num/mod.rs:437:5`, und für einen Abbruch nach einem abgefangenen Panic die Art `abort` bei `errors.rs:90:25`, wo natives Rust mit SIGABRT endet und keinen Ort nennt. Mit einem Cargo-Home in anderer Groß- und Kleinschreibung nannten der Body, `printed` und das Log `<cargo-home>` und nicht den Pfad. Von den 372 Tests des Tags, jeder einzeln und ohne genanntes Ziel ausgeführt, bestanden 290 vollständig, 2 bestanden ohne einen Teil (die Speicherspitze, den Vergleich über `/proc`), 8 meldeten ok mit ganz ausgelassenem Körper, weil der Agent `mkfifo` ersetzt hatte, keiner scheiterte, 25 wurden ignoriert und 47 nach den Regeln der Prüfmaschine ausgelassen. Sein erster Checkout hatte den Zweig desselben Namens statt des Tags genommen; der gewertete Lauf benutzte den vollen Namen des Tags.
- Vor der Veröffentlichung hatte derselbe Agent dort den Commit `0fd5a12` ausgeführt (`research/2026-12-19-0.1.23/mac-0fd5a12/`), ein Lauf, den die Verifikation oben nicht nennt: Von seinen 371 Tests bestanden 290 vollständig, 2 ohne einen Teil, 8 meldeten ok mit ganz ausgelassenem Körper, keiner scheiterte, 25 wurden ignoriert und 46 ausgelassen.
- Die README, die crates.io für 0.1.23 darstellt, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal. Als dies geschrieben wurde, führte die MCP Registry 0.1.21 als neueste Version; weder 0.1.22 noch 0.1.23 ist dort eingetragen. Der Eintrag ist der Schritt des Koordinators und wird festgehalten, wenn er da ist.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### Fehler in 0.1.23 und was sie gelehrt haben

- **Die erste Messung wurde von dem gestört, der maß.** Während `measure.py` lief, baute der Entwickler im selben Thread und ließ Tests laufen, für die Korrektur, die der Mac verlangt hatte, und verließ sich darauf, dass das Skript einen gestörten Lauf wiederholt. Das Skript bemerkt nur, was seine Schwelle überschreitet. Die Messung wurde abgebrochen und verworfen, und sie lief noch einmal von Anfang an, während Code und Tests ruhten. Die Regel: Solange eine Messung läuft, schreibt der Thread, der misst, Dokumente und sonst nichts.
- **Produktcode änderte sich, nachdem der Stand als fest gemeldet war.** Drei Beschreibungen von Werkzeugen kamen ins Programm, nach dem Commit, den der Prüfer und der Mac bekommen hatten. Nur Worte, aber sie werden veröffentlicht, und eine Prüfung gilt für den Stand, den sie gelesen hat. Die Regel gab es seit 0.1.21; gefehlt hat, eine Beschreibung für Code zu nehmen. Der feste Stand wurde neu benannt, mit dem Befehl, der den Unterschied zeigt.
- **Eine Prüfung, dass nichts übrig ist, hielt auf der Plattform nichts, für die sie geschrieben war.** Der Weg über `ps` wurde auf Linux erprobt, indem er dort erzwungen wurde, wo `ps` die Umgebung jedes Prozesses des Nutzers zeigt. Auf macOS zeigt es die eines Systemprogramms nicht, und die Liste war genau für die Hilfsprogramme leer, nach denen die Tests suchen. Einen Weg auf einer anderen Plattform zu erzwingen zeigt, dass der Code läuft, nicht, dass sein Grund dort trägt. Die Regel: Eine Prüfung, die eine leere Liste erwartet, muss zuerst finden, wonach sie sucht, auf derselben Maschine, im selben Lauf.
- **Eine Änderung an dem, was hinter der Schnittstelle erscheint, lief vor `full` nicht durch den tiefen Lauf.** Die Ersetzung eines Orts traf auch den Pfad der Toolchain in der Ausgabe einer Seite, und der Test der 172 Seiten der Prüfung vergleicht diese Ausgabe Byte für Byte mit dem nativen Programm. `quick` fährt eine Stichprobe ihrer Eingaben und bestand; `full` fuhr alle und scheiterte im Bereich `random-deep`, nach 45 Minuten. Der Vergleich liest jetzt den Platzhalter für den Ordner der Toolchain und sonst nichts, eine Mutation, die eine Zeile der Ausgabe ändert, macht ihn weiter rot, und `full` lief noch einmal. Die Regel: Eine Änderung an dem, was eine Antwort hinter der Schnittstelle enthält, fährt den tiefen Vergleich vor `full`.
- **Ein Schritt, der sich nicht rückgängig machen lässt, lief hinter einem Befehl, dessen Scheitern eine Pipe verschluckt hatte.** Der Push von `main` und dem Tag stand in einer Kette mit `cargo publish`, seine Ausgabe durch `tail` geleitet. Der Push scheiterte, weil der Arbeitszweig auf dem Server den Namen des Tags trug, `v0.1.23`; die Kette sah den Erfolg von `tail` und veröffentlichte das Crate. Der Push wurde sofort mit den vollen Namen wiederholt, und Tag und Crate sind derselbe Commit. Die Regeln, jetzt im Release-Verfahren: Jeder Schritt ist ein eigener Befehl, dessen Exit-Code vor dem nächsten gelesen wird, und ein Arbeitszweig trägt nie den Namen eines Tags.
- **Eine Länge stand neben der Liste, die sie zählt, und eine Korrektur änderte nur die Liste.** Die Korrektur von `panic_any` fügte den Funktionen rund um eine Anfrage eine siebte hinzu; die Zahl, die eine behaltene Liste davon haben muss, um wieder genommen zu werden, blieb sechs. Nichts antwortete falsch: Jede Vorbereitung einer Seite suchte die Funktionen neu und dauerte 2.6 ms länger als mit 0.1.22. Die Messung fand es, in allen drei Paaren. Der Entwickler hatte das erste Paar gesehen, den Durchgang abgebrochen, dann eine Datei gelesen, während das Skript sie überschrieb, den Unterschied für die Streuung der Maschine gehalten und das gemeldet; die ganze Phase, nach ihrem Ende gelesen, sagte etwas anderes. Die Liste ist jetzt ein Array dieser Länge, sodass der Compiler die beiden zusammenhält. Die Regel: Eine Messdatei wird erst gelesen, wenn der Lauf sie fertig geschrieben hat, und ein Unterschied von einem Drittel ist keine Streuung, solange nicht zwei Läufe desselben Programms ihn zeigen.
- **Eine Zeile, die sagt, dass ein Teil nicht lief, wurde dort gedruckt, wo niemand liest.** Das Testgerüst zeigt die Ausgabe eines Tests nur, wenn er scheitert. Der Prüfer fand es beim Lesen; die Zeilen gehen jetzt in eine Datei, die gezählt wird.

## 0.1.22 (2026-12-19)

In 0.1.22 geht es um Workspaces. Ein Projekt, dessen `Cargo.toml` neben seinem Paket Mitglieder nennt, antwortete bisher mit 501. Zuerst wurde eine Matrix aus 41 solchen Projekten neben `cargo run` gelegt, mit dem installierten 0.1.21 und mit einem Build, in dem diese eine Ablehnung abgeschaltet war: Kein Projekt antwortete mit einem anderen Wert, als `cargo run` ausgab, Mitglieder, die ein Muster nennt, antworteten mit 500, wo `cargo run` läuft, und eine Form antwortete, wo `cargo run` scheitert. Die Ablehnung ist weg, den Mustern wird gefolgt, und die Matrix, inzwischen 49 Projekte, ist Teil der Tests. Vor dem Release fanden ein Agent, der den Code nicht geschrieben hat, und der prüfende Agent auf einem Mac Wege zu einer falschen Antwort, zu einem Server, der wartet, und zu einer Frage, die ein Programm hinter der Schnittstelle zu versteckten Dateien stellen konnte, einen davon im veröffentlichten 0.1.19 bis 0.1.21; sie sind geschlossen und unten beschrieben. 0.1.22 wird auf Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) entwickelt und getestet, auf der Grundlage von 0.1.21.

### Workspaces

- **Ein Workspace mit Mitgliedern läuft.** Die Seite ist wie bisher das Paket an der Wurzel des Workspace, und seine Mitglieder sind lokale Bibliotheken wie jede Pfadabhängigkeit: Die Seite nutzt sie, die Änderung eines Mitglieds gibt bei der nächsten Anfrage das neue Ergebnis, und das Lockfile ist das, das `cargo run` schreibt, mit jedem Mitglied darin, auch einem, das niemand nutzt. Ein leeres `[workspace]` neben einer Pfadabhängigkeit, das diese Bibliothek von selbst zum Mitglied macht, wurde ebenfalls abgelehnt und läuft jetzt.
- **Was ein Workspace seinen Mitgliedern gibt, wird übernommen, wie cargo es übernimmt:** `[workspace.package]` mit Version und Edition, `[workspace.dependencies]` mit einem Pfad, mit Features und als optional übernommen, in dev- und build-dependencies, `[workspace.lints]` für die Mitglieder, die danach fragen, und für die Seite, `[workspace.metadata]`, die Profile und der `resolver` der Wurzel, auch ein Profil für ein einzelnes Paket. Ein Profil im Manifest eines Mitglieds wird nicht angesehen, wie bei cargo.
- **Ein Mitglied, das niemand nutzt, bleibt aus dem Weg.** Kein Feature, das es verlangt, erreicht ein Mitglied, das es mit der Seite teilt, mit dem Resolver 1, 2 und 3. Sein Build-Skript und sein prozedurales Makro laufen nirgends, was ein Test mit einer Marke festhält, die ein solches Skript hinterließe, und seine Quelle wird nicht gelesen, sodass eine, die nicht kompiliert, nichts aufhält. Ein Mitglied, das die Seite nutzt und das ein Build-Skript hat, wird mit 501 und seinem Namen abgelehnt, wie jede lokale Bibliothek.
- **Mitglieder über ein Muster.** `members = ["crates/*"]` wird mit `*`, `?` und einer Menge in eckigen Klammern gefolgt, in jedem Teil des Pfads, und `exclude` nimmt Ordner heraus wie bei cargo. 18 Muster liegen in einem Test neben `cargo run`: Ein Name, der mit einem Punkt beginnt, wird getroffen, `[!ab]` schließt aus und `[^ab]` nicht, ein Muster, das eine Datei trifft, nimmt daraus kein Mitglied, und eines, das nichts trifft, scheitert, wie cargo scheitert. `./` vor einem Pfad in `members` und in `exclude` wird übernommen, wie cargo es übernimmt. Ein Muster mit `**` wird mit 501 abgelehnt, ebenso eines, das mehr als 256 Ordner trifft, eines, für das mehr als 4096 Einträge von Ordnern gelesen würden, und eines mit einem Teil von mehr als 255 Zeichen oder mehr als 16 `*`.
- **Solange die Schnittstelle für Programme eingeschaltet ist, antwortet `members = ["crates/*"]` mit 501.** Ein Muster von cargo trifft Namen, die mit einem Punkt beginnen, sodass seine Antwort einem Programm hinter der Schnittstelle verriete, ob ein solcher Name da ist. Dort wird ein Teil eines Musters abgelehnt, der mit `*`, `?` oder einer Menge beginnt, die den Punkt enthält, und die Antwort nennt den Ausweg: `members = ["crates/[a-z]*"]`, das mit und ohne die Schnittstelle läuft, oder die Mitglieder einzeln. Ohne die Schnittstelle läuft `crates/*` wie bei cargo.
- **Der Ordner unter einem Muster wird beobachtet.** Ein Ordner, der dort ankommt, einer, der sein Manifest später erhält, und einer, der geht, ändern den Workspace bei der nächsten Anfrage, ohne Neustart und ohne Änderung einer Datei, die vorher gelesen wurde; das Lockfile folgt. Der Ordner wird über die Namen darin beobachtet, sodass ein Mitglied, das ankommt, auch dann gesehen wird, wenn die Zeit des Ordners zurückgesetzt wird, wie `tar` und `rsync -t` sie setzen. Dasselbe gilt für ein Mitglied, das ein Agent über `write` der Schnittstelle schreibt.
- **Ein Mitglied besteht die Prüfungen einer Pfadabhängigkeit, bevor sein Manifest gelesen wird:** Eines, das über einen Link oder außerhalb des ausgelieferten Ordners erreicht wird, und eines, dessen Manifest keine reguläre Datei ist, werden mit 501 abgelehnt, und bei eingeschalteter Schnittstelle auch eines unter einem Namen, der mit einem Punkt beginnt. Eine benannte Pipe als Manifest eines Mitglieds unter `.m/*` wird bei eingeschalteter Schnittstelle sofort mit 501 beantwortet. Ein Ordner, den `exclude` nennt, wird weder geprüft noch gelesen, wie bei cargo: Eine benannte Pipe als sein Manifest hält nichts auf. Ein Mitglied, das über einen absoluten Pfad genannt ist, wird abgelehnt, bevor cargo gefragt wird.

### Wo `cargo run` die Seite nicht ausführt

- **`default-members` ohne das Paket an der Wurzel wird mit 501 abgelehnt.** `cargo run` sucht in einem solchen Ordner unter den Standardmitgliedern nach einem Binary und nimmt die Seite nicht; der Probe-Build antwortete dort mit 200 und der Seite. Der Grund nennt `default-members` und `cargo run -p`.
- **`default-members`, die neben dem Paket an der Wurzel ein Mitglied nennen, werden ebenfalls mit 501 abgelehnt.** `cargo run` baut in einem solchen Ordner jedes Standardmitglied und vereinigt dessen Features mit denen der Seite. Mit einem Standardmitglied, das ein Feature einer Bibliothek einschaltet, die die Seite nutzt, gab `cargo run` `100` aus, wo die Seite allein `1` ausgibt, mit den Resolvern 1, 2 und 3; ein Standardmitglied, das nicht kompiliert, hält `cargo run` auf; und eines mit eigenem Binary lässt cargo nicht sagen, welches Binary laufen soll. Der erste Kandidat lehnte nur die letzte Form ab und antwortete bei den anderen mit 200 und `1`, was die unabhängige Prüfung fand. Mit `default-members = ["."]` oder ohne den Schlüssel läuft die Seite wie bisher.
- **Eine Ablehnung wegen der Form des Workspace schreibt kein Lockfile.** Der prüfende Agent fand auf dem Mac, dass 0.1.21 beim Start eines Projekts, das es dann ablehnte, `Cargo.lock` schrieb, wo `cargo run` scheitert, bevor es eines schreibt. Für einen Workspace ohne Paket an der Wurzel, für die beiden Formen von `default-members` oben, für ein Muster mit `**` und für ein Manifest, das zu groß ist, kommt die Ablehnung jetzt vor dem Lockfile, was Tests festhalten.
- **Der ausgelieferte Ordner als Mitglied eines Workspace darüber bleibt abgelehnt,** bei ausgeschalteter Schnittstelle jetzt mit diesem Grund: Lockfile, Profile und `[patch]` eines solchen Projekts liegen außerhalb des ausgelieferten Ordners. Geschrieben wird nichts, weder im ausgelieferten Ordner noch darüber.

### Sicherheit und Korrektheit: ein Manifest einer lokalen Bibliothek über 16 MiB, in 0.1.19 bis 0.1.21 wie veröffentlicht

- **Eine Änderung in der `Cargo.toml` einer lokalen Bibliothek von mehr als 16 MiB wurde nicht gesehen, und die Seite antwortete weiter mit dem alten Wert.** Gefunden von der unabhängigen Prüfung, mit einer Pfadabhängigkeit, deren Manifest 18 MB hat und deren Standard-Feature auf ein anderes derselben Länge umgestellt wird: `cargo run` gibt `100` und dann `1` aus; 0.1.19, 0.1.20 und 0.1.21, wie von crates.io installiert, antworteten beide Male mit 200 und `100`. 0.1.18 antwortete für ein solches Projekt mit 500. Das Manifest wurde für cargo ganz gelesen, aber nur bis 16 MiB auf Änderungen beobachtet, und darüber nur als „eine große Datei“. 0.1.21 hatte aufgeschrieben, dass ein Manifest einer Bibliothek von 17 MiB angenommen wird; das war der Fehler.
- **Jetzt wird ein solches Manifest mit 501 und dem Grund abgelehnt, ungelesen, und es wird kein Lockfile geschrieben,** für ein Mitglied eines Workspace, genutzt oder nicht, und für eine Pfadabhängigkeit gleichermaßen. `cargo run` liest ein Manifest dieser Größe; ein Projekt mit einem solchen muss es verkleinern, um hier zu laufen. Ein Test legt die drei Formen ohne und mit der Schnittstelle an, bringt jede von klein zu groß und zurück und ändert ein großes bei gleicher Länge.

### Was die Prüfung im ersten Kandidaten von 0.1.22 fand

Neben den beiden Punkten oben (`default-members` neben der Wurzel und das Manifest, das zu groß ist), auf dem Stand `2dc276b`, nichts davon veröffentlicht:

- **Ein Muster mit vielen `*` konnte die Vorbereitung dauerhaft festhalten.** Der Vergleich eines Musters mit einem Namen probierte jede Art, den Namen zu teilen; `*a*a*a*a*a*a*a*a*b` gegen einen Namen aus 60 Buchstaben `a` wartete mehr als 30 Sekunden, wo `cargo run` sofort antwortet, und ein Agent konnte ein solches Manifest über die Schnittstelle schreiben. Der Vergleich geht jetzt nur bis zum letzten `*` zurück, und ein Teil mit mehr als 16 `*` oder mehr als 255 Zeichen wird abgelehnt.
- **Das Manifest eines Mitglieds hinter einem Link wurde geöffnet und gelesen, obwohl das Mitglied abgelehnt war.** Die Antwort war 501, und nichts von der Datei erreichte eine Antwort oder das Log, aber die Datei hinter dem Link, auch eine außerhalb des ausgelieferten Ordners, wurde bei jeder Anfrage geöffnet, um zu sehen, ob sie sich geändert hatte. Ein Mitglied wird jetzt erst beobachtet, nachdem es seine Prüfungen bestanden hat; eines, das abgelehnt wird, wird beobachtet, ohne einem Link zu folgen, sodass das Projekt bei der nächsten Anfrage läuft, sobald der Link weg ist. Mit einer benannten Pipe hinter einem solchen Link brauchte die erste Antwort ohne die Schnittstelle 30 Sekunden, weil cargo im echten Ordner nach dem Grund gefragt wurde; diese Frage wird nicht mehr gestellt, sobald ein Mitglied abgelehnt ist.
- **Hinter der Schnittstelle verriet ein Muster einem Programm, ob ein Name existiert, der mit einem Punkt beginnt.** Die Muster von cargo treffen solche Namen, und die Antwort auf `members = ["?env"]` war 200, 500 oder 501, je nachdem, was dort lag; `[.]hid/secret` verriet dasselbe über einen geratenen Pfad unter einem solchen Namen. Solange die Schnittstelle eingeschaltet ist, wird ein Teil eines Musters, der mit `*`, `?` oder einer Menge beginnt, die den Punkt enthält, und einer, der mit einem Punkt am Anfang geschrieben ist, jetzt mit 501 abgelehnt, bevor ein Ordner aufgelistet wird. `crates/[a-z]*` und `crates/lib-*` laufen hinter der Schnittstelle; `crates/*` läuft nur ohne sie. Ein Test legt elf Formen mit je sechs Zuständen eines solchen Namens an und hält fest, dass die Antwort, der Zustand, den die Schnittstelle beschreibt, das Lockfile und das Log gleich sind.
- **`exclude = ["./m/out"]` schloss nicht aus, und `members = ["./m/*"]` antwortete mit 500,** wo `cargo run` läuft. Beides wird jetzt übernommen, wie cargo es übernimmt.
- **Auf einem Mac wurde ein Name in `members` in anderer Groß- und Kleinschreibung als der des Ordners als „über einen Link erreicht“ abgelehnt.** Das übliche Dateisystem dort unterscheidet Groß- und Kleinschreibung nicht, sodass `m/A` den Ordner `m/a` erreicht, und cargo nimmt ihn. Er wird weiter mit 501 abgelehnt, jetzt mit dem Grund, dass der Name nicht der ist, den der Ordner hat, und bevor ein Lockfile geschrieben wird; gefunden vom Agenten „Rusterpret Debugger“. Auf Linux ist das nicht erreichbar, daher wird es nur auf dem Mac geprüft.

### In 0.1.22 noch nicht unterstützt

- Ein Workspace ohne Paket an der Wurzel, der ausgelieferte Ordner als Mitglied eines Workspace darüber, `default-members`, die die Seite auslassen oder neben ihr ein Mitglied nennen, ein Muster für Mitglieder mit `**`, mit mehr als 256 Ordnern oder mit mehr als 16 `*` in einem Teil, ein Mitglied, das über einen absoluten Pfad genannt ist, und auf einem Dateisystem, das Groß- und Kleinschreibung oder die zwei Unicode-Formen eines Buchstabens nicht unterscheidet (APFS), ein Name in `members` oder in `path`, der nicht so geschrieben ist wie der Ordner.
- Eine `Cargo.toml` eines Mitglieds oder einer Pfadabhängigkeit von mehr als 16 MiB.
- Solange die Schnittstelle eingeschaltet ist, ein Muster für Mitglieder mit einem Teil, der mit `*`, `?` oder einer Menge beginnt, die den Punkt enthält, etwa `crates/*`. Ohne die Schnittstelle läuft es.
- Ein Mitglied über einen Link, außerhalb des ausgelieferten Ordners oder, bei eingeschalteter Schnittstelle, unter einem Namen, der mit einem Punkt beginnt.
- `[patch]` und `[replace]`, Abhängigkeiten mit einem Build-Skript oder einem prozeduralen Makro, `links`, und was 0.1.21 darüber hinaus aufführt.

### Tests

- Die Suite hat 362 Tests, wo 0.1.21 315 hatte: 356 laufen in `quick`, und sechs werden dort
  ignoriert, nämlich der Benchmark, der Dauerlauf und die vier des Kaltstarts. 28 der neuen sind
  Fälle der Matrix, jeder neben `cargo run` eines Zwillings seines Projekts, fünf davon nur ohne die
  Schnittstelle, weil sie ihre Mitglieder über `crates/*` nennen. 20 sind von Hand geschrieben: die
  Muster neben cargo, die Prüfungen eines Mitglieds, bevor sein Manifest gelesen wird, die
  Ablehnungen ohne Lockfile, das Mitglied, das ankommt und geht, auch mit zurückgesetzter Zeit
  seines Ordners, das Build-Skript eines Mitglieds, das niemand nutzt, die Quelle, die nach ihrem
  Manifest ankommt, das Manifest derselben Länge, das Manifest über 16 MiB, `default-members` neben
  der Wurzel, das Mitglied hinter einem Link und das Manifest, das zu einem Link wird, der Name in
  einer anderen Form eines Buchstabens, das Muster mit vielen `*`, `./` vor einem Pfad, `exclude`,
  der ausgelieferte Ordner unter einem Workspace und der Test, dass keine Antwort hinter der
  Schnittstelle von einem Namen abhängt, der mit einem Punkt beginnt. Ein Test von 0.1.21, der die
  Ablehnung von Mitgliedern festhielt, ist weggefallen.
- Zwei Fälle der Matrix, die im ersten Kandidaten Tests waren, fielen mit den Entscheidungen oben
  weg: `default-members = [".", "u"]` und das Mitglied, das niemand nutzt, mit einem Manifest von
  17 MiB antworteten dort mit 200 und antworten jetzt mit 501, was die neuen Tests festhalten.
- 40 Mutationen des neuen Codes wurden gebaut (`research/2026-12-17-0.1.22/mutations.txt`): 33
  färben ihre Tests rot. Von den sieben, die grün bleiben, ändern zwei nur die Zeit eines Starts und
  einer Anfrage, was die Messung zeigt; eine nimmt eine zweite Ablehnung eines Workspace ohne Paket
  an der Wurzel heraus, die eine frühere abdeckt; eine behält einen Teil eines Musters, wo nichts
  liegt, und eine lässt `exclude` ein Mitglied herausnehmen, das über sich selbst genannt ist, und
  cargo antwortet bei beiden gleich; und zwei betreffen den Namen in anderer Groß- und
  Kleinschreibung, den nur ein Dateisystem zeigen kann, das Groß- und Kleinschreibung gleichsetzt.

### Gemessen

Gemessen gegen 0.1.21, wie es von crates.io installiert wird, mit beiden Programmen im Wechsel, auf
einem AMD Ryzen 9 3950X, während ein Prozess eines anderen Nutzers einen Prozessor belegte; die
Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Jedes Manifest an seinen Bytes zu beobachten, kostet jede Anfrage eines Workspace mit vielen
  Mitgliedern.** Eine Seite mit fünf lokalen Bibliotheken als Mitgliedern beantwortet eine
  unveränderte Anfrage in 0.72 ms, dem Median aus 20 Runden. Mit 200 weiteren Mitgliedern unter
  einem Muster braucht sie 5.02 ms: Vor jeder Anfrage liest der Server das Manifest jedes Mitglieds
  und die Namen im Ordner des Musters, etwa 0.02 ms je Mitglied. Ein Start braucht dort 627.76 ms
  neben 262.75 ms mit fünf Mitgliedern, und die erste Anfrage, nachdem ein Mitglied angekommen ist,
  932.80 ms neben 387.24 ms. Das ist der Preis dafür, der Zeit einer Datei nicht zu vertrauen; ein
  Weg, ihn nur zu zahlen, wenn sich etwas geändert hat, ist offene Arbeit.
- **Fünf lokale Bibliotheken als Mitglieder starten schneller denn als Pfadabhängigkeiten:** 262.75
  ms neben 312.62 ms, weil cargo einmal für alle Mitglieder gefragt wird und nicht einmal für jedes
  Manifest. Die erste Anfrage nach einer Änderung im Blatt braucht 45.39 ms neben 43.21 ms.
- **Dasselbe Projekt ohne Workspace antwortet wie mit 0.1.21,** bis auf 0.02 ms je Anfrage: ein
  Start 312.62 ms neben 313.30 ms, eine unveränderte Anfrage 0.63 ms neben 0.61 ms, die erste
  Anfrage nach einer Änderung im Blatt 43.21 ms neben 41.87 ms. Die 0.02 ms sind die Frage, ob das
  Manifest einer lokalen Bibliothek ein Link ist, gestellt, bevor es gelesen wird.
- **Das Projekt des ersten Crates, je drei Läufe:** ein späterer Start 118.69 bis 130.03 ms neben
  115.96 bis 125.19 ms, die erste Anfrage nach einer Änderung von `Cargo.toml` 115.19 bis 116.92 ms
  neben 115.45 bis 116.24 ms.
- **Seiten antworten wie in 0.1.21:** Jede Zeile des Benchmarks überlappt, eine unveränderte Anfrage
  0.161 bis 0.192 ms neben 0.158 bis 0.199 ms, die erste Anfrage nach einer Änderung einer Seite von
  196 Zeilen 36.29 bis 37.04 ms neben 36.75 bis 40.40 ms, eine Anfrage, die das Schrittlimit
  beendet, 524.94 bis 528.72 ms neben 518.00 bis 525.34 ms. Von den elf Seiten der Tests, je 2,000
  Mal angefragt, liegt `system.rs` über dem, was 0.1.21 zeigte, 0.520 bis 0.535 ms neben 0.498 bis
  0.506 ms, und `doubled.rs` darunter; warum, wurde nicht untersucht.
- **Das Programm ist 2.7 Prozent größer:** 2,471,544 Bytes neben 2,407,392 des Builds von 0.1.21.
- Auf einem Mac wurde nichts von 0.1.22 gemessen.

### Überprüfung von 0.1.22

`testctl.py full` lief auf `79599a0` durch, auf einer isolierten Kopie, mit dem Referenz-Client.
Ausgeführt, alle siebzehn Bereiche: Format und Lint des Programms, des Fuzz-Pakets und des Gasts,
die 356 Tests mit 6 ignorierten, die Seite des Playgrounds, die Prüfung mit dem TypeScript-SDK
1.32.2, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen wie bisher zwei
ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797668035 über 20,000 Runden, 181 s Fuzzing
für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart mit 4 Tests in 541 s und
das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, die nichts zu
prüfen haben. Unvollständig: nichts. Kein Zeitplan ist eingerichtet. Der Kaltstart lief außerdem
allein vor jedem Push durch, der den Weg zu cargo berührte, auf den Ständen, aus denen `81a84aa` und
`8886800` wurden. Die Befehle der README liefen auf dem Release-Build von `8886800`. Das Programm
ist bei alldem das von `8886800`: Die Commits danach ändern Tests, Dokumente und Aufzeichnungen.

Nach diesem Lauf änderten sich nur Dokumente; `quick` lief auf dem Endstand mit 356 Tests durch.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte den Kandidaten in drei Runden neben
`cargo run` (Zweig `review-0.1.22`, `7c8cf03`, `research/2026-12-19-0.1.22-review/`). Im ersten
Kandidaten `2dc276b` fand er mit 39 Proben: den falschen Wert mit `default-members` neben der
Wurzel, die Änderung über 16 MiB, die nicht gesehen wird, auch im veröffentlichten 0.1.21, das
Muster, das die Vorbereitung festhält, das Manifest, das hinter einem Link gelesen wird, `./` vor
einem Pfad und ein Mitglied, das ankommt, während die Zeit seines Ordners zurückgesetzt wird. Auf
`2eb8059` war all das korrigiert, und er fand, dass ein Muster hinter der Schnittstelle etwas über
einen geratenen Pfad unter einem Namen mit Punkt verriet. Auf `8886800` fand er nichts: 27 Formen
eines Musters, jede als `members`, `exclude` und `default-members`, gegen sieben Zustände eines
Namens mit Punkt, 567 Starts eines Servers mit der Schnittstelle, ergaben eine Antwort je Form, mit
Status, Inhalt und Lockfile; ein Mitglied, das ausdrücklich unter einem Namen mit Punkt genannt ist,
verursacht ein `stat` und kein Öffnen und kein Auflisten; ein Name mit einem Umlaut und einem
Leerzeichen sowie Pfade mit `//`, `./` und `x/..` werden nicht fälschlich abgelehnt; und die 39
Proben antworten wie `cargo run`. Von diesem Agenten auf `8886800` nicht geprüft: die Suite, die
Mutationen, `full`, macOS, der in `34242eb` hinzugefügte Test und das Manifest, das zu einem Link
wird, das er gelesen und nicht ausgeführt hat.

Auf einem Mac mit Apple Silicon (macOS 27.3, APFS) ließ der Agent „Rusterpret Debugger“ `2dc276b`,
`2eb8059` und `8886800` laufen (`research/2026-12-17-0.1.22/mac-8886800/`). Auf `2dc276b` fand er
das Manifest von 17 MiB, das mit 200 antwortete, und den Namen in anderer Groß- und Kleinschreibung,
der als Link bezeichnet wurde. Auf `8886800`, ohne benanntes Ziel: Von 361 Tests bestanden 298,
keiner scheiterte, 13 wurden ignoriert und 50 nach den Regeln der Prüfmaschine ausgelassen. Die
Matrix der Workspaces, 36 Fälle mit 327 Anfragen: 221 Antworten mit dem Wert von `cargo run`, 33 mit
derselben Art von Fehlschlag, 73 mit 501 und keine mit einem anderen Wert. Ein Name in anderer Groß-
und Kleinschreibung, als Mitglied und als Pfadabhängigkeit, antwortete in beiden Modi mit 501 und
dem Grund des Namens, und vor dem Start, nach der Antwort und am Ende war kein Lockfile da. Neu
dort: Ein Name, dessen Unicode-Form von der des Ordners abweicht, wird in allen acht Kombinationen
abgelehnt, in denen cargo läuft, was eine Grenze dieser Version ist. Auf `2eb8059` war das Lockfile
in allen 28 Zuständen der beiden Fälle, die es ändern, Byte für Byte das von cargo. Der nach
`8886800` hinzugefügte Test ist auf keinem Mac gelaufen, und dort wurde nichts gemessen.

Nachtrag nach der Veröffentlichung, am 2026-12-19: Der Agent „Rusterpret Debugger“ hat die
veröffentlichte Version auf dem Mac geprüft (macOS 27.3 auf arm64, APFS;
`research/2026-12-17-0.1.22/mac-v0.1.22/`). Das Paket von crates.io, mit `--locked` installiert,
nennt den Commit des Tags, `20153e5`. Eine Seite wurde unter einem Serverprozess geändert und
antwortete davor und danach mit 200. Die Suite des Tags, ohne benanntes Ziel gelaufen: Von 362 Tests
bestanden 299, keiner scheiterte, 13 wurden ignoriert und 50 ausgelassen, dieselben 50 wie auf
`8886800`; der nach `8886800` ergänzte Test eines Mitglieds, das in einer anderen Form eines
Buchstabens genannt ist, bestand dort. Ein Workspace mit `members = ["crates/*"]` antwortete ohne
die Schnittstelle mit 200 und dem Wert von `cargo run` und mit `--api` mit 501 und dem Hinweis, und
`crates/[a-z]*` antwortete mit `--api` mit 200 und diesem Wert. Ein Mitglied, das in der anderen
Unicode-Form seines Ordners genannt ist, antwortete in beiden Betriebsarten mit 501 und dem Grund
des Namens, wo cargo lief, und vor dem Start, bei der Bereitschaft des Servers, nach der Antwort und
am Ende war kein Lockfile da.

### Veröffentlichung von 0.1.22

Veröffentlicht am 2026-12-19: der Commit `20153e5` mit dem Tag `v0.1.22` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.22 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, auf Linux (`research/2026-12-17-0.1.22/publication/`):

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.22 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war bereits auf der Maschine. Der ganze Lauf dauerte 16.0 Sekunden, der Build 14.4 Sekunden, bei einer Last von 5.4 zu Beginn. Der erste Start des installierten Befehls brauchte 15.1 Sekunden, bis die Adresse ausgegeben war, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48` nach der Änderung von `6 * 7` zu `6 * 8`. Der installierte Befehl hat 2,471,544 Bytes, so viele wie der Build im Checkout.
- Das Neue dieser Version, mit dem installierten Befehl, auf dafür angelegten Projekten, jeweils neben `cargo run` in einem Zwilling. Ein Projekt mit `members = ["crates/*"]`, einem Mitglied, das die Seite nutzt, und einem, das niemand nutzt, antwortete 200 mit `1`, wie `cargo run` es ausgab, dann `2` nach einer Änderung des Mitglieds, und nachdem ein drittes Mitglied unter dem Muster angekommen war, nannte das Lockfile des Projekts es und war Byte für Byte das von `cargo run`. Dasselbe Projekt mit `--api` antwortete 501 mit dem Grund, der `crates/[a-z]*` nennt, und schrieb kein Lockfile; mit `members = ["crates/[a-z]*"]` und `--api` antwortete es 200 mit `1` und dem Lockfile von cargo. Ein Projekt, dessen `default-members` neben der Wurzel ein Mitglied nennen, das ein Feature einschaltet, antwortete 501 ohne Lockfile, wo `cargo run` `100` ausgab. Ein Mitglied mit einem Manifest von 18,480,072 Bytes antwortete 501, wo `cargo run` `1` ausgab, und 200 mit `1`, sobald das Manifest klein war.
- Ein Update: dieselbe Zeile, ausgeführt für ein Verzeichnis, in das `rusterpret` 0.1.21 von crates.io installiert worden war, ersetzte es in 15.4 Sekunden durch 0.1.22, der Build 14.1 Sekunden. Der erste Start danach bereitete die Standardbibliothek neu vor und gab seine Adresse nach 15.0 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.21 blieb im Cache-Ordner neben dem neuen stehen, mit 101 MB und 101 MB. Der dabei installierte Befehl hat 2,471,544 Bytes. Der erste Versuch dieser Prüfung scheiterte, bevor er den Installer erreichte: Das Skript der Prüfung installierte 0.1.21 mit der stabilen Toolchain des Ordners, aus dem es aufgerufen wurde; danach wurde 0.1.21 mit der festgelegten Toolchain installiert, und die Prüfung lief erneut.
- Auf einer Maschine ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.22. 38.1 Sekunden insgesamt, 14.5 Sekunden für den Build. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 17.9 Sekunden brauchte, und `hello.rs` antwortete `42`, dann `48`. Der dort installierte Befehl hat 2,475,512 Bytes, 3,968 mehr als der in ein leeres Verzeichnis installierte; dem wurde nicht nachgegangen.
- Ein frischer Klon des Repositorys, auf `20153e5` mit dem Tag `v0.1.22`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` lief im ersten Durchgang durch, mit 356 bestandenen und 6 ignorierten Tests, in 151.1 Sekunden. Er lief einmal.
- Die README, die crates.io für 0.1.22 darstellt, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal. Als dies geschrieben wurde, führte die MCP Registry 0.1.21 als neueste Version; der Eintrag von 0.1.22 ist der Schritt des Koordinators und wird festgehalten, wenn er da ist.
- Nachtrag am 2026-12-19: 0.1.22 ist in der MCP Registry nicht eingetragen. Zwei Gerätecodes der Anmeldung, von 09:11 und 09:28 UTC am 2026-12-19, liefen unbestätigt ab. Die Registry führt 0.1.21 als neueste Version, seit 2026-12-19, 05:04 UTC, und 0.1.16.

Außer cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine nichts außerhalb der Verzeichnisse dieser Prüfung verändert.

### Fehler in 0.1.22 und was sie gelehrt haben

- **Eine Grenze wurde dort angewandt, wo eine Datei beobachtet wird, und nicht dort, wo sie gelesen
  wird.** Seit 0.1.19 wird eine Datei von cargo über 16 MiB nicht gelesen. Das Manifest einer
  lokalen Bibliothek wurde ohne diese Grenze gelesen und mit ihr beobachtet, und die beiden Hälften
  zusammen ergaben eine Seite, die einen alten Wert behielt. 0.1.21 schrieb sogar als Entscheidung
  auf, dass ein solches Manifest angenommen wird, und ein Test hielt die 200 fest. Eine Grenze
  gehört zum Lesen, und das Beobachten darf nie weniger sehen, als das Lesen genommen hat.
- **Die Frage war „welches Binary würde cargo ausführen“, und sie hätte „was baut cargo“ lauten
  sollen.** Der erste Kandidat lehnte ein Standardmitglied mit einem Binary ab und lieferte die
  Seite neben jedem anderen Standardmitglied aus. `cargo run` baut sie alle und vereinigt ihre
  Features, sodass die Seite mit einem anderen Wert antwortete als nativ. Die Matrix hatte den Fall,
  mit einem Mitglied, das nichts änderte, und sie stimmte überein.
- **Ein Vergleich von Mustern wurde rekursiv geschrieben, und niemand hat seinen schlimmsten Fall
  gemessen.** 18 Muster wurden neben cargo gelegt, um zu sehen, was sie treffen, keines, um zu
  sehen, wie lange es dauert.
- **Ein Mitglied kam auf die Liste dessen, was beobachtet wird, bevor es geprüft war.** Die Prüfung
  lehnte es ab, und die Beobachtung las es trotzdem, über einen Link.
- **Ein Orakel wurde zuerst eine bekannte Grenze genannt.** Ein Muster hinter der Schnittstelle
  verriet, ob ein Name mit einem Punkt existiert. Die erste Antwort war, es für eine spätere Version
  aufzuschreiben; der Prüfer zeigte dann, dass es jeden geratenen Pfad unter einem solchen Namen
  erreichte. Es ist jetzt für alle Formen geschlossen, um den Preis, dass `crates/*` hinter der
  Schnittstelle nicht läuft.
- **Die Entwicklung stand 33 Stunden still, mit einem Commit, der nur lokal war.** Der Thread, der
  den ersten Kandidaten baute, endete mitten in einer Messung, und sein letzter Commit lag in seinem
  Arbeitsbaum. Der Koordinator pushte ihn von dort. Jeder Durchgang endet jetzt mit einem Push, auf
  einen Zweig `wip/`, wenn der Stand nicht fertig ist.
- **Eine Messung wurde zweimal auf Code begonnen, der sich danach änderte.** Einmal im ersten Thread
  und noch einmal auf `2dc276b`, zehn Minuten bevor die Funde der Prüfung eintrafen. Nichts von
  beiden wird verwendet. Die Release-Messung läuft nach dem Urteil der Prüfung.

## 0.1.21 (2026-12-17)

0.1.21 handelt von Projekten aus mehreren Crates, die voneinander abhängen. Bevor etwas geändert
wurde, lag eine Matrix aus 37 solchen Projekten neben `cargo run`: Keines antwortete mit einem
anderen Wert, zwei antworteten mit 500, wo `cargo run` läuft, und das Lockfile wich in zwei Formen
von dem von `cargo run` ab. Das ist korrigiert, und die Matrix gehört jetzt zu den Tests. Zwei
Tests, die während der Arbeit an 0.1.20 je einmal unter der Last anderer scheiterten, hängen nicht
mehr vom Zeitverlauf ab. 0.1.21 wird auf Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) entwickelt
und getestet, auf 0.1.20 aufbauend.

### Crates, die voneinander abhängen

- **Eine lokale Bibliothek, die nur für ein anderes Ziel genannt ist, hält das Projekt nicht mehr
  auf.** Eine Bibliothek unter `[target.'cfg(windows)'.dependencies]`, oder unter
  `cfg(target_os = "macos")` auf Linux, wird nicht gebaut, und `cargo run` läuft. 0.1.19 und 0.1.20
  antworteten mit 500, „no matching package named ... found“ (mit beiden wie installiert gezeigt;
  frühere Versionen liefen nicht noch einmal): Die Kopie des Projekts, auf der cargo arbeitet,
  enthielt das Manifest dieser Bibliothek nicht. Die Kopie enthält jetzt das Manifest jeder
  Pfadabhängigkeit, die die Manifeste nennen, auch einer, die nicht gebaut wird, und der
  Bibliotheken, die eine solche Bibliothek selbst nennt. Sie durchläuft vor cargo dieselben
  Prüfungen wie eine Bibliothek, die gebaut wird: Ein Pfad, der aus dem ausgelieferten Ordner
  hinausführt, und ein Manifest, das keine reguläre Datei ist, werden mit 501 abgelehnt. Einer
  Änderung ihres Manifests wird gefolgt wie der jedes anderen. Solange die Schnittstelle
  eingeschaltet ist, wird eine solche Bibliothek unter einem Namen, der mit einem Punkt beginnt,
  abgelehnt wie eine gebaute; der erste Kandidat antwortete dort mit 200, was die unabhängige
  Prüfung fand.
- **Eine Bibliothek, die in einem Manifest mit absolutem und in einem anderen mit relativem Pfad
  genannt ist, wird mit 501 und dem Grund abgelehnt.** Ohne die Schnittstelle antworteten 0.1.19 und
  0.1.20 mit 500 und cargos „package collision in the lockfile“: Der absolute Pfad führt cargo in
  den ausgelieferten Ordner und der relative in seine Kopie, und cargo hält die beiden für
  verschiedene Pakete. `cargo run` führt ein solches Projekt aus; hier muss es die Bibliothek in
  beiden Manifesten mit relativem Pfad nennen. Mit eingeschalteter Schnittstelle bleibt ein
  absoluter Pfad wie bisher abgelehnt.
- **Was nach der Matrix wie `cargo run` antwortet,** jeweils mit und ohne die Schnittstelle, bei
  einem ersten und einem zweiten Start, bei zwei Anfragen hintereinander und nach Änderungen der
  Dateien ohne Neustart: eine Bibliothek, die zwei andere teilen, mit einem `static`, eine Kette aus
  drei, eine mit `package` umbenannte Bibliothek, zwei Versionen einer Bibliothek und eines Crates,
  ein Name für zwei verschiedene Bibliotheken in zwei Crates, über mehrere Nutzer vereinigte
  Features, eine optionale Bibliothek mit ein- und ausgeschaltetem Feature, abgeschaltete
  Default-Features, ein Crate mit einem eigenen Crate, ein Typ eines Crates, der eine Bibliothek und
  die Seite kreuzt, eine dev- und eine build-Abhängigkeit einer Bibliothek, ein Zyklus über eine
  dev-Abhängigkeit, `[lints]`, die nur für ihr eigenes Paket gelten, `--cfg` aus der Umgebung und
  aus einer Konfiguration in der Seite, einer Bibliothek und einem Crate, ein verweigertes Lint, das
  für ein Crate gekappt wird, ein Profil für ein Paket und für `"*"`, Destruktoren zweier
  Bibliotheken, die in ein `static` einer dritten schreiben, ein Trait einer dritten Bibliothek,
  generisch, über `dyn` und über seine `TypeId` benutzt, ein Typ, dessen Layout sich im Blatt ändert
  und zurück, gleichnamige Module in zwei Bibliotheken, ein Crate-Name und ein Quellpfad, die vom
  Paket abweichen, eine Bibliothek im Ordner einer anderen und ein Wechsel der Version und der
  Edition des Blatts.

### Das Lockfile

- **Ein Lockfile verliert, was `cargo run` aus ihm herausnimmt.** Wenn eine Bibliothek aufhört, eine
  andere zu nutzen, schreibt `cargo run` das Lockfile ohne diese Kante und ohne das Paket, das
  niemand mehr braucht. 0.1.19 und 0.1.20 ließen ein solches Lockfile, wie es war, weil cargo es mit
  `--locked` annimmt; jede Antwort stimmte, die Datei war nicht die von `cargo run`. Jetzt wird ein
  Lockfile, das ein lokales Paket nennt, das cargos Plan nicht enthält, cargo in der Kopie
  vorgelegt, und es wird neu geschrieben, wenn cargo es dort ändert, und nur dann: Ein Lockfile mit
  einem Paket für ein anderes Ziel wird nicht angefasst, weder seine Bytes noch seine Zeit.
- **Ein Lockfile, das cargo schreibt, bevor es scheitert, wird auch hier geschrieben.** Für ein
  Projekt, das cargo ablehnt, nachdem es die Abhängigkeiten aufgelöst hat, etwa ein Paket unter zwei
  Namen, hinterlässt `cargo run` ein neues Lockfile und scheitert. 0.1.19 und 0.1.20 scheiterten wie
  cargo und schrieben keines.
- **Ein Lockfile, das sich ändern müsste und nicht geschrieben werden darf,** antwortet mit 500 und
  dem Grund, wie `cargo run` daran scheitert, auch wenn es nur ein Paket zu viel nennt.

### Tests, die auf das Falsche warteten

- **Die Tests lesen das Protokoll des Servers erst, wenn es die Zeile jeder Antwort enthält, die sie
  gelesen haben.** Ein Thread der Tests behält das Protokoll; ein Test konnte hineinsehen, bevor
  dieser Thread die Zeilen hatte, die der Server vor der Antwort schrieb. Mit diesem Thread um 5 ms
  je Zeile gebremst scheiterte die alte Form in drei von drei Läufen der Suite, und die neue bestand
  drei von drei.
- **Der Test des cargo, das ein neuerer Stand beendet, wartet auf den Aufruf, der hängt.** Er hielt
  einen kurzen Aufruf von cargo für den wartenden und zählte zwischen zwei Aufrufen noch einmal.
  Unter 400 Rechenschleifen scheiterte der alte Test in 5 von 10 Läufen neben dem neuen, der in
  keinem scheiterte; zwei absichtlich falsch gebaute Server färben den neuen Test rot.

### In 0.1.21 noch nicht unterstützt

- Ein Workspace mit Mitgliedern, Abhängigkeiten mit einem Build-Skript oder einem prozeduralen
  Makro, `links`.
- Eine lokale Bibliothek, die zugleich mit absolutem und mit relativem Pfad genannt ist, und ein
  absoluter Pfad, solange die Schnittstelle eingeschaltet ist.
- Ein Flag für den Compiler außerhalb der zehn von 0.1.20, `profile.rustflags`, `panic = "abort"`.
- Solange die Schnittstelle eingeschaltet ist, nennt eine Ablehnung wegen eines Build-Skripts kein
  Paket einer lokalen Bibliothek, wie seit 0.1.18; ohne sie nennt die Antwort das Paket, auch im
  Blatt einer Kette.

### Tests

- Die Suite hat 315 Tests, wo 0.1.20 270 hatte: 309 laufen in `quick`, und sechs werden dort
  ignoriert, nämlich der Benchmark, der Dauerlauf und die vier des Kaltstarts. 40 der neuen sind die
  Matrix, jeder neben `cargo run` eines Zwillings seines Projekts; drei weitere halten das Lockfile
  fest, das unberührt bleibt, das, das nicht geschrieben werden darf, und die Prüfungen einer
  Bibliothek, die nicht gebaut wird. Auf der ruhigen Maschine braucht `quick` für sie etwa 23
  Sekunden länger. Ein weiterer Test hält fest, dass das Build-Skript einer Bibliothek, die nicht
  gebaut wird, nirgends läuft.
- Neun Mutationen, jede gebaut und gegen ihre Tests gelaufen
  (`research/2026-12-17-0.1.21/mutations.txt`): Acht färbten ihre Tests rot. Die neunte, cargo auch
  bei einem Crate aus einer Registry zu fragen, das der Plan nicht enthält, ändert keine Antwort und
  keine Datei, nur die Zeit eines Starts, und wird durch die Messung gezeigt.

### Gemessen

Gemessen gegen 0.1.20, wie es von crates.io installiert wird, mit beiden Programmen im Wechsel, auf
einem AMD Ryzen 9 3950X, während ein Prozess eines anderen Nutzers einen Prozessor belegte; die
Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Ein Projekt aus mehreren Crates startet und antwortet wie mit 0.1.20.** Eine Seite mit fünf
  lokalen Bibliotheken in einer Kette, Mediane aus 20 Runden: ein Start 310.19 ms neben 310.08 ms,
  eine unveränderte Anfrage 0.61 ms neben 0.61 ms. Die erste Anfrage nach einer Änderung im Blatt
  hatte in drei Durchgängen einen Median von 41.88 bis 45.29 ms neben 42.03 bis 45.05 ms.
- **Ein Lockfile, das ein Crate für ein anderes Ziel nennt, kostet nichts mehr:** ein Start 316.98
  ms neben 317.98 ms. Eine frühere Form der Korrektur brauchte dort 344.11 ms neben 317.11 ms.
- **Das Projekt des ersten Crates, je drei Läufe:** ein späterer Start 117.75 bis 127.34 ms neben
  115.45 bis 124.78 ms, die erste Anfrage nach einer Änderung von `Cargo.toml` 115.17 bis 115.94 ms
  neben 114.77 bis 115.42 ms. Der erste Start mit einem Cache-Ordner und einem Cargo-Home, die
  nichts vom Projekt enthalten: 372.03 ms neben 384.66 ms, Mediane aus 10 Starts.
- **Seiten antworten wie in 0.1.20:** eine unveränderte Anfrage 0.172 bis 0.193 ms neben 0.162 bis
  0.189 ms, die erste Anfrage nach einer Änderung einer Seite von 196 Zeilen 36.72 bis 37.00 ms
  neben 36.14 bis 40.52 ms. Eine Anfrage, die das Schrittlimit beendet, brauchte etwa ein Prozent
  länger, 525.09 bis 529.08 ms neben 519.88 bis 522.57 ms; noch einmal mit vier Programmen im
  Wechsel gemessen, ist ein Build von 0.1.20 im Checkout so langsam wie 0.1.21, und nur das
  Programm, das `cargo install` baut, ist schneller: dieselbe Quelle, ein anderes Programm. Welche
  Eigenschaft dieses Builds es ist, wurde nicht bestimmt.
- **Das Programm ist 0.5 Prozent größer:** 2,407,392 Bytes neben 2,395,616 des Builds von 0.1.20.
- **Auf einem Mac gilt dasselbe,** gemessen vom Agenten „Rusterpret Debugger“ auf einem Apple M5 Max
  im Akkubetrieb, 20 Paare im Wechsel auf `0b3970f`: ein Start der Seite mit fünf lokalen
  Bibliotheken bis zur ersten Antwort 1068.28 ms neben 1068.33 ms mit 0.1.20, die erste Anfrage nach
  einer Änderung im Blatt 20.21 ms neben 20.71 ms.

### Überprüfung von 0.1.21

`testctl.py full` lief auf `8f303d8` durch, auf einer isolierten Kopie, mit dem Referenz-Client.
Ausgeführt, alle siebzehn Bereiche: Format und Lint des Programms, des Fuzz-Pakets und des Gasts,
die 309 Tests mit 6 ignorierten, die Seite des Playgrounds, die Prüfung mit dem TypeScript-SDK
1.32.2, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen wie bisher zwei
ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797527510 über 20.000 Runden, 181 s Fuzzing
für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart mit 4 Tests in 538 s und
das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, die nichts zu
prüfen haben. Unvollständig: nichts. Kein Zeitplan ist eingerichtet. Der Kaltstart lief außerdem
allein auf `a7db76f`, `7545975`, `1af4d44`, `52dc7f1`, `bbd8b4e` und `8f303d8` durch, vor jedem
Push, der den Weg zu cargo berührte. Die Befehle der README liefen auf dem Release-Build von
`8f303d8`.

Nach diesem Lauf änderten sich nur Dokumente; `quick` lief auf dem Endstand mit 309 Tests durch.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte den Kandidaten `32dc70b` neben
`cargo run`: 20 Formen einer Bibliothek, die nicht gebaut wird, darunter eine mit Build-Skript,
`links`, einem prozeduralen Makro, `[patch]`, `[replace]`, einer Workspace-Tabelle, `[lints]` und
einem Manifest von 17 MiB, 24 Varianten eines Lockfiles, ein Lockfile als Link, harter Link oder
Ordner, und ein Manifest, das sich ändert, während es gelesen wird, mit 25 Anfragen je Weg. Er fand
keinen falschen Wert ohne ein Wort, kein natives Programm und nichts, das außerhalb geschrieben
wurde. Er fand, dass eine Bibliothek für ein anderes Ziel unter einem Namen mit Punkt hinter der
Schnittstelle nicht abgelehnt wurde, was korrigiert ist, und fünf Mutationen, die kein Test rot
färbte. Eine davon ist seitdem rot (ein Eintrag eines Lockfiles, der sich nicht lesen lässt). Vier
hält kein Test fest: Der Plan wird nach Name und Version gefragt, wo cargo den Fall selbst ablehnt;
der Wortlaut eines Fehlschlags, nachdem cargo ein Lockfile geschrieben hat; das Lesen des Manifests
einer nicht gebauten Bibliothek über die gebundene Datei, eine zweite Mauer, die nur in einem
Wettlauf zählt; und ein Fehlschlag von cargo, der das Lockfile lässt, wie es war. Ein Lockfile der
Version 1 hat die Prüfung nicht geprüft. Die zwei Korrekturen danach, beide zum Namen mit Punkt, hat
dieser Agent nicht noch einmal geprüft; die erste hat der Koordinator gelesen.

Auf einem Mac mit Apple Silicon ließ der Agent „Rusterpret Debugger“ den Stand `0b3970f` ohne
benanntes Ziel laufen: Von seinen 312 Tests bestanden 259, keiner scheiterte, 3 wurden ignoriert und
50 nach den Regeln der Prüfmaschine ausgelassen (`research/2026-12-17-0.1.21/mac-0b3970f/`). Ein
Projekt mit einer Bibliothek für Windows und eines mit einer für Linux antworteten in je drei
Zuständen des Lockfiles wie `cargo run`, mit cargos Lockfile Byte für Byte, und der Fall der Matrix
mit einer Bibliothek für macOS antwortete mit dieser Bibliothek, mit und ohne die Schnittstelle.
Diesem Stand fehlten durch einen unten beschriebenen Fehler drei Tests der Matrix, und die Änderung
danach, der Name mit Punkt, der abgelehnt wird, bevor sein Manifest gelesen wird, ist auf keinem Mac
gelaufen; der Tag auch nicht.

Nachtrag nach der Veröffentlichung, am 2026-12-17: Die Prüfung eines Namens mit Punkt wanderte nach
dem Urteil der unabhängigen Prüfung und nach dem Lauf auf dem Mac vor das Lesen des Manifests, am
Tag hatte diese Zeilen also niemand außer dem Entwickler gelesen. Der Prüfer hat danach den Tag
`c7f0f75` selbst geprüft und nichts gefunden (`research/2026-12-17-0.1.21-review/delta-v0.1.21.txt`
auf dem Zweig `review-0.1.21`, `80940a0`): 15 Formen einer Bibliothek unter einem Namen, der mit
einem Punkt beginnt, jeweils ohne und mit `--api`, neben `cargo run`; die Mutation, die die Prüfung
aus `Crates::traced` nimmt, macht einen Test rot; eine benannte Pipe als `.w/Cargo.toml` wird in 42
ms mit 501 beantwortet; und ein Ordner `.w`, der fehlt, und einer, der da ist, geben dieselbe 501.
Code, der nach dem Urteil entsteht, bekommt von nun an vor dem Tag eine Delta-Runde
(`CONTRIBUTING.md`, Release-Verfahren).

Nachtrag nach der Veröffentlichung, am 2026-12-17: Der Agent „Rusterpret Debugger“ hat die
veröffentlichte Version auf dem Mac geprüft (macOS 27.3, Apple M5 Max;
`research/2026-12-17-0.1.21/mac-v0.1.21/`). Das Paket von crates.io, mit `--locked` installiert,
nennt den Commit des Tags, `c7f0f75`. Eine Seite wurde unter einem Serverprozess geändert und
antwortete davor und danach mit 200. Die Suite des Tags, ohne benanntes Ziel gelaufen: Von 315 Tests
bestanden 262, keiner scheiterte, 3 wurden ignoriert und 50 ausgelassen, dieselben 50 wie auf
`0b3970f`; die drei Tests, die jenem Stand fehlten, bestanden. Eine nur für Windows genannte
Bibliothek antwortete wie `cargo run`, mit demselben Lockfile Byte für Byte. Eine Bibliothek unter
`.w`, nur für Windows genannt und gebaut, antwortete ohne die Schnittstelle wie `cargo run` und mit
`--api` mit 501 und dem Grund des Namens mit Punkt. Damit sind die Änderung nach `0b3970f` und der
Tag auf einem Mac gelaufen.

### Veröffentlichung von 0.1.21

Veröffentlicht am 2026-12-17: der Commit `c7f0f75` mit dem Tag `v0.1.21` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.21 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, auf Linux (`research/2026-12-17-0.1.21/publication/`):

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.21 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war bereits auf der Maschine. Der ganze Lauf dauerte 14.9 Sekunden, der Build 14.1 Sekunden, bei einer Last von 4.2 zu Beginn. Der erste Start des installierten Befehls brauchte 15.0 Sekunden, bis die Adresse ausgegeben war, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48` nach der Änderung von `6 * 7` zu `6 * 8`. Der installierte Befehl hat 2,407,208 Bytes, 184 weniger als der Build im Checkout. Dem wurde nicht nachgegangen.
- Das Neue dieser Version, mit dem installierten Befehl, auf dafür angelegten Projekten, jeweils neben `cargo run` in einem Zwilling. Ein Projekt mit einer Bibliothek, die nur unter `[target.'cfg(windows)'.dependencies]` genannt ist, und ohne Lockfile antwortete 200 mit `1`, wie `cargo run` es ausgab, und sein Lockfile war Byte für Byte das, das `cargo run` schrieb, mit dem Paket für Windows darin; ein zweiter Start ließ diese Datei, wie sie war, dieselbe Datei mit derselben Zeit. Mit der Bibliothek unter `.w` antwortete das Projekt ohne die Schnittstelle mit 200 und mit `--api` mit 501. Ein Projekt, in dem eine Bibliothek eine andere nutzt, antwortete `11`; als die Bibliothek aufhörte, sie zu nutzen, antwortete derselbe Server `1`, und das Lockfile nannte das Paket nicht mehr und war Byte für Byte das von cargo. Eine Bibliothek, die in der Seite mit absolutem und in einer Bibliothek mit relativem Pfad genannt ist, antwortete 501, wo `cargo run` `1` ausgab. Nach dem Ende der Server war kein Prozess von cargo übrig.
- Ein Update: dieselbe Zeile, ausgeführt für die Kopie eines Verzeichnisses, in das `rusterpret` 0.1.20 von crates.io installiert worden war, ersetzte es in 14.2 Sekunden durch 0.1.21, der Build 13.6 Sekunden. Der erste Start danach bereitete die Standardbibliothek neu vor und gab seine Adresse nach 15.2 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.20 blieb im Cache-Ordner neben dem neuen stehen, mit 101 MB und 101 MB. Der dabei installierte Befehl hat 2,407,208 Bytes, so viele wie der in ein leeres Verzeichnis installierte.
- Auf einer Maschine ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.21. 36.8 Sekunden insgesamt, 14.0 Sekunden für den Build. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 18.4 Sekunden brauchte, und `hello.rs` antwortete `42`, dann `48`. Der dort installierte Befehl hat 2,411,528 Bytes, 4,320 mehr als der in ein leeres Verzeichnis installierte; auch dem wurde nicht nachgegangen.
- Ein frischer Klon des Repositorys, auf `c7f0f75` mit dem Tag `v0.1.21`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` lief im ersten Durchgang durch, mit 309 bestandenen und 6 ignorierten Tests, in 131.1 Sekunden. Er lief einmal.
- Die README, die crates.io für 0.1.21 darstellt, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal. Die MCP Registry führt 0.1.16: 0.1.17 bis 0.1.21 sind dort nicht eingetragen.
- Ergänzt am 2026-12-19: Seit dem 2026-12-19, 05:04 UTC, führt die MCP Registry `io.github.LEVOGNE/rusterpret` 0.1.21 als neueste Version, aktiv, mit den drei Argumenten `mcp`, dem Ordner und `--port`. Der Koordinator trug sie mit `mcp-publisher` 1.8.33 aus der `server.json` des Tags `v0.1.21` ein, angemeldet mit einem Gerätecode, den der Besitzer bestätigte. 0.1.16 bleibt dort als ältere Version; 0.1.17 bis 0.1.20 wurden nie eingetragen.

Außer cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine nichts außerhalb der Verzeichnisse dieser Prüfung verändert.

### Fehler in 0.1.21 und was sie gelehrt haben

- **Der Preis einer Korrektur wäre fast als ihr Preis aufgeschrieben worden.** Die erste Form der
  Korrektur des Lockfiles fragte cargo ein weiteres Mal für jedes Lockfile, das ein Paket nennt, das
  der Plan nicht enthält, auch ein Crate für ein anderes Ziel, wie es viele Projekte haben. Ein
  Start auf einem solchen Projekt brauchte 344.11 ms neben 317.11 ms mit 0.1.20. Es zeigte sich nur,
  weil die Messung neben dem üblichen ein zweites Projekt hatte. Seitdem wird cargo nur bei einem
  lokalen Paket gefragt.
- **Es wurde eine Prüfung geschrieben, die kein Test zeigen konnte.** Die zweite Form sah jede Kante
  des Lockfiles an. Zwei Mutationen davon blieben grün, auch gegen zwei Tests, die für sie
  geschrieben wurden: cargo lehnt ein solches Lockfile mit `--locked` selbst ab, und der Weg eines
  Lockfiles, das nicht passt, übernimmt. Die Prüfung kam wieder heraus. Ein neuer Zweig wird
  mutiert, bevor er bleibt.
- **Eine Messung begann auf einem Programm, das sich mit der alten Nummer nannte.** Die
  Versionsdateien sollten mit den Dokumenten wechseln, nach der Messung. Ein Durchgang wurde
  verworfen und einer nach Minuten abgebrochen. Die Versionsdateien wechseln, bevor etwas gemessen
  wird.
- **In einem Arbeitsbaum wurde ein Test ergänzt, während dort ein Lauf des Kaltstarts arbeitete.**
  Der Lauf nutzte das Programm, das er geladen hatte, und `src/` änderte sich nicht, er zählt also
  für den Push, vor dem er stand, und für nichts weiter; der Kaltstart lief in `full` noch einmal.
  Auch ein Vergleich eines alten und eines neuen Tests unter Last wurde einmal verworfen: Der
  Arbeitsbaum des alten Tests bereitete während der Runden seine Standardbibliothek vor und lief,
  als die Last schon vorbei war.
- **Seit 0.1.19 hätten drei Tests auf einem Mac bestanden, ohne ihren Prozessteil zu prüfen.** Sie
  suchen die Prozesse, die ein Server hinterlässt, über `/proc`, fanden keine, wo es kein `/proc`
  gibt, und hielten das für „keiner übrig“. Kein veröffentlichter Lauf auf einem Mac zählte sie als
  bestanden, weil der prüfende Agent sie aus einem anderen Grund ausgelassen hatte; ein Entwickler,
  der sie auf einem Mac fährt, hätte Grün ohne Nachweis gesehen. Gefunden von diesem Agenten, als er
  seine Ausschlüsse gegen die Tests las. Jetzt scheitert eine solche Prüfung laut, wo sie nicht
  nachsehen kann, und ein Teil eines Tests, der auf einer Plattform nicht läuft, sagt das.
- **Eine Bearbeitung der Tests schnitt drei Tests heraus, und ein voller Lauf bestand ohne sie.**
  Der Test der Prüfungen wurde zwischen zwei Namen in der Datei ersetzt, und drei Tests der Matrix
  standen dazwischen. `full` bestand mit 306 Tests, wo 309 erwartet waren, und der Lauf auf einem
  Mac fuhr diesen Stand. Es zeigte sich, als die Zahl des Berichts gegen die erwartete gelesen
  wurde. Die drei sind wieder da, und die Namen der Tests jedes früheren Stands wurden neben die des
  endgültigen gelegt: Keiner fehlt. Eine erwartete Zahl wird vor dem Lauf aufgeschrieben, nicht von
  ihm abgelesen.

## 0.1.20 (2026-12-17)

0.1.20 nimmt die Einstellungen einer Seite und jeder lokalen Bibliothek aus den Aufrufen des
Compilers, die cargo selbst macht. Rusterpret steht in jedem solchen Aufruf als `RUSTC_WRAPPER`,
zeichnet auf, was cargo den Einheiten des Projekts gibt, und die Analyse übersetzt die Seite und die
Bibliotheken mit genau dem. Damit enden drei Ablehnungen von 0.1.18 dort, wo ein Test das Ergebnis
von `cargo run` zeigt: Flags für den Compiler, `[lints]` und die Umgebung, die cargo einem Paket
gibt. Was nicht gezeigt ist, bleibt mit seinem Namen abgelehnt. Der Entwurf wurde für 0.1.18
geschrieben und mit dem Plan des Besitzers vom 2026-12-15 hierher verschoben. 0.1.20 wird unter
Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) entwickelt und getestet, auf der Grundlage von
0.1.19.

### cargos Aufrufe des Compilers gehen durch Rusterpret

- **Was der Wrapper tut.** Für jeden Aufruf des Compilers startet cargo Rusterpret, das die
  Argumente liest, bevor der Compiler läuft. Ein Aufruf für eine Einheit des Projekts, das Paket der
  Seite oder eine lokale Bibliothek, wird mit seinen Argumenten und seiner Umgebung aufgezeichnet
  und bekommt dann eine leere Quelle, sodass cargo die Metadaten erhält, auf die es wartet, und
  keinen Code des Projekts übersetzt; der Analyseprozess übersetzt die Seite und die Bibliotheken
  aus der Aufzeichnung. Ein Aufruf für eine Crate von crates.io lässt den Compiler laufen wie
  bisher, nur für Metadaten.
- **Was der Wrapper ablehnt, bevor der Compiler startet:** jede Einstellung außerhalb zweier Listen,
  ein prozedurales Makro, einen Aufruf, der mehr als Metadaten erzeugt (ein Programm, ein
  Build-Skript, alles, was gelinkt wird), und einen Aufruf mit anderem als genau einer Quelldatei.
  Die erste Liste enthält, was die Analyse übernimmt: die Edition, den Namen und den Typ der Crate,
  `--cfg`, `--check-cfg`, die Lint-Stufen, `--cap-lints`, `--extern`, `-L`, `-O` und `-C` mit
  `overflow-checks`, `debug-assertions`, `panic` und `opt-level`. Die zweite enthält, was auf die
  Analyse keine Wirkung hat, darunter die Einstellungen, die cargo selbst mitgibt, etwa `-C
  debuginfo`, `-C metadata`, `-C incremental` und `-C codegen-units`. Beide Listen stehen in
  `CONTRIBUTING.md`.
- **Rusterprets eigene zwei Einstellungen** für den Compiler, `-Zalways-encode-mir` und seine
  vorbereitete Standardbibliothek, werden im Wrapper an die Aufrufe für das Ziel angehängt. Bis
  0.1.19 gingen sie über `CARGO_ENCODED_RUSTFLAGS`, das an die Stelle jedes Flags des Projekts trat.
- **Eine Bibliothek mit absolutem Pfad,** die seit 0.1.18 läuft, solange die Schnittstelle aus ist,
  erkennt der Wrapper an ihrem echten Ordner.

### Flags für den Compiler

- **Zehn Flags werden so übernommen, wie `cargo run` sie übernimmt:** `--cfg`, `--check-cfg`, `-A`,
  `-W`, `-D`, `-F`, `--force-warn`, `--cap-lints`, `-C overflow-checks` und `-C debug-assertions`.
  Sie werden aus `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` und
  `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` in der Umgebung des Servers genommen und aus `build.rustflags`,
  `target.<triple>.rustflags` und `target.<cfg>.rustflags` in einer Konfiguration von cargo. Die
  Tests vergleichen die Seite und eine lokale Bibliothek für jede Quelle mit `cargo run`, und jedes
  Flag mit und ohne es. Eine Änderung der Flags in einer Konfiguration wird bei der nächsten Anfrage
  gesehen, ohne Neustart.
- **Jedes andere Flag bleibt mit 501 abgelehnt,** mit seiner Quelle und seinem Namen, bevor cargo
  einen Compiler damit startet: darunter `-C target-cpu`, `-C link-arg`, `-C linker`, `-C panic`,
  `-C opt-level`, `-C codegen-units`, jedes `-Z`, `--emit` und `-g`. Sie betreffen nativen Code oder
  Programme, und kein Test zeigt ihre Wirkung im Interpreter. `build.target` für eine andere
  Maschine und `profile.rustflags` bleiben abgelehnt wie bisher. Bereitet Rusterpret für ein anderes
  Ziel als diese Maschine vor, wird auch jedes Flag eines Ziels abgelehnt, weil `cargo run` diese
  Flags nach dieser Maschine wählt; `testctl.py full` fand eine Seite, die 200 mit `1` antwortete,
  wo `cargo run` `110` ausgibt.
- **Solange die Schnittstelle für Programme an ist, bleiben Flags in der Umgebung des Servers
  abgelehnt.** cargo läuft dort ohne die Umgebung des Servers, ein solches Flag würde also nicht
  angewendet. Ein Test fand das während der Entwicklung: Die Seite antwortete 200 mit `1`, wo `cargo
  run` `110` ausgibt. Flags in einer Konfiguration von cargo werden auch dort übernommen.

### `[lints]`

Die Stufen von `[lints]` in der `Cargo.toml` des Projekts und einer lokalen Bibliothek gelten so,
wie `cargo run` sie anwendet: cargo gibt sie der Einheit des Pakets, und die Analyse nimmt sie aus
dem aufgezeichneten Aufruf. Die Tests vergleichen fünf Formen der Tabelle, darunter eine Stufe mit
Priorität und eine Tabelle für clippy, in beiden Manifesten, mit und ohne Schnittstelle. `[lints]`
eines Workspace bleibt mit dem Workspace selbst abgelehnt.

### Die Umgebung, die cargo einem Paket gibt

- **`env!` und `option_env!` antworten wie nativ** für die Variablen, die cargo für ein Paket setzt,
  etwa `CARGO_PKG_NAME`, `CARGO_PKG_VERSION` und `CARGO_PRIMARY_PACKAGE`, in einer Seite und in
  einer lokalen Bibliothek, mit und ohne Schnittstelle. Bis 0.1.19 wurde eine solche Frage mit 501
  beantwortet.
- **`CARGO_MANIFEST_DIR` ist der bediente Ordner,** nicht die Kopie, an der cargo arbeitet.
- **Ein Name aus `[env]` einer Konfiguration von cargo** erreicht den Code ohne Schnittstelle, wie
  nativ. Solange die Schnittstelle an ist, lehnt eine Konfiguration von cargo, die `[env]` setzt,
  das Projekt mit 501 ab, gleich wonach die Seite fragt, und die Antwort nennt keinen Namen, keinen
  Wert und keine Datei. Von 0.1.17 bis 0.1.19 fehlte der Name dort, und die Seite antwortete 200 mit
  `None`, wo `cargo run` den Wert gibt: ein falscher Wert ohne ein Wort, den der Test von 0.1.19 als
  beabsichtigt festhielt.
- **Hinter der Schnittstelle wird ein Projekt in einer leeren Umgebung übersetzt und ausgeführt,**
  und der Maßstab ist dort `cargo run` in einer leeren Umgebung, nicht in der des Servers. Eine
  Seite oder eine Bibliothek, die mit `env!` oder `option_env!` nach einer anderen Variable der
  Umgebung des Servers fragt, etwa `HOME`, oder nach einem Namen wie `CARGO_FEATURE_<NAME>`,
  `CARGO_CFG_<NAME>` oder `CARGO_BIN_NAME`, den cargo dieser Einheit nicht setzt, findet nichts, ob
  der Server die Variable hat oder nicht. Eine 501 an einer solchen Frage würde einem Programm, das
  Seiten schreibt, verraten, welche Namen der Betreiber gesetzt hat, auch Namen von Zugangsdaten.
  Ein Test fragt zwei Server, einen mit den Namen und einen ohne sie, und bekommt dieselben Bytes.
- **Eine Bibliothek, die nach einer Variable fragt, die ihr Paket anders setzt als das der Seite,**
  bekommt den Wert, den cargo ihr gibt; sie wird in einem eigenen Prozess übersetzt.
- **Mit 501 und dem Namen abgelehnt:** eine Frage nach einer Variable, die cargo und die Toolchain
  für den Bau selbst setzen, nämlich `PATH`, `LD_LIBRARY_PATH`, die beiden von `DYLD`,
  `CARGO_MAKEFLAGS`, `MAKEFLAGS`, `MFLAGS` und `CARGO_TARGET_DIR`.

### Sicherheit

- **Ein Flag der Umgebung erreicht keinen Compiler, bevor es abgelehnt ist.** Seit dem Wrapper
  bleibt `RUSTFLAGS` in der Umgebung von cargo, wo 0.1.19 es herausnahm. Ein Test setzt in jeder der
  vier Variablen ein Flag, das der Compiler nicht kennt, und bekommt die Ablehnung mit dem Namen der
  Variable; ohne die Ablehnung startet `cargo metadata` den Compiler mit dem Flag, und der Test
  scheitert. Ein Flag, das die erste Prüfung durchließe, träfe noch auf den Wrapper, der es ablehnt,
  bevor der Compiler startet.
- **Die Standardbibliothek wird vorbereitet wie in 0.1.19:** Ihr cargo läuft mit geleerter Umgebung
  und geleerten Wrappern, und der Fall `environment` des Bereichs `cold-start` setzt jetzt auch
  `RUSTFLAGS`.
- **Jede Prüfung vor cargo steht, wo sie stand:** was an der Stelle einer Datei von cargo steht,
  `include`, `paths`, `[patch]`, `[replace]`, die Größe, der Wächter und die Frist.

### Korrekturen

- **Ein Workspace über dem Cache, dessen Mitglieder cargo nicht laden kann,** wird mit der Meldung
  des Cache-Falls und dem Rat abgelehnt, `RUSTERPRET_CACHE` zu setzen. 0.1.19 nannte ein Mitglied
  außerhalb des bedienten Ordners, das das Projekt nicht hat. Gefunden von der unabhängigen Prüfung
  von 0.1.19.
- **`cargo test` braucht auf einem Mac kein `RUSTERPRET_TARGET`.** Drei Tests nahmen die native
  Seite von Linux, wenn kein Ziel genannt war; sie nehmen das Ziel jetzt vom Host, wie der Server,
  und der Test der Größengrenze liest den Speicher nur unter Linux aus `/proc`.

- **Hinter der Schnittstelle wird eine Variable, die cargo für den Compiler setzt, abgelehnt, wenn
  eine Seite danach fragt.** Im ersten Kandidaten antwortete `option_env!("CARGO")` dort 200 mit
  `None`, wo `cargo run` den Pfad von cargo gibt. Die Antwort ist jetzt 501 mit dem Namen. Gefunden
  von der unabhängigen Prüfung.
- **Hinter der Schnittstelle lehnt eine Einstellung von cargo in der Umgebung des Servers das
  Projekt ab. 0.1.15 bis 0.1.19 sind betroffen.** cargo läuft dort ohne die Umgebung des Servers,
  `CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false` fiel also ohne ein Wort weg: Das veröffentlichte 0.1.19
  antwortet 200 mit `true`, wo `cargo run` `false` ausgibt. Jede gesetzte Variable, auch eine leere,
  deren Name mit `CARGO_` beginnt, bekommt jetzt 501, außer den Namen, die cargo selbst setzt, und
  `CARGO_HOME`; dazu `RUSTFLAGS` und `RUSTC_BOOTSTRAP`. Die Antwort nennt die Art und nicht den
  Namen, den der Server in seine eigene Ausgabe schreibt. Ohne die Schnittstelle erreichen diese
  Variablen cargo wie bisher. Gefunden von der unabhängigen Prüfung.
- **Von einer zweimal gegebenen Einstellung des Compilers gilt die letzte,** wie bei `cargo run`,
  seit der Prüfung mit einem Test; und `-C overflow_checks` mit Unterstrich wird so genommen, wie
  der Compiler es nimmt.

### In 0.1.20 noch nicht unterstützt

- Ein Flag für den Compiler außerhalb der zehn, aus jeder Quelle, und jedes Flag in der Umgebung des
  Servers, solange die Schnittstelle an ist.
- `profile.rustflags`, `[lints]` eines Workspace, `panic = "abort"` und ein `build.target` für eine
  andere Maschine.
- Abhängigkeiten mit einem Build-Skript oder einem prozeduralen Makro und ein Workspace mit
  Mitgliedern.
- `--cfg` wird der Seite, den Bibliotheken und den Crates von crates.io gegeben, wie nativ; ein
  Name, den die Standardbibliothek liest, würde nativ nur mit einer dafür gebauten
  Standardbibliothek wirken, und dem wurde nicht nachgegangen.
- Eine Frage mit `env!` oder `option_env!` nach dem Pfad der Bibliotheken (`LD_LIBRARY_PATH`, unter
  macOS `DYLD_FALLBACK_LIBRARY_PATH`) oder nach `CARGO_MAKEFLAGS` antwortet auch ohne die
  Schnittstelle mit 501, wo `cargo run` einen Wert gibt: Dieser Wert nennt cargos Ordner des echten
  Projekts, und Rusterpret bereitet in einer Kopie vor, ein 200 trüge also ohne ein Wort einen
  anderen Pfad.
- Solange die Schnittstelle eingeschaltet ist, erreicht eine Variable der Umgebung des Servers keine
  Seite und keine Bibliothek: `option_env!` gibt `None`, wo `cargo run` in dieser Umgebung den Wert
  gibt. Der Unterschied ist beabsichtigt: Die Antwort darf nicht davon abhängen, was der Betreiber
  gesetzt hat.

### Tests

- Die Suite hat 270 Tests, wo 0.1.19 259 hatte: 264 laufen in `quick`, und sechs werden dort
  ignoriert, nämlich der Benchmark, der Dauerlauf und die vier des Kaltstarts. Die Ablehnungen von
  Flags und von `[lints]` wurden zu Vergleichen mit `cargo run`, die Fragen nach der Umgebung
  antworten wie nativ, und neue Tests halten die Ablehnungen hinter der Schnittstelle, die Wrapper
  von rustc, cargos Cache und die leere Umgebung fest.
- Siebzehn Mutationen, jede gebaut und gegen ihren Test gelaufen
  (`research/2026-12-17-0.1.20/mutations.txt`): Vierzehn auf dem fertigen Code färbten ihre Tests
  rot, drei weitere wurden rot gesehen, bevor die Korrektur kam, die ihr Commit trägt.

### Gemessen

0.1.20 gegen 0.1.19, wie es von crates.io installiert wird, im Wechsel; die Tabellen stehen in
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Ein Projekt mit einer `Cargo.toml` bereitet seine Abhängigkeiten in etwa einem Drittel der Zeit
  vor.** Ein späterer Start braucht 115 bis 118 ms neben 310 bis 315 ms mit 0.1.19, der erste Start
  358 bis 375 ms neben 473 bis 513 ms und die erste Anfrage nach einer Änderung von `Cargo.toml` 113
  bis 114 ms neben 298 bis 299 ms, beide Programme im Wechsel. Der Weg dahin: Der erste Kandidat von
  0.1.20 war rund 190 ms langsamer als 0.1.19, weil jeder Aufruf des Compilers, den cargo macht,
  zuerst Rusterpret startet, 16,3 ms statt 9,3 ms für `rustc -vV`, und cargo für eine Vorbereitung
  rund 27 solche Aufrufe machte. Es machte sie, weil Rusterpret seit 0.1.15
  `RUSTC_WORKSPACE_WRAPPER` auf einen leeren Wert setzte, was cargos Zwischenspeicher der Auskünfte
  des Compilers abschaltet, unbeabsichtigt. 0.1.20 leert die Variable nur dort, wo eine
  Konfiguration oder die Umgebung einen solchen Wrapper nennt, und in keinem Fall läuft ein Wrapper.
- **Seiten haben sich nicht geändert,** über das hinaus, was die Läufe eines Programms voneinander
  abweichen: eine unveränderte Anfrage 0,155 bis 0,207 ms neben 0,168 bis 0,204 ms mit 0.1.19, die
  erste Anfrage nach der Änderung einer Seite von 196 Zeilen 36,6 bis 40,0 ms neben 36,4 bis 37,5
  ms. In einem Projekt braucht eine unveränderte Anfrage 0,41 bis 0,50 ms neben 0,42 bis 0,44 ms und
  die erste Anfrage nach einer Änderung der Seite 6,8 bis 7,2 ms neben 7,3 bis 7,3 ms.
- **Der erste Start nach dem Update bereitet die Standardbibliothek neu vor,** wie nach jedem
  Update: 15,11 s neben 14,83 s für 0.1.19, je ein Start.
- **Das Programm ist 4,5 Prozent größer:** 2.395.616 Bytes neben 2.291.880.
- **Auf einem Mac gilt dasselbe,** gemessen vom Agenten „Rusterpret Debugger“ auf einem Apple M5 Max
  im Akkubetrieb, Mediane aus 20 Läufen im Wechsel: ein späterer Start 153 ms neben 453 ms mit
  0.1.19, die erste Anfrage nach einer Änderung von `Cargo.toml` 114 ms neben 295 ms. Der erste
  Kandidat war dort 360 bis 370 ms langsamer als 0.1.19.

### Überprüfung von 0.1.20

`testctl.py full` lief auf `d66810a` durch, auf einer isolierten Kopie, mit dem Referenz-Client.
Ausgeführt, alle siebzehn Bereiche: Format und Lint des Programms, des Fuzz-Pakets und des Gasts,
die 264 Tests mit 6 ignorierten, die Seite des Playgrounds, die Prüfung mit dem TypeScript-SDK
1.32.2, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen wie bisher zwei
ausgelassen werden, der tiefe Zufallslauf mit dem Seed 1797499484 über 20.000 Runden, 181 s Fuzzing
für jedes der vier Ziele, in jedem im Budget nichts gefunden, der Kaltstart mit 4 Tests in 552 s und
das Paket. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, die nichts zu
prüfen haben. Unvollständig: nichts. Kein Zeitplan ist eingerichtet. Drei frühere Läufe liegen
daneben in `research/2026-12-17-0.1.20/full/`: Der auf `41f3794` scheiterte in den Tests mit der
Standardbibliothek von macOS, mit dem oben beschriebenen Fehler der Flags eines Ziels, der auf
`4ba1b91` lief durch, und der auf `cf2e7b1` bestand sechzehn Bereiche und scheiterte im Kaltstart,
im Test des Limits, den die Fehler unten beschreiben; das Programm ist in `cf2e7b1` und `d66810a`
dasselbe, nur Tests und Dokumente unterscheiden sich. Auf dem Weg scheiterte `quick` zweimal mit je
einem Test, einmal am unten beschriebenen Lesen des Protokolls und einmal unter dem Bau eines
anderen Agenten, und lief auf der ruhigen Maschine durch. Die Befehle der README liefen auf dem
Release-Build von `d66810a`.

Ein Agent des Teams, der den Code nicht geschrieben hat, prüfte den Kandidaten `ac2c7d2` gegen
`cargo run` derselben Projekte, mit 114 Vergleichen, zehn Aufrufen des Wrappers von Hand und drei
Mutationen. Er fand die zwei falschen Werte ohne ein Wort hinter der Schnittstelle, die
„Korrekturen“ beschreibt, und eine Mutation, die kein Test rot färbte. Nach den Korrekturen prüfte
er `a379021`, dessen Code der veröffentlichte ist: 171 Vergleiche in 11 Proben, jede mit einem
ersten und einem zweiten Start des Servers, der zweite mit gefülltem Cache von cargo. Beide Funde
sind geschlossen, der Name einer abgelehnten Variable steht in keiner Antwort, Kopfzeile, Operation
der Schnittstelle oder Beschreibung für MCP, kein Wrapper von rustc lief in acht Fällen, und vier
Mutationen wurden rot. Sein Punkt zu den Variablen der Umgebung des Servers führte zur Regel der
leeren Umgebung und ihrem Test. Die Prüfung hat nicht geprüft: einen Workspace-Wrapper aus einer
Konfiguration in `CARGO_HOME` und den kalten und den warmen Start getrennt, die die Tests dieser
Version festhalten, ein fremdes Ziel, macOS und die Messung. Wettläufe, einen fehlenden Mitschnitt
des Wrappers und `--cfg` auf der Standardbibliothek hat sie gelesen und nicht laufen lassen. Eine
verfälschte `.rustc_info.json` änderte in ihren vier Fällen keine Antwort; die Wirkung zeigt nur der
eine Lauf der Entwicklung, von 0 auf 100.

Auf einem Mac mit Apple Silicon ließ der Agent „Rusterpret Debugger“ die Tests auf `a379021` ohne
benanntes Ziel laufen: 231 bestanden, keiner gescheitert, 4 ignoriert und 34 nach den Regeln der
Prüfmaschine ausgelassen, keiner davon wegen einer Eigenschaft von macOS
(`research/2026-12-17-0.1.20/mac-a379021/`). Der nach diesem Stand ergänzte Test und die zwei
geänderten sind auf keinem Mac gelaufen.

### Veröffentlichung von 0.1.20

Veröffentlicht am 2026-12-17: der Commit `b128700` mit dem Tag `v0.1.20` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.20 auf crates.io. Alles wurde von der Linux-Maschine aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, auf Linux (`research/2026-12-17-0.1.20/publication/`):

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.20 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war bereits auf der Maschine. Der ganze Lauf dauerte 15.9 Sekunden, der Build 13.9 Sekunden, bei einer Last von 2.8 zu Beginn. Der erste Start des installierten Befehls brauchte 15.4 Sekunden, bis die Adresse ausgegeben war, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48` nach der Änderung von `6 * 7` zu `6 * 8`. Der installierte Befehl hat 2,395,712 Bytes, 96 mehr als der Build im Checkout. Dem wurde nicht nachgegangen.
- Das Neue dieser Version, mit dem installierten Befehl, auf Kopien des Projekts mit einer lokalen Bibliothek aus dem frischen Klon unten, jeweils neben `cargo run` desselben Projekts. Eine Seite, die `cfg!(fast)` abfragt, antwortete ohne Flag 200 mit `1` und mit `RUSTFLAGS=--cfg fast` in der Umgebung des Servers sowie mit `build.rustflags` in `.cargo/config.toml` mit `101`; `cargo run` gab `1` und `101` aus. Mit `-C target-cpu=native` in dieser Datei antwortete derselbe Server 501 mit der Quelle und dem Flag, und wieder `1`, nachdem die Datei entfernt war. Mit `[lints.rust] unused_variables = "deny"` in `Cargo.toml` ging eine Seite mit einer unbenutzten Variable auf demselben Server von 200 auf 500 mit der Diagnose, und `cargo run` übersetzte sie nicht. Eine Seite mit `env!("CARGO_PKG_NAME")`, `env!("CARGO_PKG_VERSION")` und `option_env!("HOME")` antwortete `local-page 0.1.0 true 1`, wie `cargo run` es ausgab, und mit `--api` `local-page 0.1.0 false 1`, das ist die leere Umgebung. Mit `--api` antworteten `RUSTFLAGS` und `CARGO_BUILD_JOBS=2` in der Umgebung des Servers jeweils mit 501, und die Antwort nannte die Variable nicht. Drei Starts auf dem Projekt brauchten 0.25, 0.18 und 0.16 Sekunden, bis die Adresse ausgegeben war. Nach dem Ende der Server war kein Prozess von cargo übrig.
- Ein Update: dieselbe Zeile, ausgeführt für die Kopie eines Verzeichnisses, in das `rusterpret` 0.1.19 von crates.io installiert worden war, ersetzte es in 14.5 Sekunden durch 0.1.20, der Build 13.4 Sekunden. Der erste Start danach bereitete die Standardbibliothek neu vor und gab seine Adresse nach 15.0 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.19 blieb im Cache-Ordner neben dem neuen stehen, mit 101 MB und 101 MB. Der dabei installierte Befehl hat 2,395,712 Bytes, so viele wie der in ein leeres Verzeichnis installierte.
- Auf einer Maschine ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.20. 34.9 Sekunden insgesamt, 13.8 Sekunden für den Build. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 16.3 Sekunden brauchte, und `hello.rs` antwortete `42`, dann `48`. Der dort installierte Befehl hat 2,399,912 Bytes, 4,200 mehr als der in ein leeres Verzeichnis installierte; auch dem wurde nicht nachgegangen.
- Ein frischer Klon des Repositorys, auf `b128700` mit dem Tag `v0.1.20`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` lief im ersten Durchgang durch, mit 264 bestandenen und 6 ignorierten Tests, in 115.8 Sekunden. Er lief einmal.
- Die README, die crates.io für 0.1.20 darstellt, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal. Die MCP Registry führt 0.1.16: 0.1.17 bis 0.1.20 sind dort nicht eingetragen.

Außer cargos eigenem Speicher heruntergeladener Crates wurde auf der Maschine nichts außerhalb der Verzeichnisse dieser Prüfung verändert.

### Fehler in 0.1.20 und was sie gelehrt haben

- **Drei Phasen der Messung liefen unter der Last anderer.** Der Durchgang erreichte in den Phasen
  `playground`, `crates` und `install` seine Schwelle nicht und maß trotzdem. Nichts davon wird
  verwendet; sie wurden drei Stunden später auf einer ruhigen Maschine wiederholt, und der Vergleich
  des Projekts lief mit beiden Programmen im Wechsel.
- **Ein Satz im Changelog von 0.1.19 nennt die beiden Programme in der falschen Reihenfolge.** Unter
  „Gemessen“ gibt er eine unveränderte Anfrage mit 0,162 bis 0,174 ms gegen 0,145 bis 0,172 ms an
  und die Änderung einer Seite von 196 Zeilen mit 36,7 bis 39,3 ms gegen 36,4 bis 39,0 ms, in einem
  Satz, der sich als 0.1.19 gegen 0.1.18 liest; die ersten Werte sind die von 0.1.18. Die Tabellen
  der Benchmarks stimmen, und die Aussage, dass sich Seiten nicht geändert haben, gilt. Gefunden,
  als derselbe Bericht für 0.1.20 gelesen wurde. Der Satz ist an Ort und Stelle berichtigt, in allen
  sechs Sprachen; sonst hat sich in jenem Abschnitt nichts geändert.
- **Fünf Versionen lang lief cargo ohne seinen Zwischenspeicher.** Seit 0.1.15 wurde
  `RUSTC_WORKSPACE_WRAPPER` auf einen leeren Wert gesetzt, um einen Wrapper einer Konfiguration zu
  überstimmen, und niemand maß, was das kostete. Es zeigte sich, als der Wrapper von 0.1.20 jeden
  Start des Compilers teurer machte und eine Prüfung auf einem Mac den Start fast doppelt so langsam
  fand. Seitdem wird eine Einstellung, die etwas überstimmt, nur dort gesetzt, wo es etwas zu
  überstimmen gibt, und eine langsamere Zahl wird auf ihre Ursache zurückgeführt, bevor sie als
  Preis aufgeschrieben wird.
- **Ein Test des Limits hielt eine langsame Maschine für einen Fehler.**
  `cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again` gibt cargo
  40 s und verlangte 200 von der ersten Anfrage, nachdem die Pipe entfernt war. Im Lauf von `full`
  auf `cf2e7b1` lief diese Vorbereitung, 16 s auf einer ruhigen Maschine, unter der Last anderer
  länger als 40 s und wurde beendet, wie das Limit es sagt, und der Bereich `cold-start` scheiterte.
  Unter 64 Rechenschleifen scheiterte der alte Test dreimal von dreimal mit derselben Meldung, und
  der neue bestand dreimal von dreimal: Er fragt bis zu viermal, und jede Anfrage muss die
  Vorbereitung neu beginnen. Ein Server, der den ersten Fehlschlag behält, färbt ihn rot
  (`research/2026-12-17-0.1.20/cold-start-limit-under-load.txt`). Ein Zeitfenster in einem Test wird
  an dem gemessen, was der Server antworten darf, nicht an einem ruhigen Lauf.
- **Ein Test zählte Zeilen des Serverprotokolls, bevor sie angekommen waren.**
  `every_change_of_what_stands_in_the_place_of_a_configuration_of_cargo_is_a_new_state` scheiterte
  einmal in `quick`: Die Antwort war da, und der Thread des Tests, der das Protokoll liest, hatte
  die Zeilen noch nicht behalten, die der Server vor der Antwort schrieb
  (`research/2026-12-17-0.1.20/log-read-before-it-arrived.txt`). Unter Last kam der Fehler in 17
  Läufen nicht wieder, die Ursache ist also aus dem Code und aus dieser einen Ausgabe gelesen.
  Dieser Test und der Test des Limits warten jetzt auf die Zeile ihrer eigenen Anfrage, bevor sie
  zählen. Andere Tests, die das Protokoll direkt nach einer Antwort lesen, wurden nicht
  durchgegangen.
- **Eine Zeile der README behielt die Zahlen einer früheren Version.** Die Tabelle „Was tatsächlich
  ausgeführt wurde“ nannte für den ersten Start mit leerem Cache 14.4 bis 14.6 s in der Messung und
  14.1 s im Lauf der Tabelle, auch in der README von 0.1.19, deren Lauf 17.2 s brauchte. Für 0.1.20
  ergab die Messung 14.6 bis 15.0 s und der Lauf der Tabelle 15.1 s, während daneben ein Lauf von
  `full` arbeitete. Gefunden, als die Zahlen der Tabelle Zeile für Zeile gegen die Ausgabe ihres
  Laufs gelesen wurden.

## 0.1.19 (2026-12-17)

In 0.1.19 geht es um die Dateien, die cargo für ein Projekt liest: das Lockfile, die Konfigurationen
von cargo und die Quellen, die eine Konfiguration nennt. Die Regel ist die von 0.1.18: Ein
unterstützter Fall gibt das Ergebnis von `cargo run`, und ein nicht unterstützter gibt 501 mit
seinem Grund. Die Befunde stammen aus der unabhängigen Prüfung von 0.1.18 und aus den Prüfungen des
Agenten „Rusterpret Debugger“ auf einem Mac am 2026-12-16. 0.1.19 wird unter Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) entwickelt und getestet, auf Grundlage von 0.1.18.

### `Cargo.lock` wird geschrieben, wie `cargo run` es schreibt

Bis 0.1.18 antwortete ein Projekt, dessen `Cargo.lock` nicht zu `Cargo.toml` passte, mit 500, bis
jemand cargo von Hand ausführte, etwa nachdem sich die Version einer lokalen Bibliothek geändert
hatte, und ein Projekt ohne Lockfile antwortete ebenfalls mit 500. `cargo run` schreibt die Datei in
beiden Fällen. 0.1.19 tut dasselbe.

- **Wie:** cargo löst offline in Rusterprets privater Kopie der Manifeste auf, nach jeder
  Ablehnung, die vor cargo kommt. Geschrieben wird nur ein Ergebnis, das abweicht, über eine
  temporäre Datei im bedienten Ordner und ein Umbenennen.
- **Dieselbe Datei:** In einem Zwilling des Projekts schreibt `cargo run --offline` das Lockfile,
  das der Test Byte für Byte vergleicht, für ein Projekt ohne Abhängigkeiten, mit einer lokalen
  Bibliothek, mit einer Bibliothek, deren Quelltext an einem eigenen Ort liegt, und mit einem Crate
  aus einer Verzeichnisquelle.
- **Derselbe Server antwortet,** ohne Neustart. Ein Lockfile, das passt, wird nicht angefasst.
- **Es wird gesagt:** Das Protokoll nennt, dass Rusterpret die Datei geschrieben hat, und
  `describe` führt sie unter `dependencies.written`.
- **Ohne das Netz.** Braucht das Lockfile ein Paket, das nicht im cargo-Home liegt, bleibt die
  Antwort die laute, mit `cargo generate-lockfile` als Ausweg, und es entsteht keine Datei.
- **Nie im Playground,** wo für eine Sitzung kein cargo läuft.
- **Nicht vor einer Ablehnung, die cargo im Ordner hält.** Alles, was cargo davon abhält, außerhalb
  des bedienten Ordners zu lesen oder zu schreiben oder ein Programm zu starten, wird zuerst
  geprüft: die Art und die Größe der Dateien, Flags, `paths`, `include`, ein Weg aus dem Ordner und
  ein Workspace in einem Ordner darüber, für den cargo das Lockfile dort schriebe und Rusterpret
  keines schreibt.
- **Es bleibt, wenn das Projekt danach abgelehnt wird.** Ein Projekt, das Rusterpret noch nicht
  ausführen kann, mit einem Build-Skript oder `[lints]`, antwortet mit 501, und das Lockfile wird
  trotzdem geschrieben: `cargo run` schreibt es in genau diesem Projekt, bevor es baut. `describe`
  nennt es zusammen mit der Ablehnung.
- **Nicht durch einen Link und nicht gegen die Rechte der Datei.** Ein `Cargo.lock`, das ein Link
  ist, antwortet mit 501, wenn es geschrieben werden müsste, wo cargo durch den Link schreibt. Eines
  ohne Schreibrecht oder eines, das sich nicht lesen lässt, antwortet mit 500, so wie `cargo run`
  dort scheitert, und wird nicht ersetzt. Ob es geschrieben werden darf, wird so versucht, wie cargo
  es versucht, durch Öffnen zum Schreiben, und nicht aus seinem Modus gelesen; ein Lockfile eines
  anderen Eigentümers lief nicht.
- **Keine Sperre des Pakets.** cargo hält eine Sperre, während es schreibt. Rusterpret vergleicht
  die Datei vor dem Umbenennen noch einmal und schreibt nichts, wenn sie sich geändert hat; ein
  Editor, der zwischen dem Vergleich und dem Umbenennen speichert, verliert seine Änderung.
- **Ein Schutz hat keinen Test:** Lässt cargo das Lockfile unverändert, nachdem es dieses als
  veraltet gemeldet hat, wird nichts geschrieben. Dieser Zustand ließ sich nicht herstellen.

### Eine eigene Frist für cargo

`--analysis-limit` beendet das Warten einer Anfrage und nicht cargo, deshalb blieb ein hängendes
cargo bis zum Ende des Servers. `--cargo-limit <seconds>` beendet einen Aufruf von cargo, nach
600 s, wenn nichts anderes gesetzt ist. Die wartenden Anfragen erhalten 503 mit dem Grund, das Ergebnis
wird nicht behalten, und die nächste Anfrage bereitet die Abhängigkeiten erneut vor. Die Aufrufe von
cargo, die die Standardbibliothek vorbereiten, stehen unter derselben Frist.

### Was an der Stelle einer Datei von cargo steht

- **Jede Art ist ein eigener Zustand.** Fehlend, eine Datei, ein Ordner, eine Sonderdatei, größer
  als 16 MiB, nicht lesbar, ein Link, der ins Leere führt: Einem Wechsel von einer zur anderen folgt
  derselbe Server. 0.1.18 hielt einen Ordner für eine fehlende Datei, deshalb antwortete ein Ordner
  an der Stelle von `.cargo/config.toml` mit 500 und nach seinem Entfernen weiter mit 500 (gefunden
  vom Debugger auf einem Mac).
- **Woran cargo nativ scheitert, das ist 500 mit cargos Grund,** so wie `cargo run` der Seite
  scheitert: ein Ordner an der Stelle einer Konfiguration oder von `Cargo.lock`, ein Syntaxfehler,
  eine Datei, die sich nicht lesen lässt.
- **Eine Datei über 16 MiB wird mit 501 abgelehnt** und nicht gelesen. Mit einer Konfiguration von
  400 MiB brauchte der Server von 0.1.18 etwa 1.258 MB und 1,2 bis 1,4 s für jede Anfrage; 0.1.19
  braucht etwa 31 MB und unter 1 ms (Release-Builds, je drei Läufe,
  `research/2026-12-16-0.1.19/large.txt`; die Last der Maschine durch andere stieg während der
  Läufe, wovon der Speicher nicht abhängt).

### Neue Ablehnungen

- **`include` in einer Konfiguration von cargo antwortet mit 501.** Nativ nimmt cargo die Dateien,
  die es nennt. Rusterpret lehnt es vorerst ab, weil cargo diese Dateien läse, bevor Rusterpret sie
  angesehen hat: Eine benannte Pipe dort hielt cargo fest. `include` anzunehmen ist offene Arbeit.
- **Eine Verzeichnisquelle mit etwas, das keine Datei ist, antwortet mit 501:** Das Manifest und
  die Liste der Prüfsummen jedes Pakets einer Verzeichnisquelle, die die Konfiguration nennt,
  werden angesehen, bevor cargo sie liest.

### Sicherheit und Korrektheit: die Standardbibliothek und die eigene Konfiguration von cargo

Rusterpret bereitet die Standardbibliothek einmal je Version vor, mit cargo, im Ordner seines
Caches. cargo liest jede `.cargo/config.toml` in einem Ordner über dem, in dem es läuft, und liegt
der Cache an seinem üblichen Ort, ist das auch `~/.cargo/config.toml`. Bis 0.1.18 hatte das vier
Wirkungen, gezeigt mit dem veröffentlichten 0.1.18 (`research/2026-12-16-0.1.19/cold-0.1.18-*.txt`):

- Ein dort genannter `rustc-wrapper` lief, 40-mal im Lauf, und ein Linker des Hosts 5-mal.
- Ein `[profile.release]` dort baute eine andere Standardbibliothek, die im Cache blieb. Eine
  Seite, die mit einer solchen Bibliothek anders antwortet, wurde in 19 Fällen gesucht und nicht
  gefunden.
- `paths` auf einen Ordner, der fehlt, ein `include` einer fehlenden Datei oder ein Ordner an der
  Stelle der Datei beendeten den Server, bevor er lauschte.
- Eine `Cargo.toml` in einem Ordner über dem Cache, die das Hilfsprojekt der Vorbereitung als
  Mitglied ihres Workspace nennt, entschied, wie die Bibliothek gebaut wurde: Mit einer
  Überschreibung eines Pakets in ihrem Release-Profil antwortete die Seite mit 200 und einer
  anderen Bibliothek, und cargo schrieb ein `Cargo.lock` in diesen Ordner. Gefunden von der
  unabhängigen Prüfung von 0.1.19 und gezeigt mit dem veröffentlichten 0.1.18.

Eine Konfiguration des Projekts selbst hatte keine Wirkung, und bei eingeschalteter Schnittstelle
für Programme kann ein Programm keine schreiben: `write` und `move` von `.cargo/config.toml` werden
verweigert, und eine Seite, die `.cargo` erreicht, wird angehalten. Ohne die Schnittstelle schreibt
eine Seite mit den Rechten des Entwicklers, und liegt der Cache unter dem bedienten Ordner, konnte
sie eine Konfiguration darüber hinterlassen.

Seit 0.1.19:

- **Dieselbe Bibliothek, was auch immer die Konfiguration und die Umgebung sagen.** cargo läuft mit
  einer geleerten Umgebung, die `PATH`, `HOME`, `TMPDIR`, `SDKROOT` und `DEVELOPER_DIR` behält. Die
  Wrapper werden geleert, der Linker des Hosts und zehn Werte des Release-Profils werden mit dem
  Aufruf gesetzt, und die Quelle hat einen eigenen Namen, den keine Konfiguration nennen darf. Der
  Test bereitet die Bibliothek mit jeder solchen Einstellung vor und vergleicht jede Datei mit der
  Bibliothek eines Laufs ohne Konfiguration. Kein Programm einer Konfiguration läuft.
- **Nichts über dem Cache gilt als Workspace.** Das Hilfsprojekt der Vorbereitung ist ein
  eigener Workspace, cargo sucht also nicht weiter nach oben und schreibt dort kein Lockfile. Der
  Test vergleicht die Bibliothek und die Liste der Dateien über dem Cache vorher und nachher. Die
  private Kopie eines Projekts ist genauso geschützt: Nennt ein Workspace über dem Cache sie als
  Mitglied, antwortet das Projekt mit 501, und cargo schreibt nichts.
- **Was sich nicht überstimmen lässt, lehnt die Vorbereitung ab,** mit der Datei oder dem
  Schlüssel und dem Ausweg: `[env]`, `paths`, `[patch]`, `include`, ein Linker in einer Tabelle
  `target.'cfg(..)'`, eine Überschreibung eines Pakets im Profil, eine Tabelle, die Rusterpret
  nicht kennt, eine Datei, die keine reguläre Datei oder größer als 16 MiB ist, ein Ordner, ein
  Syntaxfehler. Die Antwort ist 501. Bevor etwas gebaut wird, wird cargos Plan gelesen, und ein
  Paket der Standardbibliothek, das von einem anderen Ort als den Quellen der Toolchain käme, lehnt
  die Vorbereitung ebenfalls ab; die Pfade werden zuerst aufgelöst, weil cargo ein `..` in ihnen
  behält.
- **Der Server lauscht trotzdem.** Jede Seite antwortet mit dem Grund, und sobald die
  Konfiguration repariert ist, bereitet die nächste Anfrage die Bibliothek vor, ohne Neustart. Der
  Playground endet bei seinem Start mit dem Grund und einem Exit-Code ungleich 0.
- **Die Bibliothek wird für 0.1.19 neu gebaut,** wie für jede Version: Der Ordner des Caches
  trägt die Version, eine Bibliothek von 0.1.18 wird also nicht übernommen.
- **Gegenüber 0.1.18 unterscheiden sich die Aufrufe des Compilers in zwei Zusätzen,**
  `-C linker=cc` und `-C codegen-units=16`, in allen 31 Units (`units.txt` dort).

### In 0.1.19 noch nicht unterstützt

- `include` in einer Konfiguration von cargo und ein Linker in einer Tabelle `target.'cfg(..)'`
  über dem Ordner des Caches.
- Andere Quellen als eine Verzeichnisquelle, zu denen eine Konfiguration cargo führt, werden nicht
  angesehen; die Frist für cargo beendet ein cargo, das dort hängt.
- Die Konfiguration in Rusterprets eigenem cargo-Home unter dem Cache-Ordner wird nicht angesehen,
  bevor cargo läuft: Wer dort schreiben kann, kann auch die vorbereitete Bibliothek ersetzen. Und
  cargo liest die Konfiguration dreimal, während die Standardbibliothek vorbereitet wird, für die
  Einstellungen, den Plan und den Bau; eine Änderung dazwischen wird nicht bemerkt.
- Was 0.1.18 aufgeführt hat, bleibt: Flags für den Compiler, `[lints]`, `[patch]` und `[replace]`,
  ein Workspace mit Mitgliedern, eine Bibliothek, die über einen Link erreicht wird.

### Tests

- 14 neue Tests in `quick` und vier im neuen Bereich `cold-start` von `full`, der die
  Standardbibliothek 29-mal mit einem eigenen leeren Cache vorbereitet (etwa 9 Minuten).
- Mutationen, jede gebaut und gegen ihre Tests ausgeführt (`research/2026-12-16-0.1.19/`): 9 von 10
  für das Lockfile, die Frist, `include`, die Größe und die Verzeichnisquelle wurden rot, die
  zehnte ist der oben genannte Schutz ohne Test; die Mutation, die einen Ordner für eine fehlende
  Datei hält, machte ihre beiden Tests rot; 7 von 7 für die Standardbibliothek wurden rot.

### Gemessen

0.1.19 gegen 0.1.18, wie es von crates.io installiert wird, im Wechsel, auf dem Commit `266200d` aus
einem eigenen Worktree, die Phase `install` auf `64273bf` und die Phase `crates` noch einmal auf
`e40c674`, dessen Code der endgültige ist; die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Seiten haben sich nicht verändert,** über das hinaus, worin sich die Läufe eines Programms
  unterscheiden: eine unveränderte Anfrage 0,145 bis 0,172 ms gegen 0,162 bis 0,174 ms, die erste
  Anfrage nach einer Änderung einer Seite von 196 Zeilen 36,4 bis 39,0 ms gegen 36,7 bis 39,3 ms.
  Das Formular für einen schon abgelegten Vorgang liegt in allen drei Läufen 0,02 ms niedriger.
- **Ein Projekt mit einer `Cargo.toml` braucht so lange wie in 0.1.18:** ein späterer Start 296 bis
  309 ms, die erste Anfrage nach einer Änderung von `Cargo.toml` 297 bis 298 ms, eine unveränderte
  Anfrage 0,39 bis 0,49 ms.
- **Der erste Start nach dem Update bereitet die Standardbibliothek neu vor,** wie nach jedem
  Update: 15,34 s und 15,18 s mit leerem Cache, neben 15,09 s und 14,94 s für 0.1.18, je ein Start.
  In der frischen Installation dauerte er in drei Läufen 14,7 bis 15,1 s. Dass die Aufrufe des
  Compilers jetzt `-C linker=cc` und `-C codegen-units=16` tragen, zeigt sich in keiner Zeile der
  Seiten.
- **Eine Konfiguration von cargo mit 400 MiB** steht oben im Teil über die Dateien von cargo.

### Überprüfung von 0.1.19

Auf einem Mac liefen einzelne Fälle von Hand, auf den genannten Commits, mit macOS 27.3 auf arm64;
die Tests von 0.1.19 liefen dort nicht als Ganzes.

- Auf `46f26fe`: Ein Ordner an der Stelle von `.cargo/config.toml` und von `.cargo/config`, im
  bedienten Ordner und im Ordner darüber, antwortet mit 500, dem Pfad und `Is a directory` und,
  sobald er entfernt ist, mit 200 und dem nativen Wert aus demselben Prozess.
- Auf `1f03ad5`: Mit leerem Cache und einer Konfiguration über dem Cache antworten ein Wrapper und
  ein Linker mit 200, und ihr Marker wird nicht geschrieben, `overflow-checks` antwortet mit 200,
  `[env]` und `paths` antworten mit 501 und dem Schlüssel, und ein Ordner antwortet mit 501 und
  danach mit 200 aus demselben Prozess.
- Auf `64273bf`, dem Code des ersten Kandidaten: Der erste Start mit leerem Cache antwortet mit 200,
  mit und ohne `SDKROOT` und `DEVELOPER_DIR`, `cc` findet die Werkzeuge also in der geleerten
  Umgebung; ein Wrapper in der Konfiguration und in der Umgebung des Servers hinterlässt keinen
  Marker; `[env]`, `paths`, eine Tabelle `source.rusterpret-std` und ein Ordner antworten mit 501
  und danach mit 200. Ein fehlendes Lockfile wird geschrieben, wie cargo es schreibt, eines ohne
  Schreibrecht antwortet mit 500, so wie cargo scheitert, ein Link wird abgelehnt und Link und Ziel
  bleiben unverändert, und ein Mitglied eines Workspace darüber bekommt keines. Von den Fällen des
  Bereichs `cold-start` bestanden 17 und der mit dem Cache unter dem bedienten Ordner. Dort nicht
  gelaufen: die Fälle mit einer fremden Quelle und ihrem Build-Skript, der Link, der ins Leere
  führt, die benannte Pipe und die Frist für ein cargo, das hängt.
- Ebenfalls auf `64273bf`: Ein Link ins Leere als `~/.cargo/config.toml` antwortet mit leerem und
  mit gefülltem Cache mit 200, wie nativ; `paths` und eine Tabelle `source.rusterpret-std` antworten
  mit 501 und danach mit 200; sechs Server, die mit SIGTERM beendet werden, hinterlassen nichts. Der
  Wächter lief dort unter dem `/bin/sh` von macOS, Bash 3.2.57, mit einem Ersatz für cargo: Mit
  `--cargo-limit 2` ist die Antwort 503 mit dem Grund nach 2,013 s, während eine statische Seite mit
  200 antwortet, nach SIGTERM und SIGKILL des Servers sind beide Prozessgruppen nach etwa 40 ms
  leer, und ein Exit-Code von 42 mit 3.145.728 Bytes Standardausgabe und 4.194.304 Bytes
  Standardfehler geht unverändert hindurch. Auf macOS nicht gelaufen: eine Quelle, die woandershin
  geführt wird, mit einem Marker in ihrem Build-Skript, eine Pipe, die blockiert, und SIGKILL mit
  einem echten cargo, das hängt; unter Linux zeigen der Bereich `cold-start` und die Tests des
  Wächters sie.

Die unabhängige Prüfung des Kandidaten `f4f4e5c` durch einen anderen Thread des Entwicklers, der den
Code nicht geschrieben hat (`research/2026-12-16-0.1.19-review-2/`): Ihre Proben hielten für eine
Quelle der Standardbibliothek in vier Schreibweisen, für die Umgebung des Servers und `[alias]`, die
nichts ändern, und für jeden Fall des Lockfiles, jeweils neben `cargo run`. Sie fand einen Fehler:
Eine `Cargo.toml` über dem Cache-Ordner, die das Hilfsprojekt als Mitglied ihres Workspace nimmt,
ergab eine andere Standardbibliothek und schrieb ein `Cargo.lock` neben sich, auch in 0.1.18. Und
sie zeigte, dass sich die Prüfung von cargos Plan allein mit einem Pfad durch die Quellen der
Toolchain umgehen ließ, dass das Schreibrecht eines Lockfiles aus seinem Modus gelesen wurde statt
durch Öffnen, und dass die zwei Fristen nicht beschrieben waren. `e40c674` berichtigt die vier, wie
oben beschrieben. Die Gegenprobe mit dem veröffentlichten 0.1.18 zeigt dort denselben Fehler: eine
andere Bibliothek und ein `Cargo.lock`, das in den Ordner über dem Cache geschrieben wird
(`research/2026-12-16-0.1.19/workspace-0.1.18.txt`). In ihrer zweiten Runde, auf `21dcc50` mit dem
Code von `e40c674`, liefen elf Proben: Die zehn der ersten Runde bestanden unverändert, ein
Workspace über dem Cache in vier Formen lässt dieselbe Bibliothek und kein `Cargo.lock` darüber, und
ein Projekt, dessen Seite überläuft, antwortet unter einem Workspace über dem Cache mit eigenem
Profil mit 501, wo ein 200 mit falschem Wert der Fehler gewesen wäre. Ohne die Ablehnung der Quelle
lehnte die Prüfung des Plans allein den schlichten Pfad und den Pfad mit `..` mit 501 ab, und kein
Build-Skript lief. Ihr Urteil war, zu veröffentlichen. Nur gelesen, nicht gefahren: ein Lockfile
eines anderen Eigentümers, die zwei Momente zwischen einer Prüfung und dem Aufruf von cargo, der ihr
folgt, und ein Lockfile, das cargo unverändert lässt. Eine Meldung bleibt als offene Arbeit: Ein
Workspace über dem Cache, dessen Mitglieder cargo nicht laden kann, wird mit 501 wegen eines
Mitglieds außerhalb des bedienten Ordners abgelehnt, wo der Rat hingehört, den Cache zu verlegen;
nativ läuft das Projekt dort.

Die eigenen Prüfungen des Entwicklers unter Linux, mit ihrer Ausgabe in
`research/2026-12-16-0.1.19/`: Mutationen des Codes, jede gebaut und gegen ihre Tests ausgeführt,
von denen 9 von 10, 1 von 1, 7 von 7, 7 von 9 und, für die Korrekturen nach der Prüfung, 4 von 4
einen Test rot machten. Zwei, die grün blieben, sind Schutzmaßnahmen ohne eigenen Test: ein
Lockfile, das cargo unverändert lässt, und ein Lockfile, das sich nicht lesen lässt und für ein
fehlendes gehalten wird, was die Prüfung der Rechte abfängt. Das Lesen von cargos Plan, die dritte,
die grün blieb, hat seit der Prüfung einen Test: Ohne die Ablehnung der Quelle lehnt der Plan allein
den fremden Ordner weiterhin ab, und wenn zusätzlich seine Pfade nicht aufgelöst werden, wird der
Kaltstart rot. Eine weitere beendete den Lauf, der sie maß, und zählt nicht. Ein Flag für den
Compiler in der Umgebung des Servers lässt die Standardbibliothek, wie sie ist, und lehnt ein
Projekt mit 501 ab, wie seit 0.1.18, während eine einzelne Datei mit 200 antwortet; der Fall
`environment` von `cold-start` und der Test der Flags halten das fest.

`testctl.py full` bestand auf `21dcc50`, auf einer isolierten Kopie, mit dem Referenzclient.
Ausgeführt, alle siebzehn Bereiche: Formatierung und Lint des Programms, des Fuzz-Pakets und des
Gasts, die 253 Tests mit 6 ignorierten (der Benchmark, der Dauerlauf und die vier des Kaltstarts),
die Seite des Playgrounds, die Prüfung mit dem TypeScript-SDK 1.32.2, die Tests mit der
Standardbibliothek von `aarch64-apple-darwin`, von denen zwei wie bisher ausgelassen sind, der
vertiefte Zufallslauf mit dem Seed 1797464046 über 20.000 Runden, 181 s Fuzzing für jedes der vier
Ziele, in jedem im Budget nichts gefunden, der Kaltstart mit 4 Tests in 541 s und das Paket.
Übernommen aus einem früheren Lauf: nichts. Übersprungen: Miri und Loom, die nichts zu prüfen haben.
Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet. Nach diesem Commit haben sich nur
Dokumente geändert. Die Befehle des README liefen auf dem Release-Build von `e40c674`.

### Veröffentlichung von 0.1.19

Veröffentlicht am 2026-12-17: der Commit `d3e9f2f` mit dem Tag `v0.1.19` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und die Crate `rusterpret` 0.1.19 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-16-0.1.19/publication/`):

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.19 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 14.1 Sekunden, der Build 13.2 Sekunden, bei einer Last von 2.0 zu seinem Beginn. Der erste Start des installierten Befehls dauerte 15.1 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48` nach der Änderung von `6 * 7` zu `6 * 8`. Der installierte Befehl hat 2,291,880 Bytes, 40 weniger als der Build im Checkout. Dem wurde nicht nachgegangen.
- Was in dieser Version neu ist, mit dem installierten Befehl, an einer Kopie des Projekts der ersten Crate aus dem frischen Klon unten, mit `strsim` aus einer Verzeichnisquelle: Die Seite antwortete 200 mit `1`. Nach dem Entfernen von `Cargo.lock` antwortete sie 200 mit `1`, und das Lockfile war wieder da, Byte für Byte das ursprüngliche. Mit der Version des Pakets auf 0.2.0 in `Cargo.toml` antwortete sie 200 mit `1`, und das Lockfile war gleich dem, das `cargo run --offline` in einem Zwilling des Projekts schrieb; das Log nannte beide Schreibvorgänge mit ihrem Grund. Mit `include` in `.cargo/config.toml` antwortete sie 501 mit dem Namen, mit einem Ordner an der Stelle dieser Datei 500, so wie cargo daran scheitert, und nach jeder Rücknahme wieder 200 mit `1`, ohne Neustart. Nach dem Ende des Servers war kein Prozess von cargo übrig. `--cargo-limit` lief nicht mit dem installierten Befehl.
- Ein Update: Dieselbe Zeile, für die Kopie eines Verzeichnisses ausgeführt, in das `rusterpret` 0.1.18 von crates.io installiert worden war, ersetzte es in 13.6 Sekunden durch 0.1.19, der Build 13.1 Sekunden. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 14.9 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.18 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der dabei installierte Befehl hat 2,291,880 Bytes, so viele wie der in ein leeres Verzeichnis installierte.
- Auf einem Rechner ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.19. 35.7 Sekunden insgesamt, 13.3 Sekunden für den Build. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 14.3 Sekunden dauerte, und `hello.rs` antwortete `42`, dann `48`. Der dort installierte Befehl hat 2,295,968 Bytes, 4,088 mehr als der in ein leeres Verzeichnis installierte; auch dem wurde nicht nachgegangen.
- Ein frischer Klon des Repositorys, auf `d3e9f2f` mit dem Tag `v0.1.19`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 253 bestandenen und 6 ignorierten, in 114.3 Sekunden. Es lief einmal.
- Die README, die crates.io für 0.1.19 darstellt, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal. Die MCP Registry führt 0.1.16: 0.1.17, 0.1.18 und 0.1.19 sind dort nicht eingetragen.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf dem Rechner nichts außerhalb der Verzeichnisse dieser Prüfung verändert.

### Fehler in 0.1.19 und was sie gelehrt haben

- **Ein Commit, der jeden ersten Start ablehnte, wurde gepusht.** Die Prüfung von cargos Plan las
  die Kennung eines Pakets, und cargo nennt die mitgelieferten Pakete der Toolchain mit der Kennung
  von crates.io. `quick` bestand, weil sein Cache warm ist und es die Standardbibliothek nie
  vorbereitet; der Bereich `cold-start` zeigte es Minuten später. Seitdem läuft bei einer Änderung
  dieser Vorbereitung `cold-start` vor dem Push, und der Testplan nennt es als Auslöser.
- **Eine Commit-Nachricht nannte einen grünen Lauf, der rot war.** Der Lauf von `quick` vor dem
  Commit hatte einen Fehlschlag, durch einen Test, der das Protokoll des Servers las, bevor dessen
  letzte Zeile da war; die Nachricht trug die Zahl eines früheren Laufs. Seitdem wird die Zahl in
  einer Nachricht aus der Ausgabe des Laufs genau dieses Stands gelesen. Der Test wartet jetzt auf
  seine Zeile.
- **Ein Skript änderte das Programm und brach ab, bevor es den Test änderte.** Zweimal wiederholte
  ein Lauf von sechs Minuten einen Fehlschlag, der als berichtigt galt, weil die Ausgabe des Skripts
  weggefiltert war. Seitdem ändert ein solches Skript eine Datei oder gibt aus, was es geändert
  hat, und seine Ausgabe wird ganz gelesen.
- **Die Quellen wurden geändert, während ein Lauf sie benutzte.** Ein Lauf von `quick` kam mit
  zwanzig roten Tests zurück, die mit der Änderung nichts zu tun hatten. Seitdem wird in dem
  Ordner, aus dem ein Lauf baut, nichts geändert, bis er beendet ist.
- **Eine Mutation beendete den Lauf, der sie maß.** Ohne eigene Prozessgruppe tötet der Wächter von
  cargo die Gruppe des Servers, und unter einem Test ist das der Testlauf samt dem Skript darum.
  Das Ergebnis gilt als nicht erhalten und wird so berichtet.
- **Das Ersetzen der Versionsnummer traf einen neuen Satz.** In fünf Sprachen wurde aus dem Satz
  über den Lauf von 0.1.18 auf einem Mac einer über 0.1.19. Die Zählung jeder Version je Sprache,
  gegen die englische Datei, fand es vor dem Commit.

## 0.1.18 (2026-12-16)

0.1.18 härtet die Bibliotheken eines Projekts von 0.1.17. Ihre Regel: Ein unterstützter Fall gibt
das Ergebnis von `cargo run`, und ein nicht unterstützter gibt 501 mit seinem Grund, nie 200 mit
einem anderen Wert. Die Befunde stammen aus den Prüfungen des Agenten „Rusterpret Debugger“ am
Kandidaten von 0.1.17, unter Linux und auf einem Mac, am 2026-12-15. 0.1.18 wird unter Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) entwickelt und getestet, auf Grundlage von 0.1.17.

### Flags für den Compiler werden mit ihrem Namen abgelehnt

0.1.17 ließ die rustflags einer Konfiguration von cargo und der Umgebung ohne ein Wort weg: Mit
`rustflags = ["--cfg", "fast"]` unter `[build]` antwortete eine Seite, die `cfg!(fast)` zurückgibt,
mit 200 und `false`, wo `cargo run` `true` ausgibt. Das ist eine falsche Antwort. 0.1.18 beantwortet
ein solches Projekt mit 501 und nennt die Einstellung, bis eine spätere Version die Flags aus cargos
eigenen Aufrufen des Compilers übernimmt.

- **Was abgelehnt wird:** `build.rustflags` und `target.<triple>.rustflags` oder
  `target.<cfg>.rustflags` in einer Konfiguration von cargo, als Liste oder als ein Text;
  `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` und
  `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` in der Umgebung des Servers; und `build.target` oder
  `CARGO_BUILD_TARGET`, das ein anderes Ziel nennt als das, für das Rusterpret vorbereitet.
- **Ohne Neustart.** Wenn die Konfigurationsdatei verschwindet, antwortet die nächste Anfrage
  wieder.
- **Eine Tabelle `target.<cfg>` wird abgelehnt, ohne ihr `cfg` auszuwerten.** Sie kann ein Projekt
  ablehnen, dessen Flags auf dieser Maschine nicht gelten würden: laut, nicht falsch.
- **Ein Aufruf statt zwei.** Die Einstellungen kommen aus einem `cargo config get`, das die ganze
  Konfiguration so gibt, wie cargo sie zusammengeführt hat. Dieselbe Antwort gibt die Namen von
  `[env]` und die Tabelle `unstable`, für die 0.1.17 cargo je einmal aufrief.

### Pfad-Abhängigkeiten werden geprüft, bevor cargo etwas auflöst

Für eine Bibliothek, die über einen Link erreicht wird, der aus dem ausgelieferten Ordner
hinausführt, antwortete 0.1.17 mit 501, aber eine Spur der Systemaufrufe durch den Debugger zeigte,
dass cargo die `Cargo.toml` draußen schon geöffnet und ihre `src/lib.rs` angesehen hatte. 0.1.18
fragt cargo zuerst nur nach den Pfad-Abhängigkeiten einer privaten Kopie des Manifests
(`cargo metadata --no-deps`, das keine von ihnen öffnet), öffnet das Manifest jeder einzelnen
selbst, unterhalb des ausgelieferten Ordners und über keinen Link, legt es in die Kopie und fragt
erneut, bis kein neuer Pfad mehr erscheint. Ein Pfad, der den Ordner verlässt, oder ein Link auf
seinem Weg wird dort abgelehnt.

- **Mit einer Spur geprüft:** Mit dem Link nach draußen öffnet kein Prozess des Servers eine Datei
  unterhalb des Ordners draußen; was bleibt, ist ein `readlink` dieses Ordners, mit dem Rusterpret
  einen Link nach innen von einem nach draußen unterscheidet.
- **Eine Falle an der Stelle des Manifests:** Ein ungültiges Manifest draußen oder eine Named Pipe
  an seiner Stelle, die einen Leser festhalten würde, ändert nichts: Die Antwort ist die 501, und
  die Meldung von cargo über die Datei erscheint nicht.
- **Ein Manifest, das einen Workspace oder ein Mitglied außerhalb des ausgelieferten Ordners
  nennt,** wird mit 501 abgelehnt, wo 0.1.17 mit 500 und der Meldung von cargo über die Datei
  draußen antwortete.
- **`[patch]` und `[replace]` werden abgelehnt, bevor cargo auflöst.** Ein Paket, das sie aus
  einem Pfad nehmen, gehört nicht zu den Pfad-Abhängigkeiten, die cargo nennt, und cargo öffnete
  sein Manifest, auch außerhalb des ausgelieferten Ordners, bevor 0.1.17 es ablehnte. Jetzt wird
  eine `Cargo.toml`, die `patch` oder `replace` nennt, und eine Konfiguration von cargo, die eines
  von beiden setzt, vor diesem Lauf von cargo mit 501 beantwortet. 0.1.17 lehnte jedes solche
  Paket aus einem Ordner schon ab, daher wird kein Projekt abgelehnt, das lief.
- **An den Köpfen der Tabellen und den Schlüsseln gefunden.** Rusterpret folgt den Köpfen der
  Tabellen, den gepunkteten Schlüsseln und den Inline-Tabellen des Manifests, wobei Namen in
  Anführungszeichen und ihre Escapes aufgelöst werden, nachdem cargo die Datei angenommen hat, und
  lehnt ab, wenn ein Schlüssel auf oberster Ebene mit `patch` oder `replace` beginnt. Eine
  Abhängigkeit, die selbst `patch`, `replace` oder `lints` heißt, läuft, wie ein Test gegen
  `cargo run` zeigt. Eine Datei, deren Form es nicht folgen kann, wird abgelehnt.
- **Nicht geschlossen:** Eine `Cargo.toml` in einem Ordner über dem ausgelieferten liest cargos
  eigene Suche nach einem Workspace. Wenn sie sich nicht lesen lässt, nennt die Antwort diese Art
  des Fehlers.

### `[lints]` wird mit seinem Namen abgelehnt

Die Stufen von `[lints]` in einer `Cargo.toml` wendet Rusterpret nicht an, und 0.1.17 nannte das
als bekannte Grenze: Mit `dead_code = "deny"` und einer Funktion, die niemand aufruft, hält
`cargo run` mit dem Fehler an, und die Seite antwortete mit 200. 0.1.18 antwortet mit 501 und
nennt die Datei, wenn die `Cargo.toml` des Projekts oder einer lokalen Bibliothek, die für die
Seite kompiliert wird, `lints` nennt, auch als `lints.workspace = true`. Ohne die Tabelle
antwortet die nächste Anfrage wieder, ohne Neustart. Eine Bibliothek, die nicht kompiliert wird,
etwa eine nur für Tests, bringt keine Ablehnung. Eine Tabelle `[lints]` in einer Konfiguration von
cargo wirkt mit dem festgelegten cargo nicht: Ausprobiert gibt sie die Warnung und keinen Fehler,
daher wird sie nicht abgelehnt. Über die Schnittstelle kommt die Ablehnung als Status 501 von
`run` mit demselben Text.

### Eigene Bibliotheken

- **Eine Bibliothek nur für Tests oder nur für einen Build bleibt unberührt.** Eine lokale
  Bibliothek allein unter `[dev-dependencies]` antwortete in 0.1.17 mit 500 („no matching
  package“), und eine unter `[build-dependencies]` eines Pakets ohne Build-Skript mit 501. Keine
  von beiden wirkt auf `cargo run`, und beide Projekte antworten jetzt wie nativ. Mit einem
  Build-Skript bleibt die 501.
- **`#![feature]` in einer lokalen Bibliothek.** Eine lokale Bibliothek kann ein instabiles Merkmal
  der festgelegten nightly einschalten, wie eine Seite es kann und wie nativ; 0.1.17 antwortete
  `E0725`. Ein Test führt eine Bibliothek mit `#![feature(specialization)]` gegen `cargo run` aus.
  Eine Crate von crates.io behält `E0725`.
- **Eine Bibliothek, die ein absoluter Pfad nennt,** unterhalb des ausgelieferten Ordners läuft,
  solange die Schnittstelle für Programme ausgeschaltet ist, und eine Änderung an ihr gibt bei der
  nächsten Anfrage das neue Ergebnis. Solange die Schnittstelle eingeschaltet ist, bleibt sie mit
  501 abgelehnt.
- **Eine neue Version einer lokalen Bibliothek.** Wenn sich die Version in der `Cargo.toml` einer
  Bibliothek ändert, schreibt `cargo run` die neue `Cargo.lock` selbst, und Rusterpret, das nie
  eine Lock-Datei schreibt, antwortet mit 500. Die Antwort nennt die Art des Fehlers jetzt auch
  ohne die Schnittstelle: `Cargo.lock` passt nicht zu `Cargo.toml`, mit dem Befehl, der sie
  schreibt. Nachdem cargo sie geschrieben hat, antwortet die nächste Anfrage ohne Neustart. Die
  Lock-Datei zu schreiben, ist Aufgabe einer späteren Version.
- **`pthread` und `dl` auf einem Mac.** Die Systembibliothek von macOS enthält beide, sodass für
  ein Apple-Ziel eine Crate, die sie mit `#[link]` nennt, nicht mehr abgelehnt wird. `util` bleibt
  dort abgelehnt. Geprüft mit der Standardbibliothek von macOS, interpretiert unter Linux; der
  Debugger sah die drei Ablehnungen von 0.1.17 auf einem Mac.

### Sicherheit

- **`paths` in einer Konfiguration von cargo wird abgelehnt, bevor cargo läuft.** Die unabhängige
  Prüfung des Kandidaten `b1662c5` fand, dass `paths = [...]` in der Konfiguration des Cargo-Homes
  oder des Projekts das erste `cargo metadata` ein Manifest außerhalb des ausgelieferten Ordners
  öffnen ließ, bevor die Ablehnung kam: Mit einem ungültigen Manifest dort war die Antwort 500 mit
  der Meldung von cargo, mit einer Named Pipe an seiner Stelle 503 nach 74 s, und ein Prozess von
  cargo blieb am Leben, nachdem der Server geendet hatte. 0.1.17 und frühere Versionen sind
  betroffen, gezeigt mit dem Fall: Die Pipe gegen das installierte 0.1.17 gab 503 nach 75 s und ließ
  cargo zurück. 0.1.18 lehnt `paths` mit 501 und seinem Namen aus der Antwort von `cargo config get`
  ab, wie `[patch]` und `[replace]`, vor jedem anderen Aufruf von cargo.
- **Eine Named Pipe an der Stelle einer Datei, die cargo liest, hält den Server nicht mehr auf.**
  Das Delta der Prüfung fand, dass eine Named Pipe als `.cargo/config.toml` im ausgelieferten Ordner
  oder in einem Ordner darüber den Server selbst warten ließ: der Port offen, keine Antwort, keine
  Zeile im Log, und `--analysis-limit` griff nicht, in einem Fall 14 Minuten lang. Der Server las
  diese Dateien selbst, für die Marke des Projekts, ohne Frist. 0.1.17 und frühere Versionen sind
  betroffen, belegt mit dem Fall im ausgelieferten Ordner. Jetzt liest der Server `Cargo.toml`,
  `Cargo.lock` und die Konfigurationsdateien von cargo nur, wenn sie reguläre Dateien sind, und vor
  jedem Aufruf von cargo sieht er nach `Cargo.toml`, `.cargo/config` und `.cargo/config.toml` vom
  ausgelieferten Ordner bis zur Wurzel, nach `Cargo.lock` und nach dem Cargo-Home: Ist eine davon
  eine Pipe, ein Gerät oder ein Socket, kommt 501 mit dem Grund, und cargo läuft nicht. Eine
  `Cargo.toml` über dem ausgelieferten Ordner gehört jetzt auch zu dem, was der Server beobachtet,
  sodass ihre Änderung das Projekt neu vorbereitet. Ein Test legt eine Pipe an acht Stellen, mit und
  ohne Schnittstelle: 501 in Sekunden, eine Datei des Ordners wird währenddessen ausgeliefert, und
  die Seite antwortet ohne die Pipe wieder, ohne Neustart. Zwischen dem Nachsehen und dem Lesen kann
  eine Datei weiterhin getauscht werden; für diesen Fall beendet der Wächter unten cargo mit dem
  Server.
- **Kein Prozess von cargo überlebt den Server.** Bisher beendete nur ein neuerer Stand des Projekts
  einen älteren Aufruf von cargo. Jetzt startet ein Wächter jeden Aufruf von cargo: `/bin/sh`
  startet als Führer einer neuen Prozessgruppe cargo in dieser Gruppe und wartet an einer Pipe vom
  Server; schließt sich die Pipe, auch weil der Server getötet wurde, tötet er seine eigene Gruppe
  und sonst nichts. Der Wächter ist vor cargo da, er tötet keinen Prozess über eine Nummer, und er
  benutzt nur, was die Shell eingebaut hat, sodass kein Programm aus dem `PATH` des Servers läuft.
  Ein neuerer Stand beendet einen älteren Aufruf, indem er diese Pipe schließt. Tests halten cargo
  an einer Named Pipe fest, wo es über dem Projekt nach einem Workspace sucht, mit und ohne
  Schnittstelle und mit einem `PATH`, dessen `cat`, `kill`, `sleep` und `sh` eine Spur hinterließen,
  beenden den Server mit SIGKILL und finden keinen Prozess, den er gestartet hat; ein neuerer Stand
  lässt ein cargo warten, nicht zwei. Von fünf Mutationen des Wächters lassen vier einen Test
  scheitern, und eine, bei der cargo das Leseende der Pipe erbt, ändert nichts.

### In 0.1.18 noch nicht unterstützt

Alles, was für 0.1.17 aufgeführt ist, gilt weiter, außer dem, was diese Version berichtigt. Ein
Workspace mit Mitgliedern, eine Bibliothek, die über einen Link innerhalb des ausgelieferten Ordners
erreicht wird, und eine Bibliothek, die ein absoluter Pfad nennt, solange die Schnittstelle
eingeschaltet ist, antworten mit 501. `[lints]`, Flags für den Compiler und die Umgebung, die cargo
für ein Paket setzt, werden nicht angewandt und antworten mit 501 und ihrem Namen. Ein Fall ist
bekannt, in dem ein Projekt mit 200 antwortet, wo `cargo run` einen anderen Wert gibt: Solange die
Schnittstelle für Programme eingeschaltet ist, fehlt für `option_env!` ein Name, den `[env]` einer
Konfiguration von cargo setzt, wie 0.1.17 entschied, weil die Ablehnung einem Programm verraten
würde, was die Konfiguration enthält.

Drei Dinge, die die Delta-Prüfung fand, bleiben für die nächste Version offen, und keines davon ist
neu. Ein `include` in einer Konfiguration von cargo führt cargo zu einer Datei, nach der Rusterpret
nicht sieht: Mit einer Pipe oder einem Gerät dort wartet cargo, die Seite antwortet 503, der Server
antwortet weiter, und nach seinem Ende bleibt nichts übrig; mit `/dev/zero` liest cargo ohne Ende,
und sein Speicher wurde nicht gemessen. Eine sehr große beobachtete Datei: Mit 400 MB als
`.cargo/config.toml` kam die erste Antwort als 500 nach 50 s trotz der Frist, jede weitere brauchte
2.5 s, und der Server wuchs auf 1,230 MB, weil er diese Datei bei jeder Anfrage liest und hasht; mit
0.1.17 wurde das nicht gefahren. Und die Ordner einer Verzeichnisquelle, wo eine Pipe als
`Cargo.toml` eines Pakets cargo aufhält.

### Tests

Neue Tests, jeder mit `cargo run` desselben Projekts verglichen:

- Flags in einer Konfiguration, in vier Schreibweisen, mit und ohne Schnittstelle, jede mit ihrem
  Namen abgelehnt und wieder beantwortet, nachdem die Datei entfernt ist, und `build.target` für
  eine andere Maschine;
- Flags in der Umgebung des Servers, in vier Variablen, mit und ohne Schnittstelle, und
  `CARGO_BUILD_TARGET`;
- ein Link zu einer Bibliothek draußen, mit einem ungültigen Manifest und mit einer Named Pipe an
  seiner Stelle;
- eine Pfad-Abhängigkeit draußen, deren Manifest ungültig ist, mit und ohne Schnittstelle: die 501,
  und kein Wort über die Datei in der Antwort, im Protokoll oder in der Meldung von cargo;
- eine Bibliothek nur unter `[dev-dependencies]` und eine nur unter `[build-dependencies]`;
- eine Bibliothek mit `#![feature(specialization)]` und eine mit `#![feature(rustc_attrs)]`;
- eine Bibliothek, die ein absoluter Pfad nennt, zweimal geändert, abgelehnt, solange die
  Schnittstelle eingeschaltet ist, und abgelehnt, wenn der Pfad nach draußen führt;
- eine Bibliothek, deren Version sich ändert, bis und nachdem cargo die Lock-Datei geschrieben hat;
- `[lints]` in der `Cargo.toml` der Seite und einer Bibliothek, gegen `cargo run`, das mit dem Lint
  anhält: abgelehnt über HTTP und über `run` der Schnittstelle, ohne die Tabelle wieder
  beantwortet, und nicht abgelehnt für eine Bibliothek nur für Tests;
- `[patch]` in zwei Schreibweisen, eine mit einem Escape in ihrem Namen, und `[replace]`, jede mit
  einem ungültigen Manifest draußen, mit und ohne Schnittstelle, und `[patch]` in einer
  Konfiguration von cargo, gegen `cargo run`, das den Patch nimmt;
- ein Projekt mit drei lokalen Bibliotheken namens `patch`, `replace` und `lints`, mit den drei
  Wörtern auch als Schlagwörter, in einem mehrzeiligen Text und unter `[package.metadata]`, das wie
  `cargo run` antwortet; und die drei Tabellen in 14 Schreibweisen, als Köpfe, gepunktete Schlüssel
  und Inline-Tabellen, jede abgelehnt, drei davon als Workspace mit Mitgliedern;
- `pthread`, `dl` und `util`, von einer Seite genannt, für Linux und für die Standardbibliothek von
  macOS;
- `paths` in der Konfiguration des Projekts und des Cargo-Homes, jede mit einer Named Pipe draußen
  als Manifest: 501 innerhalb von Sekunden und kein Prozess von cargo nach dem Ende des Servers, und
  ein cargo, das an einer Pipe über dem Projekt hängt und mit dem Server endet;
- `rusterpret --version` und `-V`, die `rusterpret` und die Version ausgeben und mit 0 enden. Bis
  0.1.17 gaben beide die Aufrufhilfe aus.

Tests von 0.1.17, die jetzt auch die native Seite angeben, geschrieben vom Debugger: ein zweimal
gefundenes Modul (`E0761`) mit dem Lauf von cargo, ein Build-Skript des Pakets der Seite, das
cargo ausführt, die Werte, die cargo für `CARGO_PKG_NAME`, `CARGO_PRIMARY_PACKAGE` und
`CARGO_PKG_VERSION` gibt, und `cfg!(panic = "abort")` unter dem Profil. Zwei Erwartungen gelten je
Plattform seit dem Lauf auf einem Mac: Eine Bibliothek, die mit `+verbatim` genannt wird, linkt
nativ unter macOS und scheitert unter Linux, und cargo übergibt unter macOS `-C split-debuginfo`,
das auf eine Analyse nicht wirkt. Der zweite Lauf auf einem Mac, mit dem veröffentlichten 0.1.17,
fügte zwei hinzu: Der Linker von macOS warnt bei einem zweiten `__rust_dealloc` nur, und das
Programm gibt 11 aus, wo es unter Linux nicht linkt; und cargo nennt dort
`DYLD_FALLBACK_LIBRARY_PATH` statt `LD_LIBRARY_PATH`. In beiden antwortet Rusterpret wie zuvor, im
ersten mit 501. Die vier liefen unter Linux, auch mit der Standardbibliothek von macOS
interpretiert, und nicht auf einem Mac: Ob `+verbatim` und `-C split-debuginfo=unpacked` dort
bestehen, prüft der Debugger nach der Veröffentlichung.

### Gemessen

0.1.18 gegen 0.1.17, wie es von crates.io installiert wird, im Wechsel, auf dem Commit `4f539ea` aus
einem eigenen Worktree; die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Seiten ohne Projekt** änderten sich nicht über das hinaus, worin die Läufe eines Programms
  abweichen: eine unveränderte Anfrage 0.158 bis 0.189 ms gegen 0.159 bis 0.187 ms, die erste
  Anfrage nach einer Änderung einer Seite von 196 Zeilen 36.0 bis 37.3 ms gegen 36.6 bis 37.2 ms.
- **Ein Projekt mit einer `Cargo.toml` startet 10 bis 20 ms später** und braucht nach einer Änderung
  von `Cargo.toml` ebenso viel länger: Ein späterer Start brauchte 283 bis 298 ms und braucht 300
  bis 310 ms. Ein Aufruf von cargo mehr nennt die Pfadabhängigkeiten, bevor etwas aufgelöst wird,
  und um jeden Aufruf steht eine Shell.
- **Eine unveränderte Anfrage an ein Projekt** brauchte 0.45 bis 0.51 ms neben 0.38 ms, weil der
  Server das System für jede beobachtete Datei, die fehlt, zweimal fragte. Der Commit `058c277`
  fragt einmal. Er wurde nur gemessen, während ein anderer Agent baute: 0.39 bis 0.42 ms neben 0.39
  bis 0.49 ms von 0.1.17, eine Beobachtung und kein Vergleich.
- **Das Formular für einen schon gespeicherten Fall** maß in allen drei Läufen 0.03 ms mehr, 0.425
  bis 0.432 ms gegen 0.390 bis 0.411 ms. Nach der Ursache wurde nicht gesucht.

### Überprüfung von 0.1.18

Die unabhängige Prüfung des Kandidaten `b1662c5` durch einen anderen Thread des Entwicklers, der den
Code nicht geschrieben hat (`research/2026-12-15-0.1.18-review/`): Ihre Proben der Wege aus dem
ausgelieferten Ordner, des Profils, der Flags, von `[env]`, von in einer Konfiguration genannten
Programmen, von git und einer anderen Registry offline und von `[lints]` in 18 Schreibweisen
hielten, und 9 ihrer 11 Mutationen des Codes ließen einen Test scheitern. Von den zwei, die
bestanden, lässt die der Namen auf Apple den Test scheitern, wenn er mit der Standardbibliothek von
macOS läuft, wie der Bereich `foreign-target` von `testctl.py full` ihn ausführt, und die andere
macht aus `-Zallow-features=` von cargo `-Zallow-features=x`, was weiterhin kein Merkmal erlaubt,
nach dem ein Manifest fragt, sodass sich nichts ändert, was ein Test sehen könnte. Ihr Urteil war,
nicht vor dem Fall von `paths` zu veröffentlichen, den 0.1.18 wie oben berichtigt.

Derselbe Thread prüfte danach jede Korrektur. An `bd42a22` las er den ersten Wächter und benannte
zwei Augenblicke, in denen cargo keinen hatte, und Programme aus dem `PATH`. An `fbe5b2c`, mit dem
Wächter in seiner jetzigen Form, hielten 17 Proben: kein Prozess blieb, nachdem der Server mit KILL,
TERM oder INT beendet wurde, die Pipe hielten nur der Server und die Shell, Exit-Code und 70 MB
Ausgabe von cargo wurden durchgereicht. Dieselbe Runde fand die Named Pipe an der Stelle einer
Konfigurationsdatei, die den Server selbst aufhielt. An `ce9734a`, das dies korrigiert, hielten neun
Proben, jede von sechs Mutationen der Korrekturen ließ einen Test scheitern, und sein Urteil
lautete: veröffentlichen (`research/2026-12-16-0.1.18-delta/`). Nicht geprüft: ein Socket an der
Stelle einer solchen Datei, die Verzeichnisquelle mit einer Pipe durch die Prüfung selbst, der Fall
über dem ausgelieferten Ordner gegen 0.1.17, `-C split-debuginfo` und `+verbatim` auf einem Mac und
der Augenblick zwischen dem Nachsehen nach einer Datei und ihrem Lesen.

`testctl.py full` bestand auf `a4c6fd6`, auf einer isolierten Kopie, mit dem Referenzclient.
Ausgeführt, alle sechzehn Bereiche: Format und Lint des Programms, des Fuzz-Pakets und des Gasts,
die 238 Tests mit 2 ignorierten, die Seite des Playgrounds, die Prüfung mit dem TypeScript SDK
1.32.2, die Tests mit der Standardbibliothek von `aarch64-apple-darwin`, von denen wie bisher zwei
ausgelassen sind, der tiefe Zufallslauf mit dem Seed 1797446525 über 20,000 Runden, 181 s Fuzzing
für jedes der vier Ziele, in jedem im Budget nichts gefunden, und das Paket. Aus einem früheren Lauf
übernommen: nichts. Übersprungen: Miri und Loom, die nichts zu prüfen haben. Unvollständig: nichts.
Ein Zeitplan ist nicht eingerichtet. Die Befehle der README liefen auf `058c277`; nach diesem Commit
änderten sich nur Dokumente. `mcp-publisher` 1.8.33 nannte `server.json` gültig. Die MCP Registry
führt weiterhin 0.1.16: 0.1.17 wurde dort nicht eingetragen, weil die Anmeldung dafür unbestätigt
ablief.

### Veröffentlichung von 0.1.18

Veröffentlicht am 2026-12-16: der Commit `c22b783` mit dem Tag `v0.1.18` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und die Crate `rusterpret` 0.1.18 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-16-0.1.18/publication/`):

- Der einzeilige Installer aus der README, von GitHub geholt, installierte `rusterpret` 0.1.18 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 15.4 Sekunden, der Build 13.9 Sekunden, bei einer Last von 48 zu seinem Beginn, aus der Arbeit anderer. Der erste Start des installierten Befehls dauerte 15.2 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er eine neue `hello.rs` aus: `42`, und `48` nach der Änderung von `6 * 7` zu `6 * 8`. Der installierte Befehl hat 2,211,616 Bytes, 184 mehr als der Build im Checkout. Dem wurde nicht nachgegangen.
- Was in dieser Version neu ist, mit dem installierten Befehl: `rusterpret --version` und `-V` gaben `rusterpret 0.1.18` aus. Eine Kopie des Projekts der lokalen Bibliothek aus dem frischen Klon unten, deren Seite `cfg!(fast)` zurückgibt, antwortete 200 mit `false`. Mit `rustflags = ["--cfg", "fast"]` unter `[build]` ihrer Konfiguration antwortete sie 501 und nannte `build.rustflags`, wo `cargo run` desselben Projekts `true` ausgab. Mit `paths` in der Konfiguration, mit `[lints]` in `Cargo.toml` und mit einer Named Pipe als `.cargo/config.toml` antwortete sie jedes Mal 501 mit dem Grund, und nach jeder Rücknahme wieder 200 mit `false`, ohne Neustart. Nach dem Ende des Servers war kein Prozess von cargo übrig.
- Ein Update: Dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.17 enthielt, ersetzte es in 13.2 Sekunden durch 0.1.18, der Build 12.5 Sekunden. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 15.0 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.17 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der dabei installierte Befehl hat 2,211,616 Bytes, so viele wie der in ein leeres Verzeichnis installierte. Ein erster Versuch dieser Prüfung scheiterte an ihrem eigenen Aufbau, der 0.1.17 mit der Standard-Toolchain des Rechners statt mit der festgelegten installierte.
- Auf einem Rechner ohne Rust, nachgestellt durch ein leeres Home-Verzeichnis und eine minimale Umgebung: Dieselbe Zeile installierte rustup, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zum Standard machte, dann `rusterpret` 0.1.18. 34.9 Sekunden insgesamt, 13.0 Sekunden für den Build. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 15.9 Sekunden dauerte, und `hello.rs` antwortete `42`, dann `48`. Der dort installierte Befehl hat 2,215,112 Bytes, 3,496 mehr als der in ein leeres Verzeichnis installierte; auch dem wurde nicht nachgegangen.
- Ein frischer Klon des Repositorys, auf `c22b783` mit dem Tag `v0.1.18`: Der installierte Befehl lieferte dessen `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 238 bestandenen und 2 ignorierten, in 102.8 Sekunden. Es lief einmal.
- Die README, die crates.io für 0.1.18 darstellt, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal. Die MCP Registry führt 0.1.16: Weder 0.1.17 noch 0.1.18 ist dort eingetragen, weil die Anmeldung mit einem Gerätecode unbestätigt ablief und das Token des Repositorys den Workflow nicht hinzufügen darf, der den Eintrag veröffentlichen würde.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf dem Rechner nichts außerhalb der Verzeichnisse dieser Prüfung verändert.

### Fehler in 0.1.18 und was sie gelehrt haben

- **Eine Messung auf Code, der sich unter ihr änderte.** Der Benchmark baut das Programm vor jedem
  Lauf, und der Wächter wurde im selben Checkout umgeschrieben, während die Messung lief. Ab ihrem
  zweiten Lauf maß sie Code, den kein Test ausgeführt hatte, und sie brach in der Phase `crates` ab,
  weil dieser Wächter cargo sofort tötete: Ein Hintergrundjob einer Shell liest `/dev/null`, nicht
  die Pipe. Nichts von diesem Durchgang wird verwendet. Seitdem läuft eine Messung aus einem eigenen
  Worktree auf einem festen Commit, in dem nichts geändert wird, und ihre Notiz nennt diesen Commit.
- **Ein Lauf, auf den niemand wartete.** Die Messung wurde losgelöst gestartet, damit sie die
  Sitzung überlebt. Sie brach nach 46 Minuten ab, nichts weckte den Entwickler, und die Arbeit stand
  16 Stunden, während ein Server des abgebrochenen Laufs noch lauschte. Seitdem ist ein langer Lauf
  ein Hintergrundbefehl des Zugs, dessen Ende gemeldet wird, und nach einer Unterbrechung gilt der
  erste Schritt den eigenen Läufen und Prozessen.

## 0.1.17 (2026-12-15)

0.1.17 führt Seiten aus, deren Projekt eigene Bibliotheken mit `path` nennt, der Auftrag des
Besitzers vom 2026-12-05: nur eine Funktion der eigenen Bibliothek ändern, die Seite unberührt
lassen, neu laden und das neue Ergebnis sehen. 0.1.17 wird unter Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) entwickelt und getestet, auf Grundlage von 0.1.16.

### Eigene Bibliotheken

Ein Projekt darf Bibliotheken unterhalb seines Ordners mit einem relativen `path` nennen, und eine
solche Bibliothek darf auf dieselbe Weise eine andere verwenden. Eine Änderung einer Funktion einer
Bibliothek, eines ihrer Module oder einer Moduldatei, die fehlte, gibt bei der nächsten Anfrage das
neue Ergebnis und führt kein cargo aus; siehe [Eigene Bibliotheken](README.md#eigene-bibliotheken).

- **Cargo plant, der Analyseprozess kompiliert.** Wenn der Server startet und wenn sich
  `Cargo.toml`, `Cargo.lock` oder eine Konfigurationsdatei von cargo ändert, gibt der Plan von
  `cargo check --unit-graph` auf der privaten Kopie jeder lokalen Bibliothek ihre Edition, ihre
  Features, ihr Profil und ihre Abhängigkeiten, und `cargo check` bereitet nur die Crates von
  crates.io vor. Der Analyseprozess kompiliert dann jede lokale Bibliothek selbst, in der Reihenfolge
  ihrer Verwendungen, über denselben Leser von Dateien wie die Seite, und gibt sie der Seite mit
  `--extern`.
- **Eine Bibliothek bekommt bei jedem Kompilieren einen neuen Namen.** Der Analyseprozess übergibt
  als `-C metadata` einen eigenen Zufallswert und einen Zähler, sodass ein Symbolname einer lokalen
  Bibliothek nie für zwei verschiedene Inhalte steht und keine Übersetzung, die der Analyseprozess
  von einem früheren Kompilieren behalten hat, laufen kann. Ob eine Bibliothek erneut kompiliert
  wird, entscheidet sich wie bei einer Seite an den Dateien, die der Compiler gelesen hat, und an
  denen, nach denen er vergeblich gesucht hat: Eine Bibliothek wird erneut kompiliert, wenn sich
  ihre Argumente, eine dieser Dateien, das Übersetzen einer Bibliothek, die sie verwendet, oder die
  Namen, die `[env]` setzt, geändert haben, also alles, was in ihr Ergebnis eingeht. Das Übersetzen
  einer Bibliothek, die sie verwendet, wird an seiner Nummer verglichen, nicht am Namen ihrer Datei.
- **Was ein Analyseprozess behält.** Die Funktionen und Statics einer lokalen Bibliothek und die
  Funktionen anderer Crates, die mit ihren Typen instanziiert werden, werden mit der Seite übersetzt
  und zwischen Vorbereitungen nicht behalten, wie die der Seite. Die Bibliotheksfunktionen, die ein
  Analyseprozess behält, wachsen nicht mit den Änderungen einer Bibliothek.
- **Warum nicht `cargo check` der Bibliothek.** Die Probe vor jedem Code
  (`research/2026-12-05-local-library/probe.txt`) fand auf diesem Weg zwei Fehler. Cargo benennt
  ein Pfad-Paket nach seinem Ort, nicht nach seinem Inhalt, sodass nach einer Änderung nur des
  Rumpfs einer Funktion die Symbolnamen gleich bleiben, und in der Probe lief die behaltene
  Übersetzung des alten Rumpfs in 2 von 2 Fällen (Befund A). Und cargo entscheidet nach der Zeit
  einer Datei, ob es sie erneut prüft, sodass eine Datei, deren Zeit zurückging, nicht geprüft
  wurde (Befund B). Beide haben jetzt einen Test.
- **Die Argumente sind die von cargo.** Ein Test vergleicht die Argumente jeder Bibliothek mit
  denen, die `cargo check -v` für dieselbe Einheit an `rustc` übergibt: mit einem Feature an und
  aus, Edition 2021 und 2024 und einer Bibliothek, die eine andere lokale Bibliothek verwendet. Jeder
  Unterschied lässt den Test scheitern außer `-C metadata`, `-C extra-filename`, `-C incremental`,
  den Pfaden der Ausgabe und von `-L`, dem Pfad der Quelle und dem Format der Meldungen, `-C linker=`
  und `-C strip=`, die auf eine Analyse nicht wirken, und `--sysroot`, `-Zalways-encode-mir` und
  `-Zallow-features=`, die Rusterprets eigene sind: Wie für ein Crate von crates.io fügt es
  `-Zalways-encode-mir` und den `--sysroot` seiner vorbereiteten Standardbibliothek hinzu, und
  `-Zallow-features=` stammt aus der Art, wie es cargo startet.
- **Die Seite nimmt die Einstellungen ihres Pakets.** Die Einstellungen der Seite kommen aus der
  Einheit ihres Pakets im selben Plan, über dieselbe Funktion wie bei einer Bibliothek: `--cfg` ihrer
  Features, `--check-cfg`, `-C overflow-checks`, `-C debug-assertions` und die Bibliotheken von
  crates.io. Der Test oben vergleicht sie ebenfalls mit `cargo check -v`, mit einem Profil, das
  Überlaufprüfungen, Debug-Assertions und Debug-Informationen abschaltet. Bisher lief eine Seite mit
  Überlaufprüfungen und Debug-Assertions, gleich was das Profil sagte, sodass
  `[profile.dev] overflow-checks = false` einen Panic gab, wo `cargo run` den umgebrochenen Wert
  gibt; das gilt für Seiten seit 0.1.15.
- **`panic = "abort"` wird abgelehnt.** Ein Profil mit `panic = "abort"` wird mit 501 beantwortet,
  für eine Seite und für eine lokale Bibliothek. Nativ beendet ein Panic dann den Prozess ohne
  Abwickeln, und kein Test zeigt, dass der Interpreter dasselbe tut. Bisher bekam eine Bibliothek
  `-C panic=abort` und die Seite nicht, sodass `cfg!(panic = "abort")` sich zwischen ihnen
  unterschied.
- **Eine unbenutzte Abhängigkeit, wie cargo sie behandelt.** Cargo übergibt jeder Einheit
  `--force-warn=unused_crate_dependencies` zusammen mit `--json=unused-externs-silent`. Mit dieser
  JSON-Einstellung meldet der Compiler einen solchen Lint gar nicht, gelesen in
  `report_unused_deps_in_crate` des festgelegten Compilers, sodass eine Bibliothek oder eine Seite
  mit `#![deny(unused_crate_dependencies)]` und einer Abhängigkeit, die sie nicht verwendet, nativ
  kompiliert. Rusterpret schreibt seine Meldungen als Text und kann diese Einstellung nicht
  übernehmen; es begrenzt den Lint stattdessen im Compiler auf `allow`, für Seiten und lokale
  Bibliotheken gleichermaßen, was unter `deny` und `forbid` die Antwort von `cargo run` gibt. Die
  beiden Einstellungen von cargo bleiben aus dem Vergleich oben heraus. Die Korrektur gilt auch für
  Seiten mit Abhängigkeiten von crates.io: Seit 0.1.15 antwortete eine solche Seite mit 500.
- **`describe`** nennt die lokalen Bibliotheken unter `dependencies.libraries`, jede mit ihrem
  Crate-Namen, ihrem Ordner, ihren Argumenten und den lokalen Bibliotheken, die sie verwendet, auch
  im Schema, das das Werkzeug ankündigt. Solange die Schnittstelle eingeschaltet ist, sind die Pfade
  in den Argumenten maskiert wie in den Meldungen von cargo.
- **Jede Auskunft über eine Datei zählt.** Fragt der Compiler, ob eine Datei existiert, und bekommt
  ja, ohne sie zu lesen, wie bei `mod a;` mit `a.rs` und `a/mod.rs`, gehört diese Datei jetzt auch
  zu den Quellen der Seite oder Bibliothek. Bisher behielt eine Seite den Fehler `E0761`, nachdem
  `a/mod.rs` entfernt wurde, bis sich eine andere Datei änderte; das gilt für Seiten seit vor
  0.1.15. Eine Antwort, ob Ergebnis oder Diagnose, hängt an den Dateien jeder Bibliothek, die für
  sie kompiliert wurde; die Diagnose einer Bibliothek verschwindet also, wenn sich eine Datei einer
  vor ihr kompilierten Bibliothek ändert. Ein Ordner zählt, wie der Compiler ihn zählt: Sein Leser
  der Dateien fragt `path.exists()`, was ein Ordner mit ja beantwortet, also gibt ein Ordner
  `part.rs` neben `part/mod.rs` wie nativ `E0761`, wo die Antwort bisher 200 war, für Seiten auch
  seit 0.1.16, und das Entfernen dieses Ordners wird gesehen. Cargo selbst sieht einen solchen
  Ordner nicht, weil die Dateien seiner Fingerabdrücke Dateien sind: `cargo run` auf einem vorher
  gebauten Ziel behält das alte Programm, und ein frischer Bau gibt `E0761`.
- **Ein Build-Skript, das später erscheint.** Das Dasein von `build.rs` und von `src/lib.rs` im
  Ordner des Pakets der Seite und jeder lokalen Bibliothek wird wie die Manifeste beobachtet, weil
  cargo sie ohne eine Zeile in einem Manifest findet. Ein `build.rs`, das geschrieben wird, während
  der Server läuft, bereitet die Abhängigkeiten erneut vor und wird mit 501 abgelehnt; nichts davon
  läuft.
- **Ein gestoppter Analyseprozess hinterlässt nichts.** Die kompilierten Bibliotheken eines
  Analyseprozesses liegen in einem eigenen Ordner im Cache, und der Server entfernt ihn, wenn er den
  Prozess stoppt. Jedes Übersetzen hinterlässt dort eine Bibliothek und eine Datei der
  Abhängigkeiten; bisher blieb die Datei der Abhängigkeiten jedes früheren Übersetzens liegen, weil
  der Compiler sie `mylib-<name>.d` nennt und das Entfernen `libmylib-<name>.d` suchte.
- **Ein globaler Allokator irgendwo im Programm.** Ob das Programm einen `#[global_allocator]` hat,
  wird jede Crate des Programms gefragt, wie der Compiler es fragt (`has_global_allocator` jeder
  Crate, nachgelesen in `inject_allocator_crate` des festgelegten Compilers), und nicht mehr die
  Seite allein. Ein zählender Allokator in einer lokalen Bibliothek oder in einer Crate von
  crates.io läuft jetzt wie einer in der Seite. Bisher wurde er still übergangen: Die Seite
  antwortete `12345 0`, wo `cargo run` `12345 1` gibt, und für eine Crate von crates.io galt das
  seit 0.1.15. Zwei globale Allokatoren im Programm oder ein `#[alloc_error_handler]` neben dem der
  Standardbibliothek geben den Fehler des Compilers mit seinen Worten, den der Compiler nur dort
  meldet, wo er ein Programm linkt, also nicht, wenn er eine Bibliothek kompiliert. Ein Allokator
  einer anderen Crate, deren Funktionen ohne MIR kommen, wird mit einer 501 beantwortet, die die
  Crate nennt.
- **Eine Funktion, die der Lader vor oder nach `main` ausführt, wird abgelehnt.** Ein Static, das
  eine Funktion in einen Abschnitt legt, den der Lader des Systems ausführt, etwa
  `#[used] #[link_section = ".init_array"]`, wie die Crate `ctor` es schreibt, lässt die Funktion
  nativ vor `main` laufen, oder bei `.fini_array` danach. Rusterpret führte sie nie aus: Eine Probe
  antwortete `0`, wo `cargo run` `5` ausgibt, still, seit 0.1.0. Jetzt wird ein solches Static in
  der Seite, in einer lokalen Bibliothek oder in einer Crate von crates.io bei der Vorbereitung der
  Seite mit einer 501 beantwortet, die den Abschnitt, das Static und die Crate nennt. Gefragt wird
  der Compiler nach dem Attribut (`link_section` von `codegen_fn_attrs`), nicht der Text. Die
  Abschnitte sind die, die ein natives Programm der festgelegten Toolchain ausführt, einzeln gegen
  `cargo run` ausprobiert: `.preinit_array`, `.init_array` und `.init_array.<n>` vor `main`,
  `.fini_array` und `.fini_array.<n>` danach, die Felder, die der Lader liest (`DT_PREINIT_ARRAY`,
  `DT_INIT_ARRAY`, `DT_FINI_ARRAY` in `elf.h`). `.ctors` und `.dtors` laufen mit dem Linker der
  Toolchain (`rust-lld`) nicht, also bleiben sie erlaubt und antworten wie nativ, wie jeder andere
  Abschnitt, etwa `.data.mine`. Auf macOS werden `__mod_init_func` und `__mod_term_func` abgelehnt;
  diese Liste ist auf einem Mac noch nicht geprüft. Die Crates der Toolchain sind ausgenommen, weil
  die Standardbibliothek selbst auf Linux eine Funktion in `.init_array` legt, um die Argumente des
  Prozesses zu lesen.
- **Assembler, nackte Funktionen und feste Symbolnamen werden abgelehnt.** Ein `global_asm!`, eine
  nackte Funktion (`#[unsafe(naked)]` mit `naked_asm!`) und ein `asm!` irgendwo im Code der Seite,
  einer lokalen Bibliothek oder einer Crate von crates.io werden bei der Vorbereitung der Seite mit
  501 beantwortet, ebenso eine Funktion oder ein Static, die unter einem festen Symbolnamen mit
  `#[no_mangle]` oder `#[export_name]` exportiert werden. Der Text des Assemblers wird nicht
  gelesen: Mit `.pushsection .init_array` legt er eine Funktion vor `main`, wie ein Static es tut,
  und der Compiler übersetzt ihn auch dort, wo der Code nie aufgerufen wird; die Delta-Prüfung fand
  eine Seite, die `1` antwortete, wo `cargo run` `51` ausgibt. Ein fester Symbolname tritt nativ an
  die Stelle einer Funktion der C-Bibliothek:
  `#[no_mangle] pub extern "C" fn getpid() -> i32 { 4242 }` lässt `std::process::id()` unter
  `cargo run` `4242` geben, wo Rusterpret mit der Nummer seines Prozesses antwortete, und `_init`,
  `_fini` oder `main` lassen sich gar nicht linken. Keine Liste von Symbolen entscheidet, weil eine
  solche Liste je Plattform und C-Bibliothek anders wäre. Gefragt wird der Compiler: die Art
  `GlobalAsm` einer Definition, das Kennzeichen nackter Funktionen und der Symbolname in
  `codegen_fn_attrs` und der Inline-Assembler in der MIR jeder Funktion; die Crates der Toolchain
  sind ausgenommen. Ein `asm!`, das die Seite erreicht, wird wie bisher mit seiner Zeile genannt.
  All das war vermutlich seit 0.1.0 so; es wurde nicht gegen eine frühere Version nachgestellt.
  Dasselbe gilt für eine Funktion oder ein Static, die von Hand mit `#[rustc_std_internal_symbol]`
  gekennzeichnet sind, etwa `__rust_dealloc` allein, was nativ den Linker mit einem doppelten Symbol
  anhält und was der Interpreter für eine Funktion des Allokators hielt; die Funktionen, die
  `#[global_allocator]` mit diesem Kennzeichen erzeugt, werden an ihrer Expansion erkannt und
  bleiben erlaubt.
- **Eine native Bibliothek, die die Toolchain nicht nennt, wird abgelehnt.** Eine Bibliothek, die
  die Seite, eine lokale Bibliothek oder eine Crate von crates.io mit `#[link(name = …)]` nennt,
  wird nativ geladen, und der Lader führt ihre Initialisierer vor `main` aus, was Rusterpret nie
  tat. Sie wird bei der Vorbereitung der Seite mit 501 beantwortet, die Bibliothek und Crate nennt,
  es sei denn, eine Crate der Toolchain nennt im selben Lauf dieselbe Bibliothek (`native_libraries`
  des Compilers); die Toolchain dieser Version nennt auf Linux `gcc_s`, `util`, `rt`, `pthread`,
  `m`, `dl` und `c` (`rustc --print native-static-libs`), was die sechs abdeckt, die die Crate
  `libc` dort nennt. Die Crate `libc` selbst hat ein Build-Skript und wird deshalb seit 0.1.15
  abgelehnt.
  Erlaubt ist nur die Art, die die Toolchain benutzt: keine Art oder `dylib`, auf Apple auch
  `framework`, wenn die Toolchain dasselbe Framework nennt, und kein Modifikator. `kind = "static"`,
  `raw-dylib`, `link-arg` und jeder Modifikator wie `+whole-archive` oder `+verbatim` werden mit
  Name und Art abgelehnt, auch für `c`: Nativ hält `cargo run` mit „could not find native static
  library `c`“ an.
- **Unter macOS ist diese Regel strenger als das native Programm.** Die Toolchain von macOS nennt
  `util`, `pthread` und `dl` nicht, die ein Mac über seine Systembibliothek linkt, deshalb wird eine
  Crate, die eine davon nennt, dort mit 501 beantwortet; `rt` gibt es auf einem Mac gar nicht.
  Gesehen mit der Standardbibliothek von macOS, unter Linux interpretiert, nicht auf einem Mac.
- **Die Warnungen einer übernommenen Bibliothek.** Eine früher übersetzte und übernommene
  Bibliothek bringt ihre Warnungen bei jeder Vorbereitung mit, in `diagnostics` der Antwort und von
  `describe` und im Protokoll des Servers, wie `cargo run` sie jedes Mal zeigt. Bisher kamen sie nur
  mit dem Übersetzen. Die Grenzen von 0.1.16 für die Diagnosen, 1,000 Einträge und 128 KiB JSON,
  gelten für die Seite und ihre Bibliotheken zusammen, wo die 128 KiB bisher für jedes Übersetzen
  allein galten.

Was mit 501 antwortet, noch nicht unterstützt: ein Workspace mit Mitgliedern, eine Bibliothek, die
ein absoluter Pfad nennt, eine Bibliothek, die über einen Link innerhalb des ausgelieferten Ordners
erreicht wird, und eine Bibliothek, die weder das Projekt noch eine andere lokale Bibliothek als
normale Abhängigkeit verwendet.

### Die Umgebung, die cargo einem Paket gibt

Wenn cargo ein Paket kompiliert, setzt es Variablen wie `CARGO_PKG_NAME`, `CARGO_PKG_VERSION`,
`CARGO_MANIFEST_DIR` und `CARGO_CRATE_NAME` (`fill_env` in der Quelle des festgelegten cargo) und
die Variablen von `[env]` seiner Konfiguration. Bisher bekam eine Seite eines Projekts oder eine
lokale Bibliothek, die mit `option_env!` nach einer davon fragte, `None`, und mit `env!` eine
Diagnose, wo `cargo run` den Wert gibt; unter `cargo test` erbte der Server sie von cargo, sodass
die Tests es nicht sahen. Jetzt schaut die Analyse nach der Expansion der Makros nach, nach welchen
Variablen die Seite oder die Bibliothek gefragt hat, und eine Variable dieser Liste oder ein Name,
den `cargo config get env` für die wirksame Konfiguration nennt, wird mit einer 501 beantwortet, die
sie nennt. Die Liste enthält jede Variable, die `cargo check -vv` für eine Bibliothekseinheit zeigt,
darunter den Suchpfad der dynamischen Bibliotheken (`LD_LIBRARY_PATH` auf Linux, der Name aus
`dylib_path_envvar` in cargo), und `CARGO_MAKEFLAGS`, das der Jobserver von cargo setzt; ein Test
liest die Variablen aus `cargo check -vv` und scheitert an jeder, die nicht mit einer 501
beantwortet wird. Bisher antworteten diese beiden mit dem Wert des Servers. Eine Seite ohne
`Cargo.toml` bekommt `None`, wie mit `rustc` allein. Solange die Schnittstelle für Programme
eingeschaltet ist, werden die Namen von `[env]` nicht erfragt, und eine solche Variable fehlt, wie
mit `rustc` allein: Eine 501 würde einem Programm sagen, welche Namen die Konfiguration des
Entwicklers setzt. Die Server der Tests starten ohne eine geerbte Variable von cargo. Das gilt für
Seiten seit 0.1.15.

### Die Argumente des Eintrags für die MCP Registry

Der Besitzer hat am 2026-12-05 angeordnet, Rusterpret in die offizielle MCP Registry einzutragen,
mit den Argumenten, die er festgelegt hat. `server.json` gibt dem Programm jetzt drei Argumente: das
feste Wort `mcp`, den Ordner als Positionsargument mit der Vorgabe `.`, also dem Ordner, in dem
der Client den Server startet, und den Port als benanntes Argument `--port` mit dem Wert `0`. Bis
0.1.16 war der Port zwei Positionsargumente.

- **Eine Option und ihr Wert dürfen ein Argument sein.** Das Schema der Registry beschreibt ein
  benanntes Argument als `--flag={value}`, ein Client wie VS Code übergibt Name und Wert als zwei
  Argumente, und die Dokumentation der Registry schreibt `--port 8080`. Rusterpret nimmt deshalb
  beides: Jedes Argument, das mit `--` beginnt und ein `=` enthält, wird am ersten `=` in Name und
  Wert geteilt, für `serve`, `mcp` und `playground` gleichermaßen. Bisher endete `--port=0` mit der
  Aufrufhilfe und dem Exit-Code 2. Eine Option ohne Wert nimmt keinen an: `--api=true` endet weiter
  mit der Aufrufhilfe.
- **Der Test startet das Programm so, wie der Eintrag es sagt.**
  `registry_entry_and_plugin_stay_in_step` prüft die Form der drei Argumente und dass der Eintrag
  keinen `runtimeHint` nennt, und startet das echte Programm zweimal mit der Befehlszeile, die aus
  dem Eintrag gebaut ist: mit einem absoluten Ordner und `--port` und `0` als zwei Argumenten, und
  mit der Vorgabe `.` im Ordner der Seite und `--port=0` als einem Argument. Jedes Mal fragt er
  `about` nach Ordner und Adresse, schreibt eine Seite und ruft sie ab.
  `an_option_and_its_value_may_be_one_argument` zeigt die Teilung für `--analysis-limit=30`, für
  einen Wert, der ein `=` enthält (`--host=first=second`), für einen Ordner mit einem `=` im Namen,
  der ein Argument bleibt, und für `playground --sessions=1`.
- **Jeder Teil des Wächters wurde einmal herausgenommen:** die Version oben im Eintrag und die im
  Paket geändert, die Zeile `mcp-name:` in einem README geändert, `--port` im Eintrag umbenannt,
  die Vorgabe des Ordners entfernt, ein `runtimeHint` ergänzt und die Teilung aus dem Parser
  genommen, am letzten `=` vorgenommen oder für jedes Argument vorgenommen. Jedes Mal scheiterte
  ein Test (`research/2026-12-05-0.1.17/registry/mutations.txt`).
- **Geprüft, nicht eingereicht.** `server.json` hat keinen Fehler gegen das Schema, das es nennt,
  2025-12-11, mit `jsonschema` 4.25.1, und `mcp-publisher validate` 1.8.21 der Registry antwortete,
  dass es gültig ist (`research/2026-12-05-0.1.17/registry/validate.txt`). Für 0.1.17 wurde vor der
  Veröffentlichung nichts eingereicht: Ein Eintrag beschreibt eine veröffentlichte Version. Der
  Besitzer hat 0.1.16 mit den Argumenten jener Version am 2026-12-06 selbst eingetragen.
- **Eine Regel für jedes Release.** Die `version` in `server.json` zieht mit jedem Release mit, und
  nach `cargo publish` kommen `mcp-publisher publish` und die Prüfung, dass die Registry die neue
  Version zeigt. Das Release-Verfahren in `CONTRIBUTING.md` hat diesen Schritt jetzt.

### In 0.1.17 noch nicht unterstützt

Alles, was für 0.1.16 aufgeführt ist, gilt weiter, außer dem, was diese Version berichtigt. Drei
Dinge, die cargo einem Paket nativ gibt, erreichen eine Seite oder eine lokale Bibliothek noch
nicht, und die nächste Version holt alle drei aus cargos eigenen Aufrufen des Compilers:

- **`[lints]` in `Cargo.toml`.** Die Stufen werden nicht angewandt: `dead_code = "deny"` gibt nativ
  einen Fehler und hier eine Antwort.
- **Die rustflags einer Konfiguration und der Umgebung** werden still weggelassen. Ein `--cfg fast`
  in den rustflags von `[build]` gilt nativ für jede Einheit und hier für keine, sodass `cfg!(fast)`
  falsch ist, wie in 0.1.15.
- **Die Umgebung, die cargo für ein Paket setzt,** jetzt wie oben mit 501 beantwortet.

Eine lokale Bibliothek kann kein instabiles Merkmal des Compilers mit `#![feature]` einschalten: Der
Compiler antwortet `E0725`, wie bei einer Crate von crates.io, weil beide mit `-Zallow-features=`
übersetzt werden. Eine Seite kann eines einschalten, wie nativ mit der festgelegten nightly.

Die Crate `libc` hat ein Build-Skript und wird abgelehnt, mit ihr jede Crate, die von ihr abhängt,
und das sind viele. 0.1.18 ändert das nicht, weil Build-Skripte dort gesperrt bleiben; sie als
ausgewiesenen nativen Code auszuführen, gehört zur Reihe 0.4.x.

### Sicherheit

Die Ablehnungen von 0.1.15 gelten auch für lokale Bibliotheken: ein Build-Skript, ein prozedurales
Makro, eine instabile Funktion von cargo, die `cargo-features` verlangt, auch in der `Cargo.toml`
einer lokalen Bibliothek, eine instabile Funktion des Compilers, die `#![feature]` einschaltet, und
jede Quelle außer crates.io und einem relativen Pfad unterhalb des ausgelieferten Ordners. 0.1.15
sagte, cargo lehne jedes `cargo-features` ab; es lehnt nur die instabilen ab, und eine, die es
stabilisiert hat, wie `edition2024`, nimmt es an, wie nativ. Der Pfad einer Bibliothek wird durch
ihre Links aufgelöst und muss im ausgelieferten Ordner liegen, und eine Bibliothek, zu der ein Link
innerhalb des ausgelieferten Ordners führt, wird abgelehnt, bevor cargo läuft. Solange die
Schnittstelle für Programme eingeschaltet ist, wird eine Bibliothek unter einem Namen mit Punkt
abgelehnt, der Compiler liest die Dateien einer Bibliothek nur dort, wohin die Schnittstelle reicht,
und eine Ablehnung nennt kein Paket einer lokalen Bibliothek. Ein Paket, das `[patch]` oder
`[replace]` aus einem Ordner nimmt, wird wie bisher abgelehnt, auch wenn es im ausgelieferten Ordner
liegt: Eine lokale Bibliothek ist nur ein Paket, das ein Manifest des Projekts mit `path` nennt.

### Tests

54 neue Tests:

- eine Option und ihr Wert als ein Argument mit `=`, wie oben;
- die Abnahme des Besitzers: Nur der Rumpf von `Counter::next` ändert sich, dreimal, unter
  demselben Namen und derselben Signatur, und jede Antwort gleicht `cargo run`; die Seite bleibt
  unberührt, und cargo läuft einmal;
- dasselbe über die HTTP API, MCP über HTTP und MCP über die Standardeingabe, mit `write` der
  Bibliothek und `run`;
- eine Datei einer Bibliothek, deren Inhalt sich geändert hat und deren Zeit auf das Jahr 2000
  zurückging;
- zwei Bibliotheken über den Server und `cargo run`: Edition 2021 mit den Features `loud` und
  `quiet` und `strsim` von crates.io, Edition 2024, das Feature an und aus, ein Überlauf, ein Panic
  und der temporäre Wert eines `if let`, den die beiden Editionen zu verschiedenen Zeiten verwerfen
  (`213` und `123`), je zehn Eingaben;
- die Argumente jeder Bibliothek und die Einstellungen der Seite gegen `cargo check -v`, wie oben;
- eine Bibliothek, die eine andere lokale Bibliothek mit einem Feature und mit `strsim` verwendet,
  dreimal allein geändert, gegen `cargo run`, und eine Seite, die die innere Bibliothek nennt, ohne
  sie zu deklarieren, was wie nativ mit `E0433` scheitert;
- ein Modul einer Bibliothek, das bei der ersten Anfrage fehlt und später geschrieben wird;
- eine äußere Bibliothek, deren Diagnose eine Funktion nennt, die der inneren fehlt, und dann nur
  die innere berichtigt, gegen `cargo run`;
- eine Bibliothek, die kompiliert wurde, bevor eine Konfiguration einen Namen von `[env]` setzte,
  nach dem sie fragt, die erneut kompiliert wird und mit 501 antwortet;
- ein Workspace mit Mitgliedern und einer ohne Paket, mit und ohne Schnittstelle;
- eine lokale Bibliothek, die ein prozedurales Makro ist, deren Kontrolle zeigt, dass
  `cargo check` es ausführt, und eine, deren Manifest `cargo-features` verlangt;
- solange die Schnittstelle eingeschaltet ist, eine Bibliothek unter einem Namen mit Punkt und eine
  hinter einem Link aus dem ausgelieferten Ordner hinaus;
- eine Bibliothek, die eine Datei mit Punkt einbindet: ohne Schnittstelle antwortet sie wie
  `cargo run`, mit Schnittstelle wird dem Compiler die Datei nicht gezeigt, und die Antwort enthält
  nichts davon;
- eine Bibliothek, die ein absoluter Pfad nennt;
- eine Bibliothek, die `#![feature(rustc_attrs)]` einschaltet, was `-Zallow-features=` ablehnt;
- eine Seite unter `#![deny(unused_crate_dependencies)]` und eine Bibliothek unter
  `#![forbid(...)]` desselben Lints, jede mit einer Abhängigkeit, die sie nicht verwendet, gegen
  `cargo run`, ohne Diagnose in der Antwort und ohne Warnung im Protokoll;
- der Ordner der Bibliotheken eines Analyseprozesses, den der Server an der Grenze einer Analyse
  stoppte, während ein gehaltenes Tor ihn aufhielt;
- eine Bibliothek, die ein Modul hinein-, heraus- und mit anderem Rumpf wieder hineinnimmt, der Fall
  der unabhängigen Prüfung, dann dasselbe mit `#[path]`, mit `include_str!`, mit einer Moduldatei,
  die zuerst fehlt, und in einer inneren Bibliothek unter einer äußeren, jeder Schritt gegen
  `cargo run`;
- zufällige Änderungen der drei Module einer Bibliothek (ein Rumpf, ein Modul hinein oder heraus,
  eine Datei entfernt oder geschrieben, ein früherer Stand wieder), mit festem Samen in `quick` und
  neuem in `full`, jeder Schritt gegen `cargo run`;
- sechs Änderungen einer Bibliothek, nach denen der Analyseprozess so viele Bibliotheksfunktionen
  behält wie nach der zweiten Vorbereitung;
- `mod a;` mit `a.rs` und `a/mod.rs`, dann `a/mod.rs` entfernt, in einer Bibliothek und neben einer
  Seite;
- ein später geschriebenes `build.rs` in einer Bibliothek und im Paket der Seite, dessen
  Markierungsdatei ausbleibt, und die Kontrolle, dass `cargo check` es ausführt;
- eine Bibliothek, die über einen Link innerhalb des ausgelieferten Ordners erreicht wird, mit und
  ohne Schnittstelle;
- `cargo-features = ["edition2024"]`, das cargo annimmt;
- `env!` und `option_env!` für Variablen von cargo in einer Seite und in einer Bibliothek, mit und
  ohne Schnittstelle, und eine Seite ohne `Cargo.toml`, die keine davon sieht;
- die bekannten Grenzen dieser Version: `[lints]` mit `dead_code = "deny"` und `--cfg fast` aus den
  rustflags von `[build]`, beide nativ wirksam und hier nicht;
- eine Seite unter `overflow-checks = false` und eine unter `debug-assertions = false` im Profil
  und zwei unter einem Profil mit `opt-level`, bei dem cargo eine Einstellung der Vorgabe der Stufe
  überlässt und die Seite sie ausgeschrieben bekommt, gegen `cargo run`; die zwei Bibliotheken des
  Tests oben laufen noch einmal unter `opt-level = 2` ohne Überlaufprüfungen;
- `panic = "abort"` im Profil eines Projekts nur mit einer Seite und eines mit einer lokalen
  Bibliothek;
- ein Name aus `[env]` der Konfiguration des Cargo-Homes, nach dem eine Seite und eine Bibliothek
  fragen: 501 ohne Schnittstelle, fehlend mit ihr;
- eine Seite, deren Paket seine Bibliothek ein `cdylib` nennt, die mit den Features dieser Einheit
  läuft, und dasselbe Paket als prozedurales Makro, das abgelehnt wird;
- solange die Schnittstelle eingeschaltet ist, `env!` und `option_env!` für einen Namen, den `[env]`
  setzt, und für einen Namen, den nichts setzt, in einer Seite und in einer Bibliothek: Status,
  Körper und Diagnosen sind Byte für Byte gleich, bis auf den Namen;
- zwei Seiten in zwei Analyseprozessen, gemeinsam am Tor gehalten, und zwei Änderungen ihrer
  Bibliothek, nach denen jeweils beide neu antworten;
- eine generische Funktion, eine generische Methode, ein const, zwei Statics und ein Typ mit `Drop`
  einer Bibliothek, jeweils allein geändert und dann zurück, gegen `cargo run`;
- ein Bibliotheksziel des Pakets der Seite, das ein Pfad mit `..` außerhalb seines Ordners legt, was
  mit 501 antwortet und nichts außerhalb schreibt;
- ein zählender globaler Allokator in einer lokalen Bibliothek und in einer Test-Crate der
  Verzeichnisquelle, gegen `cargo run`, und zwei globale Allokatoren im Programm, der Seite und
  einer Bibliothek und einer Bibliothek und einer Crate von crates.io, und ein
  `#[alloc_error_handler]` in einer Seite, die jeweils wie nativ den Fehler des Compilers geben;
- jede Variable, die `cargo check -vv` für eine Bibliothekseinheit zeigt, und `CARGO_MAKEFLAGS`,
  nach denen jeweils eine Seite fragt und die mit 501 beantwortet werden;
- fünf Übersetzungen einer Bibliothek, eine davon mit einem Fehler, nach denen ihr Ordner eine
  Bibliothek und eine Datei der Abhängigkeiten enthält;
- ein Ordner `part.rs` neben `part/mod.rs` in einer Bibliothek und neben einer Seite, gegen einen
  frisch gestarteten Compiler, und der Ordner wieder entfernt;
- eine Bibliothek mit einer Warnung und drei Änderungen allein der Seite, jede gegen `cargo run`,
  mit demselben Eintrag in `run` und `describe` und der Warnung im Protokoll jedes Mal, und dasselbe
  mit einer inneren Bibliothek mit einer Warnung unter einer äußeren ohne;
- 400 Warnungen einer Bibliothek und 400 der Seite, die sich den Raum von 128 KiB teilen;
- eine Funktion in `.init_array` der Seite, in `.preinit_array` einer lokalen Bibliothek, in
  `.init_array.00200` einer Test-Crate der Verzeichnisquelle und in `.fini_array` der Seite, die
  jeweils nativ laufen und hier abgelehnt werden, und ein Static in `.data.mine` und eines in
  `.ctors`, die wie `cargo run` antworten;
- ein `global_asm!`, das eine Funktion in `.init_array` legt, eine nackte Funktion, die dasselbe mit
  `naked_asm!` tut, und ein `asm!` in einer Funktion, die niemand aufruft, jeweils in der Seite und
  in einer lokalen Bibliothek, die ersten beiden auch in Test-Crates der Verzeichnisquelle, ein
  `global_asm!` mit einem leeren Abschnitt in der Seite und `getpid` unter `#[no_mangle]` in der
  Seite, in einer lokalen Bibliothek und in einer Test-Crate, jeweils gegen `cargo run`, und `_init`
  unter `#[no_mangle]` und unter `#[export_name]` in einer Seite, die nativ nicht linken; alle
  werden mit 501 beantwortet;
- `#[link(name = "z")]` in der Seite und in einer lokalen Bibliothek, mit 501 beantwortet, und eine
  Test-Crate der Verzeichnisquelle, die die sechs Bibliotheken von `libc` auf Linux nennt und wie
  `cargo run` antwortet;
- `c` der Art `static`, mit und ohne `+whole-archive`, und `c` mit `+verbatim` in einer Seite und
  `m` der Art `static` in einer lokalen Bibliothek, jeweils abgelehnt, und `c` als `dylib` und ohne
  Art, die wie `cargo run` antworten;
- `__rust_dealloc` allein unter `#[rustc_std_internal_symbol]` in einer Seite, nativ ein doppeltes
  Symbol und hier abgelehnt;
- ein fester Symbolname, der in einer lokalen Bibliothek erscheint, über eine Änderung der Seite
  bleibt und wieder verschwindet, und einer in einer Crate von crates.io über drei Änderungen der
  Seite, den die behaltene Prüfung dieser Crate jedes Mal wiederfindet;
- eine Seite, die `__rust_alloc` der Standardbibliothek selbst unter `#[rustc_std_internal_symbol]`
  schreibt, was nativ nicht linkt und mit 501 beantwortet wird;
- solange die Schnittstelle eingeschaltet ist, eine Bibliothek, die eine Datei einer Crate von
  crates.io über ihren Pfad einbindet, wonach die Konfiguration diese Crate aus einer Kopie der
  Verzeichnisquelle nimmt: Der erste Ordner ist keiner mehr, dessen Quellen gezeigt werden dürfen,
  während die Argumente der Bibliothek gleich bleiben, also wird die Bibliothek nur wegen dieses
  Vergleichs erneut übersetzt, und die Datei wird ihr nicht gezeigt;
- eine äußere Bibliothek über einer inneren, deren Name bei jedem Übersetzen gleich bleibt, durch
  einen Schalter der Tests, mit drei Änderungen der inneren, gegen `cargo run`;
- die dreizehn Seiten der Delta-Prüfung (Arrays und Slices, Funktionszeiger und rohe Zeiger, `dyn`,
  Closures, Konstanten, Statics, ein Thread-lokaler Wert, `#[track_caller]`, `Drop`, `Clone`, eine
  Crate von crates.io, ein Enum) über die Stände einer Bibliothek, deren Typen ihre Größe und ihr
  Layout ändern, jede Seite gegen `cargo run`, einmal mit einem neuen Namen bei jedem Übersetzen und
  einmal mit einem festen Namen: sechs Stände in `quick`, alle elf in `full`.

Geändert: Die beiden Tests einer Pfad-Abhängigkeit innerhalb des ausgelieferten Ordners treffen
jetzt auf die Ablehnung des Build-Skripts ihrer Bibliothek, die sie nennen; der Test von `[patch]`
aus einem Ordner erwartet die neue Meldung. Ohne seinen Schutz scheitert der Test der unbenutzten
Abhängigkeit (die Antwort ist 500), der Test des gestoppten Analyseprozesses scheitert (der Ordner
bleibt), und die Tests der Befunde A und B scheitern auf 0.1.16, das die Bibliothek ablehnt. Der
Vergleich mit `cargo check -v` fand die beiden Einstellungen von cargo für unbenutzte
Abhängigkeiten. Die Korrekturen nach der unabhängigen Prüfung wurden jede in einem eigenen Bau
weggelassen, und der Test jeder scheiterte: zehn Schutzstellen in
`research/2026-12-05-local-library/results/mutations-delta.txt` und die zwei des neuen Namens in
`mutations-f1.txt` daneben. Dort ändert die alte Benennung allein keine Antwort, weil nichts von
einer Bibliothek behalten wird; ohne beide Schutzstellen scheitern alle fünf Tests, vier davon
Tests von Antworten, und die Zählung der behaltenen Funktionen scheitert, wenn nur die zweite
fehlt. Die Korrekturen der Delta-Prüfung wurden ebenso weggelassen, jede in einem eigenen Bau:
`research/2026-12-05-local-library/results/mutations-delta2.txt`.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` am 2026-12-05 von 21:27 bis 22:11
gemessen, auf dem Commit `14eee82`, bei einer Last von 0.12 bis 1.96, nach dem Neustart der Maschine
um 05:31 an diesem Tag; jede Wartezeit auf eine ruhige Maschine erreichte ihre Schwelle. Der
Benchmark, die ersten Starts und die Phasen `pause` und `pages` liefen abwechselnd gegen
`rusterpret` 0.1.16 wie von crates.io installiert, und die Phasen `interface` und `crates` liefen
danach abwechselnd dagegen. Nach der Messung änderte der Commit `1ab95cf`, wie die Befehlszeile
gelesen wird, einmal beim Start des Programms; dafür wurde keine Phase wiederholt. Die Zahlen stehen
mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md), die Rohausgabe liegt in
`research/2026-12-05-0.1.17/measurement/`.

- **Seiten antworten wie in 0.1.16.** Jede Zeile des Benchmarks bis auf zwei überlappte den Bereich
  von 0.1.16: Die Antwort mit einer Diagnose lag knapp darunter, 10.29 bis 10.35 ms gegen 10.36 bis
  10.56 ms, und der native Vergleich des Testprozesses knapp darüber. Fünf der elf Testprogramme
  antworteten als vorbereitete Seiten unterhalb des Bereichs von 0.1.16, und die sechs anderen
  überlappten ihn.
- **Die erste Anfrage nach einer Änderung einer kleinen Seite braucht 0.1 bis 0.2 ms mehr,** 6.805
  bis 7.335 ms gegen 6.650 bis 7.231 ms über die vier Wege der Schnittstelle, mit beiden Programmen
  abwechselnd: Jede Vorbereitung prüft die Seite jetzt auf das, was der Interpreter nicht so
  ausführen würde wie das native Programm. Eine Seite mit 196 Zeilen überlappte auf jedem Weg den
  Bereich von 0.1.16.
- **Ein Start auf einem Projekt mit `strsim` und eine Änderung seiner `Cargo.toml` brauchen etwa 10
  ms mehr,** 3 bis 4 Prozent: 273.82 bis 285.10 ms gegen 267.21 bis 272.82 ms für einen späteren
  Start, und 273.18 bis 276.23 ms gegen 263.63 bis 264.40 ms für eine Änderung von `Cargo.toml`, mit
  drei Programmen abwechselnd am 2026-12-06 um 04:21. Ein Server ohne die Schnittstelle fragt cargo
  jetzt nach der Tabelle `env` seiner Konfiguration, ein weiterer Prozess von cargo bei jeder
  Vorbereitung der Abhängigkeiten. Ein Build desselben Codes ohne diesen Aufruf brauchte 263.32 bis
  271.56 ms und 262.06 bis 265.42 ms (`measurement/crates-three-04-21/`). Der Aufruf bleibt in
  0.1.17, weil eine Seite, die nach einem Namen aus `[env]` fragt, ohne ihn einen anderen Wert
  bekäme als bei `cargo run`; eine Änderung der Seite bezahlt ihn nicht.
- **Eine frische Installation unter Linux** brauchte 45.8 bis 48.2 Sekunden einmalige Einrichtung,
  gegen 46.0 bis 48.4 Sekunden für 0.1.16, davon der Download der Toolchain 19.4 bis 21.0 s; der
  erste Start brauchte 14.4 bis 14.6 s. Es ist der dritte Durchgang dieser Phase, am 2026-12-06 von
  04:12 bis 04:16: Der erste traf auf einen langsamen Download und hatte seinen Ordner der
  Ergebnisse im Checkout, wo die Toolchain 24.7 MB größer ausfiel, und der zweite lief neben dem
  Build eines anderen Projekts bei einer Last von bis zu 7.46. `measure.py` hält jetzt an, wenn sein
  Ordner der Ergebnisse im Checkout liegt.
- **Das Programm ist 201,040 Bytes größer,** 2,146,264 Bytes gegen 1,945,224 Bytes von 0.1.16 wie
  installiert, 10.3 Prozent; der Build, der gemessen wurde, vor der letzten Änderung des Codes,
  hatte 2,141,872 Bytes.

Die lokale Bibliothek, die 0.1.16 nicht ausliefert, wurde getrennt gemessen. Auf der Linux-Maschine
(AMD Ryzen 9 3950X, 16 Kerne, 32 Threads, 60 GiB Speicher) am 2026-12-05 von 21:14 bis 21:16 bei
einer Last von 0.7 bis 1.2, Release-Bauten, 40 Anfragen jeder Art, eine nach der anderen, jede
Änderung unmittelbar vor ihrer Anfrage geschrieben, mit
`research/2026-12-05-local-library/probe.py`. Der Code von 0.1.17, wie er gemessen wurde, steht
neben `e8ab26d`, derselben Version vor den Ablehnungen von Assembler, festen Symbolnamen, nativen
Bibliotheken und den Kennzeichen der Standardbibliothek (`results/*-0.1.17.txt` und
`results/*-e8ab26d.txt`):

| Von der Änderung bis zur Antwort | 0.1.17 Median | p95 | `e8ab26d` Median | p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, unveränderte Anfrage | 0.5 ms | 0.7 ms | 0.4 ms | 0.6 ms |
| `project/`, Änderung einer Funktion der Bibliothek | 16.3 ms | 18.3 ms | 16.4 ms | 20.2 ms |
| `project/`, Änderung der Seite | 10.0 ms | 10.3 ms | 9.8 ms | 10.3 ms |
| `project/`, Änderung der `Cargo.toml`, mit cargo | 202.0 ms | 210.6 ms | 202.2 ms | 208.0 ms |
| eine Bibliothek mit 400 Funktionen, die Seite ruft 200: Änderung einer Funktion | 100.6 ms | 112.5 ms | 100.1 ms | 111.1 ms |
| dieselbe, Änderung der Seite | 18.5 ms | 19.2 ms | 18.5 ms | 19.6 ms |
| eine Seite mit `pxfm` 0.1.30 (3,715 KiB Rust), Änderung der Seite | 9.0 ms | 12.7 ms | 8.9 ms | 9.9 ms |
| eine Seite mit `linux-raw-sys` 0.12.1 (16,495 KiB), Änderung der Seite | 8.4 ms | 9.3 ms | 9.1 ms | 9.9 ms |

- **Was sich seit der Messung vor F1 geändert hat.** Gemessen auf `9c837b1` dauerte eine Änderung
  der Bibliothek 12.5 ms und eine Änderung der Seite 5.2 ms. Jetzt dauern sie etwa 16 und 10 ms,
  weil seit der Korrektur von F1 nichts von einer lokalen Bibliothek behalten wird: Jede
  Vorbereitung übersetzt erneut, was die Seite von der Bibliothek benutzt, auch wenn sich nur die
  Seite geändert hat. Bei einer Bibliothek mit 400 Funktionen, von denen die Seite 200 aufruft, sind
  das etwa 100 ms für eine Änderung der Bibliothek und 18.5 ms für eine Änderung der Seite.
  `e8ab26d` gibt schon diese Zahlen, die danach hinzugekommenen Prüfungen kosten also nichts
  Messbares.
- **Die Prüfung jeder Crate wird je Crate behalten.** Die erste Fassung der Prüfungen fragte bei
  jeder Vorbereitung die MIR jeder Funktion jeder Crate außerhalb der Toolchain ab: Eine Änderung
  der Seite mit `pxfm` dauerte 39.6 ms statt 9.0 ms, mit `linux-raw-sys` 18.0 ms statt 8.9 ms
  (`results/check-without-cache.txt`). Seitdem behält der Analyseprozess das Ergebnis jeder Crate
  unter ihrem Crate-Hash und prüft eine Crate erst wieder, wenn sich der Hash ändert, was bei einer
  lokalen Bibliothek bei jedem Übersetzen geschieht; die Seite wird jedes Mal geprüft. `pxfm` und
  `linux-raw-sys` sind die größten Crates im lokalen Cache von cargo ohne Build-Skript und ohne
  Abhängigkeiten.
- **Die erste Anfrage nach einem Start bezahlt diese Prüfung einmal.** Mit `pxfm` brauchte sie 315.8
  und 317.3 ms gegen 276.9 und 277.4 ms vor den Prüfungen, der Median von 15 Starts in zwei Runden,
  und mit `linux-raw-sys` 265.7 und 265.9 ms gegen 260.6 und 260.0 ms (`results/start-*.txt`).
- **Speicher** über 1,000 Änderungen einer Funktion der Bibliothek mit 400 Funktionen, auf demselben
  Bau (`results/memory.txt`): Der Server wuchs von 33,780 auf 34,756 KiB, der Analyseprozess von
  105,348 KiB auf 133,768 KiB nach 100 Änderungen und auf 135,212 KiB nach 1,000. Er wächst in den
  ersten 100 Änderungen um etwa 28 MB und danach kaum noch; die Ursache dieses Anstiegs wurde nicht
  untersucht. Die behaltenen Bibliotheksfunktionen blieben bei 980, und keine Antwort war falsch.
  Dasselbe Szenario über 100 Änderungen, nacheinander mit dem Release-Bau von `e8ab26d`, dem Stand
  vor den Prüfungen der Delta-Prüfung, und mit 0.1.17 (`results/memory-e8ab26d.txt`,
  `results/memory-0.1.17.txt`, Last 0.4 bis 1.1): Der Analyseprozess wuchs mit `e8ab26d` von
  104,264 auf 135,296 KiB und mit 0.1.17 von 98,492 auf 134,236 KiB. Der Anstieg bestand schon vor
  den Prüfungen und ihrem Zwischenspeicher, und 0.1.17 ändert ihn nicht.

### Überprüfung von 0.1.17

- 224 Tests in `tests/acceptance.rs`, alle unter Linux, und 2, die dort ignoriert werden und von
  `measure.py` laufen: der Benchmark und der Dauerlauf. 54 der 224 sind neu.
- `uv run --no-project testctl.py full` bestand auf einer isolierten Kopie des Commits `b5f6c3d`,
  mit gesetztem `RUSTERPRET_REFERENCE` und mit vorher geleertem Cache-Ordner der Kopie, sodass jeder
  Test einen ersten Start traf. Ausgeführt: Format und Lint des Programms, des Fuzz-Pakets und des
  Pakets des Gasts, die 224 Tests, dieselben Tests mit der Standardbibliothek von macOS, unter Linux
  interpretiert (222 bestanden, 2 ausgelassen, jeweils mit Begründung), der Test der Seite in Node
  (40 Prüfungen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33 Prüfungen über jeden
  Transport), der tiefe Zufallslauf mit dem neuen Seed 1797364875 und 20,000 Runden, in dem die
  dreizehn Seiten der Delta-Prüfung in elf Zuständen liefen, drei Minuten Fuzzing für jedes der vier
  Ziele (in diesem Budget nichts gefunden) und `cargo package`. Aus einem früheren Lauf übernommen:
  nichts. Übersprungen: Miri und Loom, weil das Skript in `src/` kein `unsafe`, keine Atomics und
  keine `UnsafeCell` fand. Unvollständig: nichts. Es ist kein Zeitplan eingerichtet, und der Lauf
  sagt das. Er lief am 2026-12-15, nachdem `main` mit der Aufnahme des Playgrounds vom Besitzer
  eingemischt war; ein Lauf auf `30823ad` hatte am 2026-12-06 bestanden. Seit `b5f6c3d` änderten
  sich nur die Changelogs und der Bericht in `research/`.
- Ein erster Lauf von `full`, auf `9e20259`, scheiterte im Bereich der Standardbibliothek von macOS:
  Drei der neuen Tests galten nur für Linux. Zwei fahren dort jetzt ein Gegenstück für macOS, ein
  Static in `__DATA,__mod_init_func` oder `__DATA,__mod_term_func`, das abgelehnt wird, und die
  Bibliothek `rt`, die die Toolchain von macOS nicht nennt; der dritte vergleicht mit
  `cargo check -v` für das Ziel und wird dort mit Begründung ausgelassen. Ist die Regel für die
  Sektionen von macOS aus dem Programm genommen, scheitert der erste von ihnen. Jeder andere Bereich
  dieses Laufs bestand.
- Eine unabhängige Prüfung las die Kandidaten der lokalen Bibliothek in mehreren Runden, mit eigenen
  Fällen und ohne den Code zu ändern, und der koordinierende Thread las danach jede Korrektur; was
  sie fanden, nennen die Abschnitte oben, jedes mit seinem Test. Die dreizehn Seiten der
  Delta-Prüfung bleiben als Tests in `tests/lab/` erhalten.
- Jeder Schutz, den „Tests“ und der Abschnitt zum Eintrag für die MCP Registry nennen, wurde einmal
  von Hand herausgenommen, und jedes Mal scheiterte ein Test (`mutations-*.txt` in
  `research/2026-12-05-local-library/results/` und `research/2026-12-05-0.1.17/registry/`).
- Die Messung lief wie oben beschrieben; alle ihre Läufe liegen in
  `research/2026-12-05-0.1.17/measurement/` und `research/2026-12-05-local-library/results/`.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ in der README lief am 2026-12-06 mit
  dem Programm des Commits `e222cae`, dessen Code der endgültige ist, und ergab das Ergebnis, das
  die Tabelle nennt (`research/2026-12-05-0.1.17/readme/`). Abgesehen von den Feldern `libraries`
  und `page`, die `describe` jetzt trägt, sind die Antworten der Seiten, der Formulare, der
  Schnittstelle und des Playgrounds gleich denen von 0.1.16.
- Der koordinierende Thread startete den Release-Build des endgültigen Codes am 2026-12-06 von Hand
  über MCP, mit der Befehlszeile des Eintrags in beiden Schreibweisen und eigenen Ports anstelle von
  `0`: `mcp <folder> --port <port>` und `mcp . --port=<port>` im Ordner der Seite. Jedes Mal nannte
  der Server 0.1.17, `about` nannte den Ordner, `write` legte eine Seite an, und `GET /?x=21`
  antwortete 200 mit `42`; `mcp . --api=true` endete mit der Aufrufhilfe und dem Exit-Code 2.
- Nicht gelaufen: alles auf einem Mac, darunter die Abnahme des ersten externen Crates dort, die der
  Auftrag vom 2026-12-05 an die erste Stelle setzt; ein Client unter Linux; das von GitHub
  installierte Plugin.
- Der Besitzer schrieb am 2026-12-15, dass keine Version mehr auf seine Freigabe wartet. 0.1.17
  hatte seit dem 2026-12-05 darauf gewartet und wurde an diesem Tag veröffentlicht; der Eintrag in
  der MCP Registry folgt der Veröffentlichung.

### Veröffentlichung von 0.1.17

Veröffentlicht am 2026-12-15: der Commit `58c0f9d` mit dem Tag `v0.1.17` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.17 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-05-0.1.17/publication/`):

- Der Einzeiler zur Installation aus der README, von GitHub geholt, installierte `rusterpret` 0.1.17 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 13.4 Sekunden, der Build 12.5 Sekunden. Der erste Start des installierten Befehls dauerte 15.3 Sekunden, bis die Adresse ausgegeben war, mit der Vorbereitung der Standardbibliothek. Danach lieferte er ein neues `hello.rs` aus: `42`, und `48`, nachdem `6 * 7` zu `6 * 8` geändert war. Der installierte Befehl hat 2,146,520 Bytes, 256 mehr als der Build im Checkout. Das wurde nicht untersucht.
- Eine lokale Bibliothek, mit dem installierten Befehl: eine Kopie von `research/2026-12-05-local-library/project/` aus dem frischen Klon unten. `rusterpret serve` bereitete die Abhängigkeiten in 214 ms vor, bevor es seine Adresse ausgab, und antwortete `1`; nachdem in `mylib/src/lib.rs` aus `self.start + 1` `self.start + 2` geworden war, mit unberührter Seite und ohne Neustart, antwortete es `2`. `cargo run` desselben Projekts gab `2` aus, und `1` mit der Bibliothek wie zuvor.
- Die Befehlszeile des Eintrags für die MCP Registry, mit dem installierten Befehl: `rusterpret mcp . --port=0` in diesem Projekt, über seine Standardeingabe befragt, nannte die Version 0.1.17, und `about` nannte den Ordner und eine Adresse mit einem Port, den das System gewählt hatte. `run` von `/` antwortete 200 mit `1`; nach `write` von `mylib/src/lib.rs` mit `self.start + 2` antwortete `run` 200 mit `2`, `describe` nannte die Abhängigkeiten `ready` mit der Bibliothek `mylib`, und ein `GET` an der Adresse von `about` antwortete `2`. `rusterpret serve` mit `--api=true` endete mit der Aufrufhilfe und dem Exit-Code 2.
- Eine Seite mit einem Static in `.init_array`, vom installierten Befehl ausgeliefert: 501 mit "a function the loader runs before main (`.init_array`), placed there by the static `START` of the page".
- Ein Update: dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.16 enthielt, ersetzte es in 15.1 Sekunden durch 0.1.17, der Build dauerte 14.1 Sekunden. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 23.0 Sekunden aus, während der Rechner bei einer Last von bis zu 18 lag, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.16 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der so installierte Befehl hat 2,146,520 Bytes, so viele wie der in ein leeres Verzeichnis installierte.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Voreinstellung machte, dann `rusterpret` 0.1.17. 58.4 Sekunden insgesamt, 12.6 Sekunden für den Build. Der Installer von rustup meldete wieder, dass das Home-Verzeichnis nicht das des Nutzers sei, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 14.7 Sekunden dauerte, und `hello.rs` antwortete `42`, dann `48`. Der dort installierte Befehl hat 2,150,344 Bytes, 3,824 mehr als der in ein leeres Verzeichnis installierte; auch das wurde nicht untersucht.
- Ein frischer Klon des Repositorys, bei `58c0f9d` mit dem Tag `v0.1.17`: Der installierte Befehl lieferte sein `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 224 bestandenen und 2 ignorierten Tests, in 102.9 Sekunden. Er lief einmal.
- Die README, die crates.io für 0.1.17 gerendert hat, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal, gefolgt von `<`.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf dem Rechner außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### Fehler in 0.1.17 und was sie gelehrt haben

- **Eine Marke aus dem, was beim vorigen Mal gelesen wurde, ist eine Vorhersage.** Der erste
  Kandidat benannte eine Bibliothek nach ihren Argumenten, ihrer ersten Datei und den Dateien, die sie
  beim vorigen Kompilieren gelesen hatte. Die unabhängige Prüfung nahm ein Modul hinein, heraus und
  mit einem anderen Rumpf wieder hinein: Das dritte Kompilieren hatte das Modul nicht gelesen, also
  bekam das vierte den Namen des zweiten, und die Seite antwortete `10`, wo `cargo run` `20` gibt.
  Regel: Ein Name, der für einen Inhalt stehen muss, wird nie aus einer Vermutung abgeleitet, was
  gelesen wird; er ist bei jedem Kompilieren neu, und was gelesen wurde, entscheidet nur, ob
  kompiliert wird.
- **Ein Name, für eine Identität gehalten.** Die Übersetzungen, die ein Analyseprozess behält,
  werden über den Symbolnamen gefunden, und der Symbolname eines Pfad-Pakets ändert sich nicht mit
  seinem Inhalt. Eine Bibliothek von crates.io konnte es nicht zeigen, weil eine andere Version
  ihren Namen ändert. Regel: Was ein Cache über einen Namen findet, braucht einen Namen, der sich mit
  dem ändert, was er enthält.
- **Eine Einstellung, dem Format zugerechnet, die nicht nur Format war.** Der erste Vergleich mit
  `cargo check -v` ließ `--force-warn=unused_crate_dependencies` als Teil des Formats der Meldungen
  weg. Die unabhängige Prüfung verlangte einen Test mit `#![deny(unused_crate_dependencies)]`, und
  er scheiterte: Die Einstellung entscheidet, ob ein Crate kompiliert, und sie tat es für Seiten
  seit 0.1.15. Regel: Was cargo an den Compiler gibt, kann Verhalten auch dort ändern, wo es wie ein
  Format der Ausgabe aussieht, daher bleibt eine Einstellung nur dann aus einem Vergleich heraus,
  wenn ein Test zeigt, dass ihr Weglassen nichts Beobachtbares ändert.
- **„Aus einem Ordner“ ist nicht „mit `path` genannt“.** Die erste Fassung hielt jedes Paket ohne
  Quelle in `cargo metadata` für eine lokale Bibliothek, auch eines, das `[patch]` aus einem Ordner
  nimmt, und der Test von `[patch]` antwortete mit dem gepatchten Code. Regel: Was das Projekt
  deklariert, entscheidet, nicht was den Metadaten fehlt.
- **Eine Frage an das Programm, gestellt an die Seite.** Ob das Programm einen eigenen Allokator
  hat, wurde allein die Funktionen der Seite gefragt, also wurde der Allokator einer Bibliothek
  still übergangen. Regel: Eine Eigenschaft des ganzen Programms wird jede Crate des Programms
  gefragt, so wie der Compiler fragt.
- **Was ein Schritt gibt, gibt er auch, wenn sein Ergebnis übernommen wird.** Eine übernommene
  Bibliothek gab ihre Datei und ihre Quellen zurück, aber nicht ihre Warnungen, also hing, was ein
  Programm über seinen Code erfuhr, davon ab, ob eine Bibliothek neu übersetzt worden war. Regel:
  Ein übernommenes Ergebnis bringt alles mit, was das erste Übersetzen brachte, auch seine
  Meldungen.
- **Was vor `main` läuft, wurde nie gefragt.** Seit 0.1.0 läuft eine Seite ab ihrem Einstiegspunkt,
  und niemand fragte, was ein natives Programm vor `main` oder danach ausführt. Ein Static in
  `.init_array` gab eine still falsche Antwort, in einer Seite wie in einer Bibliothek. Regel:
  Alles, was ein natives Programm außerhalb der aufgerufenen Funktionen tut, gehört zu den Fragen an
  eine neue Art von Code, der Lader wie der Allokator.
- **Ein Weg wurde gesperrt, die Frage nicht beantwortet.** Für die Funktion in `.init_array` wurde
  der eine bekannte Weg, Code vor `main` laufen zu lassen, ein Static, abgelehnt, und die Frage, was
  sonst Code dorthin legen kann, blieb unbeantwortet: Die Delta-Prüfung fand `global_asm!`, nackte
  Funktionen und feste Symbolnamen binnen einer Stunde. Regel: Wird eine Art stiller Abweichung
  gefunden, werden alle Wege dorthin aus der Quelle aufgezählt, bevor der erste gesperrt wird.
- **Eine Probe nach einem fehlgeschlagenen `cd` läuft im gemeinsamen Ordner.** Dreimal lief eine
  Probe im Ordner, den die Threads teilen, statt in ihrem eigenen: eine Seite des Prüf-Threads, die
  Datei, die `rustc -Zls` schreibt, wenn es abstürzt, und ein `cargo run`, das dort das Projekt
  baute. Jedes Mal war ein `cd` davor fehlgeschlagen, und die Shell startet jeden Befehl im
  gemeinsamen Ordner. Regel: Eine Probe nennt jeden Pfad absolut und gibt cargo `--manifest-path`,
  nie ein `cd` davor.
- **Der Ordner der Ergebnisse lag im Checkout.** `CONTRIBUTING.md` sagt, dass die Ergebnisse von
  `measure.py` außerhalb davon liegen; der Durchgang von 0.1.17 schrieb sie direkt nach `research/`.
  Die frische Installation dort fiel mit zwei Komponenten mehr aus, 24.7 MB, und die Phasen
  `install` und `crates` liefen noch einmal. Regel: `measure.py` hält an, wenn sein Ordner der
  Ergebnisse im Checkout liegt, und die Rohausgabe wird danach nach `research/` kopiert.
- **Ein neuer Test lief vor `full` nie für macOS.** `quick` fährt die Tests nur für Linux, deshalb
  trafen drei Tests, die eine Sektion von ELF, die Bibliotheken von Linux oder eine native Kontrolle
  nennen, erst im Lauf von `full` auf dem Kandidaten auf die Standardbibliothek von macOS, und die
  Regel für die Sektionen von macOS hatte gar keinen Test. Regel: Ein Test, der etwas von der
  Plattform nennt, eine Sektion, eine native Bibliothek oder eine native Kontrolle, läuft einmal mit
  `RUSTERPRET_TARGET=aarch64-apple-darwin`, wenn er geschrieben wird.
- **Eine Schutzstelle verdeckte den Verlust einer anderen.** Mit dem neuen Namen bei jedem
  Übersetzen blieben alle Tests grün, als die Regel für Typargumente in dem, was ein Analyseprozess
  behält, zurückgenommen wurde; erst mit einem festen Namen scheiterten 17 von 143 Vergleichen der
  Delta-Prüfung. Regel: Jede Schicht einer Abwehr bekommt einen Test, der sie allein laufen lässt.

## 0.1.16 (2026-12-05)

0.1.16 gibt einem Agenten drei Dinge, die er braucht, um Rusterpret über die Schnittstelle zu
steuern, die erste Priorität, die der Besitzer am 2026-12-04 gesetzt hat. Die Warnungen und die
Diagnosen des Compilers kommen als Daten, jede mit ihrer Datei, Zeile, Spalte, Stufe, ihrem Code und
Text und mit der vorbereiteten Version der Seite, zu der sie gehört. Welche Typen ein Parameter einer
Seite haben darf, steht vor der ersten Seite fest, in den Anweisungen des MCP-Servers, im Prompt
`new-page` und in den Beschreibungen von `describe` und `run`. Und ein Link, den eine Seite anlegt,
enthält kein `..` in seinem Ziel, sodass ihn kein Verschieben aus dem ausgelieferten Ordner
hinausführt; das schließt den Fall S3 der Prüfung von 0.1.15. Eine unabhängige Prüfung des ersten
Kandidaten fand vier weitere Dinge, die hier behoben sind: Ein harter Link, den eine Seite von einem
Link anlegte, konnte `..` enthalten, die Regel der Parameter versprach 128-Bit-Ganzzahlen, die der
Einstiegspunkt ablehnte, der Compiler schrieb für einen langen Typ eine Datei in sein Arbeitsverzeichnis,
auch in 0.1.15, und die Daten hatten eine Grenze der Zahl, aber keine der Größe. 0.1.16 wurde unter
Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) entwickelt und getestet, auf der Grundlage von
0.1.15.

### Warnungen und Diagnosen als Daten

Bis 0.1.15 gingen die Warnungen einer Seite, die der Compiler angenommen hatte, auf die
Standardfehlerausgabe des Servers und erreichten keine Antwort, und die Diagnose einer Seite, die
nicht kompilierte, war ein Text. Jetzt tragen `run`, `get` und `evaluate` neben `body` ein Feld
`diagnostics`, und `describe` trägt es ebenso, über die HTTP-API, MCP über HTTP und MCP über die
Standardeingabe gleich:

```json
{"version":1,"items":[{"level":"warning","code":"unused_variables","message":"unused variable: `unused`","file":"index.rs","line":2,"column":9,"end_line":2,"end_column":15,"notes":[{"level":"note","message":"`#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default"},{"level":"help","message":"if this is intentional, prefix it with an underscore"}]}],"truncated":false,"omitted":0}
```

- **Was ein Eintrag enthält:** die Stufe (`error` oder `warning`), den Code (den Lint, etwa
  `unused_variables`, oder den Code des Fehlers, etwa `E0308`), die Meldung, den Ort der ersten
  primären Spanne mit Zeile und Spalte, von 1 an gezählt, wie `rustc --error-format=json` sie zählt,
  und die Hinweise und die Hilfe des Compilers als Text. Kein Feld enthält eine Zeile Quelltext.
- **Welche Version:** `version` ist der Zähler, den `X-Rusterpret-Version` und die `version` von
  `describe` tragen. Eine Anfrage, die die Seite vorbereitet vorfindet oder auf eine Vorbereitung
  wartet, die eine andere Anfrage begonnen hat, bekommt dieselben Einträge ohne zweite Analyse.
  `evaluate` hat keinen vorbereiteten Stand, deshalb kommen seine Einträge ohne Version.
- **Wie viele:** höchstens 1,000, mit zusammen höchstens 128 KiB, so wie sie in JSON geschrieben
  werden, gezählt mit dem Encoder, der die Antwort schreibt, und jede Meldung und jeder Hinweis
  höchstens 4,096 Bytes JSON, gekürzt an einem Zeichen, mit der Zahl der weggelassenen Bytes am Ende.
  Danach `truncated`, und `omitted` zählt die weggelassenen Einträge. Eine Seite mit 10,000 Warnungen
  antwortet mit den ersten in weniger als 1 MB; eine Seite mit 1,000 Warnungen von je 100,000
  Zeichen, die die Prüfung schrieb und die beim ersten Kandidaten 100 MB in einer Antwort ergab,
  antwortet mit 127,879 Bytes. Mit `"`, `\`, einem Steuerzeichen oder `é` anstelle der Buchstaben,
  die JSON länger schreibt, brauchte eine Antwort der HTTP-API höchstens 259,050 Bytes und eine von
  MCP über HTTP, das das Ergebnis zweimal schreibt, höchstens 772,073 Bytes. Die Grenzen gelten dort,
  wo die Einträge entstehen, im Analyseprozess. Die erste Korrektur zählte die Bytes des Textes, und
  die Nachprüfung bekam mit Steuerzeichen Antworten von 1.8 MB über die HTTP-API und von 3.8 MB über
  MCP.
- **Orte außerhalb des ausgelieferten Ordners:** Eine Datei darin wird mit ihrem Pfad dort genannt.
  Eine Datei außerhalb wird mit einem Platzhalter genannt, `<toolchain>` für die Quellen der
  Standardbibliothek, `<cache>`, `<copy>` und `<cargo-home>` wie in den Meldungen von cargo seit
  0.1.15, und `<outside>` für jede andere.
- **Der Text bleibt.** Der Compiler schreibt seinen Text wie zuvor, und der Text in `body`, im
  Browser und auf der Standardfehlerausgabe des Servers ist der Text von 0.1.15, Byte für Byte, außer bei
  einem Text über 256 KiB und einem langen Typ, siehe unten. Der
  Analyseprozess gibt jede Diagnose an den bisherigen Emitter und zeichnet die Daten daneben auf,
  sodass der Compiler einmal läuft.
- **Die Reihenfolge** ist die, in der der Compiler die Einträge gemeldet hat. Zwischen verschiedenen
  Funktionen kann sie sich von einer Vorbereitung zur nächsten ändern, wie nativ auch: In sechs
  Läufen von `rustc` über dieselben zwei Dateien gab einer die Warnungen zweier Funktionen in einer
  anderen Reihenfolge.
- **Ein Makro eines anderen Crates:** Für einen Fehler darin nennen die Einträge die Stelle im Makro,
  wie `rustc --error-format=json` es tut, und der Text nennt die Stelle des Aufrufs.

### Der Text einer Diagnose

- **Höchstens 128 KiB, wie JSON sie zählt.** Der Analyseprozess behält den Text der Diagnosen einer
  Vorbereitung bis 128 KiB, so wie JSON ihn schreibt, Escapes eingeschlossen, und beendet ihn mit
  einer Zeile, die sagt, wie viele Bytes weggelassen wurden. Das
  gilt für `body`, für `report` und für die Standardfehlerausgabe des Servers. Bis 0.1.15 hatte der
  Text keine Grenze: Die Seite der Prüfung schrieb 100 MB davon. Mit dem ersten Kandidaten, der auch
  die Einträge ohne Grenze der Größe lieferte, maß die Prüfung bis zu 805 MB Speicher für den Server
  und seine Analyseprozesse; mit beiden Grenzen brauchte dieselbe Seite in einem Debug-Build höchstens
  141 MB.
- **Keine Datei für einen langen Typ.** Wo ein Typ für eine Zeile zu lang ist, schrieb der Compiler
  ihn ganz in eine Datei `rusterpret_source.long-type-<hash>.txt` im Arbeitsverzeichnis des
  Analyseprozesses, das der ausgelieferte Ordner ist, wenn der Server dort gestartet wird, auch mit
  Schnittstelle, und nannte die Datei in einem Hinweis. So war es in 0.1.15. Die Analyse läuft jetzt
  mit `-Zwrite-long-types-to-disk=no`, schreibt keine Datei, und die Diagnose gibt den Typ ganz an.
  Der Bericht, den der Compiler über einen eigenen internen Fehler schreibt,
  `rustc-ice-<time>-<process>.txt`: Den Haken, der ihn bei einer Panic des Compilers schreibt,
  installiert nur `rustc_driver::main`, das Rusterpret nicht aufruft, aber der Bericht verzögerter
  Fehler nimmt seinen Pfad in `compiler_entrypoint`, das Rusterpret aufruft, aus dem
  Arbeitsverzeichnis, wenn `RUSTC_ICE=0` nicht gesetzt ist. Der Analyseprozess startet damit.
  Gelesen in der Quelle, und kein interner Fehler wurde ausgelöst.

Die Lints laufen innerhalb der Abfrage `analysis` des Compilers, bevor Rusterpret das Programm
bekommt, gelesen in der Quelle des festgelegten Compilers, Commit `5f4effd57`. Der Name eines Lints
ist privat in dem Crate des Compilers, das die Diagnosen hält; Rusterpret nimmt ihn aus der eigenen
JSON-Form der Diagnose, die der Compiler erzeugt.

### Die Typen der Parameter vor der ersten Seite

`run` und `post` nehmen Ganzzahlen bis 64 Bit, `bool`, `&str` und `Option<&str>`. Bis 0.1.15 erfuhr
ein Agent
das aus dem 501 seiner ersten Seite mit einem anderen Typ: In der Abnahme vom 2026-12-04 schrieb
Claude Code `Option<String>` und korrigierte es nach der Antwort. Jetzt tragen die Anweisungen des
MCP-Servers, der Prompt `new-page` und die Beschreibungen von `describe` und `run` die Regel, aus
demselben Text gemacht wie die Antwort 501, sodass beide nicht voneinander abweichen können. Der
Skill des Plugins wiederholt sie nicht, weil er nur Claude Code mit dem Plugin erreicht. Der erste
Kandidat sagte „integer types“, und die Prüfung fand, dass `u128` und `i128` mit 501 antworten; die
Regel sagt jetzt „up to 64 bits“, und ein Test geht jeden Rand durch: Die Ganzzahltypen bis 64 Bit,
`bool`, `&str`, `&'static str` und `Option<&str>` laufen, während `u128`, `i128`, `String`,
`Option<String>`, `Option<u8>`, `char`, `f64` und `&mut str` mit 501 antworten. `&mut str` wurde
vorher angenommen, und nichts zeigte, dass eine Änderung des Arguments wie nativ wirkt.

### Ein Link, den eine Seite anlegt, enthält kein `..`

Ein Link, den eine Seite anlegt, muss beim Anlegen in den ausgelieferten Ordner führen. Ein Ziel mit
`..` führte hinaus, sobald die Seite den Link verschob oder eine Seite oder die Schnittstelle den
Ordner verschob, der ihn enthielt, und nur die Mauer bei jedem Zugriff lehnte ab, was draußen lag.
Jetzt kann eine Seite keinen Link anlegen, dessen Ziel `..` enthält, in keiner Schreibweise, die das
System gleich liest: `x/../y`, `./..`, `..` am Ende, mehrere Schrägstriche. Die Anfrage endet mit
501, wo natives Rust den Link anlegt. Ein relatives Ziel ohne `..` führt vom Ordner des Links
abwärts, und ein absolutes Ziel nennt einen Ort, sodass ein Link einer Seite nach keinem Verschieben
aus dem ausgelieferten Ordner hinausführt. Ein harter Link, den eine Seite von einem Link anlegt,
bekommt dieselbe Prüfung, weil er den Link mit seinem Ziel kopiert: Die Prüfung legte einen harten
Link vom Link des Entwicklers `a/up → ../c` an der Spitze des Ordners an, wo er sofort hinausführte.
Rusterpret lehnt einen Namen, den es schon gibt, mit `EEXIST` ab, wie natives Rust, bevor es
irgendetwas verlinkt. Ist die Quelle ein Link, liest und prüft es sein Ziel, bevor irgendetwas
angelegt wird, sodass ein Link mit `..` gar keinen Eintrag hinterlässt. Dann verlinkt es die Quelle unter einem eigenen Namen, der mit einem Punkt
beginnt, im selben Ordner, den bei eingeschalteter Schnittstelle weder eine Seite noch die
Schnittstelle erreicht, prüft diesen Eintrag, dessen Ziel sich nicht ändern kann, und verlinkt ihn
erst dann unter dem Namen, den die Seite verlangt hat. Die erste Korrektur prüfte den Eintrag unter
seinem endgültigen Namen, nachdem er angelegt war, und die Nachprüfung ließ ihn in diesem Moment von
einer Seite umbenennen: Einer von 1,000 Versuchen kam an der Prüfung vorbei. Eine zweite Runde
dieser Prüfung wechselte die Rechte des Ordners in einer Schleife, sodass der Name mit Punkt angelegt,
aber nicht entfernt werden konnte, und fand 92 bis 108 davon liegen gelassen, darunter Links mit
`..`; jetzt entsteht kein solcher Link, und ein Name mit Punkt, der sich nicht entfernen lässt, wird
im Log des Servers mit dem Fehler des Systems genannt. Ein Link des
Entwicklers, den eine Seite verschiebt, kann danach hinausführen, und die Mauer lehnt jeden Zugriff
über ihn ab.

- **Ebenfalls geschlossen:** ein Ziel mit `..` durch einen Ordner, den es noch nicht gibt. Eine
  Seite legte `x/../..` an, bevor es `x` gab, was die Prüfung bestand, weil das Ziel ins Leere
  führte, legte `x` an, und der Link führte ohne jedes Verschieben hinaus. Ein Test von 0.1.15 tat
  genau das und erwartete es.
- **Was bleibt:** Ein Link, den der Entwickler oder ein anderes Programm anlegt, darf `..` enthalten,
  und ein Link einer Seite darf durch ihn hindurchführen. Ein Test legt `a/b/d → ../../c` an, lässt
  eine Seite `a/b/p → d/x.txt` anlegen und `a/b` an die Spitze des Ordners verschieben; `p` führt
  dann über `d` hinaus, und jeder Zugriff über ihn wird abgelehnt, von der Seite, von der
  Schnittstelle und von einer Anfrage, wie zuvor.
- **Nicht übernommen:** das Verschieben eines Links durch eine Seite abzulehnen, wie `move` der
  Schnittstelle es tut. Mit der Regel schützt es nichts weiter, und es bräche, was nativ
  funktioniert: einen Link, der mit `fs::rename` auf einmal ersetzt wird. Auch das Verschieben eines
  Ordners abzulehnen, der einen Link mit `..` enthält, bräuchte vor jedem Verschieben eine Suche
  durch den ganzen Ordner, und eine zweite Anfrage könnte zwischen der Suche und dem Verschieben
  trotzdem einen Link darin anlegen.

### Das erste Crate über die Schnittstelle

Die Abnahme des ersten externen Crates über die Schnittstelle, `write` der geänderten Seite und
`run` mit `1` und dann `3` über die HTTP-API, MCP über HTTP und MCP über die Standardeingabe, läuft
seit 0.1.15 als Test. Sein `describe` prüft jetzt auch die Diagnosen der vorbereiteten Version.

### Tests

170 Tests. Neu:

- die Warnungen und die Diagnosen als Daten über die HTTP-API, MCP über HTTP und MCP über die
  Standardeingabe, jeweils verglichen mit `rustc --error-format=json` derselben Dateien: eine
  Warnung, drei Warnungen in zwei Dateien nach einer Änderung, zwei Läufe und ein `get`, die die
  Vorbereitung wiederverwenden, mit denselben Einträgen und derselben Version, ein Typfehler, zwei
  Fehler mit Hinweisen auf die Standardbibliothek und `evaluate` ohne Version;
- eine zweite Anfrage, die auf die Vorbereitung wartet, die die erste begonnen hat, mit denselben
  Einträgen und derselben Version;
- der Text einer Diagnose und einer Warnung gegen den Text, den 0.1.15 für dieselben Dateien gab;
- eine Seite mit 10,000 Warnungen;
- ein Modul, das mit `#[path]` aus einer Quelle der Standardbibliothek genommen wird und dessen Orte
  mit `<toolchain>` genannt werden, und im Test der Quelle einer Abhängigkeit ein Modul aus
  `strsim`, dessen 25 Warnungen `<outside>` nennen;
- die Regel der Parameter in den Anweisungen, im Prompt `new-page` und in den Beschreibungen von
  `describe` und `run`, über alle drei Wege, gegen den Text der Antwort 501;
- Links mit `..` in acht Schreibweisen, zwei Namen, die auf zwei Punkte enden, und ein Link einer
  Seite durch einen Link des Entwicklers, den ein Verschieben nach draußen kehrt;
- harte Links, die eine Seite von Links des Entwicklers anlegt: mit `..` an der Spitze des Ordners und
  in einem Unterordner, mit einem absoluten Ziel draußen und mit einem Ziel drinnen ohne `..`, das
  funktioniert;
- jeder Typ eines Parameters, den die Regel nennt oder der knapp jenseits davon liegt, jeweils
  ausgeführt oder abgelehnt;
- ein langer Typ in einer Diagnose, mit und ohne Schnittstelle, nach der der ausgelieferte Ordner
  keine neue Datei enthält;
- die Seite der Prüfung mit 1,000 Warnungen von je 100,000 Zeichen über alle drei Wege und ein Fehler
  von 400,000 Zeichen, jede Antwort unter 1 MiB;
- eine Meldung, die eine Datei im Cache-Ordner nennt, die die Daten als `<cache>/…` angeben;
- `"`, `\`, ein Steuerzeichen und `é` in einem Hinweis von 30,000 Zeichen, 300 Mal, über alle drei
  Wege, jede Antwort unter 1 MiB, mit gezählten Einträgen;
- 1,000 harte Links eines Links mit `..`, während eine Seite ihren Namen in einer Schleife umbenennt,
  von denen keiner angelegt wird, und sieben harte Links auf Namen, die es gibt oder nicht, beantwortet
  wie nativ;
- ein harter Link, der einem Link folgt (`AT_SYMLINK_FOLLOW`) und die Datei verlinkt, verglichen mit
  nativem Rust;
- 300 harte Links eines Links mit `..` und 300 einer Datei, während eine Seite die Rechte ihres
  Ordners in einer Schleife wechselt, wonach kein Name mit Punkt ein Link ist und jeder übrige im Log
  steht.

Geändert: Der Test zu S3 aus 0.1.15 legt seine Links als Entwickler an und prüft, dass eine Seite
für sie 501 bekommt; der Test eines Links, den eine Seite anlegt, während ein Lesen angehalten ist,
erwartet das 501; `files.rs` bekommt den Link nach oben in seinem Fall 27 vom Test, als Link des
Entwicklers, und nimmt in seinem Fall 28 absolute Ziele. Der Test einer `Cargo.toml`, die angelegt,
geändert und entfernt wird, zählte die Zeilen des Logs sofort nach einer Antwort, während die Zeile,
die er zählte, erst geschrieben wird, nachdem der Zustand freigegeben ist; er wartet jetzt auf die
Zeile. Er scheiterte einmal in `quick`, während 0.1.16 gebaut wurde, ohne eine Änderung des Codes,
den er prüft.

Jeder neue Test scheitert gegen einen Build, dem sein Schutz fehlt: Einträge nur für die Anfrage,
die vorbereitet hat, keine Version, keine Grenze, keine Platzhalter, der Pfad einer Datei außerhalb
anstelle von `<outside>`, keine Platzhalter in einer Meldung, ein Text-Emitter, der die Zeile zu
`--explain` weglässt, eine alte Kopie der Regel in den Anweisungen, keine Regel im Prompt, die
Prüfung auf `..` nur im ersten Teil des Ziels, keine Prüfung eines harten Links, `&mut str`
angenommen, 128-Bit-Ganzzahlen angenommen, die langen Typen in eine Datei geschrieben, jede der drei
Grenzen in Bytes angehoben, die Grenzen in Bytes des Textes statt in JSON gezählt, die Prüfung eines
harten Links, nachdem er seinen Namen bekommen hat, die Prüfung der Quelle eines harten Links, bevor
etwas angelegt wird, und die Zeile des Logs zu einem Rest.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` am 2026-12-05 von 16:42 bis 17:34
gemessen, auf dem Commit `a97e2db`, dessen Programm das veröffentlichte ist, bei einer Last von 1.17
bis 4.47, nach einem Neustart der Maschine um 05:31 an diesem Tag. Der Benchmark, die ersten Starts
und die Phasen `pause` und `pages` liefen abwechselnd gegen `rusterpret` 0.1.15 wie von crates.io
installiert. Während des Benchmarks nahm ein Lauf von Miri eines anderen Agenten etwa einen
Prozessor. Die Zahlen stehen mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md), die Rohausgabe
liegt in `research/2026-12-05-0.1.16/measurement/`.

- **Seiten antworten wie in 0.1.15.** Jede Zeile des Benchmarks überlappte den Bereich von 0.1.15;
  die Antwort mit einer Diagnose lag an seinem oberen Ende, 10.45 bis 10.64 ms gegen 10.34 bis 10.47
  ms.
- **Die vier Wege der Schnittstelle:** Im Durchgang, von 17:15 bis 17:20, brauchte die erste Anfrage
  nach einer Änderung der kleinen Seite 20.3 bis 25.8 ms; jeder Lauf danach und beide Programme
  nebeneinander brauchten etwa 7 ms. Die Phase maß das Speichern und die Anfrage zusammen. In der
  Phase `install` desselben Durchgangs brauchte das Speichern einer kleinen Datei in ihrem ersten
  Lauf im Median 19.7 ms und in den beiden danach 0.15 ms; die Phase `interface` selbst trennte sie
  nicht. Jetzt tut sie es, und ein Lauf mit der Trennung ergab 6.7 bis 7.6 ms für die kleine Seite,
  davon 0.1 bis 0.5 ms für das Speichern. Warum ein Speichern in diesem Zeitfenster etwa 20 ms
  brauchte, ist nicht bestimmt.
- **Ein Projekt mit `strsim`:** In einem Lauf der Phase allein um 19:20 brauchten die späteren
  Starts 259 bis 265 ms und eine Änderung der `Cargo.toml` 260 bis 263 ms, wie in 0.1.15, und eine
  Änderung der Seite 6.88 bis 7.23 ms, gegen 7.03 bis 7.08 ms. Im Durchgang, im Zeitfenster des
  langsamen Speicherns, brauchte eine Änderung der Seite 22.0 bis 24.8 ms.
- **Eine frische Installation unter Linux** brauchte 46.0 bis 48.4 Sekunden einmalige Einrichtung,
  gegen 42.9 bis 44.3 Sekunden für 0.1.15, davon den Download der Toolchain 20.6 bis 22.6 s; der
  erste Start brauchte 14.3 bis 14.6 s.
- **Das Programm ist 63,760 Bytes größer,** 1,945,056 Bytes gegen 1,881,296 Bytes von 0.1.15 wie
  installiert, 3.4 Prozent.

### Überprüfung von 0.1.16

- 170 Tests in `tests/acceptance.rs`, alle unter Linux, und 2, die dort ignoriert werden und von
  `measure.py` laufen: der Benchmark und der Dauerlauf.
- `uv run --no-project testctl.py full` bestand auf einer isolierten Kopie des Commits `2c629d6`,
  mit gesetztem `RUSTERPRET_REFERENCE` und mit vorher geleertem Cache-Ordner der Kopie, sodass jeder
  Test einen ersten Start traf. Ausgeführt: Format und Lint des Programms, des Fuzz-Pakets und des
  Pakets des Gasts, die 170 Tests, dieselben Tests mit der Standardbibliothek von macOS, unter Linux
  interpretiert (169 bestanden, einer mit Begründung ausgelassen), der Test der Seite in Node (40
  Prüfungen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33 Prüfungen über jeden
  Transport), der tiefe Zufallslauf mit dem neuen Seed 1796492104 und 20,000 Runden, drei Minuten
  Fuzzing für jedes der vier Ziele (in diesem Budget nichts gefunden) und `cargo package`. Aus einem
  früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, weil das Skript in `src/` kein
  `unsafe`, keine Atomics und keine `UnsafeCell` fand. Unvollständig: nichts. Es ist kein Zeitplan
  eingerichtet, und der Lauf sagt das. Seit `2c629d6` änderten sich nur Dokumente und die Rohdaten
  in `research/`.
- Eine unabhängige Prüfung las den ersten Kandidaten `d3216c1` mit eigenen Fällen und fand die vier
  Dinge, die dieser Abschnitt als Befunde der Prüfung nennt; eine zweite Runde las `92bf313` und fand,
  dass die Grenzen Bytes des Textes zählten und dass ein harter Link vor seiner Prüfung umbenannt
  werden konnte; eine dritte Runde las `79098f4` und fand die Namen mit Punkt, die liegen blieben,
  während sich die Rechte eines Ordners änderten. Jedes ist mit einem Test behoben; der koordinierende
  Thread las die letzte Korrektur, `9c4356e`. Die Fälle der Prüfung dienten als Vorlagen der Tests.
- Jeder Schutz, den „Tests“ nennt, wurde einmal von Hand herausgenommen, und sein Test scheiterte
  jedes Mal.
- Die Grenzen dessen, was cargo einem Crate gibt, die die README nennt, liefen gegen `cargo run`
  derselben Projekte mit dem Programm von 0.1.16 und mit 0.1.15 wie installiert, mit denselben
  Antworten in beiden (`research/2026-12-05-0.1.16/probes/`).
- Die Messung lief mit `measure.py` am 2026-12-05 von 16:42 bis 17:34, wie oben beschrieben, und
  die Phase `interface` lief bis 18:31 noch viermal, um zu finden, was sie langsam machte, und die
  Phase `crates` um 19:20 noch einmal allein; alle Läufe liegen in
  `research/2026-12-05-0.1.16/measurement/`.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ in der README lief mit dem Programm
  des Commits `a97e2db`, dessen Code der endgültige ist, und ergab das Ergebnis, das die Tabelle
  nennt; `cargo package` und die Installation des gepackten Crates liefen auf den Dokumenten des
  Endkandidaten. Die Zeiten in der Tabelle nennen die Last, wo sie hoch war. Auf der Linux-Maschine
  nicht wiederholt: eine Seite im Browser öffnen, wofür sie keinen Browser hat, und die zwei Befehle
  des Abschnitts für Assistenten, für die dort keiner der beiden Clients angemeldet ist.
- Auf dem Mac lief nichts von 0.1.16, weil der Prüfrechner nicht verfügbar war. Dort zu prüfen: die
  170 Tests, darunter der harte Link, der einem Link folgt, dessen Seite die Konstanten von macOS
  nutzt, und die harten Links von Links, deren Quelle macOS folgt, wenn sie auf einen Schrägstrich
  endet; die Diagnosen als Daten über die drei Wege; der Einzeilen-Installer und der erste Start.
  Die Prüfungen von 0.1.13 bis 0.1.15 auf dem Mac so, wie ein Nutzer sie installiert, und die Abnahme
  des ersten externen Crates dort stehen weiter aus, Letztere nach der Reihenfolge vom 2026-12-05
  zuerst.
- Nicht gelaufen: ein Client unter Linux, das Plugin von GitHub installiert, eine Einreichung bei
  einem Verzeichnis und alles auf dem Mac.

### Veröffentlichung von 0.1.16

Veröffentlicht am 2026-12-05: der Commit `379af67` mit dem Tag `v0.1.16` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.16 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-05-0.1.16/publication/`):

- Der Einzeiler zur Installation aus der README, von GitHub geholt, installierte `rusterpret` 0.1.16 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 12.2 Sekunden, der Build 10.9 Sekunden. Der erste Start des installierten Befehls dauerte 14.8 Sekunden, bis die Adresse ausgegeben war, mit der Vorbereitung der Standardbibliothek. Danach lieferte er ein neues `hello.rs` aus: `42`, und `48`, nachdem `6 * 7` zu `6 * 8` geändert war. Der installierte Befehl hat 1,945,224 Bytes, 168 mehr als der Build im Checkout. Das wurde nicht untersucht.
- Das Projekt mit `strsim`, mit dem installierten Befehl: eine Kopie von `research/2026-12-04-first-crate/project/` aus dem frischen Klon weiter unten, mit einem Cargo-Home, das crates.io aus `tests/crates/` des Klons nimmt. `rusterpret serve` bereitete die Abhängigkeiten in 473 ms vor, bevor es seine Adresse ausgab, antwortete `1` und `3`, nachdem `index-two.rs` über `index.rs` kopiert war, ohne Neustart. `rusterpret mcp` auf demselben Projekt, über seine Standardeingabe: `run` von `/` antwortete 200 mit `1`; nach `write` von `index.rs` mit dem Inhalt von `index-two.rs` antwortete `run` 200 mit `3`, und `describe` nannte die Abhängigkeiten `ready` mit `strsim 0.11.1` und trug `diagnostics` ohne Eintrag, für die Version 2 der Seite.
- Eine Seite mit einer ungenutzten Variablen, mit `--api` vom installierten Befehl ausgeliefert: `run` über die HTTP-API antwortete 200 mit dem Rumpf `42` und einem Eintrag in `diagnostics`, der Warnung `unused_variables` in `warn.rs` in Zeile 2, Spalte 9, und `GET` antwortete `42`. Das installierte 0.1.15 antwortete auf dasselbe `run` mit dem Rumpf `42` und ohne `diagnostics`.
- Ein Update: dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.15 enthielt, ersetzte es in 11.1 Sekunden durch 0.1.16, der Build dauerte 10.5 Sekunden. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 14.6 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.15 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der so installierte Befehl hat 1,945,224 Bytes, so viele wie der in ein leeres Verzeichnis installierte.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Voreinstellung machte, dann `rusterpret` 0.1.16. 32.3 Sekunden insgesamt, 11.0 Sekunden für den Build. Der Installer von rustup meldete wieder, dass das Home-Verzeichnis nicht das des Nutzers sei, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 14.5 Sekunden dauerte, und `hello.rs` antwortete `42`, dann `48`. Der dort installierte Befehl hat 1,949,112 Bytes, 3,888 mehr als der in ein leeres Verzeichnis installierte; auch das wurde nicht untersucht.
- Ein frischer Klon des Repositorys, bei `379af67` mit dem Tag `v0.1.16`: Der installierte Befehl lieferte sein `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 170 bestandenen und 2 ignorierten Tests, in 83.8 Sekunden. Er lief einmal.
- Bevor der Eintrag für die MCP Registry eingereicht wird: Die README, die crates.io für 0.1.16 gerendert hat, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal, gefolgt von `<`, und `mcp-publisher validate` 1.8.21 fand die `server.json` des Tags `v0.1.16` gültig, mit der Version 0.1.16. Eingereicht wurde nichts.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf dem Rechner außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### In 0.1.16 noch nicht unterstützt

Alles, was für 0.1.15 aufgeführt ist, gilt weiter. Dazu:

- **Ein Link mit `..` in seinem Ziel, den eine Seite anlegt,** auch als harter Link eines Links. Er
  wird mit 501 beantwortet.
- **Parameter von 128-Bit-Ganzzahltypen und vom Typ `&mut str`.** Sie werden mit 501 beantwortet.
- **Was cargo einem Crate gibt und die Seite nicht bekommt,** wie in 0.1.15: die Variablen von
  cargo, die `rustflags` und `[env]` einer Konfiguration, ein Profil und `[lints]`; drei davon
  antworten mit 200 und einem anderen Wert als `cargo run`. Dazu eine Diagnose, die nach einem
  doppelt gefundenen Modul bleibt, ein `build.rs`, das nach dem Start erscheint, und ein Crate, das
  `unused_crate_dependencies` verbietet. Die README nennt sie.
- **Ein `#[global_allocator]`, den eine Abhängigkeit festlegt,** wie in 0.1.15: Die Seite
  antwortet mit 200 und einem anderen Wert als `cargo run`.
- **Der Browser zeigt nichts von einer Warnung.** Was er zeigen soll, ist nicht entschieden.
- **Die Befunde eines 501** (ein Konstrukt, das der Interpreter nicht ausführen kann, mit Zeile und
  Spalte) sind ein Text, keine Daten.
- **Gekürzte Typnamen in Diagnosen.** Rusterpret nennt `std::string::String`, wo `rustc` `String`
  schreibt, weil sein Compiler ohne die Einstellung gestartet wird, die sie kürzt, und eine Änderung
  den Text ändern würde.

### Fehler in 0.1.16 und was sie gelehrt haben

- **Eine Prüfung im Moment, in dem ein Link angelegt wird, galt für diesen Moment.** Ein Ziel, das
  ins Leere führte, bestand die Prüfung, und `x/../..` führte hinaus, sobald die Seite `x` anlegte;
  ein Test von 0.1.15 erwartete das sogar als natives Verhalten. Regel: Eine Eigenschaft eines Links,
  die später gelten muss, ist eine Eigenschaft seines Textes, hier kein `..`, nicht dessen, wohin er
  beim Anlegen führt.
- **Ein offener Punkt, der erledigt war.** „Open work“ nannte die zweite Abnahme des ersten Crates
  über die Schnittstelle als offen, obwohl 0.1.15 ihren Test ausgeliefert hatte; die Arbeit begann
  mit dem Lesen der Tests und fand ihn. Regel: Bevor ein offener Punkt gebaut wird, werden die Tests
  nach ihm durchsucht.
- **Ein Test las das Log eines anderen Threads sofort.** Der Test einer `Cargo.toml` zählte eine
  Zeile, die der Thread von cargo schreibt, nachdem er den neuen Zustand freigegeben hat, sodass
  eine Anfrage ihre Antwort bekommen konnte, bevor die Zeile im Log stand. Regel: Ein Test, der
  liest, was ein anderer Thread schreibt, wartet darauf, mit einer Grenze.
- **Der Vergleich mit nativem Rust zeigte eine Einstellung unseres eigenen Treibers.** Die
  Diagnosen von Rusterpret nennen Typen mit ihrem ganzen Pfad, weil seine Callbacks
  `trimmed_def_paths` nicht setzen, wie der Treiber von `rustc` es tut; das fiel erst auf, als die
  Daten mit `rustc --error-format=json` verglichen wurden. Regel: Ein Format, das der Compiler
  erzeugt, wird mit demselben Format von `rustc` verglichen, Feld für Feld.
- **Eine Reihenfolge, die für fest gehalten wurde.** Der erste Vergleich scheiterte, weil `rustc`
  selbst die Warnungen zweier Funktionen in einem anderen Lauf in anderer Reihenfolge gab. Regel:
  Was der Compiler nicht verspricht, vergleicht ein Test nicht.
- **Eine Regel an einer von zwei Türen.** Die Prüfung auf `..` saß in `symlink`, und `hard_link` legt
  ebenfalls einen Link an, wenn seine Quelle einer ist; die Prüfung kam sofort daran vorbei. Regel:
  Eine Regel darüber, was existieren darf, wird an dem geprüft, was angelegt wurde, bei jedem Aufruf,
  der es anlegen kann, über eine Funktion.
- **Ein Text versprach mehr, als die Prüfung annahm.** Die Regel sagte „integer types“, der
  Einstiegspunkt nahm höchstens 64 Bit, und `&mut str` wurde ohne ein Wort angenommen. Regel: Der Text
  einer Regel und die Prüfung kommen von einer Stelle, und ein Test geht die Ränder beider durch.
- **Der Compiler schrieb in den ausgelieferten Ordner, in einer veröffentlichten Version.** Ein langer
  Typ ging in eine Datei im Arbeitsverzeichnis des Analyseprozesses; 0.1.15 und die Versionen davor
  taten das, die Prüfung fand es. Regel: Jede Datei, die ein vom Server gestartetes Werkzeug schreiben
  kann, wird in der Quelle des Werkzeugs nachgesehen, und ein Test listet den Ordner nach dem Lauf.
- **Eine Grenze der Zahl ist keine Grenze der Größe.** Der erste Kandidat gab höchstens 1,000
  Einträge, jeden so lang, wie der Compiler ihn machte, und die Prüfung brachte 100 MB in eine
  Antwort. Regel: Was für ein Programm begrenzt wird, wird in Bytes begrenzt, dort, wo es entsteht.
- **Eine Grenze, in anderen Bytes gezählt als die Antwort.** Die erste Korrektur zählte die Bytes des
  Textes, während die Antwort sie escaped schreibt, und MCP zweimal; Anführungszeichen und
  Steuerzeichen machten eine Antwort dreimal so lang wie die Grenze. Regel: Eine Grenze einer Antwort
  wird mit dem Encoder gezählt, der die Antwort schreibt, für jeden Weg, den sie nimmt.
- **Eine Prüfung nach dem Anlegen, unter dem endgültigen Namen.** Die erste Korrektur legte den
  harten Link unter dem Namen an, den die Seite verlangte, und prüfte ihn dort, und eine zweite Seite
  benannte ihn in diesem Moment um. Regel: Was eine Seite erreichen darf, wird geprüft, bevor es einen
  Namen bekommt, den die Seite erreichen kann.

## 0.1.15 (2026-12-04)

0.1.15 führt Seiten aus, die eine Bibliothek von crates.io aufrufen. Ein ausgelieferter Ordner mit
einer `Cargo.toml` und einer `Cargo.lock` ist ein Projekt: cargo bereitet seine Abhängigkeiten mit
ihrer MIR vor, offline und ohne ihren Code auszuführen, und der Interpreter führt sie aus, wie er
die Seite ausführt. Die Seite des Projekts des Debuggers ruft `strsim` 0.11.1 auf, antwortet `1` und
nach einer Änderung `3`, wie dasselbe Projekt nativ, ohne Neustart. Eine unabhängige Prüfung des
ersten Kandidaten fand fünf Wege an seinen Prüfungen vorbei, zwei davon über die Schreibweise von
`Cargo.toml` und `Cargo.lock`; die Prüfungen von Text sind entfernt, und gebaut wird jetzt, was
cargo selbst plant. Zwei weitere Runden der Prüfung lasen die Korrekturen und fanden, dass die erste
von ihnen außerhalb des Cache-Ordners schrieb. 0.1.15 wurde unter Linux (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04) entwickelt und getestet, auf der Grundlage von 0.1.14.

### Eine Bibliothek von crates.io

Der Auftrag des Besitzers vom 2026-12-04 nannte den Nachweis: ein Projekt mit einer `Cargo.toml`,
einer `Cargo.lock` und einer gewöhnlichen Bibliothek, einmal ausgeliefert, eine Seite, die die
Bibliothek aufruft, eine Änderung, ein Neuladen und der zweite Wert aus der Bibliothek ohne
Neustart. Das Projekt ist das des Debuggers, in `research/2026-12-04-first-crate/project/`,
unverändert. Seine Seite gibt `strsim::hamming("café", "cafe")` als `i32` zurück, `1`, und nach der
Änderung `strsim::hamming("café", "Kanu")`, `3`. Ein Test führt dasselbe Projekt nativ mit
`cargo run` aus und vergleicht, über HTTP, über die HTTP-API, über MCP über HTTP und über MCP über
die Standardeingabe (`write` und `run`).

- **Wenn der Server auf einem Projekt startet,** bereitet er die Abhängigkeiten vor, nachdem er den
  Port geöffnet hat und bevor er seine Adresse ausgibt, wie er die Standardbibliothek vorbereitet.
  Die erste Anfrage wartet nicht auf sie.
- **Was cargo tut:** `cargo metadata`, `cargo check --unit-graph` und `cargo check` der Toolchain
  von Rusterpret, mit `-Zalways-encode-mir` und `--sysroot` der vorbereiteten Standardbibliothek,
  sodass die `.rmeta` jeder Abhängigkeit die MIR ihrer Funktionen trägt. Eine Seite wird mit
  `--extern` für jede direkte Abhängigkeit analysiert, mit `-L dependency=` für deren
  Abhängigkeiten, der Edition ihres Pakets und seinen Features. Der Interpreter behandelt die
  Funktionen einer Abhängigkeit als Bibliotheksfunktionen, behält sie für die nächste Vorbereitung
  wie die der Standardbibliothek und führt ihre MIR aus, wie sie ist: Das Profil dev übersetzt sie
  mit `mir-opt-level` 1 ohne Inlining, in der Form einer Seite, mit den Überlaufprüfungen eines
  nativen `cargo run`.
- **Eine Änderung einer Seite bereitet nur die Seite vor;** cargo läuft nicht. Eine Änderung von
  `Cargo.toml`, `Cargo.lock` oder einer Konfigurationsdatei von cargo bereitet die Abhängigkeiten
  erneut vor, und die nächste Anfrage wartet darauf innerhalb der Grenze einer Analyse
  (`--analysis-limit`); an der Grenze bekommt sie eine 503 mit dem Grund, und die Vorbereitung läuft
  für eine spätere Anfrage weiter. Eine entfernte `Cargo.toml` macht den Ordner wieder zu einem ohne
  Abhängigkeiten. Eine gescheiterte Vorbereitung bleibt bestehen, bis sich eine dieser Dateien
  ändert oder der Server startet, und ihre Meldung sagt das.
- **`describe`** nennt den Zustand der Abhängigkeiten (`none`, `preparing`, `ready` oder die Art des
  Fehlers) und ihre Pakete.
- **Offline.** Jeder Aufruf von cargo läuft mit `--frozen`. Rusterpret lädt nichts herunter; eine
  Quelle, die im Cargo-Home fehlt, wird mit 500 und dem Rat beantwortet, `cargo fetch` auszuführen.

### Was entscheidet, was gebaut wird

Cargo läuft nur auf einer privaten Kopie genau der `Cargo.toml` und `Cargo.lock`, die Rusterpret
gelesen hat, in seinem Cache-Ordner, mit keiner anderen Datei als einer leeren `src/lib.rs` an
festem Pfad, und das Ergebnis wird unter einer Marke dieser Bytes behalten. Für ein Projekt läuft
höchstens ein cargo; ein neuerer Stand beendet die Prozessgruppe eines älteren Laufs. Vor
`cargo check` nennt `cargo check --unit-graph` auf derselben Kopie jede Einheit, die es bauen würde,
ohne eine zu bauen, und Rusterpret lehnt mit 501 ab:

- eine Einheit, die ein Build-Skript ausführt, ein prozedurales Makro und jede Einheit, die für den
  Rechner selbst gebaut wird, weil `cargo check` sie nativ ausführen würde;
- eine andere Quelle als crates.io: git, eine andere Registry, eine Pfad-Abhängigkeit, auch
  innerhalb des ausgelieferten Ordners, und ein Paket, das `[patch]` oder `[replace]` aus einem
  Ordner nimmt;
- ein Projekt innerhalb des Workspace eines darüberliegenden Ordners und einen Workspace mit
  weiteren Mitgliedern.

Jeder Aufruf beginnt mit `-Zallow-features=`, sodass cargo jedes `cargo-features` eines Manifests in
jeder Schreibweise ablehnt und die leere Liste an rustc weitergibt, und er setzt mit `--config`
dreizehn Felder von `[unstable]` auf false, darunter `codegen-backend`, `profile-rustflags`,
`host-config` und `target-applies-to-host`, die eine Konfiguration sonst einschalten könnte: Ein
Profil könnte rustc eine Bibliothek mit nativem Code laden lassen, während es nur prüft, und ein
Host könnte einen anderen Linker bekommen. `RUSTC_WRAPPER` und `RUSTC_WORKSPACE_WRAPPER` sind leer,
`RUST_TARGET_PATH` nennt einen leeren Ordner von Rusterpret, und der Linker des Hosts ist ein
Programm, das es nicht gibt, sodass kein Build-Skript und kein prozedurales Makro gelinkt werden
kann, selbst wenn eine Prüfung eines übersähe. Solange die Schnittstelle eingeschaltet ist, bekommt
cargo keine Umgebung außer `PATH`, `HOME` und `TMPDIR`, und `cargo config get unstable` lehnt eine
Einstellung ab, die nicht wahr oder falsch ist, etwa `build-std`. Die Quellen in cargo `ede6cefea`
und rustc `5f4effd57` für jedes davon stehen in `CONTRIBUTING.md` unter "Decisions so far".

Ohne die Schnittstelle vertraut Rusterpret der Konfiguration und der Umgebung des Entwicklers, wie
dessen eigenes `cargo build` es tut. Mit der Schnittstelle schützt es gegen das, was ein Programm
oder eine Seite schreiben kann: die Dateien ohne Punkt im ausgelieferten Ordner. Dann erreicht die
Meldung von cargo weder die Antwort noch das Protokoll, das die Schnittstelle ausgibt, weil cargo
die Dateien zitiert, die es liest, und eine Pfad-Abhängigkeit es eine `Cargo.toml` außerhalb des
ausgelieferten Ordners lesen lassen kann; die Antwort nennt die Art des Fehlers, den Rat und die
Datei im Cache-Ordner, die die Meldung enthält. Der Server startet nicht, wenn der ausgelieferte
Ordner im Cache-Ordner liegt oder der Cache-Ordner im ausgelieferten Ordner unter einem ersten Namen
ohne Punkt; unter einem ersten Namen mit Punkt, wie `~/.cache/rusterpret`, wenn der Home-Ordner
ausgeliefert wird, erreicht ihn weder die Schnittstelle noch eine Seite. Die Regel gilt für den Pfad
mit aufgelösten Links; führt ein Link auf dem Weg noch ins Leere oder folgt `..` auf einen Ordner,
den es noch nicht gibt, startet der Server nicht, und sobald der Cache-Ordner angelegt ist,
vergleicht er noch einmal. Legt ein anderer Server den Cache-Ordner an, während die Prüfung seinen
Pfad ansieht, sieht die Prüfung noch einmal hin; ein Pfad, der sich bei ihrem letzten Blick immer
noch ändert, beendet den Start mit Exit-Code 1 und dem Rat, noch einmal zu starten. Der
Cache-Ordner, der geprüft wurde, ist der, der benutzt wird: Nach der Prüfung wird sein Pfad einmal
aufgelöst, und der Prozess benutzt nur diesen Pfad. Ein geschriebener Pfad, der durch einen Ordner
oder einen Link im sichtbaren Teil des ausgelieferten Ordners führt, wird abgelehnt, weil ein
Programm sonst bestimmen könnte, wohin der nächste Start den Cache legt. Einem Link auf dem Pfad
wird durch jede Station seines Ziels gefolgt, und Links, die aufeinander führen, beenden den Start.
Eine Antwort und das Protokoll der Schnittstelle nennen den Cache, die Kopie und das Cargo-Home mit
Platzhaltern, und eine Ablehnung nennt kein Paket, das eine Pfad-Abhängigkeit ist, ob innerhalb oder
außerhalb des ausgelieferten Ordners. Die Art eines Fehlers verrät einem Programm weiterhin, ob ein
Pfad, den es gewählt hat, eine `Cargo.toml` enthält, die cargo lesen kann, eine, die es nicht lesen
kann, oder keine.

### Der Playground und eine einzelne Datei

Eine Sitzung des Playgrounds bereitet keine Abhängigkeiten vor, weil cargo auf dem Rechner des
Playgrounds liefe, und beantwortet eine `Cargo.toml` mit 501. Ein Server, der eine einzelne Datei
ausliefert, liest keine `Cargo.toml`. Der Gast einer virtuellen Maschine einer Sitzung setzt
dieselbe Marke einer Sitzung (`RUSTERPRET_SESSION`).

### Dokumente

Das arabische README markiert jetzt die Richtung um `mcp-name: io.github.LEVOGNE/rusterpret` wie um
jeden anderen Inline-Code. Eine Zeile des englischen Changelogs von 0.1.14 begann mit einer Zahl und
einem Punkt, und die Prüfung der Übersetzungen zählte sie als Listenpunkt; sie ist jetzt anders
umbrochen.

Die README sagte, ein Link, den eine Seite anlegt, müsse in den Ordner führen. Das gilt in dem
Moment, in dem der Link angelegt wird: Ein Link, dessen Ziel `..` enthält, führt hinaus, sobald eine
Seite ihn verschiebt oder eine Seite oder die Schnittstelle den Ordner verschiebt, der ihn enthält;
das zeigte die Prüfung, in 0.1.14 ebenso. Jeder Zugriff über einen solchen Link wird abgelehnt, was
jetzt ein Test festhält, und die README sagt es so.

### Tests

153 Tests. Neu für das erste externe Crate, alle in `tests/acceptance.rs`, mit `strsim` 0.11.1
von crates.io unverändert und fünf Paketen der Tests als Verzeichnisquelle von cargo in
`tests/crates/`, sodass kein Test das Netz braucht:

- die Abnahme über HTTP und über die Schnittstelle, jeweils gegen `cargo run` desselben Projekts;
- ein Build-Skript, ein prozedurales Makro, eine Pfad-Abhängigkeit außerhalb und innerhalb des
  Ordners und ein Patch durch einen Ordner, jeweils abgelehnt, und jeweils mit einer Gegenprobe, in
  der cargo selbst das Build-Skript oder das Makro ausführt und eine Datei schreibt;
- fünf Schreibweisen von `cargo-features` und die Tabelle `[unstable]` eines Cargo-Home, die ein
  Backend oder `rustflags` freischaltet, jeweils ohne dass rustc etwas lädt, mit einer Gegenprobe,
  in der cargo rustc die Datei zu laden versuchen lässt;
- git über einen escapten Schlüssel und zwei andere Registries, jeweils gegen einen Ersatzserver,
  den keine Verbindung erreicht, mit einer Gegenprobe, in der `cargo metadata` ohne `--frozen` ihn
  erreicht; eine Abhängigkeit aus git, die das Cargo-Home schon enthält, abgelehnt wegen ihrer
  Quelle; eine Quelle, die im Cargo-Home fehlt;
- die Umgebung von cargo, solange die Schnittstelle eingeschaltet ist, ein Wrapper von rustc in
  einer Konfiguration, `build-std` einer Konfiguration mit und ohne Schnittstelle, ein Workspace
  eines darüberliegenden Ordners auf zwei Wegen;
- eine `Cargo.toml`, die ohne Neustart angelegt, geändert und entfernt wird, die 503 an der Grenze,
  ein Fehler im Code einer Abhängigkeit, die Quelle einer Abhängigkeit in einer Diagnose, solange
  die Schnittstelle eingeschaltet ist, und eine Sitzung des Playgrounds;
- die Marke einer Vorbereitung und zwei Wettläufe, in denen die Schnittstelle oder eine laufende
  Seite ein Manifest schreibt, während cargo an einem Tor vor `cargo check` wartet, mit einem
  Feature, das eine Abhängigkeit mit Build-Skript hereinholen würde; und `cargo check` mit dem
  Linker, den Rusterpret ihm gibt, das kein Build-Skript ausführt;
- ein Manifest, dessen Ziele Pfade außerhalb des ausgelieferten Ordners nennen, das dort keine Datei
  ändert; der Cache-Ordner im ausgelieferten Ordner, wo der Server mit Schnittstelle nur unter einem
  ersten Namen mit Punkt startet, den die Schnittstelle dann nicht erreicht, auch in den Startfällen
  der Prüfung mit Links, `..` und einem Link ins Leere, und der ausgelieferte Ordner im
  Cache-Ordner, wo er nicht startet; der Cache-Ordner unter einem Workspace, mit den Platzhaltern
  der Antwort; und eine Pfad-Abhängigkeit, deren `Cargo.toml` außerhalb kein gültiges TOML ist,
  deren Zeile weder die Antwort noch das Protokoll erreicht, solange die Schnittstelle eingeschaltet
  ist; und eine Pfad-Abhängigkeit außerhalb mit einem Build-Skript, deren Namen und Version keine
  Ablehnung nennt.
- ein Start mit eingeschalteter Schnittstelle, der an einem Tor zwischen den beiden Blicken der
  Prüfung des Cache-Ordners angehalten wird, während der Ordner dort angelegt wird, wie ihn ein
  zweiter Server anlegt, der im selben Moment startet. Außerhalb der Tests: 32 Server gleichzeitig
  auf einen Cache-Ordner gestartet, den es noch nicht gibt, in 300 Runden endete keiner beim Start,
  wo das Programm von `e1536ad` in 2 von 100 Runden einen beendete
  (`research/2026-12-04-first-crate/review/start-race/`).
- der Start mit einem Cache-Pfad durch einen sichtbaren Ordner oder einen Link des ausgelieferten
  Ordners, der abgelehnt wird; ein Ordner, der nach dem Start auf dem geschriebenen Pfad des Caches
  getauscht wird, was den Cache nicht verlegt; ein Cache-Pfad, dem das System nicht folgen kann,
  beantwortet mit dem Fehler des Systems; eine Pfad-Abhängigkeit über einen Link, der hinausführt,
  deren Paket keine Ablehnung nennt; und ein Link, der hinausführt, nachdem er oder sein Ordner
  verschoben wurde, bei jedem Zugriff abgelehnt.
- ein Cache-Pfad über einen Link, dessen Ziel durch einen sichtbaren Ordner führt, von außerhalb des
  ausgelieferten Ordners, über einen Namen mit Punkt und über eine Kette aus zwei Links, jeweils
  abgelehnt, und Links, die aufeinander führen; und eine Pfad-Abhängigkeit innerhalb des
  ausgelieferten Ordners, deren Paket keine Ablehnung nennt, solange die Schnittstelle eingeschaltet
  ist.

Zehn der neuen Tests scheitern gegen das Programm von `ca998c4`, dem ersten Kandidaten, den die
Prüfung las, jeder an seinem Befund
(`research/2026-12-04-first-crate/review/new-tests-with-ca998c4.txt`); der Test der Pfade von Zielen
leert die Datei außerhalb mit dem Programm von `d5ff16a`, und der Test der Meldung von cargo zeigt
die Zeile außerhalb mit dem Programm von `27971df`. Bauten, denen je eine Schicht fehlt, lassen
ihren Test scheitern: Ohne die Kopie und den Linker zusammen läuft das Build-Skript des Wettlaufs,
und ohne die Ablehnungen des Graphen von `cargo metadata` lehnt der Plan der Einheiten weiterhin ein
Build-Skript, ein prozedurales Makro und git ab (`review/race-mutants-*.txt`,
`review/layers-*.txt`). Die drei Tests der letzten Korrekturen scheitern ohne ihre ebenso.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` am 2026-12-04 von 21:49 bis 22:30
gemessen, nach demselben Start der Maschine wie die Zahlen von 0.1.1 bis 0.1.14, auf dem Commit
`cf1472e`, dessen Programm das veröffentlichte ist, abgesehen von der Startprüfung des Cache-Ordners
aus `7d48808`, bei einer Last von 0.07 bis 3.26, mit 0.02 bis 0.09 Prozessoren anderer Prozesse in
den behaltenen Läufen. Der Benchmark, die ersten Starts und die Phasen `pause` und `pages` liefen
abwechselnd gegen `rusterpret` 0.1.14 wie von crates.io installiert. Die Zahlen stehen mit ihrer
Methode in [`BENCHMARKS.md`](BENCHMARKS.md), und die Rohausgabe liegt in
`research/2026-12-04-first-crate/measurement/`.

- **Ein Projekt mit `strsim`:** Eine Änderung der Seite dauerte vom Speichern bis zur Antwort 7.03
  bis 7.08 ms, wie in einem Ordner ohne `Cargo.toml`. Ein späterer Start auf dem Projekt dauerte 265
  bis 279 ms bis zur Adresse, davon 257 bis 261 ms die Vorbereitung der Abhängigkeiten, und eine
  Änderung von `Cargo.toml` 262 bis 265 ms bis zur Antwort.
- **Seiten antworten wie in 0.1.14.** Jede Zeile des Benchmarks überlappte den Bereich von 0.1.14,
  außer `fib(27)` in nativem Rust; im dritten Lauf von 0.1.15 lagen `fib(27)` und die Schrittgrenze
  höher, was nicht untersucht wurde. `collections.rs` antwortete in jedem Lauf höher, 1.056 bis
  1.065 ms gegenüber 1.045 bis 1.055 ms, mit denselben Schritten.
- **Die vier Wege der Schnittstelle:** Die erste Anfrage nach einer Änderung überlappte auf jeder
  Zeile den Bereich von 0.1.14. Für eine unveränderte Seite lagen die HTTP-API und MCP über HTTP bei
  der großen Seite 0.003 bis 0.007 ms höher.
- **Der Playground,** zum ersten Mal seit 0.1.13 gemessen: Eine Sitzung startete in 7.7 bis 8.4 ms,
  und ihre erste Vorschau dauerte 72.4 bis 73.4 ms, wie in 0.1.13.
- **Eine frische Installation unter Linux** dauerte 42.9 bis 44.3 Sekunden einmalige Einrichtung,
  gegenüber 43.9 bis 44.7 Sekunden für 0.1.14, und der erste Start 14.3 bis 14.6 s. Die ersten
  Starts abwechselnd mit 0.1.14 überlappen sich: 14.64 bis 14.83 s gegenüber 14.03 bis 14.71 s.
- **Das Programm ist 130,216 Bytes größer,** 1,864,200 Bytes gegenüber 1,733,984 Bytes von 0.1.14
  wie installiert, 7.5 Prozent; mit der Startprüfung hat das veröffentlichte Programm 1,881,248
  Bytes.
- **Die Prüfung des Ports von `measure.py` hielt die Phase `crates` zweimal an:** Ein Server, der
  beendet und abgewartet wurde, kann seinen Port weniger als eine Millisekunde lang gebunden lassen.
  Die Phasen `crates` und `install` liefen über eine Hülle, deren Prüfung bis zu 2 Sekunden wartet,
  und `measure.py` tut seit `e1536ad` dasselbe.
- **Die Startprüfung änderte sich nach der Messung und wurde am 2026-12-05 auf `7d48808` noch einmal
  gemessen,** mit den Phasen `interface` und `playground`, nach einem Neustart der Maschine: Keine
  Anfrage war langsamer als in den Tabellen, und der Start einer Sitzung dauerte 8.37 bis 8.42 ms
  gegenüber 7.72 bis 8.35 ms.

### Überprüfung von 0.1.15

- 153 Tests in `tests/acceptance.rs`, alle unter Linux, und 2, die dort ignoriert werden und die
  `measure.py` ausführt: der Benchmark und der Dauerlauf.
- `uv run --no-project testctl.py full` bestand auf einer isolierten Kopie von Commit `0666975`, mit
  gesetztem `RUSTERPRET_REFERENCE` und vorher geleertem Cache-Ordner der Kopie, sodass jeder Test
  einen ersten Start vorfand. Ausgeführt: Format und Lint des Programms, des Fuzz-Pakets und des
  Pakets des Gasts, die 153 Tests, dieselben Tests mit der Standardbibliothek von macOS, unter Linux
  interpretiert (152 bestanden, einer mit Begründung ausgelassen), der Test der Seite in Node (40
  Prüfungen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33 Prüfungen über jeden
  Transport), der tiefe Zufallslauf mit dem neuen Seed 1796474365 und 20,000 Runden, drei Minuten
  Fuzzing für jedes der vier Ziele (in diesem Budget nichts gefunden) und `cargo package`. Aus einem
  früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, weil das Skript in `src/` kein
  `unsafe`, keine Atomics und keine `UnsafeCell` fand. Unvollständig: nichts. Es ist kein Zeitplan
  eingerichtet, und der Lauf sagt das.
- Die unabhängige Prüfung las den ersten Kandidaten `ca998c4` und jede Korrektur danach und prüfte
  `e1536ad`, `cd608a3`, `5f3eec3` und `7d48808`. Was sie dabei fand, ist korrigiert und oben
  beschrieben: der Cache-Ordner, der über seinen geschriebenen Pfad benutzt wurde, das Paket, das
  über einen Link genannt wurde, und die Links auf dem Pfad des Caches, denen in einem Zug gefolgt
  wurde. Ihre letzte Prüfung auf `7d48808` fand nichts
  (`research/2026-12-04-first-crate/review/7d48808/`).
- Die Schichten wurden mit Builds geprüft, denen eine Schicht fehlt
  (`research/2026-12-04-first-crate/review/layers-*.txt`), und die Startprüfung des Cache-Ordners
  und der Ort eines Pakets mit dreizehn Mutanten, von denen zwölf einen Test scheitern lassen; ohne
  den zweiten Vergleich nach dem Anlegen des Cache-Ordners scheitert kein Test
  (`research/2026-12-04-first-crate/review/dot-mutants.txt`).
- 32 Server, gleichzeitig mit eingeschalteter Schnittstelle auf einen Cache-Ordner gestartet, den es
  noch nicht gab: In 300 Runden endete keiner beim Start, wo das Programm von `e1536ad` in 2 von 100
  Runden einen beendete, und in 3 Runden, die bis zum Ende liefen, bereiteten die 32 Server die
  Standardbibliothek hinter ihrer Sperre vor, und jeder antwortete `1`
  (`research/2026-12-04-first-crate/review/start-race/`).
- Auf dem Mac lief nichts von 0.1.15, weil der Prüfrechner nicht verfügbar war. Dort zu prüfen: die
  153 Tests; das Projekt mit `strsim` über `serve` und die Schnittstelle; die Startprüfung des
  Cache-Ordners auf einem Dateisystem, das Groß- und Kleinschreibung nicht unterscheidet; der
  Einzeiler zur Installation und der erste Start. Die Prüfung von 0.1.13 und 0.1.14 auf dem Mac so,
  wie ein Nutzer sie installiert, steht weiter aus.
- Die Messungen liefen mit `measure.py` am 2026-12-04 von 21:49 bis 22:30 und die Phasen `interface`
  und `playground` noch einmal am 2026-12-05 von 13:27 bis 13:31 auf `7d48808`, wie oben
  beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ in der README lief auf dem Commit
  `0666975`, dessen Programm das endgültige ist, und lieferte das Ergebnis, das die Tabelle nennt.
  Auf der Linux-Maschine nicht wiederholt: das Öffnen einer Seite in einem Browser, für das sie
  keinen Browser hat, und die beiden Befehle des Abschnitts für Assistenten, für die keiner der
  beiden Clients dort eine Anmeldung hat.
- Nicht gelaufen: ein Client unter Linux, das von GitHub installierte Plugin, eine Einreichung in
  ein Verzeichnis und alles auf dem Mac.

### Veröffentlichung von 0.1.15

Veröffentlicht am 2026-12-05: der Commit `bf6f54f` mit dem Tag `v0.1.15` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.15 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-04-first-crate/publication/`):

- Der Einzeiler zur Installation aus der README, von GitHub geholt, installierte `rusterpret` 0.1.15 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 13.2 Sekunden, der Build 11.8 Sekunden. Der erste Start des installierten Befehls dauerte 14.8 Sekunden, bis die Adresse ausgegeben war, mit der Vorbereitung der Standardbibliothek. Danach lieferte er ein neues `hello.rs` aus: `42`, und `48`, nachdem `6 * 7` zu `6 * 8` geändert war. Der installierte Befehl hat 1,881,296 Bytes, 48 mehr als der Build im Checkout. Das wurde nicht untersucht.
- Das Projekt mit `strsim`, mit dem installierten Befehl: eine Kopie von `research/2026-12-04-first-crate/project/` aus dem frischen Klon weiter unten, mit einem Cargo-Home, das crates.io aus `tests/crates/` des Klons nimmt. `rusterpret serve` bereitete die Abhängigkeiten in 457 ms vor, bevor es seine Adresse ausgab, antwortete `1` und `3`, nachdem `index-two.rs` über `index.rs` kopiert war, ohne Neustart. `rusterpret mcp` auf demselben Projekt, über seine Standardeingabe: `run` von `/` antwortete 200 mit `1`; nach `write` von `index.rs` mit dem Inhalt von `index-two.rs` antwortete `run` 200 mit `3`, und `describe` nannte die Abhängigkeiten `ready` mit `strsim 0.11.1`.
- Ein Update: dieselbe Zeile, für ein Verzeichnis ausgeführt, das `rusterpret` 0.1.14 enthielt, ersetzte es in 10.3 Sekunden durch 0.1.15, der Build dauerte 9.7 Sekunden. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab seine Adresse nach 14.7 Sekunden aus, und er lieferte `hello.rs` mit `42` aus. Der Ordner von 0.1.14 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB. Der so installierte Befehl hat 1,885,408 Bytes, 4,112 mehr als der in ein leeres Verzeichnis installierte; auch das wurde nicht untersucht.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Voreinstellung machte, dann `rusterpret` 0.1.15. 33.5 Sekunden insgesamt, 11.9 Sekunden für den Build. Der Installer von rustup meldete wieder, dass das Home-Verzeichnis nicht das des Nutzers sei, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 18.3 Sekunden dauerte, und `hello.rs` antwortete `42`, dann `48`.
- Ein frischer Klon des Repositorys, bei `bf6f54f` mit dem Tag `v0.1.15`: Der installierte Befehl lieferte sein `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen` aus, und `cargo test` bestand im ersten Lauf, mit 153 bestandenen und 2 ignorierten Tests, in 85.8 Sekunden. Er lief einmal.
- Bevor der Eintrag für die MCP Registry eingereicht wird: Die README, die crates.io für 0.1.15 gerendert hat, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal, gefolgt von `<`, und `mcp-publisher validate` 1.8.21 fand die `server.json` des Tags `v0.1.15` gültig, mit der Version 0.1.15. Eingereicht wurde nichts.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf dem Rechner außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### In 0.1.15 noch nicht unterstützt

Alles, was für 0.1.14 aufgeführt ist, gilt weiterhin. Dazu kommt:

- **Eine Abhängigkeit mit einem Build-Skript oder einem prozeduralen Makro.** Eines auszuführen ist
  native Ausführung und kommt als eigener Schritt.
- **Eine lokale Bibliothek, ein Crate aus git oder aus einer anderen Registry** und ein Workspace
  mit Mitgliedern.
- **`#![feature]` in einer Abhängigkeit,** das rustc ablehnt, weil cargo die leere Liste von
  `-Zallow-features=` an ihn weitergibt.
- **Herunterladen.** Rusterpret führt cargo offline aus; `cargo fetch` ist deine Sache.
- **Der Cache-Ordner im ausgelieferten Ordner unter einem ersten Namen ohne Punkt, solange die
  Schnittstelle eingeschaltet ist,** wie `~/Library/Caches/rusterpret` unter macOS, wenn der
  Home-Ordner ausgeliefert wird: Der Server startet nicht, und `RUSTERPRET_CACHE` nennt einen
  anderen Ordner.
- **Ein Projekt auf einem Mac.** Nichts vom ersten externen Crate ist dort gelaufen.

### Fehler in 0.1.15 und was sie gelehrt haben

- **Eine Prüfung des Texts einer Datei statt der Prüfung des Werkzeugs, das sie liest.** Der erste
  Kandidat suchte nach Zeilen, die mit `cargo-features` beginnen oder `git` nennen. Cargo liest auch
  eine Bytereihenfolgemarke, einen Schlüssel in Anführungszeichen und einen escapten Schlüssel, und
  die Prüfung kam an beiden Prüfungen vorbei. Regel: Eine Entscheidung über Sicherheit beruht auf
  dem, was das Werkzeug selbst meldet oder durchsetzt, hier `-Zallow-features=`, `--frozen` und der
  Plan von `cargo check --unit-graph`, nie auf eigenem Lesen seines Eingabeformats.
- **Ein Schutz gegen das Netz, der nach dem Netz greift.** `--locked` vergleicht die Sperrdatei,
  nachdem cargo aufgelöst hat, und `cargo metadata` holte vorher eine Quelle aus git und den Index
  einer anderen Registry. Regel: Ein Schutz gegen das Netz ist der Schalter, der cargo offline hält,
  und sein Test lauscht auf die Verbindung.
- **Was geprüft und was gebaut wurde, wurde zu verschiedenen Zeiten gelesen.** Der Graph kam von
  `cargo metadata`, und `cargo check` las `Cargo.toml` und `Cargo.lock` erneut; ein Manifest, das
  die Schnittstelle oder eine laufende Seite dazwischen schrieb, wäre ungeprüft gebaut worden. Das
  Ergebnis wurde auch unter einer Marke anderer Bytes behalten als derer, aus denen es gebaut wurde.
  Regel: Was geprüft und was verwendet wird, sind dieselben Bytes, einmal gelesen, und der Schlüssel
  eines behaltenen Ergebnisses wird aus genau diesen Bytes gebildet.
- **Einem Schalter wurde mehr Reichweite zugetraut, als er hat.** Der Plan erwartete, dass
  `-Zallow-features=` auch `[unstable]` einer Konfiguration aufhält; die Quelle zeigt, dass cargo
  diese Tabelle als Ganzes liest und nur die Befehlszeile und die Manifeste prüft. Regel: Bevor ein
  Schalter als Schutz genannt wird, wird seine Reichweite in der Quelle gelesen, und was er nicht
  erreicht, wird geschlossen oder genannt.
- **Ein Test eines Wettlaufs, der nicht scheitern konnte.** Der erste Test des Wettlaufs verwendete
  `[replace]`, und ohne jeden Schutz endete cargo mit einem eigenen Panic, bevor es etwas baute,
  sodass der Test nichts bewies; ein Test mit eingeschalteter Schnittstelle verlor außerdem seinen
  Beleg, weil das Build-Skript über eine Variable der Umgebung meldete, die die Schnittstelle
  entfernt. Regel: Ein Test eines Schutzes zählt erst, wenn ein Bau ohne den Schutz ihn mit der
  Wirkung scheitern lässt, gegen die er schützt, und sein Beleg übersteht die Umgebung des Schutzes.
- **Ein Pfad aus der Ausgabe eines Werkzeugs ist eine Eingabe des Agenten.** Der Umbau `d5ff16a`
  legte leere Platzhalter für die Ziele des Pakets in die Kopie, an den Pfaden, die `cargo metadata`
  nannte. Cargo behält ein führendes `..` im Pfad eines Ziels, sodass ein über die Schnittstelle
  geschriebenes Manifest mit `[[bin]] path = "../../…"` Rusterpret jede Datei leeren oder anlegen
  ließ, die der Nutzer des Servers schreiben darf; die Prüfung fand es mit einem Fall. Die Kopie
  enthält jetzt nur `Cargo.toml`, `Cargo.lock` und eine leere Datei am festen Pfad `src/lib.rs`, und
  jeder Pfad, der in sie geschrieben wird, wird darauf geprüft, dass er aus einfachen Namen besteht.
  Regel: Ein Pfad aus der Ausgabe eines Werkzeugs, das die Dateien des Agenten gelesen hat, wird als
  Eingabe des Agenten behandelt und nie ohne eine Prüfung beschrieben oder gelesen, die ihn innen
  hält.
- **Die Meldung eines Werkzeugs zitiert, was das Werkzeug gelesen hat.** Der erste Umbau gab die
  Meldung von cargo in die Antwort und das Protokoll weiter, und cargo liest die `Cargo.toml` einer
  Pfad-Abhängigkeit, bevor Rusterpret den Pfad ablehnen kann; ein über die Schnittstelle
  geschriebenes Manifest zeigte so eine Zeile einer Datei außerhalb des ausgelieferten Ordners.
  Regel: Solange die Schnittstelle eingeschaltet ist, geht die Ausgabe eines Werkzeugs, das Pfade
  gelesen hat, die der Agent gewählt hat, in eine Datei des Entwicklers, und die Antwort nennt ihre
  Art.
- **Eine Ablehnung nannte, was sie ablehnte.** Die Ablehnung eines Build-Skripts nannte das Paket,
  auch wenn das Paket aus einem Pfad außerhalb des ausgelieferten Ordners kam; ein Programm, das
  einen Namen und eine Version in `Cargo.lock` geraten hatte, bekam sie bestätigt. Regel: Eine
  Ablehnung nennt nur, was der Fragende wissen darf, und die Quelle einer Sache wird geprüft, bevor
  irgendetwas anderes über sie gesagt wird.
- **Eine Messung, die auf einem Kandidaten in der Prüfung begann.** Die Messung von 0.1.15 begann
  vor der Prüfung, und der Umbau des Codes machte sie nach acht Minuten ungültig. Regel: Die Messung
  einer Version beginnt nach der Prüfung ihres Codes.
- **Ein Hilfsskript schrieb in den gemessenen Checkout.** Die Hülle um `measure.py` importierte es
  aus dem Checkout, und Python hinterließ dort einen Ordner `__pycache__`, den die Phase `install`
  als nicht committete Änderungen festhielt; die Phase lief noch einmal. Regel: Ein Hilfsskript, das
  ein Skript des Checkouts lädt, läuft mit `PYTHONDONTWRITEBYTECODE=1`, und der Zustand des
  Checkouts wird vor einem Lauf angesehen, der ihn festhält.
- **Eine Prüfung, die zweimal hinsah, hielt ihren Nachbarn für einen Angriff.** Die Startprüfung des
  Cache-Ordners löste den vorhandenen Teil des Pfads auf und sah dann nach, ob der erste fehlende
  Teil wirklich fehlte, um einen Link ins Leere zu erkennen. Ein zweiter Server, der den Ordner
  zwischen den beiden Blicken anlegte, wurde für einen solchen Link gehalten, und sein Start endete
  mit Exit-Code 2 und einem Rat zu Links. `testctl.py full` traf darauf in einer frischen Kopie, in
  der jeder Test auf einem leeren Cache startet. Die Prüfung sieht jetzt noch einmal hin, wenn der
  Teil beim zweiten Blick da ist. Regel: Eine Prüfung, die zweimal ins Dateisystem sieht, rechnet
  damit, dass gewöhnliche Nutzung es dazwischen geändert hat, und sagt es, wenn es so ist.
- **Die Tests waren nur auf einem vorbereiteten Cache gelaufen.** `quick` läuft im Arbeitsordner,
  dessen Cache-Ordner die Standardbibliothek enthält; so ging der Kandidat mit Tests in die Prüfung
  und in die Messung, die nie auf einem leeren Cache gestartet waren, und die frische Kopie von
  `full` war der erste Ort, an dem sie es taten. Regel: Bevor ein Kandidat in die Prüfung geht,
  laufen seine Tests einmal mit leerem Cache-Ordner, so wie ihn ein erster Start vorfindet.
- **Ein Helfer der Tests verließ sich auf das, was andere Tests vorbereitet hatten, und verlinkte,
  was ein Server schreibt.** Der Helfer, der einen Cache-Ordner an eine gewählte Stelle legt,
  kopierte den ersten Ordner der Version aus dem Cache der Tests. Auf einem leeren Cache gab es
  keinen, und mit der Standardbibliothek eines anderen Ziels nahm er den Ordner des Hosts, sodass
  der Server seine Bibliothek unter dem Workspace vorbereitete, den der Test angelegt hatte, und
  cargo ablehnte. Außerdem legte er harte Links auf Dateien des gemeinsamen Caches an, die ein
  Server schreibt, seine Sperre und seine behaltenen Funktionen. Regel: Ein Test bereitet selbst
  vor, was er braucht, und teilt mit anderen Tests nur, was niemand schreibt.
- **Ein Server, der beim Start endete, sagte nichts.** Die Tests gaben die Fehlerausgabe des Servers
  an niemanden weiter; so lautete der Fehlschlag in `full` „rusterpret ended during startup“, und
  seine Ursache musste durch Nachstellen gefunden werden. Regel: Ein Test, der ein Programm startet,
  behält dessen Ausgabe und zeigt sie mit dem Exit-Status, wenn der Start scheitert.
- **Ein Lauf, der seinen Arbeitsgang überlebte.** `testctl.py full` wurde am Ende eines Arbeitsgangs
  des Agenten gestartet und endete mit ihm, mit drei gescheiterten Tests in seinen Logs, einen
  halben Tag lang unbemerkt; dasselbe war früher am 2026-12-04 einer Messung passiert. Regel: Der
  Agent beendet keinen Arbeitsgang, solange ein eigener Lauf aussteht, und wartet innerhalb des
  Arbeitsgangs darauf.
- **Die Prüfung sah an, wo der Pfad endet, und benutzt wurde der Weg.** Die Startprüfung entschied
  danach, wohin der Pfad des Cache-Ordners mit aufgelösten Links führte, und der Cache wurde danach
  über den Pfad benutzt, wie er geschrieben war. War `RUSTERPRET_CACHE` durch einen sichtbaren
  Ordner des ausgelieferten Ordners geschrieben, schob eine Seite diesen Ordner weg und legte einen
  anderen an seine Stelle, und die Meldung von cargo lag dort, wo die Schnittstelle liest; die
  Prüfung fand es mit einem Fall. Jetzt wird der Pfad nach der Prüfung einmal aufgelöst und nur
  dieser Pfad benutzt, und ein geschriebener Pfad durch den Teil, den ein Programm ändern kann, wird
  abgelehnt. Regel: Was eine Prüfung aufgelöst hat, wird danach benutzt, und ein Pfad, den die
  Gegenseite unterwegs ändern kann, wird nicht angenommen.
- **Ein Ort wurde so verglichen, wie das Werkzeug ihn schrieb.** Die Ablehnung einer
  Pfad-Abhängigkeit außerhalb des ausgelieferten Ordners verglich den Ordner ihres Manifests so, wie
  cargo ihn nennt; eine Abhängigkeit über einen Link, der hinausführt, galt deshalb als innerhalb,
  und die Ablehnung nannte ihr Paket. Regel: Ein Pfad wird aufgelöst, bevor er mit einer Grenze
  verglichen wird.
- **Ein Satz der README galt nur für einen Moment.** Er sagte, ein Link, den eine Seite anlegt,
  müsse in den Ordner führen, und die Tests zeigten das für den Moment, in dem der Link angelegt
  wird; ein Link, der danach verschoben wird, kann hinausführen. Jeder Zugriff darüber wird
  abgelehnt, aber der Satz sagte mehr. Regel: Ein Satz über eine Grenze nennt den Moment, für den er
  gilt, und ein Test hält den Zustand nach den anderen Momenten fest.
- **Die Schrittprüfung folgte den Teilen, wie sie geschrieben waren, nicht dem Weg, den das System
  geht.** Die Prüfung des geschriebenen Pfads des Cache-Ordners löste jeden geschriebenen Teil in
  einem Zug auf und sah deshalb die Stationen zwischen einem Link und seinem Ziel nicht: Ein Link
  außerhalb des ausgelieferten Ordners, der auf einen Link in einem sichtbaren Ordner führte, ging
  durch, und ein Programm, das den sichtbaren Link änderte, bestimmte, wohin der nächste Start den
  Cache legte. Die Prüfung fand es mit einem Fall. Die Schrittprüfung klappt jetzt jeden Link von
  Hand auf und sieht jede Station an. Regel: Eine Prüfung eines Pfads geht ihn so, wie das System
  ihn geht, einen Namen und einen Link nach dem anderen.

## 0.1.14 (2026-12-04)

0.1.14 setzt an den Anfang der README einen Abschnitt für Assistenten: die Befehle, die Codex oder
Claude Code mit Rusterpret als MCP-Server starten, einen Prompt, der eine Seite mit einem Typfehler
anlegt und korrigiert, und was die beiden Clients mit genau diesen Befehlen und diesem Prompt auf
einem Mac taten. Sie bringt einen Eintrag für die offizielle MCP Registry und ein Plugin für Claude
Code, und sie berichtigt zwei Fehler der Schnittstelle für Programme, die die Arbeit daran fand: Von
0.1.2 bis 0.1.13 beschrieb MCP die Werkzeuge, die eine Seite ausführen, als Werkzeuge, die nur
lesen, und ein Server mit eingeschalteter Schnittstelle beantwortete eine Anfrage nach einer Seite
oder einer Datei unter jedem Namen eines Hosts. 0.1.14 wurde unter Linux entwickelt und getestet
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), auf Grundlage von 0.1.13; die Clients liefen auf dem
MacBook des Besitzers, mit dem Code dieser Version, bevor der Playground von 0.1.13 in ihn
zusammengeführt wurde.

### Ein Abschnitt für Assistenten

Die README beginnt mit „Mit Codex oder Claude Code verwenden“. Sie druckt einen Befehl für jeden
Client,

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

die dem Client den Server für eine Sitzung geben und nichts in seine Konfiguration schreiben, und
einen Prompt: `index.rs` mit `let total: i32 = "42";` in Zeile 2 schreiben, `/` abfragen, die
Diagnose zeigen, die Zeile zu `6 * 7` ändern, erneut abfragen und die Adresse für den Browser
nennen. Der Port ist 0, also wählt das System einen freien, und der Assistent bekommt die Adresse
vom Werkzeug `about`. Ein fester Port kann auf dem Rechner eines Nutzers belegt sein, und dann
startet der Server nicht.

Ein Test, `the_steps_of_the_section_for_assistants_run_through_every_way`, führt die Schritte des
Prompts über MCP über Standardeingabe, MCP über HTTP und die HTTP-API aus, mit einer Anfrage über
HTTP nach jedem Zustand, und vergleicht die letzte Antwort mit der nativ kompilierten Seite. Ein
weiterer, `the_commands_of_the_section_start_the_server_on_a_free_port`, hält beide Befehle fest,
startet den Server mit ihren Argumenten und prüft, dass die sechs READMEs sie gleich drucken.

### Codex und Claude Code auf einem Mac

Der Agent „Rusterpret Debugger“ führte die Befehle und den Prompt von Hand auf dem MacBook aus
(Mac17,6, Apple M5 Max, macOS 27.0.1), in der interaktiven Oberfläche von Codex CLI 0.174.0 und von
Claude Code 2.1.336, mit einem Build des Kandidaten
(`research/2026-12-04-clients/mac-acceptance.txt`). Der Mitschneider, der an der Stelle des
Programms stand, setzte den Port auf 29480, weil der Rechner diesem Lauf nur einen festen Bereich
von Ports erlaubte. Jeder Client schrieb `index.rs`, bekam 500 mit `error[E0308]: mismatched types`
bei `index.rs:2:22`, änderte Zeile 2, bekam 200 und nannte die Adresse, und Chromium zeigte dort die
Diagnose und danach „Total: 42“.

Was die Clients fragten, unterscheidet sich, und der Abschnitt sagt es für jeden einzeln:

- Codex fragte vor jedem Aufruf von `write` und von `get`, „Allow the rusterpret MCP server to run
  tool "write"?“, und nicht vor `about`. Während der Server startete, durchsuchte es den Ordner mit
  seiner eigenen Shell, ohne zu fragen.
- Claude Code fragt nach dem Berechtigungsmodus, den sein Nutzer eingestellt hat. In seinem
  automatischen Modus fragte es nichts. Mit `--permission-mode default`, für diesen Lauf an den
  gedruckten Befehl angehängt, fragte es „Do you want to proceed?“ vor jedem der fünf Aufrufe, auch
  vor `about`.

Mit leerem Cache-Ordner erreichten die Werkzeuge Codex 14.9 s und Claude Code 12.1 s nach dem Start
des Clients, und beide warteten auf sie. Beide Clients eröffnen mit `server/discover` und schicken
zusätzlich `initialize`, wenn keine Antwort gekommen ist. Codex 0.174.0 beendete dann den ersten
Prozess des Servers und startete einen zweiten, der die Bibliothek vorfand, die der erste
vorbereitet hatte. In einem Modell, das jede Antwort des Servers 15 s zurückhielt, so lange, wie die
Vorbereitung unter Linux dauert, warteten beide Clients, und Codex bekam die Werkzeuge von seinem
zweiten Prozess. Unter Linux ist noch kein Client gelaufen.

Ein früher Lauf mit dem veröffentlichten 0.1.12, Codex 0.172.0 und Claude Code 2.1.336 hatte mit
leerem Cache dasselbe Warten gezeigt (`research/2026-12-04-clients/mac-0.1.12-start.txt`). Der Start
des Servers bleibt also, wie er war: Er beantwortet nichts, bevor die Standardbibliothek vorbereitet
ist.

Das Plugin, aus einem Checkout mit `--scope local` installiert, gab Claude Code die 11 Werkzeuge.
Auf „Create a page that greets a visitor by the name in the address“ schrieb Claude Code
`pub fn run(name: Option<String>) -> String`, bekam 501 mit dem Befund, der die Typen nennt, die ein
Parameter haben darf, änderte ihn zu `Option<&str>` und nannte die Adresse, unter der Chromium
„Hallo, Lena!“ zeigte. Danach führte das Profil dieselben Plugins und Marktplätze wie vorher.

Die Tests des Kandidaten auf dem Mac: 87 bestanden, keiner fehlgeschlagen, 2 ignoriert und 11
ausgelassen: die sieben, die einen Ordner ändern, während ein Aufruf oder ein Lesen läuft, die zwei,
in denen eine Seite die Grenze des ausgelieferten Ordners zu umgehen versucht, während die
Schnittstelle an ist, und die zwei, die den Server auf einem Port starten, den das System wählt, was
dieser Rechner nicht erlaubte.

### Werkzeuge, die eine Seite ausführen, können Dateien ändern

Eine Seite ist gewöhnliches Rust und kann im ausgelieferten Ordner Dateien schreiben, verschieben
und löschen. Von 0.1.2 bis 0.1.13 kennzeichnete MCP `run`, `get` und `evaluate`, die eine Seite
ausführen, mit `readOnlyHint` true und `destructiveHint` false, weil die Hinweise davon abhingen, ob
die Operation selbst Dateien ändert. Ein Client entscheidet nach diesen Hinweisen, ob er einen
Menschen fragt: Mit 0.1.12 führte Codex `get` ohne Rückfrage aus. Diese drei Werkzeuge sagen jetzt
`readOnlyHint` false und `destructiveHint` true, und `GET /.rusterpret/api` führt sie mit
`runs_pages`. Ob eine Operation der HTTP-API `GET` annimmt, hängt weiter davon ab, was sie selbst
tut (`changes_files`); für ein Skript ändert sich also nichts. Jedes Werkzeug sagt `openWorldHint`
false, weil eine Seite keinen anderen Rechner erreicht: `TcpStream`, `UdpSocket` und das Auflösen
eines Namens beenden die Anfrage mit 501. `tools_say_that_running_a_page_can_change_files` zeigt
eine Seite, die über `get` eine Datei schreibt und löscht, die 501 der drei Aufrufe des Netzes und
die Hinweise über beide Wege von MCP und in der Liste der HTTP-API.

### Ein Server mit Schnittstelle beantwortet nur seine eigenen Namen

Bis 0.1.13 prüften nur die Schnittstelle und Formulare den Namen, an den eine Anfrage gerichtet war.
Ein `GET` für eine Seite oder für jede Datei, deren Name nicht mit einem Punkt beginnt, wurde unter
jedem Namen in der Kopfzeile `Host` beantwortet
(`research/2026-12-04-clients/tower/expose/result.txt`). Ein Server, den ein Assistent oder ein
Plugin mit einem Port startet, liefert einen Ordner aus, den niemand veröffentlichen wollte, und
eine Webseite, deren eigener Name dazu gebracht wurde, auf `127.0.0.1` zu führen, schickt diesen
Namen. Jetzt beantwortet ein Server mit eingeschalteter Schnittstelle, mit `--api` oder
`rusterpret mcp --port`, eine Anfrage aus dem Netz nur, wenn ihre Kopfzeile `Host` `127.0.0.1` oder
`localhost` mit dem Port des Servers ist oder ein mit `--host` angegebener Name, verglichen mit der
ganzen Kopfzeile, wie der Playground sie vergleicht. Jede andere Anfrage bekommt 403 mit dem Namen,
nach dem sie gefragt hat, und der Option, die ihn erlauben würde. Gegen einen Browser wurde das
nicht geprüft. `rusterpret serve` ohne Schnittstelle beantwortet jeden Namen wie bisher, weil dort
ein Entwickler seine eigene Website ausliefert, auch über einen Tunnel. Die Schnittstelle selbst
antwortet weiter nur `127.0.0.1` und `localhost`, auch mit `--host`. Die Operationen erreichen
Seiten ohne das Netz und sind nicht berührt.
`a_server_with_the_interface_answers_only_its_own_names` zeigt das für eine Datei und eine Seite,
mit und ohne `--host`, über `rusterpret mcp --port` und mit `--api`, und dass `serve` unverändert
ist.

### Ein Eintrag für die MCP Registry

`server.json` im Wurzelordner ist der Eintrag von Rusterpret für die offizielle MCP Registry,
`io.github.LEVOGNE/rusterpret`, ein Paket der Art `cargo` auf crates.io, das
`rusterpret mcp <folder> --port 0` startet. Die Registry verbindet den Eintrag mit der Crate über
die Zeile `mcp-name: io.github.LEVOGNE/rusterpret` in der README, die crates.io darstellt; die
README trägt sie jetzt in sechs Sprachen. Ihre Prüfung, im Quelltext der Registry beim Commit
`0a04a16` gelesen, verlangt, dass direkt nach dem Namen kein Buchstabe, keine Ziffer und kein `.`,
`_`, `/` oder `-` folgt; deshalb steht die Zeile als eigener Code. Der Port sind zwei
Positionsargumente, weil das Schema ein benanntes Argument als `--flag={value}` beschreibt und
`rusterpret` kein `--port=8787` annimmt. `server.json` wurde gegen das Schema geprüft, das sie
nennt, 2025-12-11, mit `jsonschema` 4.25.1, und mit `mcp-publisher validate` 1.8.21 der Registry:
kein Fehler. `registry_entry_and_plugin_stay_in_step` hält ihren Namen, beide Versionen, das Paket,
das Repository und die Zeile der sechs READMEs im Schritt mit `Cargo.toml` und startet den Server
mit genau ihren Argumenten. Eingereicht wurde nichts: Ein Eintrag beschreibt eine veröffentlichte
Version, und bei der Registry meldet sich der Besitzer an.

### Ein Plugin für Claude Code

`claude-plugin/` enthält ein Plugin für Claude Code und für Anthropics Verzeichnis, und
`.claude-plugin/marketplace.json` macht das Repository zu einem Marktplatz dafür. Es startet
`rusterpret mcp` über dem Ordner, in dem Claude Code arbeitet, mit `--port 0`, fragt nichts und hat
einen Skill, der einen Assistenten durch `about`, `pages`, `write` und `get` führt. Es enthält kein
Programm, deshalb muss `rusterpret` im `PATH` liegen. Anthropics Verzeichnis nimmt einen lokalen
Server nur innerhalb eines solchen Plugins an, gelesen aus einem Ordner eines GitHub-Repositorys.
`claude plugin validate` bestand für das Plugin und für den Marktplatz mit Claude Code 2.1.332 unter
Linux und 2.1.336 auf dem Mac. Derselbe Test hält seinen Namen, seine Version, sein Repository und
seine Lizenz im Schritt mit `Cargo.toml` und startet den Server mit seinen Argumenten. Für OpenAI
wurde nichts gebaut: Ein Plugin für den Desktop braucht das Programm im Paket, und ein Programm von
Rusterpret, das sich verschieben lässt, gibt es nicht.

### Tests

111 Tests, fünf mehr als in 0.1.13: die fünf oben genannten. `command_line_rejects_bad_invocations`
prüft außerdem `--host` ohne Schnittstelle, ohne Wert, leer und mit einem Leerzeichen. Die Seite des
Abschnitts ist `tests/programs/total.rs`, nativ in das Testprogramm kompiliert.

- **Der Test der längsten Lebensdauer einer Sitzung** schlug in einem von sechs Läufen von
  `cargo test` in einem frischen Klon des veröffentlichten 0.1.13 fehl. Mit 64 Shell-Schleifen
  daneben dauerte die erste Vorschau einer Sitzung mit einer Lebensdauer von 2 Sekunden länger als 2
  Sekunden, und die Sitzung endete währenddessen, wie vorgesehen, mit 500 und „the session has
  ended“. So schlug der Test von 0.1.13 64 von 64 Mal fehl, und der neue bestand 64 von 64, 24 davon
  in seiner endgültigen Form. Der Test nimmt diese Antwort, oder die 404 einer beendeten Vorschau,
  jetzt nur an, wenn die Vorschau die ganze Lebensdauer gebraucht hat, und er begrenzt das Ende auf
  beiden Seiten: nicht vor 2 Sekunden, nachdem die Sitzung angefordert wurde, und nicht später als
  3.5 Sekunden, nachdem sie sich öffnete. Gegen zwei für die Prüfung gebaute Server, die eine
  Sitzung bei der Hälfte und beim Doppelten ihrer Lebensdauer beenden, bestand der Test von 0.1.13 6
  von 6 Läufen, und der neue schlug 6 von 6 fehl. Ein Test, der fehlschlägt, gibt jetzt das ganze
  Log des Servers aus, den er gestartet hat. `src/` ist unverändert
  (`research/2026-12-04-playground/lifetime/`).

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` am 2026-12-04 von 18:27 bis 18:55
gemessen, nach demselben Start der Maschine wie die Zahlen von 0.1.1 bis 0.1.13, auf dem Commit
`9311720`, dessen Programm das veröffentlichte ist, abgesehen von der Versionsnummer, bei einer Last
von 0.40 bis 2.30, mit 0.02 bis 0.06 Prozessoren anderer Prozesse in den behaltenen Läufen. Der
Benchmark, die ersten Starts und die Phasen `pause` und `pages` liefen abwechselnd gegen
`rusterpret` 0.1.13, wie von crates.io installiert. Die Zahlen stehen mit ihrer Methode in
[`BENCHMARKS.md`](BENCHMARKS.md), und die Rohausgabe liegt in
`research/2026-12-04-clients/measure/`.

- **Seiten antworten wie in 0.1.13.** Jede Zeile des Benchmarks überlappte den Bereich von 0.1.13
  außer `fib(27)`, das 0.02 bis 0.28 ms niedriger lag; `waiting.rs` und `details.rs` antworteten in
  jedem Lauf mit denselben Schritten schneller. Der Interpreter hat sich nicht geändert, und warum,
  wurde nicht untersucht.
- **Die vier Wege der Schnittstelle, mit dem Vergleich der Kopfzeile `Host`:** Die erste Anfrage
  nach einer Änderung dauerte 6.66 bis 7.49 ms für die kleine Seite und 36.46 bis 37.78 ms für die
  große, und jede Zeile überlappte den Bereich von 0.1.13 oder lag darunter. Für eine unveränderte
  Seite lag der erste von drei Läufen für ein `GET` und für MCP über HTTP höher, im Median um bis zu
  0.066 ms.
- **Eine frische Installation unter Linux** dauerte 43.9 bis 44.7 Sekunden einmaliger Einrichtung,
  gegenüber 52.2 bis 62.2 Sekunden für 0.1.13 auf einer beschäftigten Maschine, und der erste Start
  13.9 bis 14.4 s. Die ersten Starts abwechselnd mit 0.1.13 überlappen sich: 14.32 bis 14.89 s
  gegenüber 14.61 bis 14.77 s.
- **Das Programm ist 6,432 Bytes größer,** 1,733,920 Bytes gegenüber 1,727,488 Bytes von 0.1.13 wie
  installiert.

### Überprüfung von 0.1.14

- 111 Tests in `tests/acceptance.rs`, alle unter Linux, und 2, die dort ignoriert werden und die
  `measure.py` ausführt: der Benchmark und der Dauerlauf. Davon starten 110 das echte Programm und
  sprechen mit ihm über HTTP, über seine Standardeingabe oder über einen Playground, einer hält die
  sechs Sprachen und den Installer synchron.
- Die neuen Tests liefen gegen den Code von 0.1.13: dessen `src/` in einer Kopie von Commit
  `593c101` mit den Tests dieser Version (`research/2026-12-04-clients/tests-against-0.1.13.txt`).
  Der Test der Hinweise schlug fehl, weil 0.1.13 `run` als nur lesend kennzeichnet. Der Test der
  Befehle des Abschnitts schlug fehl, weil 0.1.13 eine Anfrage für `rebound.example` mit 200 und der
  Seite beantwortete. Der Test der Host-Regel schlug fehl, bevor er die Regel erreichte, weil 0.1.13
  `--host` für `mcp` nicht kennt. Der Test des Registry-Eintrags und des Plugins, der Test der
  Schritte des Abschnitts und `command_line_rejects_bad_invocations` bestanden dort.
- Die Abnahme des Abschnitts auf dem MacBook des Besitzers ist oben beschrieben
  (`research/2026-12-04-clients/mac-acceptance.txt`). Sie lief mit einem Build von `45d925e`, dessen
  Code und Tests die von `62d6de6` sind; der Playground von 0.1.13 kam danach in den Zweig.
- `e033f8b`, der Release-Kandidat, der den Abschnitt für Assistenten mit dem Playground von 0.1.13
  zusammenführt: nur unter Linux, in `quick` und `full`. Seine Prüfung auf dem Mac lief nicht, weil
  der Prüfrechner nicht verfügbar war. Auf dem Mac wurden die beiden Teile getrennt geprüft: der
  Abschnitt auf `45d925e` oben und der Code des Playgrounds auf `aa1e014`, dem Code von 0.1.13. Der
  Test der längsten Lebensdauer einer Sitzung ist auf dem Mac noch nicht gelaufen. Eine Prüfung von
  0.1.13 und 0.1.14 auf dem Mac so, wie ein Nutzer sie installiert, ist eingereiht; ihr Ergebnis
  kommt in eine spätere Version.
- `uv run --no-project testctl.py full` bestand auf einer isolierten Kopie von Commit `e033f8b`, mit
  gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt: Format und Lint des Programms, des Fuzz-Pakets und
  des Pakets des Gastes, die 111 Tests, dieselben Tests mit der Standardbibliothek von macOS, unter
  Linux interpretiert (110 bestanden, einer mit seinem Grund ausgelassen), der Test der Seite in
  Node (40 Prüfungen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33 Prüfungen über
  jeden Transport), der tiefe Zufallslauf mit dem neuen Seed 1796408727 und 20,000 Runden, drei
  Minuten Fuzzing für jedes der vier Ziele (in diesem Budget nichts gefunden) und `cargo package`.
  Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, weil das Skript kein
  `unsafe`, keine Atomics und keine `UnsafeCell` in `src/` fand. Unvollständig: nichts. Kein
  Zeitplan ist eingerichtet, und der Lauf sagt das.
- Die Messungen liefen mit `measure.py` von 18:27 bis 18:55, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ in der README lief auf dem endgültigen
  Code und gab das Ergebnis, das die Tabelle nennt. Auf dem Linux-Rechner nicht wiederholt: das
  Öffnen einer Seite in einem Browser, für das er keinen Browser hat, und die beiden Befehle des
  Abschnitts, für die dort keiner der beiden Clients angemeldet ist.
- Nicht ausgeführt: ein Client unter Linux, zwei Vorbereitungen der Standardbibliothek zur selben
  Zeit, das von GitHub installierte Plugin, eine Einreichung in ein Verzeichnis und auf dem Mac die
  11 oben genannten Tests, die unter Linux liefen.

### Veröffentlichung von 0.1.14

Veröffentlicht am 2026-12-04: der Commit `72ba3d5` mit dem Tag `v0.1.14` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.14 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux (`research/2026-12-04-clients/publication/`):

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.14 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 10.5 Sekunden, der Build 9.3 Sekunden. Der erste Start des installierten Befehls dauerte 14.7 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Der installierte Befehl hat 1,733,984 Bytes, 88 mehr als der Build im Checkout. Dem wurde nicht nachgegangen.
- Die Schritte des Abschnitts für Assistenten mit dem installierten Befehl, über seine Standardeingabe: `rusterpret mcp . --port 0` in einem leeren Ordner, mit dem Cache dieses ersten Starts. Er beantwortete `initialize` sofort als 0.1.14 und listete die 11 Tools, mit `run`, `get` und `evaluate` unter denen, die nicht nur lesen, und `about` nannte eine Adresse auf einem Port, den das System gewählt hatte. Nach `write` von `index.rs` mit `let total: i32 = "42";` antwortete `get` für `/` mit 500 und `error[E0308]: mismatched types` bei `index.rs:2:22`, ebenso eine Anfrage über HTTP. Nach dem korrigierten `write` antworteten beide mit 200 und `<h1>Rusterpret</h1><p>Total: 42</p>`, und eine Anfrage mit `Host: rebound.example` bekam 403.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.13 enthielt, ersetzte es in 9.6 Sekunden durch 0.1.14. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab nach 14.9 Sekunden seine Adresse aus, und er lieferte für `hello.rs` `42`. Der Ordner von 0.1.13 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.14. 29.3 Sekunden insgesamt, 9.3 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 14.6 Sekunden dauerte, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `72ba3d5` mit dem Tag `v0.1.14`: Der installierte Befehl lieferte sein `examples/vorgaenge/` mit A-101 und A-103 für `/vorgaenge?status=offen`, und `cargo test` bestand im ersten Lauf, mit 111 bestandenen und 2 ignorierten Tests, in 87.3 Sekunden, darunter der Test der längsten Lebensdauer einer Sitzung. Er lief einmal.
- Bevor der Eintrag für die MCP Registry eingereicht wird: Die README, die crates.io für 0.1.14 darstellte, enthält `mcp-name: io.github.LEVOGNE/rusterpret` einmal, gefolgt von `<`, und `mcp-publisher validate` 1.8.21 fand die `server.json` des Tags `v0.1.14` gültig. Eingereicht wurde nichts.

Abgesehen von cargos eigenem Speicher heruntergeladener Crates wurde auf dem Rechner außerhalb der Verzeichnisse dieser Prüfung nichts verändert.

### In 0.1.14 noch nicht unterstützt

Alles, was für 0.1.13 aufgeführt ist, gilt weiterhin. Dazu kommt:

- **Ein Agent erfährt die Typen, die ein Parameter haben darf, erst aus einer 501.** Die Anweisungen
  von MCP, der Prompt `new-page` und die Beschreibungen der Werkzeuge nennen sie nicht.
- **Ein Start, der auf die Vorbereitung eines anderen Prozesses wartet, wartet ohne Grenze** und
  schreibt nichts in sein Log, bis er die Sperre hat.
- **Unter Linux ist noch kein Client gelaufen,** wo die Vorbereitung etwa 15 s dauert und Codex
  0.174.0 seinen ersten Prozess auf dem Mac 2.7 s nach seinem `initialize` beendete.
- **Das Plugin wurde nicht von GitHub und nicht in Cowork installiert,** und bei keinem Verzeichnis
  wurde etwas eingereicht.
- **Auf einem Mac** liefen die elf Tests oben nicht, und ein von macOS gewählter Port wurde nicht
  ausprobiert.

### Fehler in 0.1.14 und was sie gelehrt haben

- **Ein Hinweis beschrieb die Operation, nicht ihre Folgen.** Ab 0.1.2 war `readOnlyHint` true für
  jede Operation, die selbst keine Datei schreibt, auch für `run`, `get` und `evaluate`, die eine
  Seite ausführen, die schreiben kann. Nichts zeigte das, bis ein Client nach dem Hinweis entschied
  und `get` ausführte, ohne einen Menschen zu fragen. Regel: Ein Hinweis für einen Client sagt, was
  ein Aufruf bewirken kann, den Code eingeschlossen, den er ausführt, und er wird mit einem echten
  Client geprüft.
- **Eine Prüfung des Namens schützte die Schnittstelle und Formulare, den Rest nicht.** Seit die
  Schnittstelle mit 0.1.2 kam, wurden die gewöhnlichen Anfragen eines Servers mit eingeschalteter
  Schnittstelle unter jedem Namen beantwortet. Es kam heraus, als ein voreingestellter Port für die
  Registry und das Plugin erwogen wurde: Eine Voreinstellung hätte den Ordner jedem geöffnet, der
  den Port erreicht. Regel: Bevor eine Voreinstellung etwas öffnet, das niemand gewählt hat, wird
  geprüft, wer es erreichen kann, unter welchem Namen und über jeden Weg hinein.
- **Ein Satz über einen Client, geschrieben, bevor der Client lief.** Der erste Entwurf des
  Abschnitts bat den Leser, die Schreibzugriffe freizugeben, wenn er gefragt wird. Claude Code
  fragte in seinem automatischen Modus nichts. Regel: Was ein Client tut, wird nur aus einem
  aufgezeichneten Lauf dieses Clients geschrieben, in dem Modus, in dem er lief, und für jeden
  Client einzeln.
- **Ein fester Port in einem für andere gedruckten Befehl.** Der Entwurf benutzte 8787, der belegt
  sein kann und den der Rechner der Abnahme nicht erlaubte. Regel: Ein für andere gedruckter Befehl
  nimmt kein festes Betriebsmittel des Rechners in Anspruch.
- **Ein Modell eines langsamen Starts, das eine Nachricht zurückhielt.** Das erste Modell verzögerte
  nur die Antwort auf `initialize`, und Claude Code eröffnet mit `server/discover`, sah also keine
  Verzögerung. Regel: Ein Modell eines langsamen Servers hält jede Antwort ab der ersten Nachricht
  des Clients zurück, über jeden Prozess, den der Client startet.
- **Aufzeichnungen aus einem benutzten Profil tragen dieses Profil.** Dateien der Abnahme stammten
  aus dem Profil von Claude Code des Besitzers, und dessen eigene Anweisungen zeigten sich in der
  Antwort des Assistenten, im Quelltext und im HTML der Seite und in ihrem Bild. Eine Suche nach
  Namen und Pfaden fand das nicht. Regel: Eine Aufzeichnung aus einem benutzten Profil wird darauf
  gelesen, was sie zeigt, nicht nur nach Namen durchsucht, bevor sie ins Repository kommt.
- **Ein Test eines Zeitlimits, der nur prüfte, dass das Limit erreicht wurde.** Der Test der
  längsten Lebensdauer einer Sitzung wartete auf die Zeile, dass die Sitzung geendet hatte, und
  prüfte, dass sie weg war. Er prüfte nicht, wann sie endete, also bestanden ihn Server, die eine
  Sitzung bei der Hälfte oder beim Doppelten ihrer Lebensdauer beendeten, und er erwartete die erste
  Vorschau innerhalb der Lebensdauer, was eine beschäftigte Maschine nicht gewährt. Regel: Ein Test
  eines Zeitlimits begrenzt den Zeitpunkt des Ereignisses auf beiden Seiten und nimmt jede Antwort
  an, die das Limit erlaubt, während es läuft.

## 0.1.13 (2026-12-04)

0.1.13 bringt den Playground: `rusterpret playground` liefert eine Seite mit einem
Editor für `index.rs`, einer Vorschau und der Diagnose des Compilers aus und gibt jedem Besucher
eine eigene Sitzung. Der Besitzer hat ihn am 2026-12-04 vor jedem anderen offenen Auftrag bestellt,
als Playground, den ein Link erreicht. Diese Version ist der Teil dieses Auftrags, der sich heute
als wahr zeigen lässt: der Playground auf dem Rechner der Person, die ihn startet. Er lauscht nur
auf `127.0.0.1`, das Betriebssystem hält keine Sitzung von einer anderen getrennt, und **es gibt
keinen öffentlichen Playground und keinen Link**. Eine virtuelle Maschine für jede Sitzung ist
geschrieben und ist nie gelaufen, weil die Linux-Testmaschine keine starten kann. Sie wurde auf Linux entwickelt und getestet
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Der Playground

```console
$ rusterpret playground
rusterpret 0.1.13 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

Die Seite unter dieser Adresse hat links die Quelle von `index.rs` und rechts die Vorschau.
**Save**, oder Ctrl+S (Cmd+S auf einem Mac), schreibt die Datei und lädt die Vorschau neu. Eine
Seite, die nicht kompiliert, die etwas erreicht, das Rusterpret nicht ausführen kann, oder die zur
Laufzeit scheitert, zeigt anstelle der Vorschau, was der Server geantwortet hat, unter einer von
vier Überschriften. **Reset** fragt einmal und beendet dann die Sitzung und startet eine frische.
Eine Sitzung, die geendet hatte, wird beim nächsten Speichern ersetzt, mit der Quelle, die der
Besucher auf dem Bildschirm hat, und die Seite sagt, dass die Sitzung geendet hatte und dass das
Gespeicherte fort ist. Sie nennt keinen Grund, weil sie nur erfährt, dass die Sitzung fort ist;
der Playground schreibt den Grund in sein Log.

Die Seite, mit der eine Sitzung beginnt, ist `examples/playground/index.rs`: drei Vorgänge, je mit
einem Knopf, der den Vorgang über ein Formular als erledigt markiert, festgehalten in einer Datei
der Sitzung. Die Beschriftung des Knopfes ist eine Konstante der Seite. Ein Test und die README
gehen damit den Auftrag vom 2026-12-04 durch: Ein Vorgang, der in einer Sitzung abgeschlossen
wurde, bleibt abgeschlossen, wenn die Beschriftung geändert und gespeichert wird, und ein zweiter
Besucher beginnt, ohne dass etwas abgeschlossen ist.

Die Seite ist aus den Dateien gebaut, mit denen jedes Projekt des Besitzers beginnt, und bringt
nichts von außen mit: keine Bibliothek, keine Schrift, keine Anfrage an einen anderen Rechner. Ihr
Skript und ihr Stylesheet wurden auf das gekürzt, was diese Seite benutzt.

### Eine Sitzung ist ein eigenes Rusterpret

- **Eine Sitzung ist ein Prozess: `rusterpret mcp` über einem eigenen Ordner.** Der Playground
  startet ihn und ruft seine Operationen mit `tools/call` über seine Standardeingabe und
  Standardausgabe auf. Die andere Wahl war ein Server mit einem Port und einem Token für jede
  Sitzung. Die Standardeingabe braucht beides nicht, die Sitzung endet, wenn der Playground endet,
  weil sich ihre Eingabe schließt, und was vom Playground zu einer Sitzung geht, ist ein Paar von
  Bytefolgen. Ein Kindprozess ist ein solches Paar, eine Verbindung in eine virtuelle Maschine
  ebenso, also spricht derselbe Code mit beiden. Eine Sitzung beantwortet einen Aufruf nach dem
  anderen.
- **Der Playground baut jede Antwort selbst.** Von einer Sitzung nimmt er Daten, das Ergebnis
  einer Operation, und nie eine fertige Antwort. Er gibt den Status weiter, den Body, einen
  Medientyp nur, wenn er einer aus der Liste ist, die der Server selbst verwendet, und sieben
  Kopfzeilen beim Namen: `Location`, `Allow` und die fünf Kopfzeilen `X-Rusterpret-`. Ein
  `Location` wird nur weitergegeben, wenn es ein Pfad auf der Sitzung ist, mit dem Präfix der
  Vorschau davor. Eine Sitzung, die jemand übernommen hat, kann deshalb keine Kopfzeile ihrer Wahl
  und kein Skript an die Adresse des Editors schicken.
- **Ein Besucher ist ein Token in einer Kopfzeile.** `POST /.rusterpret/playground/session`
  öffnet eine Sitzung und gibt ihr Token zurück, 16 Bytes aus der Zufallsquelle des Systems, und
  `POST /.rusterpret/playground/reset` beendet sie und öffnet eine frische. Die Seite hält das
  Token im Sitzungsspeicher ihres Tabs und schickt es als `Authorization: Bearer`. Es gibt kein
  Cookie, also trägt keine Anfrage eine Sitzung, ohne sie zu kennen, und ein zweiter Tab ist ein
  zweiter Besucher.
- **Die Operationen einer Sitzung sind die Schnittstelle, die es gibt.** Mit dem Token antwortet
  `/.rusterpret/api/<operation>` wie die HTTP-API eines Servers, mit denselben elf Operationen,
  Argumenten, Ergebnissen und Arten von Fehlern, und `/.rusterpret/mcp` spricht MCP über HTTP für
  die Sitzung. Die Seite des Playgrounds benutzt `read`, `write` und `describe` auf diesem Weg und
  hat keinen eigenen Zugang. Im Programm hält der MCP-Server keinen Server mehr: Er hält etwas, das
  eine Operation beantwortet und den ausgelieferten Ordner nennt, und ein Server und eine Sitzung
  sind je eines davon.

### Die Vorschau

- **Eine Vorschau wird mit einem eigenen Schlüssel benannt,** nicht mit dem Token:
  `/.rusterpret/preview/<key>/<address of the page>`. Wer die Adresse einer Vorschau sieht, in
  einem Log oder in einem `Referer`, hat die Sitzung nicht. Das Log des Playgrounds zeigt vier
  Zeichen eines Schlüssels.
- **Jede Antwort einer Vorschau steht in einer Sandbox.** Sie trägt
  `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'` und ein
  `frame-ancestors`, das den Editor nennt, und der Rahmen der Seite hat dieselbe `sandbox`. Der
  Browser gibt einem solchen Dokument einen eigenen Ursprung, gleich von welcher Adresse es kam,
  also kann das Skript der Seite eines Besuchers den Speicher des Editors nicht lesen, in dem das
  Token liegt. Jede Antwort des Ports der Vorschauen trägt sie, auch eine 404 außerhalb der
  Vorschauen und die Antwort auf eine Anfrage, die nicht gelesen werden konnte, etwa ein Formular
  von mehr als 64 KiB (413) oder ein zu großer Kopf (431). An einer Adresse bekommt sie ein Pfad
  unterhalb von `/.rusterpret/preview/`, soweit die Anfragezeile angekommen ist.
- **Zwei Ursprünge oder eine Adresse.** Standardmäßig kommen die Vorschauen von einem zweiten
  Port, einem zweiten Ursprung: Der Port des Editors beantwortet keine Vorschau, und der Port der
  Vorschauen beantwortet nichts anderes. `--one-address` liefert beides an einem Port aus, für
  einen Ort, der nur einen Port bietet. Dann hält nur die Sandbox eine Vorschau vom Editor
  getrennt, und der Playground sagt das beim Start.
- **Eine Seite in einer Vorschau verlinkt relativ.** Die Vorschau liegt unterhalb eines Präfixes,
  also verlässt `href="/x"` sie und bekommt 404. Der Playground schreibt ein `Location` um und
  nichts in einem Body. Ein Hostname für jede Sitzung ließe eine Seite verlinken, wie sie will.
  Das braucht einen Wildcard-Namen und ein Wildcard-Zertifikat und wird zusammen mit einem Host
  entschieden.

### Wer beantwortet wird, und wie lange

- **Der Playground lauscht auf `127.0.0.1` und hat keine Option für eine andere Adresse.** `Host`
  muss `127.0.0.1` oder `localhost` mit dem Port sein oder ein mit `--host` gegebener Name, der
  für einen Proxy auf demselben Rechner gedacht ist. Ein anderer Name bekommt 403 und einen Satz,
  der `--host` nennt.
- **Eine Anfrage, die eine Sitzung öffnet, zurücksetzt oder benutzt, nennt keinen fremden
  Ursprung:** kein `Origin`, einen der bekannten Namen, oder irgendeinen Ursprung, wenn der Browser
  selbst sagt, dass die Anfrage vom selben Ursprung kommt (`Sec-Fetch-Site: same-origin`), was ein
  Proxy, der `Host` umschreibt, von der Adresse übrig lässt, die der Besucher eingegeben hat.
  `cross-site` und `same-site` werden abgewiesen. Eine Vorschau wird allein über ihren Schlüssel
  beantwortet, weil ein Dokument in einer Sandbox keinen Ursprung hat, den es nennen könnte.
- **Grenzen:** 8 Sitzungen gleichzeitig (`--sessions`), und ein Besucher darüber hinaus bekommt
  503 mit der Art `busy`. Eine Sitzung endet nach 600 Sekunden ohne Nutzung (`--idle`), nach
  3,600 Sekunden in jedem Fall (`--lifetime`) und wenn ein Aufruf an sie länger als 120 Sekunden
  dauert (`--call-limit`), was mehr ist, als eine Analyse und das Warten auf eine Sperre zusammen
  dauern dürfen. Um eine Sitzung zu beenden, tötet der Playground ihren Prozess, schließt die
  Verbindung zu ihr selbst und löscht ihren Ordner, also kann eine Sitzung, die ihr Ende offen
  hält, keine Anfrage warten lassen. Ein Faden beendet die Sitzungen. Er schläft bis zur frühesten
  Frist, die er kennt, und nie länger als die Aufrufgrenze, also wird ein Aufruf, der beginnt,
  während er schläft, zu seiner eigenen Frist beendet.
- **In einer Sitzung gelten die Grenzen einer Anfrage und einer Analyse,** wie in jedem
  Rusterpret mit eingeschalteter Schnittstelle: 100,000,000 Schritte, 1,000 verschachtelte
  Aufrufe, 4 MiB Stack und 64 MiB Heap für einen Lauf, 30 Sekunden für eine Analyse, Dateien nur
  unterhalb des Ordners der Sitzung, eine leere Umgebung für den Compiler. Ein Test schreibt elf
  Versuche, hinauszukommen, in die Seite eines Besuchers, während ein zweiter Besucher und eine
  Datei außerhalb existieren: eine Datei außerhalb und die Quelle des Nachbarn, je zur
  Kompilierzeit und zur Laufzeit, ein Modul außerhalb, ein Link, der hinausführt, die Umgebung zur
  Kompilierzeit und zur Laufzeit, eine ausgehende Verbindung, eine Schleife ohne Ende und Speicher
  ohne Ende. Zehn werden mit dem Status und der Art von Fehler beantwortet, die sie in einem Server
  mit `--api` haben, `option_env!("HOME")` findet nichts, und danach zeigen beide Sitzungen das
  unberührte Beispiel, und die Datei außerhalb ist unverändert.

### Die Grenze, die geschrieben ist und nicht gelaufen ist

Der Auftrag nennt, was ein Playground hinter einem Link braucht: Isolation durch das
Betriebssystem, eine vorbereitete und schreibgeschützte Laufzeit, eine Sitzung im Speicher,
begrenzte Ressourcen und kein ausgehendes Netz. Die Prüfungen oben sind nichts davon. Sie wurden
gemacht, damit ein Programm, das Seiten für dich schreibt, nicht lesen kann, was du ihm nicht
gezeigt hast, und ein Fehler im Interpreter oder im Compiler-Frontend wäre ein Fehler mit den
Rechten des Benutzers, der den Playground gestartet hat. Die Analyse einer Seite ist in der Zeit
begrenzt und in nichts anderem.

Deshalb ist eine zweite Grenze geschrieben. Mit `--machine`, `--kernel` und `--image`, und
`--memory` und `--processors`, ist jede Sitzung eine virtuelle Maschine: Der Playground schreibt
einen Plan für Firecracker mit dem Kernel, dem Abbild als schreibgeschütztem Wurzelgerät, der
Größe des Speichers, der Zahl der Prozessoren, einem vsock-Gerät und keinem Netzwerkgerät,
startet ein Firecracker je Sitzung mit `--no-api` und diesem Plan und erreicht die Sitzung, indem
er sich mit dem Unix-Socket der Maschine verbindet und `CONNECT 1024` sendet. Seine Schnittstelle
wurde in den Dokumenten von Firecracker 1.18.0 gelesen und nicht aus dem Gedächtnis geschrieben.
Im Gast hängt ein erster Prozess von 79 Zeilen (`guest/`, ein eigenes Paket mit den Crates
`vsock` und `nix`, weil die Standardbibliothek keinen vsock-Socket und kein `mount` hat) `/proc`
und zwei Dateisysteme im Speicher von je 64 MiB ein, wartet auf die eine Verbindung und gibt sie
`rusterpret mcp` als Standardeingabe und Standardausgabe, als Benutzer ohne Rechte. Wenn die
Sitzung endet, beendet er die Maschine. `guest/image.py` baut das Abbild aus dem Programm, den
Bibliotheken, gegen die es gelinkt ist, den Quellen der Standardbibliothek und der vorbereiteten
Bibliothek: 559 MB Dateien in einem squashfs von 167 MB, gebaut in 12 Sekunden.

**Nichts davon ist in einer virtuellen Maschine gelaufen.** Der Benutzer, als der die Agenten auf
der Linux-Testmaschine arbeiten, darf `/dev/kvm` nicht öffnen. Was lief: Der erste Prozess wurde
gebaut, das Abbild wurde gebaut und aufgelistet, und ein Test startet den Playground mit einem
Stellvertreter für Firecracker, einem Skript, das nur am Leben bleibt, während der Test dort
lauscht, wo Firecracker es täte, `OK` antwortet und die Bytes an eine echte Sitzung weitergibt.
Das zeigt, dass der Plan, die Verbindung und das Ende einer Sitzung zusammenpassen. Es zeigt
nicht, dass Firecracker tut, was seine Dokumente sagen, dass der Gast bootet, was eine Maschine
kostet oder dass auch nur ein Angriff von ihr aufgehalten wird.
`research/2026-12-04-playground/border.txt` enthält jede abgerufene Datei mit ihrer Prüfsumme,
was gelesen wurde und was ungeprüft ist.

### Tests

106 Tests, dreizehn mehr als in 0.1.12:

- `a_session_of_the_playground_keeps_what_its_page_stored_and_runs_a_changed_page` geht den
  Auftrag durch: ein Vorgang, mit dem Formular abgeschlossen, die Beschriftung des Knopfes
  geändert, der Vorgang weiterhin abgeschlossen, ein zweiter Besucher mit der unberührten Seite.
  Die Funktionen des Beispiels werden auch in den Test kompiliert und antworten nativ gleich.
- `the_playground_shows_the_diagnostic_of_a_page_and_runs_it_again_after_the_correction`.
- `a_reset_ends_a_session_and_starts_a_fresh_one`,
  `a_session_ends_when_it_was_not_used_for_the_idle_time`, `a_session_ends_at_its_longest_lifetime`
  und `the_playground_takes_no_more_sessions_than_it_was_started_for`.
- `the_playground_keeps_the_application_and_the_previews_apart` und
  `a_playground_at_one_address_serves_the_previews_there_and_sandboxes_them`: welcher Port was
  beantwortet, die Kopfzeilen jeder Art von Antwort, die Namen und Ursprünge, die abgewiesen
  werden.
- `an_agent_drives_a_session_of_the_playground_through_the_api_and_both_ways_of_mcp`.
- `a_request_that_cannot_be_read_gets_the_headers_of_the_door_it_reached`: 40 Anfragen, die der
  Server nicht lesen kann, an beiden Ports und an einer Adresse, jede auf ihren Status und ihre
  ganze `Content-Security-Policy` geprüft.
- `a_session_behind_a_machine_starts_from_a_plan_without_a_network_device_and_is_reached_over_its_socket`
  und `a_call_that_hangs_ends_its_session_at_the_call_limit_also_when_the_idle_time_is_longer`,
  mit dem oben beschriebenen Stellvertreter. Sie werden auf jedem System außer Linux ignoriert.
  Der zweite gibt zwei Sitzungen einen Gast, der aufhört zu antworten, mit einer Zeit ohne Nutzung
  von 60 Sekunden und einer Aufrufgrenze von 2 Sekunden, und verlangt, dass jede Sitzung zwischen
  der Aufrufgrenze und 1.5 Sekunden danach endet, einmal für den ersten Aufruf einer Sitzung und
  einmal für einen Aufruf, der beginnt, nachdem sich der Faden, der Sitzungen beendet, schlafen
  gelegt hat.
- `a_page_of_a_visitor_reaches_nothing_outside_its_session`, die elf oben beschriebenen Versuche.

`command_line_rejects_bad_invocations` hat die Optionen des Playgrounds bekommen. Ein neuer
Bereich der Teststeuerung, `playground-page`, lässt das Skript der Seite in Node gegen einen
echten Playground und einen Stellvertreter für das Dokument laufen, der die Einträge im Verlauf
des Tabs zählt, und in einem zweiten Playground mit einer Lebensdauer von 3 Sekunden: 40
Prüfungen. Mit dem Skript des ersten Modells scheitern 9 der 35 Prüfungen, die es damals gab, und
mit dem Skript von `d8a8cfd` die 2, die den Text des Hinweises nach dem Ende einer Sitzung prüfen,
wie unten bei den Fehlern beschrieben. Zwei weitere Bereiche prüfen Format und Lint des Pakets des
Gastes.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` am 2026-12-04 gemessen, nach demselben
Start der Maschine wie die Zahlen von 0.1.1 bis 0.1.12, auf dem Commit `aa1e014`, dessen Code der
veröffentlichte Code ist, abgesehen von der Versionsnummer, in zwei Durchgängen: von 14:08 bis
15:27, während ein anderes Projekt der Maschine mit einer Last bis 54 baute und testete, und von
15:40 bis 16:15, bei einer Last von 0.4 bis 3.5, für die vier Phasen, deren erste Läufe keinen
Vergleich trugen. Der Benchmark, die ersten Starts und die Phasen `pause` und `pages` liefen
abwechselnd gegen `rusterpret` 0.1.12, wie von crates.io installiert. Die Zahlen stehen mit ihrer
Methode und beiden Durchgängen in [`BENCHMARKS.md`](BENCHMARKS.md), und die Rohausgabe beider
Durchgänge liegt in `research/2026-12-04-playground/measure/`.

- **Der Playground:** Eine Sitzung startet in etwa 8 ms, und ihre erste Vorschau, die die Seite in
  einem frischen Analyseprozess der Sitzung vorbereitet, dauert 71 bis 74 ms. Eine unveränderte
  Vorschau dauert im Median 0.51 ms, 0.12 bis 0.13 ms mehr als dieselbe Seite von `serve`, und ein
  Speichern, bis die Vorschau es zeigt, 24.2 bis 29.5 ms, 0.6 bis 2.3 ms mehr als ein Speichern und
  ein `GET` von `serve` im selben Lauf. Eine Sitzung hält nach ihrer ersten Vorschau 128 MiB in
  ihren beiden Prozessen und nach 200 Speichervorgängen 142 MiB, also brauchen die 8 Sitzungen, die
  ein Playground standardmäßig hält, etwa 1.0 GiB.
- **Seiten antworten wie in 0.1.12.** Jede Zeile des Benchmarks überlappte den Bereich von 0.1.12;
  in einem Lauf von 0.1.13, mit 0.75 Prozessoren anderer Prozesse, lagen drei Zeilen nach einer
  Änderung höher. `examples/vorgaenge`, `collections.rs` und `integers.rs` lagen mit denselben
  Schritten in jedem Lauf niedriger, dem wurde nicht nachgegangen. Die vier Wege der Schnittstelle
  lagen innerhalb der Bereiche des Abschnitts von 0.1.12 oder darunter.
- **Eine frische Installation unter Linux** dauerte 52.2 bis 62.2 Sekunden einmaliger Einrichtung,
  gegenüber 44.9 und 47.5 Sekunden bei 0.1.12 in zwei seiner Läufe, mit 25.0 bis 30.1 s für die
  Toolchain und 16.6 bis 16.9 s für den ersten Start. Die ersten Starts des zweiten Durchgangs,
  abwechselnd mit 0.1.12, überlappen: 13.85 bis 14.62 s gegenüber 14.41 bis 14.77 s.
- **Das Programm ist 13.9 Prozent größer:** 1,727,504 Bytes gegenüber 1,516,368 Bytes von 0.1.12
  wie installiert. Die Dateien der Seite des Playgrounds und ihres Beispiels machen 58,721 Bytes
  davon aus.
- **Im ersten Durchgang dauerte die erste Anfrage nach einer Änderung der kleinen Seite der
  Schnittstelle im Median 22.7 bis 33.2 ms** statt etwa 7 ms, in allen drei Läufen und auf allen
  vier Wegen. Nebeneinander brauchten beide Programme 7.0 bis 7.6 ms, und der zweite Durchgang
  ergab 6.8 bis 7.6 ms. Was den ersten Durchgang langsamer machte, wurde nicht gefunden.

### Überprüfung von 0.1.13

- 106 Tests in `tests/acceptance.rs`, alle unter Linux, und 2, die dort ignoriert werden und die
  `measure.py` ausführt: der Benchmark und der Dauerlauf. Davon starten 105 das echte Programm und
  sprechen mit ihm über HTTP, über seine Standardeingabe oder über einen Playground, einer hält die
  sechs Sprachen und den Installer synchron.
- Jeder neue Test lief gegen den Code, den er korrigiert: der Test der Seite in Node mit dem Skript
  des ersten Modells `b2edcb2`, bei dem 9 seiner 35 Prüfungen scheiterten, und mit dem Skript von
  `d8a8cfd`, bei dem die 2 Prüfungen des Hinweises scheiterten; der Test der Anfragen, die nicht
  gelesen werden können, und der Test eines hängenden Aufrufs gegen den Code von `d8a8cfd`, wo
  beide scheiterten, der zweite in 4 von 4 Läufen
  (`research/2026-12-04-playground/corrections-with-d8a8cfd.txt`).
- Unabhängige Prüfungen durch den Agenten „Rusterpret Debugger“ auf dem MacBook mit Apple M5 Max
  und macOS 27.0.1, mit Chromium 158.0.8127.108, von außen als Besucher und durch Lesen des Codes
  (`research/2026-12-04-playground/probe.txt` und `mac/`):
  - `b2edcb2`, das erste Modell: 18 von 19 Prüfungen eines Besuchers bestanden; der Rahmen kehrte
    nach einem Zurücksetzen und nach einem Schritt zurück zu einer beendeten Vorschau zurück (der
    erste Fehler unten).
  - `fba5524`, die Korrektur: 19 von 19 Prüfungen und beide Tests des Verlaufs bestanden.
  - `d8a8cfd`, der erste Kandidat: 19 von 19 Prüfungen und beide Tests des Verlaufs, zwölf
    Bildpaare gegen `fba5524`, die Grenzen als Besucher, drei Arten von Fehlern einer Seite über den
    Editor, und die 18 Antworten der Schnittstelle eines Servers gleich denen von `v0.1.12`. Die
    Suite: 94 bestanden, 0 fehlgeschlagen, 2 ignoriert und 10 namentlich ausgelassen, die der Agent
    nicht ausführt: die sieben, die einen Ordner tauschen, während ein Aufruf oder ein Lesen läuft,
    und drei, die außerhalb des ausgelieferten Ordners oder in der Sitzung eines anderen Besuchers
    zu lesen versuchen, darunter die Angriffe eines Besuchers. Er fand die drei Fehler unten, die
    `aa1e014` korrigiert.
  - `aa1e014`, die Prüfung dieser Korrekturen: 19 von 19 Prüfungen und beide Tests des Verlaufs,
    ein Formular von 65,537 Bytes mit 413 und der Sandbox an beiden Türen und an einer Adresse
    beantwortet, der Hinweis ohne Grund nach der längsten Lebensdauer, der Wächter in einem Modell
    der Zeiten, der Test der Seite in Node mit 40 Prüfungen und die Suite: 94 bestanden,
    0 fehlgeschlagen, 4 ignoriert, dieselben 10 ausgelassen.
  - `6a6f779`, der Release-Kandidat, dessen Code der veröffentlichte Code ist: auf dem Mac nicht
    geprüft, weil der Prüfrechner vor der Veröffentlichung nicht verfügbar war. Der zuletzt dort
    geprüfte Stand ist `aa1e014` oben, dessen Code sich nur in der Versionsnummer unterscheidet;
    der Test der Dokumente lief in `full` unter Linux.
- `uv run --no-project testctl.py full` bestand auf einer isolierten Kopie von Commit `6a6f779`,
  dessen Code der veröffentlichte Code ist, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt:
  Format und Lint des Programms, des Fuzz-Pakets und des Pakets des Gastes, die 106 Tests, dieselben
  Tests mit der Standardbibliothek von macOS, unter Linux interpretiert (105 bestanden, einer mit
  seinem Grund ausgelassen), der Test der Seite in Node (40 Prüfungen), die Prüfung mit dem
  offiziellen TypeScript-Client für MCP (33 Prüfungen über jeden Transport), der tiefe Zufallslauf
  mit dem neuen Seed 1796398725 und 20,000 Runden, drei Minuten Fuzzing für jedes der vier Ziele
  (in diesem Budget nichts gefunden) und `cargo package`. Aus einem früheren Lauf übernommen:
  nichts. Übersprungen: Miri und Loom, weil das Skript kein `unsafe`, keine Atomics und keine
  `UnsafeCell` in `src/` fand. Unvollständig: nichts. Kein Zeitplan ist eingerichtet, und der Lauf
  sagt das.
- Die Messungen liefen mit `measure.py`, in zwei Durchgängen, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ in der README lief auf dem
  endgültigen Code und gab das Ergebnis, das die Tabelle nennt, darunter die 13 Zeilen des
  Playgrounds. Nicht wiederholt: das Öffnen einer Seite in einem Browser auf dem Linux-Rechner, der
  dafür keinen Browser hat.
- Nicht ausgeführt: eine Sitzung in einer virtuellen Maschine, auf keinem Rechner, und auf dem Mac
  die 10 oben genannten Tests, die unter Linux liefen.

### Veröffentlichung von 0.1.13

Veröffentlicht am 2026-12-04: der Commit `f11be59` mit dem Tag `v0.1.13` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.13 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.13 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 10.4 Sekunden, der Build 9.1 Sekunden. Der erste Start des installierten Befehls dauerte 14.8 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/` aus einem frischen Klon: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,727,488 Bytes, 256 mehr als der Build im Checkout. Dem wurde nicht nachgegangen.
- Der Playground des installierten Befehls, mit zwei Ports und dem Cache dieses ersten Starts: Seine Seite antwortete mit 200. Eine neue Sitzung zeigte in ihrer Vorschau das Beispiel mit dem Knopf `Erledigt`, und deren Antwort trug `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors http://127.0.0.1:20015 http://localhost:20015`; das Protokoll nannte 76 ms für die erste Vorbereitung der Seite in der Sitzung. Nach einem Speichern über die Schnittstelle der Sitzung, das die Beschriftung zu `Abhaken` änderte, zeigte die Vorschau `Abhaken`. Nach einem Speichern mit einem Typfehler antwortete sie mit 500 und `error[E0308]: mismatched types`, und nach dem Speichern, das ihn korrigierte, wieder mit 200. Eine zweite Sitzung zeigte `Erledigt`. Ein Zurücksetzen gab der Sitzung ein neues Token, und ihre alte Vorschau antwortete mit 404.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.12 enthielt, ersetzte es in 9.5 Sekunden durch 0.1.13. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab nach 14.5 Sekunden seine Adresse aus, und er lieferte für `hello.rs` `42`. Der Ordner von 0.1.12 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.13. 31.7 Sekunden insgesamt, 9.4 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 14.7 Sekunden dauerte, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `f11be59` mit dem Tag `v0.1.13`, bestand `cargo test` in seinem ersten Lauf nicht: 105 bestanden, 1 gescheitert, 2 ignoriert, in 80.6 Sekunden. Der gescheiterte Test, `a_session_ends_at_its_longest_lifetime`, startet einen Playground, dessen Sitzungen 2 Sekunden dauern, und erwartet, dass die erste Vorschau einer Sitzung innerhalb dieser Zeit mit 200 antwortet; sie antwortete anders. Was sie antwortete, ist nicht bekannt, weil der Test seinen Ordner mit dem Protokoll entfernt und das Skript dieser Prüfung nur die Zeilen behielt, die das Scheitern nannten. Derselbe Test bestand danach allein 5 von 5 Malen, und die ganze Suite bestand 5 weitere von 5 Malen mit 106 bestandenen und 2 ignorierten Tests, in 64.3 bis 64.5 Sekunden. Im Debug-Build, den `cargo test` verwendet, dauerte die erste Vorbereitung der Seite einer Sitzung in einem allein gestarteten Playground 408 bis 571 ms. Der Test kommt in 0.1.14 als Erstes.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert.

### In 0.1.13 noch nicht unterstützt

Alles, was für 0.1.12 aufgeführt ist, gilt weiterhin. Dazu kommt:

- **Ein Playground für andere.** Keine Grenze des Betriebssystems ist gelaufen, also gibt es keinen
  öffentlichen Playground, und das Programm kann auf keiner anderen Adresse als `127.0.0.1`
  lauschen.
- **Eine Sitzung in einer virtuellen Maschine** ist geschrieben und nicht geprüft, wie oben
  beschrieben. Nirgends gelaufen ist auch: Quelltext, der die Analyse Speicher oder Zeit ohne Ende
  verbrauchen lässt, weil er sie ohne Grenze dem Rechner selbst nehmen würde. Eine Grenze der
  Prozessorzeit auf dem Host und der Jailer von Firecracker, der Rechte braucht, fehlen.
- **Browser.** Die Seite wurde in Chromium 158 auf macOS geöffnet. Firefox und Safari haben sie
  nicht gezeigt.
- **Der Editor** ist ein Textfeld für die eine Datei `index.rs`, ohne Hervorhebung. Eine
  Einrückung mit der Tab-Taste nimmt das Rückgängigmachen des Browsers nicht in jedem Browser
  zurück.
- **Eine Seite in einer Vorschau, die ab der Wurzel verlinkt,** verlässt die Vorschau.
- **Ein Playground, der hart beendet wird,** lässt die Ordner seiner Sitzungen zurück, bis der
  nächste am selben Port startet. Die Sitzungen selbst enden, weil sich ihre Eingabe schließt.
- **`about` nennt einer Sitzung den Pfad ihres Ordners** auf dem Rechner des Playgrounds.

### Fehler in 0.1.13 und was sie gelehrt haben

- **Ein Dialog und ein Rahmen teilten sich die Historie des Tabs.** Die Seite des Playgrounds
  schloss einen Dialog, indem sie in der Historie einen Schritt zurückging; so lässt die Seite, von
  der sie ausgegangen ist, die Zurück-Geste einen Dialog schließen. Eine neue Vorschau zeigte sie,
  indem sie ihrem Rahmen eine neue Adresse gab. Ein Rahmen, der navigiert wird, legt einen Eintrag
  in der Historie seines Tabs an. Nach einem Reset nahm der Schritt zurück des Dialogs diesen
  Eintrag statt des eigenen, und der Rahmen kehrte zu der Vorschau zurück, die gerade geendet
  hatte. Nachdem eine Sitzung im Leerlauf geendet hatte, tat die Zurück-Taste des Browsers
  dasselbe. Die Linux-Maschine hat keinen Browser, deshalb war die Seite über HTTP geprüft worden
  und dadurch, dass ihr Skript in Node gegen einen Ersatz für das Dokument lief, und dieser Ersatz
  hatte keine Historie. Der Agent „Rusterpret Debugger“ fand beides beim ersten Besuch in Chromium
  auf einem Mac. Regel: Eine Seite, die einen Rahmen mit fremden Dokumenten hält, baut nichts auf
  die Historie des Tabs. Eine Vorschau bekommt für jede Adresse einen frischen Rahmen, ein Dialog
  legt keinen Eintrag an, und der Ersatz für das Dokument zählt die Einträge der Historie, sodass
  der Test mit dem Skript im alten Stand fehlschlägt. Was eine Seite mit der Historie, dem Fokus
  oder einem Rahmen tut, wird in einem Browser angesehen, bevor sie jemandem gezeigt wird.
  Die korrigierte Seite bestand denselben Besuch in Chromium 158 auf macOS, auch mit Schritten
  zurück über die Einträge, die ein Formular in einem ersetzten Rahmen hinterlassen hatte. Firefox
  und Safari sind offen.
- **Eine arbeitende Sitzung galt als untätig.** Die Zeit ohne Nutzung wurde ab dem Beginn des
  letzten Aufrufs einer Sitzung gezählt. Ein Aufruf, der länger lief als diese Zeit, zum Beispiel
  eine Analyse, hätte seine eigene Sitzung beendet. Gefunden wurde das, als ein Test mit einer
  Leerlaufzeit von einer Sekunde geschrieben wurde, bevor ein Lauf es zeigte. Regel: Eine Zeit
  ohne Nutzung beginnt, wenn die Arbeit endet, und was arbeitet, ist nicht untätig.
- **Ein Test wartete auf Fäden, die nicht enden konnten.** Ein Test der zweiten Grenze reichte
  Bytes zwischen einem Socket und einer Sitzung in zwei Fäden innerhalb von `thread::scope`
  weiter. Als eine Zusicherung fehlschlug, wartete der Scope auf diese Fäden, die auf das andere
  Ende warteten, und der Lauf hing, statt fehlzuschlagen. Er hielt die Linux-Maschine zehn
  Minuten lang kurz vor der Messung eines anderen Threads fest und wurde von Hand beendet.
  Regel: Ein Faden, der erst endet, wenn die andere Seite endet, wird nicht in einem Scope
  gestartet, dessen Zusicherungen fehlschlagen können, und ein neuer Test, der Prozesse startet,
  läuft zuerst allein und mit einer Zeitgrenze.
- **`std::io::copy` zwischen einem Socket und einer Pipe.** Derselbe Test hing aus einem zweiten
  Grund. `std::io::copy` aus einem Unix-Socket in eine Pipe benutzt unter Linux `splice`, und auf
  der Linux-Maschine (Kernel 7.0.0-44) bekam der Prozess, der die Pipe las, nichts, solange die
  Kopie auf mehr aus dem Socket wartete: Er saß in nicht unterbrechbarem Schlaf, was ein Programm
  von 60 Zeilen zeigt (`research/2026-12-04-playground/splice/`). Mit einer Schleife aus `read`
  und `write` besteht der Test. Regel: Wo ein Prozess eine Pipe liest, die aus einem Socket
  gespeist wird, werden die Bytes mit `read` und `write` weitergereicht, oder der Prozess bekommt
  den Socket selbst, wie es der erste Prozess eines Gasts tut.
- **Eine Antwort trug nicht die Kopfzeilen ihrer Tür.** Jede Antwort einer Vorschau trägt eine
  `Content-Security-Policy` mit `sandbox`, und der Playground setzte sie dort, wo er eine Anfrage
  beantwortet. Eine Anfrage, die der Server nicht lesen kann, etwa ein Formular von mehr als
  64 KiB, ein zu großer oder fehlerhafter Kopf oder eine Anfrage, die nicht rechtzeitig ankommt,
  wird früher beantwortet, dort, wo die Verbindung gelesen wird, und diese Antwort ging mit der
  Richtlinie hinaus, die jeder Server seinen eigenen Texten gibt, ohne `sandbox`. Ein Besucher sah
  einen blockierten Rahmen statt der 413. Der Agent „Rusterpret Debugger“ fand das mit einem
  Formular von 65,537 Bytes, an beiden Türen und mit `--one-address`. Regel: Was für jede Antwort
  einer Tür zugesagt ist, wird dort gesetzt, wo die Tür antwortet, auch für eine Antwort, die
  kommt, bevor die Anfrage gelesen werden konnte, und ein Test schickt jede Art unlesbarer Anfrage
  an jede Tür.
- **Ein Hinweis nannte einen Grund, den die Seite nicht kannte.** Wenn ein Speichern seine Sitzung
  beendet vorfand, sagte die Seite, die Sitzung sei eine Weile nicht benutzt worden. Die Seite
  erfährt nur, dass die Sitzung fort ist. Sie kann auch ihre längste Lebensdauer erreicht haben
  oder von einem Aufruf beendet worden sein, der zu lange dauerte. Der Agent „Rusterpret Debugger“
  sah das mit `--lifetime 20` und einem Lesezugriff alle 750 ms. Der Playground kennt den Grund
  und schreibt ihn in sein Protokoll. Regel: Eine Seite sagt, was sie weiß. Der Hinweis sagt
  jetzt, dass die Sitzung beendet war, und die zwei Antworten des Servers, die nur ein
  Zurücksetzen und die Zeit ohne Nutzung nannten, nennen jeden Grund oder keinen.
- **Ein Wächter schlief über eine Frist hinweg, die entstand, während er schlief.** Der Wächter
  der Sitzungen schlief bis zur frühesten Frist, die er kannte: dem Ende der Zeit ohne Nutzung,
  der längsten Lebensdauer oder der Aufrufgrenze eines laufenden Aufrufs. Ein Aufruf, der begann,
  nachdem er sich schlafen gelegt hatte, setzte eine Frist vor sein Aufwachen, und nichts weckte
  ihn. Mit den Standardwerten wurde ein hängender Aufruf so erst nach bis zu 600 Sekunden bemerkt
  und nicht nach 120. Der Test der Maschine hatte eine Zeit ohne Nutzung, die kürzer war als die
  Aufrufgrenze, und das verbarg den Fehler. Der Agent „Rusterpret Debugger“ fand ihn im Code und in
  einem Modell der Zeiten. Regel: Ein Wächter schläft höchstens bis zur frühesten Frist, die
  entstehen kann, während er schläft, bei diesem also bis zur Aufrufgrenze, und ein Test einer
  Grenze belegt eine obere Schranke, mit einem Ereignis, das seine Schritte ordnet, statt mit
  einer Wartezeit.
- **Ein Test, der früh zurückkehrte, galt als bestanden.** Der Test einer Sitzung hinter einer
  Maschine kehrte auf jedem System außer Linux vor seiner ersten Zusicherung zurück, und der Lauf
  des Agenten „Rusterpret Debugger“ auf macOS zählte ihn als bestanden. Regel: Ein Test, der auf
  einem System nicht laufen kann, wird dort als ignoriert markiert, mit seinem Grund, damit die
  Zahlen sagen, was lief.
- **Ein Test, der einen Schritt vor einer festen Zeit beendet braucht, während die Suite neben ihm
  läuft.** `a_session_ends_at_its_longest_lifetime` gibt einer Sitzung 2 Sekunden und erwartet ihre
  erste Vorschau innerhalb dieser Zeit. Allein wird diese Vorschau im Debug-Build in 0.4 bis 0.6
  Sekunden vorbereitet, aber `cargo test` führt so viele Tests gleichzeitig aus, wie der Rechner
  Threads hat, hier 32, und fast alle starten Server und Analysen. In einem von sechs Läufen in
  einem frischen Klon des veröffentlichten 0.1.13 antwortete die Vorschau nicht mit 200. Regel: Ein
  Test, der einen Schritt vor einer Zeitgrenze beendet braucht, misst diesen Schritt unter der Last
  der ganzen Suite oder nimmt die Grenze von einem Ereignis statt von der Uhr.
- **Eine Prüfung nach der Veröffentlichung, die eine Zeile eines Scheiterns behielt.** Das Skript,
  das `cargo test` im frischen Klon ausführte, leitete die Ausgabe durch einen Filter für die
  Zeilen des Ergebnisses, und der Test entfernt seinen Ordner mit dem Protokoll seines Playgrounds,
  deshalb ist verloren, was die Vorschau antwortete, als der Test scheiterte. Regel: Eine Prüfung
  behält die ganze Ausgabe jedes Laufs in einer Datei, und ein Test, der scheitert, zeigt das
  Protokoll des Servers, den er gestartet hat.

## 0.1.12 (2026-12-04)

0.1.12 wendet die Regel von 0.1.11, dass ein Pfad dort verwendet wird, wo er geprüft wurde, auf
alles andere an, was einen Pfad prüft: die Operationen der Schnittstelle für Programme, die Dateien
lesen, schreiben, verschieben und entfernen, die Auslieferung einer Datei, die Quelle einer Seite
und die Dateien, aus denen eine Seite kompiliert wird, solange die Schnittstelle eingeschaltet ist.
Mit dem Code von 0.1.11 führte ein Ordner, der zwischen der Prüfung und der Verwendung gegen einen
symbolischen Link getauscht wurde, jede der 15 Operationen eines neuen Tests aus dem ausgelieferten
Ordner hinaus, über jeden der drei Wege der Schnittstelle: 13 änderten Dateien außerhalb, und 2
antworteten mit einer Datei von außerhalb. Eine ausgelieferte Datei, die Quelle einer Seite, eine
Datei, die eine Seite einbindet, die Antwort von `get` und die Größe, die `describe` angibt, folgten
einem solchen Tausch ebenfalls. Da jetzt jedes Lesen eines geprüften Pfads gebunden ist, darf eine
Seite wieder symbolische Links anlegen und verschieben, solange die Schnittstelle eingeschaltet ist,
was 0.1.9 bis 0.1.11 mit 501 ablehnten. Eine Datei ohne Endung nimmt einem Programm gleichen Namens
nicht mehr die Adresse. Dieser Abschnitt hält außerdem fest, dass das veröffentlichte 0.1.11 die
Prüfung auf dem MacBook bestanden hat. 0.1.12 wurde unter Linux entwickelt und getestet
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### 0.1.11 auf einem Mac, nach seiner Veröffentlichung

Der Agent „Rusterpret Debugger“ prüfte das veröffentlichte 0.1.11, den Tag `v0.1.11` auf `29e7cb9`,
am 2026-12-04 ab etwa 01:33 mit den Schritten 1 bis 4 unter „Checking a Mac by hand“ in
`CONTRIBUTING.md`, auf dem MacBook des Inhabers, das als Modell `Mac17,6` ausgab, macOS 27.0.1
(Build `26A434`) auf `arm64`, Apple M5 Max, und mit der festgelegten Toolchain
(`rustc 1.102.0-nightly 5f4effd57`, LLVM 23.1.5).

- **Drei frische Installationen von crates.io** mit `measure.py` und der Phase `install`: rustup
  brauchte 0.8, 1.2 und 0.9 Sekunden, die Toolchain 13.1, 10.7 und 12.9 Sekunden, `cargo install`
  10.5, 9.4 und 9.7 Sekunden. Der erste Start mit leerem Cache-Ordner dauerte 8.22, 11.11 und 8.08
  Sekunden, die erste Anfrage danach 156.05, 161.39 und 156.13 ms. Alle 13,299 Antworten, 4,433 pro
  Lauf, hatten den erwarteten Status, den erwarteten Body, die erwartete Version und den erwarteten
  Zustand der Vorbereitung. Der Load Average des Mac blieb in jedem Lauf über 0.9: 4.62, 5.05 und
  8.05 nach den längsten Wartevorgängen.
- **Der Installer, wie ein Nutzer ihn ausführt**, vom Tag geladen und Byte für Byte gleich
  `install.sh`, installierte 0.1.11 in 27.641 Sekunden in ein leeres Home-Verzeichnis. Der Server gab
  `rusterpret 0.1.11 serving hello.rs` aus, die Seite antwortete `42`, und nachdem `6 * 7` zu
  `6 * 8` geändert wurde, antwortete sie `48`, 11.3 ms nach der Änderung.
- **Die Tests:** `cargo test -- --skip swapped --skip climbs` endete mit diesem Ergebnis: 86
  bestanden, keiner fehlgeschlagen, der Benchmark und die Messung `endurance` ignoriert, und die
  vier Tests, die einen Ordner tauschen, während ein Aufruf läuft, wie vereinbart ausgelassen, weil
  der Agent sie nicht ausführt. Die Tests dauerten 83.61 Sekunden. Die Umgebung des Agenten hielt
  die Ports der Server in einem ihm zugewiesenen Bereich; die Quellen und die Tests des Tags waren
  unverändert.
- **Das Beispiel zum Speichern:** Beide `POST`s für A-101 antworteten mit 303 und
  `Location: /vorgaenge?erledigt=A-101`, die Datei enthielt A-101 einmal, und nach einem Neustart
  zeigte die Liste den Vorgang als erledigt. Mit dem Ordner `.daten` auf `555` antwortete der `POST`
  für A-102 mit 500 und `Permission denied (os error 13)`, und die sechs Bytes der Datei blieben
  unverändert.

Die Prüfung fand einen Fehler in der Anleitung: Sie erwartete drei Zeilen in jeder Tabelle von
`install.txt`, und die Tabelle der Anfragen hat in jedem Lauf eine Zeile für jede der beiden
Beispielseiten, sechs insgesamt. `CONTRIBUTING.md` sagt das jetzt. Nicht ausgeführt: der Benchmark
gegen 0.1.10 auf einem ruhigen Mac, der fünfte Schritt, den der Inhaber freigibt, und die vier
Tests, die einen Ordner tauschen, die der Prüfung des Inhabers von Hand überlassen bleiben.

### Die Operationen der Schnittstelle verwenden einen Pfad dort, wo sie ihn geprüft haben

Die Schnittstelle für Programme liest, schreibt, verschiebt und entfernt Dateien mit ihren
Operationen `read`, `write`, `move` und `remove`, über die HTTP-API, MCP über HTTP und MCP über die
Standardeingabe gleichermaßen. Bis 0.1.11 prüfte jede von ihnen ihren Pfad, indem sie den Teil davon
auflöste, der existiert, und sah, dass er innerhalb des ausgelieferten Ordners liegt und keinen Teil
hat, der mit einem Punkt beginnt, und gab dann denselben Pfad an das System, das ihm erneut folgte.
Jetzt nehmen sie den Gang der Aufrufe einer Seite, `Walk` in `src/main.rs`, von einem offenen
Deskriptor des ausgelieferten Ordners aus:

- `read` und `write` durchlaufen den ganzen Pfad. Ein Link auf dem Weg oder an seinem Ende wird vom
  Gang gelesen, und die Datei wird relativ zu dem offenen Ordner geöffnet, der ihren letzten Namen
  enthält, mit `O_NOFOLLOW` und `O_NONBLOCK`, sodass eine Named Pipe, die in diesem Moment dorthin
  gelegt wird, die Anfrage nicht aufhält. Nur eine reguläre Datei wird gelesen.
- `write` legt fehlende Ordner einzeln an: Jeder wird durchlaufen und geprüft und in dem offenen
  Ordner darüber angelegt. Einem Ordner auf dem Pfad, der ein Link auf einen Ordner ist, wird
  gefolgt, wie bisher, und eine Datei an der Stelle eines Ordners beendet die Operation mit dem
  Fehler, den `fs::create_dir_all` liefert, `File exists` für den Ordner der Datei und
  `Not a directory` darüber, wie in 0.1.11.
- Ein Pfad, der einen Link passiert, der ins Leere führt, wird mit 403 abgelehnt, wie in 0.1.11, wo
  die Prüfung einen solchen Link nicht auflösen konnte: `write` legt das fehlende Ziel eines Links
  nicht an, und `read`, `move` und `remove` lehnen einen solchen Pfad ab, bevor sie sagen, dass eine
  Datei fehlt. Der neue Pfad von `move` wird ebenfalls mit 403 abgelehnt, wenn er ein Link zu einem
  Namen ist, der mit einem Punkt beginnt, oder ein Link aus dem Ordner hinaus, bevor die Quelle
  angesehen wird, wie in 0.1.11.
- `move` und `remove` durchlaufen den Ordner, der den letzten Namen enthält, und verwenden den Namen
  relativ zu ihm. Sie folgen nie einem Link am Ende eines Pfads: `remove` löscht einen Link und nicht
  das, wohin er führt, und `move` lehnt einen Link ab, wie bisher.
- Was abgelehnt wurde, bleibt mit 403 abgelehnt: ein Pfad, der den Ordner verlässt, ein Name, der mit
  einem Punkt beginnt, ein Link, der nach außen oder zu einem solchen Namen führt, und jede Datei
  außer der ausgelieferten, wenn eine einzelne Datei ausgeliefert wird. Ein Pfad mit einer Datei an
  der Stelle eines Ordners ist für `read`, `move` und `remove` eine fehlende Datei (404), wie bisher,
  und die Reihenfolge, in der `move` seine beiden Pfade ansieht, ist die von 0.1.11.

`an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`
zeigt es. Er führt 15 Operationen auf Pfaden unterhalb von `tor` aus, über jeden der drei Wege: das
Lesen einer Datei und eines Links auf sie, das Schreiben einer vorhandenen Datei, einer neuen Datei,
einer Datei in einem neuen Ordner und einer Datei in einem Ordner, das Verschieben einer Datei in
einen Ordner, eines Ordners, einer Datei in einen neuen Ordner, einer Datei in den ausgelieferten
Ordner und einer Datei aus dem ausgelieferten Ordner nach `tor`, und das Entfernen einer Datei, eines
Links, eines leeren Ordners und einer Datei in einem Ordner. Ist `RUSTERPRET_GATE` gesetzt, kündigt
jede Operation jeden Pfad an, den sie geprüft hat, und wartet, bevor sie ihn verwendet. Der Test
führt jede Operation einmal ohne Tausch aus und dann einmal für jede Ankündigung, und in diesem
Moment schiebt er `tor` weg und setzt an seine Stelle einen Link auf einen Ordner außerhalb der
Website, der dieselben Namen mit anderem Inhalt enthält. Er prüft zuerst den Zustand: den Ordner
außerhalb mit den Namen, Modi, Inhalten und Zeiten aller seiner Einträge vorher und nachher, und den
Link. Dann prüft er die Antwort: Nach der letzten Prüfung ist sie die Antwort ohne Tausch, und die
Website, mit dem weggeschobenen Ordner an der Stelle von `tor`, enthält, was die Operation ohne
Tausch hinterlässt; nach einer früheren Prüfung trifft ein späterer Pfad der Operation auf den Link
und wird mit 403 abgelehnt. Wird sie abgelehnt, enthält der ausgelieferte Ordner, was er vorher
enthielt, außer den leeren Ordnern, die die Operation vor dem Tausch auf ihrem Pfad angelegt hat.
Er gibt in jedem Lauf die Ereignisse, beide Zustände und die Antwort aus, und dass der Tausch an der
Prüfung kam, für die er gedacht war. Von 153 Tauschvorgängen wurden 99 an einem späteren Pfad
abgelehnt, und 54 wurden dort verwendet, wo sie geprüft wurden, und außerhalb änderte sich nichts.
Ohne Tausch antworten die drei Wege gleich, und ein `read` ändert nichts.

Derselbe Test gegen den Code von 0.1.11, dem nur die Ankündigung am Ende seiner Prüfung hinzugefügt
wurde (`research/2026-12-04-interface`), ergab über jeden der drei Wege dieses Ergebnis:

| Operationen | Nach einem Tausch, mit dem Code von 0.1.11 |
| --- | --- |
| `read` einer Datei und eines Links auf sie | antwortete mit dem Inhalt der Datei außerhalb |
| `write` einer vorhandenen Datei, einer neuen Datei, einer Datei in einem neuen Ordner und einer Datei in einem Ordner | schrieb die Dateien außerhalb und legte dort den neuen Ordner an |
| `move` einer Datei in einen Ordner, eines Ordners und einer Datei in einen neuen Ordner | verschob die Einträge des Ordners außerhalb innerhalb dieses Ordners |
| `move` einer Datei in den ausgelieferten Ordner und einer Datei des ausgelieferten Ordners nach `tor` | verschob die Datei außerhalb in den ausgelieferten Ordner und die Datei des ausgelieferten Ordners hinaus |
| `remove` einer Datei, eines Links, eines leeren Ordners und einer Datei in einem Ordner | entfernte sie außerhalb |

Unter Linux wurde der Weg eines Systems ohne gebundenen Pfad erneut mit einem Build erzwungen, der
nach `/proc/self/fdX` und `/.volX` suchte: Außerhalb änderte sich in 150 Tauschvorgängen nichts, und
das Lesen über einen Link endete mit 500 und der Meldung, dass das Dateisystem keine Datei relativ zu
einem offenen Ordner benennt, weil der Gang dort keinen Link lesen kann.

Die ersten beiden Kandidaten dieser Version, `b63f9d5` und `e1760f1`, beantworteten neun Fälle ohne
jeden Tausch anders als 0.1.11, was die unabhängige Prüfung fand (siehe „Überprüfung von 0.1.12“).
Eine Tabelle von 15 Ablehnungen in `api_is_closed_without_its_switch_its_token_and_its_own_origin`
fragt jetzt jede davon ab, erwartet die Antwort von 0.1.11 und prüft, dass der Ordner danach
unverändert ist, mit Namen, Modi, Inhalten und Zeiten: Links, die ins Leere führen, am Ende und in
der Mitte eines Pfads, ein Link, der auf einen versteckten Namen verschoben wird, eine fehlende und
eine vorhandene Datei, verschoben auf einen Link, der ins Leere führt, und auf einen Link auf eine
versteckte Datei, und eine Datei an der Stelle eines Ordners für jede Operation. Dieselbe Tabelle
besteht mit 0.1.11 und scheitert mit beiden Kandidaten.

### Jedes Lesen eines geprüften Pfads

Drei weitere Stellen prüften einen Pfad und verwendeten ihn später, und keine davon war in der
offenen Arbeit von 0.1.11 genannt:

- **Die Auslieferung einer Datei.** Eine Adresse wird zum kanonischen Pfad einer Datei innerhalb des
  ausgelieferten Ordners aufgelöst, und die Datei wurde dann über diesen Pfad geöffnet. Jetzt wird
  sie vom ausgelieferten Ordner aus Ordner für Ordner mit `O_NOFOLLOW` geöffnet, und nur eine
  reguläre Datei wird ausgeliefert. Eine Datei, deren Pfad sich dazwischen geändert hat, wird mit
  404 beantwortet. Die Größe, die `describe` für eine Datei angibt, wird auf dieselbe Weise aus dem
  offenen Ordner gelesen, der sie enthält, ohne die Datei zu öffnen, sodass eine Datei, die nicht
  gelesen werden darf, trotzdem ihre Größe hat; eine Datei, die nicht mehr da ist, antwortet mit
  404, wo 0.1.11 0 Bytes angab.
- **Die Quelle einer Seite,** die der Server bei jeder Anfrage liest, um zu sehen, ob sie sich
  geändert hat, wird auf dieselbe Weise gelesen.
- **Die Dateien, aus denen eine Seite kompiliert wird, solange die Schnittstelle eingeschaltet
  ist.** Der Compiler fragt nach jedem Modul und jeder eingebundenen Datei, und jede wurde darauf
  geprüft, dass sie innerhalb des ausgelieferten Ordners liegt, und dann über ihren Pfad gelesen.
  Jetzt wird der Pfad ab `/` durchlaufen und betritt den ausgelieferten Ordner über dessen offenen
  Deskriptor, wenn er ihn erreicht, wie es der absolute Pfad einer Seite tut, und die Datei wird
  relativ zum offenen Ordner gelesen. Die Quellen der Standardbibliothek werden wie bisher gelesen.
  Ohne die Schnittstelle wird eine Seite aus den Dateien kompiliert, die sie nennt, so wie
  geschrieben, wie bisher.

`a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
hält jede davon im Moment zwischen der Prüfung und der Verwendung an: Der Server kündigt
`read <path>` an, bevor er eine ausgelieferte Datei oder die Quelle einer Seite liest, wenn
`RUSTERPRET_GATE_READS` gesetzt ist, und der Compiler kündigt die Pfade des Gangs an. Fünf Anfragen,
jede bei jeder Ankündigung getauscht: `/tor/datei.txt`, die Seite `/tor/seite`, eine Seite, die
`tor/datei.txt` einbindet, und `get` und `describe` von `/tor/datei.txt` über die Schnittstelle. In
6 Tauschvorgängen wurde nichts beantwortet, was außerhalb liegt: Die Datei wurde nicht gefunden
(404, auch innerhalb der Antwort von `get`), die Seite konnte nicht gelesen werden (500), die Seite,
die die Datei einbindet, kompilierte nicht, wenn der Tausch kam, bevor der Compiler sie las, und
zeigte die Datei innerhalb, wenn er danach kam, und `describe` antwortete mit 404. Der Test verlangt
jede Ankündigung, die er erwartet, und die genaue Antwort nach jedem Tausch. Mit dem Code von 0.1.11
und denselben Ankündigungen antworteten 5 der 6 mit dem, was außerhalb liegt: die Datei, die Seite
außerhalb lief, die eingebundene Datei, die Antwort von `get` und ihre Größe.

Einige Pfade werden weiterhin über ihre Namen gelesen, und keiner davon gibt einer Seite oder einem
Programm eine Datei des Nutzers: die Quellen der Standardbibliothek, die außerhalb des ausgelieferten
Ordners liegen, wo keine Seite sie ändern kann; die Quellen, aus denen eine Seite vorbereitet wurde,
die bei jeder Anfrage erneut gelesen werden, nur um zu sehen, ob sie sich geändert haben; die Namen,
die `pages` auflistet, von denen jeder gegen den ausgelieferten Ordner geprüft wird, bevor er gezeigt
wird; und der ausgelieferte Ordner selbst, den jede Anfrage über seinen kanonischen Pfad öffnet, da
das, was über ihm liegt, außer Reichweite einer Seite ist.

Wer könnte einen solchen Tausch vornehmen? Ein anderes Programm des Nutzers kann es, aber es erreicht
die Dateien ohnehin. Eine Seite könnte es auch, ohne die Schnittstelle: In 0.1.11 konnte eine Seite
einen Link `pub` auf `x/../..` anlegen, während `x` nicht existierte, was erlaubt war, weil sich das
Ziel eines Links, der ins Leere führt, nicht beurteilen lässt, und dann den Ordner `x` anlegen,
wonach der Link zu dem Ordner über dem ausgelieferten führte. Eine Anfrage nach `/pub/geheim.txt`,
die geprüft wurde, bevor die Seite das tat, lieferte dann die Datei `geheim.txt` über dem
ausgelieferten Ordner aus. `research/2026-12-04-interface/held.py` hält diese Anfrage am Gate an:
0.1.11 antwortete mit der Datei außerhalb, 0.1.12 mit 404. Ohne die Schnittstelle darf die Quelle
einer Seite beim Kompilieren jede Datei lesen, das gab einer Seite also nichts, was sie nicht
ohnehin erreichen konnte. Mit eingeschalteter Schnittstelle konnten Seiten in 0.1.11 keine Links
anlegen, und diese Regel hielt sie davon ab.

### Links einer Seite, solange die Schnittstelle eingeschaltet ist

0.1.9 lehnte `symlink` und das Umbenennen eines Links mit 501 ab, solange die Schnittstelle
eingeschaltet ist, weil ein Link einer Seite einen geprüften Pfad aus dem Ordner hinausführen lassen
könnte, bevor er verwendet wird. Jede Stelle, die einen Pfad prüft, verwendet ihn jetzt dort, wo sie
ihn geprüft hat: die Aufrufe einer Seite, die Operationen der Schnittstelle, die Auslieferung einer
Datei, die Quelle einer Seite und der Compiler. Deshalb hebt 0.1.12 die Regel auf. Eine Seite legt
Links an und verschiebt sie wie nativ. Ein Link zu einem Namen, der mit einem Punkt beginnt, oder
aus dem Ordner hinaus wird weiterhin abgelehnt, wenn er angelegt wird, weil sein Ziel dann
durchlaufen wird, und jede spätere Verwendung durchläuft es erneut, auch bei einem Link, der ins
Leere führte, als er angelegt wurde. Wird eine einzelne Datei ausgeliefert, kann eine Seite
überhaupt keinen Link anlegen, weil sie keinen anderen Namen erreicht.

`a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
stellt den Fall des Abschnitts oben mit eingeschalteter Schnittstelle nach: Eine Anfrage nach
`/pub/geheim.txt` und dieselbe über `get` der Schnittstelle werden nach ihrer Prüfung angehalten,
eine Seite schiebt `pub` weg, legt den Link `pub` auf `x/../..` und den Ordner `x` an und antwortet
`Ok(()) Ok(()) Ok(())` wie nativ. Der Test liest die Datei über dem ausgelieferten Ordner über den
Link, und die angehaltenen Anfragen antworten mit 404. `read` der Schnittstelle lehnt den Pfad mit
403 ab. `a_page_reaches_no_hidden_file_while_the_interface_is_on` legt Links an und verschiebt sie
mit eingeschalteter Schnittstelle und lehnt einen Link auf `.env` ab. Der Test von 24 Aufrufen mit
einem Ordner, der zwischen der Prüfung und der Verwendung getauscht wird, führt den Aufruf, der
einen Link anlegt, jetzt mit `--api` wie die anderen aus, bei jedem Tausch mit dem nativen Programm
verglichen.

### Eine Datei ohne Endung und ein Programm gleichen Namens

Eine Adresse, die eine Datei genau benennt, wurde von dieser Datei beantwortet, bevor nach einem
Programm gleichen Namens gesucht wurde. Eine Seite, die ihre Daten in einer Datei `doppelt` neben
`doppelt.rs` hielt, verlor ihre Adresse `/doppelt` an diese Datei, wie ein Test von 0.1.9 fand.
Jetzt antwortet ein Programm unter seiner Adresse auch dann, wenn eine Datei ohne Endung denselben
Namen hat, so wie wenn eine `.html`-Datei ihn hat. Die Antwort nennt die Datei in
`X-Rusterpret-Hidden`, das Log sagt, dass das Programm Vorrang hat, `pages` listet die Datei ohne
Adresse und mit `hidden_by` auf, und `describe` nennt sie in `hides`. Die Datei hat keine andere
Adresse, ein Browser bekommt sie also nicht, solange das Programm da ist; die Schnittstelle liest sie
weiterhin. Eine Datei, deren Name einen Punkt enthält, ist nicht betroffen: `/about.html` und
`/notes.txt` liefern die Datei wie bisher aus.

Der Grund ist die Adresse der Seite: Sie ist `/doppelt`, weil die Seite `doppelt.rs` ist, und eine
Datei, die die Seite selbst schreiben darf, soll ihr diese Adresse nicht stillschweigend wegnehmen,
und ebenso wenig sollen die Daten einer Seite einen Browser erreichen, der nach der Seite fragt.

### Tests

93 Tests, drei mehr als in 0.1.11:

- `an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`,
  `a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
  und `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
  sind oben beschrieben.

Geändert: `api_is_closed_without_its_switch_its_token_and_its_own_origin` fragt die 15 oben
beschriebenen Ablehnungen ab und die Größe einer Datei mit Modus 000 über `describe`, die er mit
ihrem Grund auslässt, wenn die Tests mit den Rechten von root laufen;
`a_page_reaches_no_hidden_file_while_the_interface_is_on` erwartet, dass Links angelegt und
verschoben werden; der Test von 24 Aufrufen mit einem Ordner, der zwischen der Prüfung und der
Verwendung getauscht wird, vergleicht den Aufruf, der einen Link anlegt, auch mit `--api` mit dem
nativen Programm; `folder_serves_pages_files_and_programs` legt eine Datei `calc` neben `calc.rs`,
und `pages_lists_what_answers_and_follows_no_link_to_a_folder` erwartet, dass `/README`
`README.rs` ausführt. Die Analyseprozesse eines Servers mit eingeschalteter Schnittstelle, die mit
einer leeren Umgebung starten, behalten `RUSTERPRET_GATE` und `RUSTERPRET_GATE_READS`, damit ein
Test sie anhalten kann.

Der Helfer, der fragt, ob das System einen offenen Ordner benennt, und den drei Tests gleichzeitig
aufrufen, verwendete einen Ordner pro Testprozess. Am 2026-12-04 entfernte ein Aufruf auf einer
ausgelasteten Maschine den Ordner eines anderen, und
`remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` schlug
mit `NotFound` im Helfer fehl, nachdem seine beiden Fälle geantwortet hatten, wie sie sollten. Der
Helfer verwendet jetzt für jeden Aufruf einen eigenen Ordner.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` gemessen, je drei Läufe, außer der
Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf pro Version, am
2026-12-04 zwischen 10:07 und 10:56, nach demselben Start der Maschine wie die Zahlen von 0.1.1 bis
0.1.11, auf dem Commit `3f7f65c`, dessen Code der veröffentlichte Code ist. Der Benchmark, die
ersten Starts und die Phasen `pause` und `pages` liefen abwechselnd gegen `rusterpret` 0.1.11, wie
von crates.io installiert. Für die vier Wege der Schnittstelle und für eine frische Installation
sind die Zahlen von 0.1.11 die aus seinem eigenen Abschnitt, der auf einer ruhigen Maschine gemessen
wurde. Die Messung `endurance` und die Phasen `written` und `long` liefen nicht. Diesmal war die
Maschine ausgelastet: Die Tests, das Fuzzing und Miri von zwei anderen Projekten liefen den ganzen
Vormittag, und ein Warten auf eine ruhige Maschine von 08:00 bis 10:07 fand keine. Andere Prozesse
verbrauchten während der Läufe des Benchmarks 0.05 bis 1.33 Prozessoren und während derer der
Schnittstelle 0.12 bis 2.08, und 10 der 19 Wartevorgänge von `measure.py` auf eine Last unter 0.9
erreichten sie nicht. Die Zahlen stehen mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine frische Installation unter Linux** brauchte in zwei Läufen 44.9 und 47.5 Sekunden einmalige
  Einrichtung und im ersten, der bei einer Last von 4.75 begann, 102.5 Sekunden, gegenüber 41.8 bis
  43.4 bei 0.1.11. Danach dauert die erste Anfrage nach einem Start des Servers 30.1 bis 31.6 ms bei
  `examples/calculator.rs` und 49.5 bis 50.7 ms bei Seite und Modul von `examples/vorgaenge`, eine
  unveränderte Anfrage 0.28 bis 0.30 ms und 0.38 bis 0.46 ms und die erste Anfrage nach einer
  Änderung 6.5 bis 7.4 ms und 23.3 bis 24.3 ms, gezählt ab dem Ende des Speicherns, mit einem Client
  in Python.
- **Eine Anfrage einer vorbereiteten Seite dauert einige Mikrosekunden länger.** Bei jeder Anfrage
  öffnet der Server den ausgelieferten Ordner und dann die Quelle der Seite relativ zu ihm: ein
  `openat`, ein `close` und ein `lseek` mehr als 0.1.11, gezählt mit `strace`. Eine Anfrage einer
  vorbereiteten Seite mit 7 Zeilen dauerte im Median 0.179 bis 0.206 ms gegenüber 0.144 bis 0.198
  ms, und ihre schnellste Anfrage lag in jedem Paar von Läufen 6 bis 16 µs über der von 0.1.11.
- **Sonst antworten Seiten so schnell wie in 0.1.11, innerhalb der Bereiche der Läufe.** Die erste
  Anfrage nach einer Änderung des Programms mit 196 Zeilen dauerte 36.69 bis 37.18 ms gegenüber
  37.36 bis 40.29 ms, und `fib(27)` 32.51 bis 34.19 ms gegenüber 33.89 bis 34.57 ms. Die erste
  Anfrage eines frischen Prozesses lag in einem Lauf höher, dem mit der geringsten anderen Last, und
  die erste Anfrage nach einer Änderung an einem Modul in den beiden Läufen, die auf 0.59 und 0.61
  Prozessoren anderer Prozesse trafen. `math.rs` dauerte bei denselben Schritten 3.43 bis 3.47 ms
  gegenüber 3.33 bis 3.38 ms; nebeneinander beantworteten das installierte 0.1.11 und der Code von
  0.1.11 und von 0.1.12, beide auf dieselbe Weise gebaut, die Seite ohne eine Reihenfolge, die dem
  Code folgt.
- **Die vier Wege der Schnittstelle:** Im ersten Lauf, mit 0.12 Prozessoren anderer Prozesse, lag
  jede Zeile im Bereich des Abschnitts von 0.1.11 oder höchstens 0.006 ms darüber bei einer
  unveränderten Seite und 0.38 ms nach einer Änderung. Die beiden anderen Läufe trafen auf 1.67 und
  2.08 Prozessoren und lagen höher.
- **Das Programm ist 2.2 Prozent größer:** 1,520,104 Bytes gegenüber 1,487,272 Bytes von 0.1.11, wie
  installiert. Der erste Start mit leerem Cache-Ordner dauert 14.64 bis 14.78 s, bis die Adresse
  ausgegeben wird, gegenüber 14.07 bis 14.80 s.

### Überprüfung von 0.1.12

- 93 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 92 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron.
- Unabhängige Prüfung des ersten Kandidaten `b63f9d5` durch den Agenten „Rusterpret Debugger“ auf
  dem Linux-Rechner, über HTTP und durch Lesen des Codes, gegen `8aa9c5d`, dessen Code der von
  0.1.11 ist: zwei falsche Erfolge ohne jeden Tausch, `describe` einer Datei mit Modus 000 mit 0
  Bytes statt 4 und `write` über einen Link auf eine fehlende Datei, das diese Datei anlegte, wo
  0.1.11 mit 403 ablehnte, sowie fünf Antworten mit einem anderen Status: ein Link, der auf einen
  versteckten Namen verschoben wird (aus 400 wurde 403), eine fehlende Datei, verschoben auf einen
  Link, der ins Leere führt (aus 403 wurde 404), eine vorhandene, darauf verschoben (aus 403 wurde
  400), das Lesen eines Links, der ins Leere führt (aus 403 wurde 404), und eine Datei an der Stelle
  eines Ordners für `read`, `move` und `remove` (aus 404 wurde 500). Alle sieben antworten jetzt wie
  in 0.1.11. Der Agent durchsuchte den Code nach Stellen, die einen Pfad prüfen und ihn noch über
  seinen Namen verwenden, die der Abschnitt oben aufführt, und fand, dass die drei neuen Tests den
  ausgelieferten Ordner nach einer Ablehnung nicht verglichen, nicht die genaue Antwort nach einem
  Tausch verlangten und im Test eines Links, den eine Seite anlegt, den Ordner außerhalb nicht
  verglichen; alle drei tun es jetzt. Der Agent führte die Tests, die einen Ordner tauschen, nicht
  aus, weil die Ports, die er verwenden darf, die freien Ports nicht enthalten, die die Tests nehmen.
- Delta-Prüfung des zweiten Kandidaten `e1760f1` durch denselben Agenten: Beide falschen Erfolge und
  die fünf Status antworten wie in 0.1.11, ebenso die 22 Fälle seiner ersten Matrix und die
  Beispiele. Er fand zwei weitere Antworten von `move`, die ohne Tausch abwichen: Auf einen Link auf
  eine versteckte Datei lieferte eine vorhandene Datei 400 und eine fehlende 404, wo 0.1.11 den
  neuen Pfad mit 403 ablehnte. Sie antworten jetzt wie in 0.1.11. Er fand außerdem, dass der Test
  der Lesevorgänge nicht verlangte, dass der Tausch bei dem Lesen kam, für das er gedacht war; beide
  Tests, die tauschen, verlangen es jetzt.
- Jeder neue Fall wurde gegen den Code ausgeführt, den er korrigiert: die Operationen der
  Schnittstelle gegen den Code von 0.1.11, dem nur die Ankündigung hinzugefügt wurde, wo alle 15
  Operationen über jeden der drei Wege nach außerhalb reichten; die Lesevorgänge gegen den Code von
  0.1.11 mit denselben Ankündigungen, wo 5 von 6 mit dem antworteten, was außerhalb liegt; die
  Seite, die einen Link anlegt, während eine Auslieferung angehalten ist, ohne die Schnittstelle
  gegen 0.1.11, das die Datei außerhalb auslieferte; und der Weg eines Systems ohne gebundenen Pfad,
  erzwungen in einem Build, der nach Pfaden suchte, die es nicht gibt.
- Unabhängige Prüfungen durch den Agenten „Rusterpret Debugger“ auf dem MacBook mit Apple M5 Max und
  macOS 27.0.1, wobei die sieben Tests, die einen Ordner tauschen, während ein Aufruf oder ein Lesen
  läuft, wie vereinbart ausgelassen wurden, weil der Agent sie nicht ausführt:
  - `3f7f65c`, der dritte Kandidat, dessen Code der veröffentlichte Code ist: 85 Tests bestanden,
    der Test der Dokumente schlug fehl, weil die Übersetzungen noch nicht fertig waren, und 2 wurden
    ignoriert. Alle 15 Ablehnungen der Schnittstelle antworteten wie unter Linux, und eine Datei mit
    Modus 000 hatte in `describe` 4 Bytes. Die 70 Antworten von `files.rs` waren Byte für Byte
    gleich nativem Rust, und die 24 Aufrufe der Seite der Grenze antworteten mit und ohne `--api`
    wie das native Programm.
  - `714fb6c`, der Kandidat für die Veröffentlichung: `cargo test` endete mit 86
    bestandenen, keinem fehlgeschlagenen und 2 ignorierten Tests.
- `uv run --no-project testctl.py full` lief auf einer isolierten Kopie von Commit `714fb6c`
  durch, dessen Code der veröffentlichte Code ist, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt:
  Formatierung und Lint des Programms und des Fuzz-Pakets, die 93 Tests, dieselben Tests mit der
  Standardbibliothek von macOS, unter Linux interpretiert (92 bestanden, einer mit seinem
  Grund ausgelassen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33
  Prüfungen über jeden Transport), der vertiefte Zufallslauf mit dem neuen Seed 1796380184 und 20,000
  Runden, der jede Seite des Reviews ausführt, drei Minuten Fuzzing für jedes der vier Ziele (in
  diesem Budget nichts gefunden) und `cargo package`. Aus einem früheren Lauf übernommen: nichts.
  Übersprungen: Miri und Loom, weil das Skript in `src/` kein `unsafe`, keine Atomics und kein
  `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet, und der
  Lauf sagt das.
- Die Messungen liefen mit `measure.py`, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen
  Code ausgeführt und lieferte das Ergebnis, das die Tabelle nennt. Eine Zeile wurde nicht
  wiederholt: das Öffnen einer Seite im Browser, weil der Browser dieser Maschine keine lokalen
  Adressen öffnen darf.

### Veröffentlichung von 0.1.12

Veröffentlicht am 2026-12-04: der Commit `6b6a426` mit dem Tag `v0.1.12` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.12 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.12 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 10.4 Sekunden, der Build 8.6 Sekunden. Der erste Start des installierten Befehls dauerte 15.0 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/` aus einem frischen Klon: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,516,368 Bytes, 3,736 weniger als der Build im Checkout. Dem wurde nicht nachgegangen.
- Die neuen Aufrufe mit dem installierten Befehl, mit `--api`: Eine Seite, die einen symbolischen Link auf `about.html` anlegte, ihn verschob und die Datei über ihn las, antwortete `Ok(()) Ok(()) Ok(556)`, und `about.html` hat 556 Bytes. Neben `doppelt.rs` überließ eine Datei `doppelt` die Adresse `/doppelt` dem Programm, das mit `X-Rusterpret-Hidden: doppelt` `7` antwortete, und das Protokoll meldete `note: doppelt.rs takes precedence over doppelt`.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.11 enthielt, ersetzte es in 9.6 Sekunden durch 0.1.12. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab nach 20.2 Sekunden seine Adresse aus, und er lieferte für `hello.rs` `42`. Der Ordner von 0.1.11 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.12. 38.9 Sekunden insgesamt, 9.0 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 15.1 Sekunden dauerte, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `6b6a426` mit dem Tag `v0.1.12`, bestand `cargo test` mit 93 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert.

### In 0.1.12 noch nicht unterstützt

Alles, was für 0.1.11 aufgeführt ist, gilt weiterhin. Dazu kommt:

- **Eine Datei, deren Pfad sich zwischen der Prüfung und der Auslieferung geändert hat,** wird mit
  404 beantwortet, auch wenn der neue Pfad zu einer Datei innerhalb des ausgelieferten Ordners
  führt.
- **`move` kann eine Datei ersetzen,** die zwischen der Prüfung und dem Umbenennen an seinem neuen
  Pfad erscheint, weil die Standardbibliothek kein Umbenennen hat, das sich weigert, eine Datei zu
  ersetzen. Die ersetzte Datei liegt innerhalb des ausgelieferten Ordners. 0.1.11 tat dasselbe.
- **Auf einem Dateisystem ohne gebundenen Pfad** liest und schreibt die Schnittstelle nicht über
  einen Link und antwortet mit 500, wo 0.1.11 das tat.
- **Die Tests, die einen Ordner tauschen, während ein Aufruf läuft,** vier von 0.1.11 und die drei
  neuen, sind nicht auf einem Mac gelaufen.

### Fehler in 0.1.12 und was sie gelehrt haben

- **Eine Stelle einer Art wurde korrigiert, nach den anderen wurde nicht gesucht.** 0.1.11 band die
  Aufrufe einer Seite und nannte die Operationen der Schnittstelle als offene Arbeit. Die
  Auslieferung einer Datei, die Quelle einer Seite und der Compiler prüften auf dieselbe Weise einen
  Pfad und verwendeten ihn später, und niemand hatte sie genannt. Sie kamen ans Licht, als die
  Entscheidung über Links fragte, welche lesenden Stellen ein Link einer Seite hinausführen könnte.
  Regel: Wenn eine Art von Fehler korrigiert wird, wird im Code nach jeder Stelle derselben Form
  gesucht, hier nach jeder Prüfung eines Pfads, auf die eine Verwendung desselben Pfads folgt, und
  jede wird korrigiert oder als offene Arbeit genannt.
- **Eine Regel, die eine schwache Prüfung schützte, verbarg sie.** Die 501 für Links, solange die
  Schnittstelle eingeschaltet ist, hielt Seiten davon ab, drei Stellen auszunutzen, die einen Pfad
  prüften und später verwendeten, und diese Stellen blieben, wie sie waren. Regel: Eine
  Einschränkung, die eine schwache Prüfung schützt, wird zusammen mit der Prüfung aufgeschrieben,
  die sie schützt, als offene Arbeit an dieser Prüfung.
- **Eine Prüfung, die nicht beurteilen kann, was es noch nicht gibt.** Ein Link, dessen Ziel nicht
  existiert, wird erlaubt, wenn er angelegt wird, und ein später angelegter Ordner kann ihn
  hinausführen lassen. Nur die Verwendung eines Pfads lässt sich beurteilen. Regel: Eine Grenze wird
  bei jeder Verwendung geprüft, über das Objekt, das verwendet wird.
- **Ein neuer Weg, gegen Angriffe geprüft, nicht gegen die alten Antworten.** Die ersten beiden
  Kandidaten bestanden jeden Test, der einen Ordner tauscht, und beantworteten trotzdem neun
  gewöhnliche Fälle anders als 0.1.11: Links, die ins Leere oder zu einer versteckten Datei führen,
  eine Datei an der Stelle eines Ordners, eine Datei, die nicht gelesen werden darf. Die Prüfung über
  den Pfad hatte diese Antworten als Nebenwirkung geliefert, und niemand hatte sie aufgeschrieben.
  Regel: Wenn die Art ersetzt wird, wie ein Pfad aufgelöst wird, werden die Antworten der vorigen
  Version für die Randfälle eines Pfads als Tabelle genommen und vor den Angriffstests verglichen,
  und ein Test einer Ablehnung prüft auch, dass sich nichts geändert hat.
- **Eine erwartete Ausgabe, beschrieben statt kopiert.** Die Schritte für einen Mac erwarteten drei
  Zeilen in jeder Tabelle von `install.txt`. Die Tabelle der Anfragen hat zwei Zeilen pro Lauf.
  Regel: Die erwartete Ausgabe in einer Anleitung wird aus einem echten Lauf übernommen.
- **Eine Messung, die von selbst starten sollte.** Die Messung dieser Version sollte um 04:12
  starten, in einem ruhigen Zeitfenster, das mit der anderen Arbeit der Maschine abgestimmt war,
  durch einen Prozess, den die Arbeit an der Veröffentlichung zurückließ, als sie zum Warten
  anhielt. Der Prozess endete mit ihr, und nichts wurde gemessen. Die Messung lief um 10:07 auf
  einer ausgelasteten Maschine. Regel: Wer auf einen eigenen Lauf wartet, bleibt bei ihm, bis er
  endet, und ein ruhiges Zeitfenster nutzt der, der misst, nicht ein Zeitgeber.

## 0.1.11 (2026-12-04)

0.1.11 schließt die Lücke zwischen der Prüfung eines Pfads und seiner Verwendung. Bis 0.1.10 prüfte
jeder Aufruf einer Seite, der einen Pfad nimmt, die Grenze des ausgelieferten Ordners an diesem Pfad
und gab dann denselben Pfad an das System, das ihm erneut folgte. Ein Ordner auf dem Pfad, der
dazwischen gegen einen symbolischen Link getauscht wurde, führte den Aufruf aus dem ausgelieferten
Ordner hinaus: Mit dem Code von 0.1.10 erreichten nach einem solchen Tausch 20 von 22 Aufrufen
Dateien außerhalb, und 17 von 21 mit eingeschalteter Schnittstelle für Programme. Jetzt wird jeder
Pfad in einem Gang von einem offenen Deskriptor des ausgelieferten Ordners aus durchlaufen, Ordner
für Ordner, ohne einem Link zu folgen, den der Gang nicht selbst gelesen hat, und der letzte Name wird
relativ zu dem offenen Ordner verwendet, der ihn enthält. Der Gang korrigiert auch einen stillen
Fehler: `fs::symlink_metadata` eines Links, der auf sich selbst zeigt, antwortete mit
`FilesystemLoop`, wo natives Rust den Link liefert. Eine Seite kann jetzt ihren Arbeitsordner
wechseln und die Zeiten einer Datei setzen. Eine Prüfung auf einem Mac fand zwei weitere
Unterschiede, die korrigiert sind: Unter macOS nimmt `fs::canonicalize` eine Datei an, auf die `/`
folgt, und ein Schrägstrich am Ende folgt einem Link, wo Linux das nicht tut. Dieser Abschnitt hält
außerdem fest, dass das veröffentlichte 0.1.10 die Prüfung auf dem MacBook bestanden hat. Die
Operationen der Schnittstelle für Programme sind unverändert. 0.1.11 wurde unter Linux entwickelt
und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### 0.1.10 auf einem Mac, nach seiner Veröffentlichung

Der Agent „Rusterpret Debugger“ prüfte das veröffentlichte 0.1.10, den Tag `v0.1.10` auf `f6ded2a`,
am 2026-12-03 ab etwa 22:29 mit den Schritten unter „Checking a Mac by hand“ in `CONTRIBUTING.md`,
auf dem MacBook des Inhabers, das als Modell `Mac17,6` ausgab, macOS 27.0.1 (Build `26A434`) auf
`arm64`, Apple M5 Max mit 18 logischen Prozessoren und 64 GiB Arbeitsspeicher, und mit der
festgelegten Toolchain (`rustc 1.102.0-nightly 5f4effd57`).

- **Drei frische Installationen von crates.io** mit `measure.py` und der Phase `install`: rustup
  brauchte 1.1, 2.1 und 1.0 Sekunden, die Toolchain 20.2, 21.6 und 18.3 Sekunden, `cargo install`
  10.4, 7.7 und 9.5 Sekunden, insgesamt 31.7, 31.4 und 28.8 Sekunden. Der erste Start mit leerem
  Cache-Ordner dauerte 8.07, 8.09 und 8.04 Sekunden, die erste Anfrage danach 158.80, 164.97 und
  159.31 ms. Alle 13,299 Antworten, 4,433 pro Lauf, hatten den erwarteten Status, den erwarteten
  Body, die erwartete Version und den erwarteten Zustand der Vorbereitung. Der Load Average des Mac
  blieb in jedem Lauf über 0.9: 6.39, 5.11 und 5.02 nach den längsten Wartevorgängen.
- **Der Installer, wie ein Nutzer ihn ausführt**, vom Tag geladen und Byte für Byte gleich
  `install.sh`, installierte 0.1.10 in 23.234 Sekunden in ein leeres Home-Verzeichnis. Der Server gab
  seine Adresse nach 8.687 Sekunden aus, die Seite antwortete nach 8.846 Sekunden `42`, und nachdem
  `6 * 7` zu `6 * 8` geändert wurde, antwortete sie `48`, 12 ms nachdem die Änderung begann.
- **Die Tests:** `cargo test` endete mit dem Exit-Code 0: 88 bestanden, keiner fehlgeschlagen, der
  Benchmark und die Messung `endurance` ignoriert, in 91.788 Sekunden mit dem Build. Die Umgebung des
  Agenten hielt die Ports der Server in einem ihm zugewiesenen Bereich; die Quellen und die Tests des
  Tags waren unverändert. Der Test eines Ordners, der getauscht wird, nachdem er geöffnet wurde, gab
  für das Ziel innerhalb der Website und für das außerhalb `bound true` und `Err(NotADirectory)` mit
  Status 200 aus, beide Ziele behielten jeden Eintrag mit seinem Namen, seiner Größe und seiner Zeit,
  der Link blieb, und der weggeschobene Ordner war leer. Die Ereignisse zeigen die Reihenfolge des
  Mac: `zwei` wurde vor `x.txt` und `tief` aufgelistet und geleert.
- **Das Beispiel zum Speichern:** Beide `POST`s für A-101 antworteten mit 303 und
  `Location: /vorgaenge?erledigt=A-101`, die Datei enthielt A-101 einmal, und nach einem Neustart
  zeigte die Liste den Vorgang als erledigt. Mit dem Ordner `.daten` auf `555` antwortete der `POST`
  für A-102 mit 500 und `Permission denied (os error 13)`, und die Datei war Byte für Byte
  unverändert.

Nicht ausgeführt: der Benchmark gegen 0.1.9 auf einem ruhigen Mac, der fünfte Schritt, den der
Inhaber freigibt.

### Ein Pfad wird dort verwendet, wo er geprüft wurde

Jeder Aufruf einer Seite, der einen Pfad nimmt, geht jetzt durch einen einzigen Gang, `Walk` in
`src/main.rs`. Er beginnt bei einem Deskriptor des ausgelieferten Ordners, den eine Anfrage einmal
öffnet, beim Arbeitsordner der Seite oder bei dem offenen Ordner, den ein Aufruf nennt (`fstatat`
eines Eintrags einer Auflistung). Er nimmt den Pfad Name für Name:

- Ein Ordner auf dem Weg wird relativ zum Ordner davor geöffnet, mit `O_NOFOLLOW` und
  `O_DIRECTORY`, unter Linux mit `O_PATH` und unter macOS mit `O_EXEC`, sodass ein Ordner, den eine
  Seite durchsuchen, aber nicht lesen darf, durchlaufen werden kann, wie nativ.
- Einem Link auf dem Weg folgt nicht das System. Der Gang liest ihn über einen Pfad, der an seinen
  offenen Ordner gebunden ist, und macht mit seinem Ziel weiter: relativ zu diesem Ordner oder, bei
  einem absoluten Ziel, ab der Wurzel. Nach 40 Links antwortet er mit `FilesystemLoop`, wie Linux.
- `..` geht über den offenen Ordner hinauf. Am ausgelieferten Ordner selbst verlässt es ihn, was am
  Gerät und am Inode des Ordners erkannt wird, und ein Pfad, der außerhalb endet, wird wie bisher
  abgelehnt. Ein Gang, der hinaufging, wird an seinem Ende noch einmal geprüft: von dem Ordner, den
  er erreicht hat, hinauf bis zum ausgelieferten Ordner. Ein Ordner, den ein anderes Programm aus dem
  ausgelieferten Ordner verschiebt, während eine Seite darin arbeitet, lässt sich nicht nach oben
  verlassen.
- Der letzte Name wird dem System relativ zu dem offenen Ordner übergeben, der ihn enthält:
  `openat`, `fstatat`, `mkdirat`, `unlinkat` und `renameat` über `std::fs::Dir`. Wo die
  Standardbibliothek keinen solchen Aufruf hat, für eine Änderung der Rechte, das Anlegen eines
  Ordners mit einem Modus, einen symbolischen oder einen harten Link und das Lesen eines Links, nimmt
  der Aufruf einen Pfad, der den offenen Ordner selbst benennt: `/proc/self/fd/<descriptor>/<name>`
  unter Linux und `/.vol/<device>/<inode>/<name>` unter macOS. Auf einem Dateisystem, das keins von
  beiden bietet, enden diese Aufrufe mit 501, und ebenso ein Pfad über einen Link.
- Ein Aufruf, der dem letzten Link folgt, etwa `fs::read` oder `fs::metadata`, löst ihn im Gang auf
  und verwendet den Namen dann mit `O_NOFOLLOW` oder dessen Entsprechung. Erscheint dort
  zwischendurch ein Link, beginnt der Gang von vorn.
- Zwei Stellen geben dem System noch einen längeren Pfad, und keine verwendet darüber eine Datei:
  `fs::canonicalize` fragt das System nach der Schreibweise des Pfads, den der Gang erreicht hat, was
  unter macOS die Schreibweise ist, die der Ordner enthält, und behält sie nur, wenn sie innerhalb des
  ausgelieferten Ordners liegt und die Datei nennt, die der Gang gefunden hat, nach ihrem Gerät und
  ihrem Inode; `remove_dir_all` behält die Pfade der Ordner, die es auflistet, um die Auflistung der
  Ebene darüber zu finden, wie seit 0.1.9.

Die Regeln von 0.1.10 bleiben: Ein Pfad, der außerhalb des ausgelieferten Ordners endet, ein Link,
den eine Seite anlegt und der hinausführen würde, und mit eingeschalteter Schnittstelle ein
versteckter Name werden mit 501 und dem Pfad abgelehnt, den die Seite angegeben hat. Ob ein Eintrag
einer Auflistung versteckt ist, wird jetzt ebenfalls über den offenen Ordner entschieden.

`a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` zeigt
es. Die Seite `tests/programs/border.rs` hat 24 Aufrufe auf Pfaden unterhalb von `tor`: Lesen, ein
Pfad mit `..`, ein absoluter Pfad, Schreiben, Anlegen, Anhängen, Metadaten einer Datei und eines
Links, eine Auflistung und die Metadaten ihrer Einträge, ein kanonischer Pfad, Rechte, Lesen und
Anlegen eines Links, ein harter Link, Anlegen und Entfernen von Ordnern, Entfernen, Umbenennen und
Kopieren einer Datei, `remove_dir_all`, ein Wechsel des Arbeitsordners und die Zeiten einer Datei.
Ist `RUSTERPRET_GATE` gesetzt, kündigt der Server jeden Pfad an, den er geprüft hat, und wartet,
bevor er ihn verwendet. Der Test führt jeden Aufruf einmal ohne Tausch aus und dann einmal für jede
solche Ankündigung, und in diesem Moment schiebt er `tor` weg und setzt an seine Stelle einen Link
auf einen Ordner außerhalb der Website, der dieselben Namen mit anderem Inhalt enthält. Er tut das
mit und ohne `--api`, vergleicht jede Antwort mit demselben Aufruf des nativen Programms auf einem
nicht getauschten Ordner und gibt in jedem Lauf die Ereignisse, den Ordner außerhalb vorher und
nachher, den weggeschobenen Ordner und die Antwort aus. Außerhalb ändert sich nichts. Nach der
letzten Prüfung eines Aufrufs ist die Antwort die native, und der weggeschobene Ordner enthält, was
der native Aufruf dort hinterlässt, als wäre der Aufruf kurz vor dem Tausch gekommen. Nach einer
früheren Prüfung eines Aufrufs mit zwei Pfaden trifft der spätere Pfad auf den Link und wird mit 501
abgelehnt.

Derselbe Test gegen den Code von 0.1.10, dem nur die Ankündigung am Ende seiner Prüfung hinzugefügt
wurde, ergab für die 22 Aufrufe, die er unterstützt, dieses Ergebnis
(`research/2026-12-03-border/swap-with-0.1.10.txt`):

| Ohne die Schnittstelle | Mit eingeschalteter Schnittstelle |
| --- | --- |
| 13 Aufrufe änderten den Ordner außerhalb: Schreiben, Anlegen, Anhängen, Rechte, ein Link, ein harter Link, zwei Arten, einen Ordner anzulegen, das Entfernen eines Ordners und einer Datei, Umbenennen, Kopieren und `remove_dir_all`, das dort Einträge entfernte | 11 Aufrufe änderten den Ordner außerhalb: dieselben ohne das Anlegen eines Links, das abgelehnt wird, solange die Schnittstelle eingeschaltet ist, und ohne `remove_dir_all`, das versuchte, den Ordner dort zu entfernen, und vom System nur deshalb aufgehalten wurde, weil er nicht leer war |
| 7 Aufrufe antworteten mit dem, was außerhalb liegt: Lesen auf drei Arten, die Größe der Datei, eine Auflistung, die Größen ihrer Einträge und ein kanonischer Pfad, der den Ordner außerhalb nannte | 5 Aufrufe antworteten mit dem, was außerhalb liegt: Lesen auf drei Arten, die Größe der Datei und der kanonische Pfad |
| `symlink_metadata` und `read_link` eines Links lieferten Antworten, die die beiden Ordner nicht unterscheiden können | die Auflistung und ihre Einträge wurden als versteckt abgelehnt, weil die Prüfung eines Eintrags seinen Pfad erneut las |

Mit eingeschalteter Schnittstelle griffen 17 Aufrufe nach außen: die 11, die dort etwas änderten,
die 5, die mit dem antworteten, was dort liegt, und `remove_dir_all`, das versuchte, den Ordner dort
zu entfernen.

Ein zweiter Test, `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it`,
wechselt den Arbeitsordner einer Seite nach `tor/unter`, verschiebt in diesem Moment `tor` aus der
Website und lässt die Seite `../datei.txt` lesen. Die Antwort ist 501 mit dem Pfad. Ohne die Prüfung
am Ende eines Gangs, der hinaufging, las die Seite die Datei in dem Ordner, der hinausgeschoben
wurde.

Unter Linux wurde der Weg eines Systems ohne gebundenen Pfad mit einem Build erzwungen, der nach
`/proc/self/fdX` und `/.volX` suchte: Außerhalb änderte sich nichts, die fünf Aufrufe, die einen
gebundenen Pfad brauchen, und jeder Aufruf, dessen Pfad einen Link passiert, endeten mit 501, auch
ein Pfad, der auf den getauschten Ordner traf, und eine Auflistung nach dem Tausch mit der Antwort
501 von 0.1.10 (`research/2026-12-03-border/swap-without-a-bound-path.txt`).

### Ein Link, der auf sich selbst zeigt

`fs::symlink_metadata` und `fs::read_link` beschreiben einen Link und folgen ihm nicht. Bis 0.1.10
folgte die Prüfung der Grenze einem Link bis zu seinem Ende, um zu sehen, wohin er führt, auch für
diese Aufrufe, und ein Link, der auf sich selbst zeigt, beendete diese Prüfung mit `FilesystemLoop`,
was die Seite als Antwort des Systems erhielt. Natives Rust liefert die Metadaten des Links. Der neue
Fall 32 von `tests/programs/files.rs` fand das für `fs::symlink_metadata`; mit dem Code von 0.1.10
ist es die einzige Antwort dieses Falls, die abweicht. Jetzt folgt die Prüfung dem Link wie bisher,
aber ein Link, der sich nicht bis zu seinem Ende auflösen lässt, ändert die Antwort eines Aufrufs,
der ihm nicht folgt, nicht mehr.

### Ein Schrägstrich am Ende

Ein Name mit einem Schrägstrich am Ende wird dem System jetzt nie übergeben. Linux und macOS
behandeln ihn unterschiedlich, und der native Vergleich auf beiden Systemen fand das
(`research/2026-12-03-border`): Ist der letzte Name vor dem Schrägstrich ein Link, folgt macOS ihm
bei jedem Aufruf des Vergleichs, sodass `rmdir` von `link/` den Ordner entfernt, den der Link nennt,
`mkdir` von `link/` das fehlende Ziel des Links anlegt und `rename` von `link/` diesen Ordner
umbenennt. Linux folgt ihm dort nie: Es antwortet mit `NotADirectory` für `rmdir` und `rename` und
mit `AlreadyExists` für `mkdir`. Mit seinem Schrägstrich an das System übergeben, hätte der Name
macOS einem Link folgen lassen, den der Gang nicht gelesen hatte. Der Gang folgt einem solchen Link
jetzt auf einem Mac selbst und unter Linux nie, und der Interpreter liefert die Fehler des jeweiligen
Systems für einen Schrägstrich nach einer Datei, nach einem fehlenden Namen und nach einem Link:
`mkdir` von `file/` antwortet unter macOS mit `NotADirectory` und unter Linux mit `AlreadyExists`,
das Anlegen von `new/` mit `File::create` antwortet unter macOS mit `NotFound` und unter Linux mit
`IsADirectory`. Ein neuer Fall von `files.rs` führt 36 solche Aufrufe auf beiden Systemen aus und
vergleicht jede Antwort und den Zustand des Ordners danach mit dem nativen Programm. Der Agent
„Rusterpret Debugger“ führte dieselben Aufrufe als natives Programm auf dem MacBook aus; ein Build,
der unter Linux die Regeln von macOS anwandte, ergab für alle 36 Aufrufe dieselben Zustände des
Ordners und für 34 dieselben Antworten; die beiden anderen, `unlink` eines Ordners und eines Links
auf einen Ordner, unterscheiden sich nur im Fehler, den der Kernel liefert: `IsADirectory` unter
Linux, `PermissionDenied` unter macOS.

### Ein kanonischer Pfad unter macOS

Auf einem Mac liefert `fs::canonicalize` von `file.txt/` den Pfad der Datei, wo Linux mit
`NotADirectory` antwortet. Der Agent „Rusterpret Debugger“ fand das am Kandidaten `d787ef8`, der auf
dem MacBook mit Status 200 und `NotADirectory` antwortete. `realpath` ist unter macOS eine Schleife
seiner C-Bibliothek, kein Aufruf des Kernels (`stdlib/FreeBSD/realpath.c` in der Libc von Apple): Es
überspringt leere Teile und `.`, und `..` entfernt den letzten Teil, den es aufgelöst hat, auch nach
einer Datei. Auf einem Mac tut der Gang für `fs::canonicalize` jetzt dasselbe: `file/` und `file/.`
nennen die Datei, `file/..` ihren Ordner, und `file/x` ist `NotADirectory`. Zehn weitere Pfade von
`files.rs` prüfen das auf beiden Systemen.

### Der Arbeitsordner und die Zeiten einer Datei

`std::env::set_current_dir` wechselt den Arbeitsordner der Seite für den Rest der Anfrage. Er muss
unterhalb des ausgelieferten Ordners liegen, wird als offener Ordner gehalten, und relative Pfade
beginnen dort, auch für `fs::canonicalize` und `std::env::current_dir`. Die nächste Anfrage beginnt
wieder im ausgelieferten Ordner, so wie ein natives Programm in dem Ordner beginnt, in dem es
gestartet wird.

`File::set_times` und `File::set_modified` setzen die Zeiten über die offene Datei: `futimens` unter
Linux, wo eine Zeit ausgelassen (`UTIME_OMIT`) oder auf die Gegenwart gesetzt werden kann
(`UTIME_NOW`), und `fsetattrlist` unter macOS, das die Standardbibliothek von macOS für die Zeiten
der Änderung, des Zugriffs und der Erstellung verwendet. Unter Linux lässt sich die Erstellungszeit
einer Datei nicht setzen, deshalb erhält eine Seite von macOS, unter Linux interpretiert, dafür
`Unsupported`.

Ein neuer Fall von `files.rs` vergleicht beides mit nativem Rust: zwei Zeiten mit Nanosekunden, eine
Zeit vor 1970, Zeiten, die über eine nur zum Lesen geöffnete Datei gesetzt werden, eine leere Menge
von Zeiten und eine Seite, die in einen Ordner wechselt, dort liest und schreibt, mit `..`
hinaufgeht, beim Wechsel in eine Datei und in einen fehlenden Ordner scheitert und zurückwechselt.

### Tests

90 Tests, zwei mehr als in 0.1.10:

- `a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` und
  `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it` sind oben
  beschrieben.

`tests/programs/files.rs` hat drei Fälle mehr, wie die anderen zweimal mit nativem Rust verglichen:
32, mit einem Ordner, der durchsucht, aber nicht gelesen werden darf, Ketten von Links, einem Link
auf sich selbst, Schrägstrichen am Ende, Rechten über einen Link, einem mit einem Modus angelegten
Ordner unterhalb eines Links und einem absoluten Pfad, der den ausgelieferten Ordner verlässt und
zurückkommt; 33, die Zeiten einer Datei und der Arbeitsordner; 34, die 36 Aufrufe mit einem
Schrägstrich am Ende. Fall 25 hat zehn weitere Pfade für `fs::canonicalize`.

`rust_outside_the_scope_is_reported` verwendete `std::env::set_current_dir` als einen Aufruf, der
nicht unterstützt wird. Er verwendet jetzt `std::os::unix::fs::chown`, das weiterhin mit 501
beantwortet wird.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` gemessen, je drei Läufe, außer der
Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf pro Version, am
2026-12-03 zwischen 23:34 und 00:02 des nächsten Tages, nach demselben Start der Maschine wie die
Zahlen von 0.1.1 bis 0.1.10, auf dem Commit `e5d4f0e`, dessen Code der veröffentlichte Code ist. Der
Benchmark, die ersten Starts und die Phasen `pause` und `pages` liefen abwechselnd gegen
`rusterpret` 0.1.10, wie von crates.io installiert. Für die vier Wege der Schnittstelle und für eine
frische Installation sind die Zahlen von 0.1.10 die aus seinem eigenen Abschnitt. Die Messung
`endurance` und die Phasen `written` und `long` liefen nicht. Andere Prozesse verbrauchten während
jedes Laufs, der sie zählt, 0.04 bis 0.09 Prozessoren. Die Zahlen stehen mit ihrer Methode in
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine frische Installation unter Linux** braucht 41.8 bis 43.4 Sekunden einmalige Einrichtung,
  gegenüber 42.2 bis 42.6 bei 0.1.10. Danach dauert die erste Anfrage nach einem Start des Servers
  29.5 bis 30.1 ms bei `examples/calculator.rs` und 47.9 bis 49.6 ms bei Seite und Modul von
  `examples/vorgaenge`, eine unveränderte Anfrage 0.28 bis 0.29 ms und 0.39 bis 0.51 ms und die
  erste Anfrage nach einer Änderung 6.2 bis 6.3 ms und 22.4 bis 22.7 ms, gezählt ab dem Ende des
  Speicherns, mit einem Client in Python.
- **Seiten antworten so schnell wie in 0.1.10 oder schneller, innerhalb des Unterschieds zwischen
  zwei Builds.** Eine Anfrage einer vorbereiteten Seite mit 7 Zeilen dauerte 0.144 bis 0.165 ms
  gegenüber 0.174 bis 0.194 ms, die erste Anfrage nach einer Änderung des Programms mit 59 Zeilen
  8.09 bis 8.17 ms gegenüber 8.26 bis 8.37 ms, ein Vorgang, der schon gespeichert ist, 0.415 bis
  0.420 ms gegenüber 0.477 bis 0.507 ms, und der Start, die anderen ersten Anfragen nach einer
  Änderung, das Schrittlimit und das Speichern eines neuen Vorgangs dauerten so lange wie in 0.1.10.
  `fib(27)` dauerte 33.47 bis 33.78 ms gegenüber 32.36 bis 33.37 ms, und `numbers.rs` und `math.rs`
  lagen bei denselben Schritten etwas höher. Nebeneinander führten der Code von 0.1.10 und der Code
  von 0.1.11, je aus einem gepackten Crate gebaut, `fib(27)`, `math.rs`, `integers.rs` und
  `numbers.rs` gleich schnell aus, oder mit 0.1.11 schneller; aus dem Checkout gebaut, lag `math.rs`
  mit 0.1.11 um 2.2 Prozent höher. Das installierte 0.1.10 führte `fib(27)` schneller aus als jeder
  Build seines eigenen Codes, der auf dieser Maschine gemacht wurde: Der Unterschied folgt dem Build
  und nicht dem Code.
- **Die vier Wege der Schnittstelle** dauern so lange wie im Abschnitt von 0.1.10, in allen
  sechzehn Zeilen.
- **Das Programm ist 3.1 Prozent größer:** 1,487,232 Bytes gegenüber 1,442,272 Bytes von 0.1.10, wie
  installiert. Der erste Start mit leerem Cache-Ordner dauert 14.34 bis 14.70 s, bis die Adresse
  ausgegeben wird, gegenüber 14.40 bis 14.56 s.

### Überprüfung von 0.1.11

- 90 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 89 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron.
- Jeder neue Fall wurde gegen den Code ausgeführt, den er korrigiert: der Test eines Ordners, der
  zwischen der Prüfung und der Verwendung getauscht wird, gegen den Code von 0.1.10, dem nur die
  Ankündigung hinzugefügt wurde, wo ohne die Schnittstelle 20 von 22 Aufrufen nach außerhalb
  reichten und mit ihr 17 von 21; der Test eines Ordners, der aus dem ausgelieferten Ordner
  verschoben wird, ohne die Prüfung eines Gangs, der hinaufging, wo die Seite die Datei außerhalb
  las; Fall 32 von `files.rs`, gegen den Code von 0.1.10, wo `fs::symlink_metadata` eines Links auf
  sich selbst abwich; der Weg eines Systems ohne gebundenen Pfad, erzwungen in einem Build, der nach
  Pfaden suchte, die es nicht gibt; und die Regeln von macOS für einen Schrägstrich am Ende,
  erzwungen in einem Build unter Linux, der 34 der 36 nativen Antworten des MacBook lieferte, wobei
  die beiden anderen der Fehler des Kernels selbst sind.
- Unabhängige Prüfungen durch den Agenten „Rusterpret Debugger“, auf dem MacBook mit Apple M5 Max
  und macOS 27.0.1:
  - `d787ef8`, der erste Kandidat: 64 von 66 Antworten von `files.rs` gleich nativem Rust, die
    beiden anderen der kanonische Pfad von `file.txt/` unter macOS, ein stiller Fehler des
    Kandidaten (siehe „Ein kanonischer Pfad unter macOS“). Ein Programm des Agenten zeigte auf APFS,
    dass `mkdir`, `symlink`, `link`, `fchmodat` und `readlink` über `/.vol/<device>/<inode>/<name>`
    den Ordner erreichen, der geöffnet wurde, auch nachdem er umbenannt wurde, und dass `O_EXEC`
    einen Ordner öffnet, der durchsucht, aber nicht gelesen werden darf. Ein Lesen des Codes fand,
    dass ein Link dort, wo es keinen gebundenen Pfad gibt, noch über seinen Pfad gelesen wurde, dass
    ein Name seinen Schrägstrich am Ende behielt und dass `..` aus einem Ordner, der aus dem
    ausgelieferten Ordner verschoben wurde, nicht geprüft wurde; alle drei sind korrigiert.
  - Die 36 Aufrufe mit einem Schrägstrich am Ende als natives Programm, was zeigte, dass macOS einem
    Link vor dem Schrägstrich folgt.
  - `b802c8f`: alle 70 Antworten von `files.rs`, die Fälle 0 bis 34 je zweimal, Byte für Byte gleich
    nativem Rust, darunter die Fälle 25, 32, 33 und 34 mit dem Zustand des Ordners nach jedem der 36
    Aufrufe; `unlink` eines Ordners antwortete auf beiden Seiten mit `PermissionDenied`. 86 Tests
    bestanden, wobei der Agent die drei Tests eines getauschten Ordners ausließ, und die 24 Aufrufe
    der Seite der Grenze antworteten mit und ohne `--api` wie das native Programm, mit `bound true`.
  - `9e42947`, der Kandidat für die Veröffentlichung: 86 Tests bestanden, darunter der Test der
    Dokumente, keiner schlug fehl und 2 wurden ignoriert, und die Seite der Grenze antwortete ohne
    Tausch wie das native Programm, mit `bound true`. Der Agent ließ die vier Tests aus, die einen
    Ordner tauschen, während ein Aufruf läuft, auch als er danach gefragt wurde, weil er den Tausch
    eines Pfads während eines laufenden Zugriffs auf eine Datei nicht nachstellt. Diese vier Tests
    sind für 0.1.11 nicht auf einem Mac gelaufen.
- `uv run --no-project testctl.py full` lief auf einer isolierten Kopie von Commit `9e42947`
  durch, dessen Code der veröffentlichte Code ist, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt:
  Formatierung und Lint des Programms und des Fuzz-Pakets, die 90 Tests, dieselben Tests mit der
  Standardbibliothek von macOS, unter Linux interpretiert (89 bestanden, einer mit seinem
  Grund ausgelassen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33
  Prüfungen über jeden Transport), der vertiefte Zufallslauf mit dem neuen Seed 1796341570 und 20,000
  Runden, der jede Seite des Reviews ausführt, drei Minuten Fuzzing für jedes der vier Ziele (in
  diesem Budget nichts gefunden) und `cargo package`. Aus einem früheren Lauf übernommen: nichts.
  Übersprungen: Miri und Loom, weil das Skript in `src/` kein `unsafe`, keine Atomics und kein
  `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet, und der
  Lauf sagt das.
- Die Messungen liefen mit `measure.py` auf `e5d4f0e`, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen
  Code ausgeführt und lieferte das Ergebnis, das die Tabelle nennt, auch das über die HTTP-API
  geschickte Formular und die neue Seite, die ihren Arbeitsordner wechselt. Eine Zeile wurde nicht
  wiederholt: das Öffnen einer Seite im Browser, weil der Browser dieser Maschine keine lokalen
  Adressen öffnen darf.

### Veröffentlichung von 0.1.11

Veröffentlicht am 2026-12-04: der Commit `29e7cb9` mit dem Tag `v0.1.11` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.11 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.11 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 17.6 Sekunden, der Build 12.3 Sekunden. Der erste Start des installierten Befehls dauerte 19.8 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/` aus einem frischen Klon: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,487,272 Bytes, 40 mehr als der Build im Checkout. Dem wurde nicht nachgegangen.
- Die neuen Aufrufe mit dem installierten Befehl: Eine Seite, die ihren Arbeitsordner nach `daten` wechselte, dort eine Datei las und deren Änderungszeit setzte, antwortete `true eins 1000000000`; eine Seite, die `../outside.txt` las, antwortete mit 501 und `which lies outside the served folder`; eine Seite, die `std::os::unix::fs::chown` aufrief, antwortete mit 501 und dem Namen der Funktion.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.10 enthielt, ersetzte es in 9.0 Sekunden durch 0.1.11. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab nach 17.5 Sekunden seine Adresse aus, und er lieferte für `hello.rs` `42`. Der Ordner von 0.1.10 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.11. 33.1 Sekunden insgesamt, 8.8 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 16.8 Sekunden dauerte, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `29e7cb9` mit dem Tag `v0.1.11`, bestand `cargo test` mit 90 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert.

### In 0.1.11 noch nicht unterstützt

Alles, was für 0.1.10 aufgeführt ist, gilt weiterhin, außer dem Wechseln des Arbeitsordners und den
Zeiten einer Datei, die 0.1.11 beantwortet. Dazu kommt:

- **Ein Dateisystem ohne gebundenen Pfad.** Wo weder `/proc/self/fd` noch `/.vol` einen offenen
  Ordner benennt, enden eine Änderung der Rechte, das Anlegen eines Ordners mit einem Modus, ein
  symbolischer oder harter Link, das Lesen eines Links und jeder Pfad über einen Link mit 501. Unter
  Linux ist `/proc` vorhanden; auf einem Mac wurde `/.vol` auf dem APFS-Volume des MacBook
  ausprobiert, und ein Volume eines anderen Dateisystems auf einem Mac wurde nicht ausprobiert.
- **Ein Ordner, den ein anderes Programm aus dem ausgelieferten Ordner verschiebt,** während eine
  Seite ihn offen hält, als ihren Arbeitsordner oder als Auflistung, bleibt für diese Anfrage über
  Namen unterhalb davon nutzbar, wie in einem nativen Programm. Von ihm aus hinaufzugehen, wird
  abgelehnt.
- **Die vier Tests, die einen Ordner tauschen, während ein Aufruf läuft, sind nicht auf einem Mac
  gelaufen.** Auf dem MacBook wurde der Gang über die 35 Fälle von `files.rs`, die 36 Aufrufe mit
  einem Schrägstrich am Ende, die Seite der Grenze ohne Tausch und ein Programm geprüft, das nach
  einer Umbenennung `/.vol/<device>/<inode>/<name>` verwendete (siehe „Überprüfung von 0.1.11“).
- **Die Erstellungszeit einer Datei** lässt sich nur auf einem Mac setzen.
- **Einer Kette von Links** wird bis zu 40 Links gefolgt, dem Limit von Linux, auch auf einem Mac,
  dessen Kernel nach 32 aufhört (`MAXSYMLINKS` in seinen Headern). Das ist gelesen, nicht
  ausgeführt: Eine Kette von 33 bis 40 Links würde auf einem Mac antworten, wo natives Rust
  `FilesystemLoop` liefert.

### Fehler in 0.1.11 und was sie gelehrt haben

- **Eine Grenze, in einem Moment geprüft und in einem anderen verwendet.** Seit 0.1.6 konnte eine
  Seite nur Dateien unterhalb ihres Ordners erreichen, und die Tests zeigten das für jeden Pfad, der
  hinausführt. Keiner von ihnen änderte einen Ordner zwischen der Prüfung und der Verwendung, und mit
  dem Code von 0.1.10 ließ ein Tausch in diesem Moment 20 von 22 Aufrufe hinaus. Die Lücke war
  bekannt und unter „Open work“ aufgeführt, aber nur als Möglichkeit; der Test, der den Tausch
  ausführt, zeigte, was er erreicht. Regel: Eine Prüfung, die eine Ressource schützt, wird an
  demselben Objekt gemacht, das danach verwendet wird, hier am offenen Ordner, und ein Test einer
  solchen Prüfung ändert den Zustand zwischen der Prüfung und der Verwendung.
- **Der Kernel ist nicht der Einzige, der einen Pfad auflöst.** Der erste Kandidat gab den Namen mit
  seinem Schrägstrich am Ende an das System, im Vertrauen auf Linux, das dort nie einem Link folgt;
  macOS tut es. Und `realpath` ist unter macOS eine Schleife der C-Bibliothek mit eigenen Regeln.
  Beides wurde erst auf dem Mac gefunden. Regel: Was der Gang dem System übergibt, trägt keinen Teil,
  den das System selbst auflösen würde, und bei einer Funktion der C-Bibliothek, die mehr als einen
  Aufruf des Systems macht, wird der Quelltext dieser Bibliothek auf jedem Ziel gelesen, bevor sie
  nachgebildet wird.
- **Eine Prüfung einer Plattform, erst am Ende verlangt.** Die Tests, die einen Ordner tauschen,
  waren der Nachweis, den der Arbeitsauftrag unter Linux und auf einem Mac verlangte. Der Agent, der
  den Mac prüft, ließ sie bei jedem Kandidaten aus und sagte, beim letzten danach gefragt, dass er den
  Tausch eines Pfads während eines laufenden Zugriffs auf eine Datei nicht nachstellt. Regel: Was eine
  Prüfung auf einer Plattform ausführen kann und was nicht, wird beim ersten Kandidaten vereinbart,
  und eine Prüfung, die dort niemand ausführen kann, wird als offen benannt, bevor die
  Veröffentlichung vorbereitet wird.
- **Eine Prüfung, die dem folgte, was sie nur beschreiben sollte.** Die Prüfung der Grenze folgte
  einem Link bis zu seinem Ende auch bei Aufrufen, die den Link beschreiben, und machte aus einem
  Link auf sich selbst einen Fehler des Systems. Regel: Eine Prüfung, die einen Pfad ablehnt, lässt
  die Antwort des Aufrufs selbst unverändert, wo immer sie den Pfad durchlässt.

## 0.1.10 (2026-12-03)

0.1.10 liest jeden Zweig, den die Standardbibliothek nimmt, weil sie mit `--cfg miri` vorbereitet
wird, in `std`, `core`, `alloc` und den Crates, aus denen sie gebaut werden, und beurteilt jeden
danach, was eine Seite sehen kann. Einer davon lieferte ein falsches Ergebnis ohne einen Fehler, und
er ist korrigiert: 148 Funktionen der Bibliothek tragen `#[track_caller]` nur für Miri, deshalb
nannte eine Panic in einer atomaren Operation mit einer ungültigen Speicherordnung oder in
`offset_from` für einen Typ der Größe null die Zeile der Seite statt der Zeile der Bibliothek. Ein
zweiter stiller Fehler ist ebenfalls korrigiert: Seit 0.1.0 schnitt der Server jede Zeile einer
Seite ab, die wie einer der beiden Hinweise des Standard-Panic-Hooks begann, auch ohne Panic, und
jetzt lässt der Interpreter nur weg, was der Hook schreibt. Drei Unterschiede bleiben und sind
dokumentiert: zur Laufzeit erkannte Merkmale des Prozessors, die Bytes von `mem::uninitialized` und
auf x86_64 die Reihenfolge einer Hashtabelle mit einem festen Hasher, ihr Speicher und die Kapazität
einer kleinen, wovon nur die Kapazität neu ist. Unter macOS wird ein Ordner,
den eine Seite offen hält, jetzt über `/.vol/<device>/<inode>` aufgelistet, und `remove_dir_all`
liefert dort das native Ergebnis, wenn ein Ordner getauscht wird. 34 weitere Formen von Aufrufen
werden mit nativem Rust verglichen. Dieser Abschnitt hält außerdem fest, dass die endgültigen Tests
von 0.1.9 auf einem MacBook mit Apple M5 Max bestanden haben, nachdem 0.1.9 veröffentlicht war, was
zwei Aussagen seines Changelogs korrigiert. Die Operationen der Schnittstelle für Programme sind
unverändert. 0.1.10 wurde unter Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04).

### 0.1.9 auf einem Mac, nach seiner Veröffentlichung

Der Agent „Rusterpret Debugger“ führte die Tests von `e036d9f` am 2026-12-03 von 14:44:32 bis
14:45:42 auf dem MacBook des Inhabers aus, das als Modell `Mac17,6` ausgab und macOS 27.0.1 (Build
`26A434`) auf `arm64`. Es lief auf seinem Akku, bei 78 bis 79 Prozent, mit einem Load Average der
letzten Minute von 1.59 bis 1.75 und mit einer eigenen Kopie der festgelegten Toolchain
(`rustc 1.102.0-nightly 5f4effd57`). `e036d9f` enthält den Code und die Tests von 0.1.9:
`git diff e036d9f v0.1.9 -- src tests` ist leer, und der Tag unterscheidet sich in 19
Markdown-Dateien. `/proc/self/fd` gibt es dort nicht.

- **Die Tests:** `cargo test` endete mit dem Exit-Code 0: 84 bestanden, keiner fehlgeschlagen, der
  Benchmark und die Messung `endurance` ignoriert, in 60.12 Sekunden.
- **Ein Ordner, der getauscht wird, nachdem er geöffnet wurde:** Der Test bestand im ganzen Lauf
  und noch einmal allein. Für das Ziel innerhalb der Website und für das außerhalb behielten die
  fünf Einträge des Ziels ihre Namen, Größen und Zeiten, der weggeschobene Ordner verlor genau die
  Einträge, deren Entfernen das Gate angekündigt hatte, und `baum/a` war weiterhin ein Link. Ein
  eigener Beobachter des Agenten, der nur die Ordner dieses Tests las, sah bei seiner letzten
  Ablesung, mit dem Link an seinem Platz, `tief` und `tief/y.txt` im verschobenen Ordner übrig und
  `x.txt`, `zwei` und `zwei/z.txt` verschwunden, innerhalb und außerhalb. Der Mac listet die
  Einträge eines Ordners in einer anderen Reihenfolge auf als Linux, deshalb wurden `zwei` und
  `x.txt` über den offenen Ordner entfernt, bevor `tief` erreicht war.
- **Was dieser Lauf nicht zeigt:** Der Test gab seine Ereignisse und seinen Zustand nur aus, wenn er
  scheiterte, deshalb hielt der Lauf weder den Status der Antwort noch die Reihenfolge der
  Ereignisse fest. Der Code von 0.1.9 antwortet an dieser Stelle auf einem Mac mit 501, und keine
  Zahl dieses Laufs zeigt das. Der erste Kandidat von 0.1.10, `8312749`, listete auf einem Mac noch
  über den Pfad auf, wie 0.1.9, und sein Test, der sie in jedem Lauf ausgibt, zeigte für beide Ziele
  501 bei `baum/a/tief` (siehe „Auflisten unter macOS über `/.vol`“).

Zwei Aussagen des Changelogs von 0.1.9 gelten nicht mehr: der Punkt „Die endgültigen Tests von
0.1.9 sind nicht auf einem Mac gelaufen“ unter „In 0.1.9 noch nicht unterstützt“ und der Punkt von
„Überprüfung von 0.1.9“, der sagt, dass der geänderte Test von `e036d9f` nicht auf einem Mac lief.
Beide bleiben im Abschnitt von 0.1.9 so stehen, wie sie bei seiner Veröffentlichung geschrieben
wurden, und das veröffentlichte 0.1.9 ist unverändert.

### Die Zweige, die die Bibliothek für Miri nimmt

Rusterpret bereitet die Standardbibliothek mit `--cfg miri` vor (seit 0.0.3), damit die Bibliothek
Code für einen bestimmten Prozessor meidet. Jedes Crate der Vorbereitung wird mit diesem Flag
kompiliert: `std`, `core` mit `core_arch` und `core_simd`, `alloc`, `std_detect`, `panic_unwind`,
`unwind`, `test`, `compiler_builtins` mit seinem `libm`, `hashbrown`, `memchr` und die Crates des
Backtraces. 0.1.9 las `std/src/sys/fs` und `std/src/sys/pal` nach einem stillen Fehler in
`remove_dir_all`. 0.1.10 liest den Rest: jede Zeile der Quellen der festgelegten Toolchain, die
`miri` außerhalb eines Kommentars nennt (31 in `std`, 138 in `core`, 56 in `alloc`, 40 in
`core_arch`, 7 in `core_simd`, 8 im Backtrace, 1 in `std_detect`, 2 in `panic_unwind`, 3 in `test`,
8 in `libm`, 4 in `hashbrown` und 2 in `memchr`), für Linux auf x86_64 und für macOS auf Apple
Silicon.

Ein Zweig gilt nur dann als erreicht, wenn ein Lauf es zeigt: ein Build des Programms, in dem der
Aufruf, den der Zweig macht, aus der Tabelle des Interpreters genommen ist, sodass eine Seite, die
ihn erreicht, bei diesem Aufruf mit 501 endet, oder ein Ergebnis, das nur der Zweig liefern kann.
Ein Zweig, den der Code nennt und den kein Lauf erreicht, ist „gelesen“. Die Tabelle nennt jede
Stelle, ob eine Seite den Unterschied zu nativem Rust sehen kann und was getan wurde.

| Wo | Was der Zweig für Miri tut | Kann eine Seite es sehen | Gelesen, gelaufen | Folge |
| --- | --- | --- | --- | --- |
| `core`, `alloc`, `std`: `#[cfg_attr(miri, track_caller)]` an 148 Funktionen, für Linux auf x86_64 kompiliert (115 in `core`, 26 in `alloc`, 7 in `std`), und an 147 für macOS, das kein `cmpxchg16b` hat | gibt der Funktion die Stelle ihres Aufrufers, sodass eine Panic in ihr oder in einer Funktion mit `#[track_caller]`, die sie aufruft, diese Stelle nennt | ja: Eine Panic einer atomaren Operation mit einer ungültigen Speicherordnung oder von `offset_from` und `offset_from_unsigned` für einen Typ der Größe null nannte die Zeile der Seite, in der Meldung und in `PanicHookInfo::location` | gelesen, gelaufen: `places.rs` mit 24 Eingaben, Byte für Byte gleich dem nativen Programm; ohne die Korrektur weichen 20 seiner 21 Stellen ab | korrigiert, siehe unten |
| `core`: `hint::spin_loop` | ruft `miri_spin_loop` statt der Instruktion `pause` oder `isb` auf | nein, es wartet nur | gelesen, gelaufen: Ist `miri_spin_loop` herausgenommen, endet `spin_loop` mit 501 | nichts zu ändern |
| `core`: `ptr::align_offset`, `slice::align_to`, `align_to_mut` | ruft `miri_promise_symbolic_alignment` auf | nein: Die Ergebnisse sind die von nativem Rust (`pages/m19-addresses.rs`) | gelesen, gelaufen: Ist der Aufruf herausgenommen, enden beide mit 501 | nichts zu ändern |
| `core`: `slice::fill` für Ganzzahlen | nimmt `write_bytes` für mehr als 32 Elemente, deren Bytes alle gleich sind | nein: dieselben Werte, in weniger Schritten | gelesen, gelaufen: Ist `write_bytes` herausgenommen, enden 40 Elemente von `0x01010101` mit 501, 32 Elemente und ungleiche Bytes nehmen die Schleife | nichts zu ändern |
| `core`: `ub_checks::check_language_ub` | schaltet die Prüfungen der Vorbedingungen der Sprache ab | nicht über diesen Zweig: Der Interpreter beantwortet `ub_checks` mit false, deshalb wird auch keine Vorbedingung der Bibliothek geprüft, wo ein nativer Debug-Build sie prüft und abbricht. Nur ein Programm mit undefiniertem Verhalten sieht es | gelesen | bleibt, wie seit 0.0.3 unter „Noch nicht unterstützt“ aufgeführt |
| `core`: `mem::uninitialized` | füllt den Speicher nicht mit `0x01` | ja, aber nur über undefiniertes Verhalten: Die Funktion ist als veraltet markiert und für fast jeden Typ als undefiniertes Verhalten dokumentiert | gelesen, gelaufen: `pages/d08-library-for-miri.rs` liefert `0` und `[0, 0, 0, 0]`, wo natives Rust `1` und `[257, 257, 257, 257]` liefert | dokumentiert |
| `core`: `intrinsics::va_copy` | prüft per Assertion, dass sein Fallback unter Miri nicht verwendet wird | nein: Nur eine in Rust geschriebene C-variadische Funktion erreicht es, und solche Funktionen sind instabil | gelesen | nichts zu ändern |
| `core`: `#[miri::intrinsic_fallback_is_spec]` an 23 Intrinsics | ein Attribut für das Werkzeug Miri, kein `cfg` | nein | gelesen | nichts zu ändern |
| `std`: der Standard-Hook einer Panic und einer gescheiterten Allokation | gibt einen zweiten Hinweis aus, zu `MIRIFLAGS` | nein: Der Interpreter lässt beide Hinweise des Hooks in der Ausgabe einer Seite weg; eine gescheiterte Allokation kommt nicht bis dorthin, siehe „Noch nicht unterstützt“. Bis 0.1.10 schnitt der Server jede Zeile einer Seite ab, die wie einer der Hinweise begann, auch ohne Panic | gelesen, gelaufen: Ohne den Filter steht der Hinweis zu `MIRIFLAGS` nach einer Panic im Log; `printing.rs` vergleicht Zeilen der Seite, die wie die Hinweise lauten | korrigiert, siehe unten |
| `std`: `sys::backtrace::_print_fmt` | fragt nicht nach dem Arbeitsordner | nein: Es gibt einen Backtrace nur aus, wenn `RUST_BACKTRACE` gesetzt ist, was eine Seite nie gesetzt sieht | gelesen | nichts zu ändern |
| Backtrace: die Implementierung für Miri | fragt Miri nach den Frames | ja, bekannt seit 0.1.3: `Backtrace::force_capture()` hat den Status `Unsupported` | gelesen, gelaufen: Ist `miri_backtrace_size` herausgenommen, endet `force_capture` mit 501 | bleibt |
| `std`: `sys::fs` | nimmt das portable `remove_dir_all` | ja, ein stiller Fehler bis 0.1.9 | gelesen und gelaufen in 0.1.9 | in 0.1.9 an offene Ordner gebunden |
| `std`: `sys::pal::unix::stack_overflow` | installiert keinen Handler für einen Stack-Überlauf | nein: `std::rt::init` läuft für eine Seite nicht, Threads werden nicht unterstützt, und der Interpreter beendet eine Seite an seinem eigenen Stack-Limit | gelesen in 0.1.9 | nichts zu ändern |
| `std`: `sys::thread::unix`, unter Linux | liest das Kontingent an Prozessoren einer cgroup nicht | noch nicht: `available_parallelism` endet mit 501 bei `sched_getaffinity`, nicht bei `/proc/self/cgroup` | gelesen, gelaufen | bleibt 501, der Grund in den Dokumenten ist korrigiert |
| `std`: `sync::mpmc::list` | gibt nach der ersten Nachricht eines Kanals einmal den Prozessor ab | nein: dieselben Ergebnisse | gelesen, gelaufen: Ist `sched_yield` herausgenommen, endet das erste `send` mit 501 | nichts zu ändern |
| `std_detect` | meldet jedes Merkmal des Prozessors, das das Ziel beim Kompilieren nicht einschaltet, als fehlend | ja: `is_x86_feature_detected!("sse3")` ist false, wo natives Rust true sagt. Auf Apple Silicon schaltet das Ziel beim Kompilieren die Merkmale des M1 ein, und nur ein Merkmal, das ein späterer Chip hinzufügt, etwa `i8mm`, würde als fehlend gemeldet | gelesen, gelaufen: `pages/d08-library-for-miri.rs` weicht unter Linux ab und stimmt auf einem Mac bei `pmull` überein, das `aes` beim Kompilieren mit einschließt; `i8mm` auf einem Mac nur gelesen | dokumentiert |
| `panic_unwind` | würde ein Unwinding über Miri beginnen | nein: Der Zweig für Unix kommt zuerst, unter Linux und unter macOS | gelesen, gelaufen: Ist `miri_start_unwind` herausgenommen, ändert sich nichts, ist `_Unwind_RaiseException` herausgenommen, endet jede Panic mit 501 | das ungenutzte `miri_start_unwind` ist aus der Tabelle des Interpreters entfernt |
| `test`: terminfo | Farben für den Testrahmen | nein: Das Crate `test` ist für eine Seite instabil | gelesen | nichts zu ändern |
| `hashbrown`: `control/group` | nimmt die generische Gruppe von 8 Plätzen statt SSE2 mit 16 oder NEON mit 8 | auf x86_64, bekannt seit 0.1.3: die Reihenfolge einer `HashMap` mit einem festen Hasher und ihr Speicher. Auf Apple Silicon hat NEON Gruppen von 8 wie die generischen | gelesen, gelaufen: `pages/m25-hash-order.rs` weicht unter Linux bei einer Eingabe ab, `pages/l17-allocator-accounting.rs` und `found2/02-hash-table-layout.rs` bei allen 19, und auf einem Mac keine der drei; `found2/09-hash-capacity.rs` zeigt die Kapazität eines `HashSet<u8>` | bleibt: beobachtbar und kein Fehler nach den Regeln von Rust, die weder die Reihenfolge noch die Kapazität über die verlangte hinaus festlegen. Die Erwartung des Reviews gilt jetzt je Prozessor |
| `memchr`, `libm` von `compiler_builtins` | Testcode, `allow(dead_code)`, kein Assembler in `libm` | nein: Der Interpreter beantwortet die Funktionen der C-Bibliothek über ihren Namen und führt das `libm` von `compiler_builtins` nie aus | gelesen, gelaufen: Ist `cbrt` herausgenommen, endet `f64::cbrt` mit 501 bei `core::num::imp::libm::cbrt` | nichts zu ändern |
| `cfg_attr(miri, ignore)` und `cfg!(miri)` in Tests und die Zweige für Windows | für eine Seite nicht kompiliert | nein | gelesen | nichts zu ändern |
| die Seite selbst | die Seite wird ohne `--cfg miri` kompiliert | nein: `cfg!(miri)` ist in einer Seite false, wie nativ | gelesen, gelaufen: `pages/d08-library-for-miri.rs` | nichts zu ändern |

Nicht mit einem nativen Programm verglichen: `std::arch::x86_64::cmpxchg16b`, das dieselbe Prüfung
der Speicherordnung erreicht wie `compare_exchange`, weil ein natives Programm dafür
`-C target-feature=+cmpxchg16b` oder die Bibliothek `libatomic` braucht. Interpretiert endet es wie
`compare_exchange`.

### Eine Panic in der Bibliothek nennt ihre eigene Stelle

`#[track_caller]` gibt einer Funktion die Stelle, von der aus sie aufgerufen wurde, als verborgenes
Argument, und eine Panic in ihr nennt diese Stelle. Die vorbereitete Bibliothek hat das Attribut an
148 Funktionen mehr als die native Bibliothek, über `#[cfg_attr(miri, track_caller)]` und den
Kommentar „even without panics, this helps for Miri backtraces“. Die meisten davon lösen nie eine
Panic aus. Die, die es tun, sind die atomaren Operationen mit einer ungültigen Speicherordnung,
`load` mit `Release` oder `AcqRel`, `store` mit `Acquire` oder `AcqRel`, `compare_exchange`,
`compare_exchange_weak`, `update` und `try_update` mit einer Speicherordnung für den Fehlschlag von
`Release` oder `AcqRel`, `fence` und `compiler_fence` mit `Relaxed`, und `offset_from` und
`offset_from_unsigned` für einen Typ der Größe null. Natives Rust nennt
`library/core/src/sync/atomic.rs:4322:24` für `load(Release)`, der Interpreter nannte die Zeile der
Seite. Ein Hook der Seite sieht dieselbe Stelle in `PanicHookInfo::location`.

Der Interpreter fragt jetzt für jede Funktion der Bibliothek mit `#[track_caller]`, woher das
Attribut kommt: Der Compiler behält seine Stelle im Quelltext (`TrackCaller(span)`), der Quelltext
der vorbereiteten Bibliothek ist der der Toolchain, und wenn die Zeile des Attributs
`cfg_attr(miri, track_caller)` enthält, wird die Funktion wie nativ behandelt, ohne die Stelle ihres
Aufrufers. Wo sich der Quelltext nicht lesen lässt, zählt das Attribut, wie bisher. Das Ergebnis
wird für jede Funktion im Analyseprozess behalten. Jede Stelle, die die Stelle eines Aufrufers
übergibt oder empfängt, nimmt dieselbe Antwort, sodass ein Aufrufer und die Funktion, die er
aufruft, nicht uneins sein können.

### Auflisten unter macOS über `/.vol`

Seit 0.1.9 wird ein Ordner, den eine Seite offen hält, über `/proc/self/fd/<n>` aufgelistet, sodass
das Auflisten den offenen Ordner liest und nicht das, wohin sein Pfad jetzt führt. macOS hat kein
`/proc`, und 0.1.9 listete dort über den Pfad auf, mit 501, wenn der Pfad nicht mehr zum offenen
Ordner führte. Der Plan für 0.1.10 war `/dev/fd/<n>`. Der Agent „Rusterpret Debugger“ führte einen
Kandidaten mit diesem Weg, `8312749`, auf dem MacBook aus: `/dev/fd/<n>` eines Ordners antwortet
dort mit `NotADirectory`, deshalb ging das Auflisten weiter über den Pfad, der späte Tausch endete
für beide Ziele mit 501, und beide Ziele behielten jeden Eintrag mit seinem Namen, seiner Größe und
seiner Zeit. Ein kleines Programm des Agenten zeigte danach auf demselben MacBook, dass
`/.vol/<device>/<inode>`, der Pfad, über den macOS eine Datei anhand der Nummer ihres Volumes und
ihres Inodes erreicht, den Ordner auflistet, der geöffnet wurde, auch nachdem der Ordner getauscht
und nachdem er in einen anderen übergeordneten Ordner verschoben wurde, mit dem Gerät und dem Inode
des offenen Ordners, und dass es mit `NotFound` antwortet, sobald der Ordner entfernt ist.

0.1.10 listet einen Ordner über `/proc/self/fd/<n>` auf, dann über `/.vol/<device>/<inode>` und
erst dann über seinen Pfad, und vergleicht in jedem Fall das Gerät und den Inode dessen, was es
auflistet, mit denen des offenen Ordners, mit 501, wenn sie sich unterscheiden. `/.vol` wurde auf
dem APFS-Volume des MacBook ausprobiert; auf einem Dateisystem, das es nicht beantwortet, geht das
Auflisten wie bisher über seinen Pfad.

Der Test eines Ordners, der getauscht wird, nachdem er geöffnet wurde, findet jetzt selbst heraus,
ob sich ein Auflisten an einen offenen Ordner binden lässt: Er öffnet einen Ordner, schiebt ihn weg,
legt an seiner Stelle einen neuen an und listet ihn über beide Wege auf. Er erwartet die native
Antwort, wenn einer davon den Ordner auflistet, den er geöffnet hat, und sonst 501, und er gibt die
Ereignisse, den Zustand und die Antwort jedes Laufs aus. Unter Linux wurde der Weg über den Pfad mit
einem Build erzwungen, in dem der Interpreter und der Test nach `/proc/self/fdX` suchten: Der späte
Tausch endete am Ordner `baum/a/zwei` mit 501, die Ziele behielten jeden Eintrag und jede Zeit, und
der weggeschobene Ordner verlor die beiden Einträge, die über seinen Deskriptor entfernt wurden. Auf
dem MacBook führte der Agent den Test am 2026-12-03 um 15:53 auf `8445d13` aus: `bound true` und
`Err(NotADirectory)` für beide Ziele, wie nativ. Beide Ziele behielten jeden Eintrag mit seinem
Namen, seiner Größe und seiner Zeit, der Link blieb, und der weggeschobene Ordner war leer: Der Mac
listet `zwei` zuerst auf, deshalb kam der Tausch beim ersten Entfernen unterhalb von `baum/a`, und
alle fünf Einträge wurden danach über die offenen Ordner entfernt, wobei der letzte Schritt, `rmdir`
von `baum/a`, auf den Link traf.

### Eine vorbereitete Seite, die bei jeder Anfrage die Bibliothek las

Die Korrektur der Stelle einer Panic machte jede Anfrage einer vorbereiteten Seite langsamer, und die
Messung des Kandidaten `38ea394` gegen 0.1.9 zeigte es: Bei denselben Schritten brauchten neun der
elf gewöhnlichen Seiten im Median 0.18 bis 0.69 ms länger, `numbers.rs` 0.86 bis 0.87 ms gegenüber
0.47 ms. Der Bericht dieser Messung liegt in `research/2026-12-03-library-sources`. Um zu entscheiden,
ob `#[track_caller]` einer Funktion der Bibliothek aus `cfg_attr(miri, track_caller)` stammt, liest
die Analyse die Zeile des Attributs aus dem Quelltext der Toolchain. Der Compiler liest diese Datei über den Dateilader
der Seite, und der Lader vermerkte jede Datei, die er las, als eine Datei, aus der die Seite
kompiliert wurde. Vor jeder Anfrage einer vorbereiteten Seite liest der Server jede solche Datei
erneut und vergleicht ihren Hash, damit ein geändertes Modul erkannt wird: 13 Dateien von `core` mit
1,057,755 Bytes für `numbers.rs`, wie `strace` zeigte. Auf dieselbe Weise gebaut und abwechselnd
ausgeführt, antwortete `99000d0` (der Code von 0.1.9) in 0.67 bis 0.70 ms, der Commit der Korrektur
in 1.02 bis 1.09 ms und die beiden Commits danach wie dieser.

Die Analyse liest die Zeile des Attributs jetzt selbst: Der Compiler nennt die Datei und die Zeile
des Attributs (`lookup_char_pos`), ohne die Datei über den Dateilader der Seite zu laden, und die
Analyse liest diese eine Datei. So vermerkt der Dateilader nur, was das Crate der Seite liest, seine
Module, `include_str!` und `include_bytes!`, wo immer sie liegen. Die Antwort für eine Funktion der
Bibliothek wird außerdem bei den übersetzten Funktionen des Analyseprozesses behalten, sodass eine
Änderung derselben Seite die Datei nicht erneut liest. Eine erste Korrektur, `fa1d51d`, ließ
stattdessen jede Datei unterhalb der Quellen der Toolchain aus der Liste weg. Der Agent „Rusterpret
Debugger“ lieferte mit einem für diesen Test gebauten Programm eine Seite aus, deren Ordner
innerhalb dieser Quellen lag, und ihr Modul verlor die Prüfung auf Änderungen: Nach einer Änderung
antwortete die Seite `11`, Version 1, `reused`, wo `22` fällig war. Abwechselnd ausgeführt,
antwortete die Korrektur nach der Herkunft in 0.57 bis 0.79 ms und `99000d0` in 0.57 bis 0.71 ms,
auf einer Maschine, auf der andere Projekte einen Load Average von etwa 11 hielten, und eine Anfrage
der vorbereiteten Seite öffnete keine Datei der Toolchain. Die Rohergebnisse liegen in
`research/2026-12-03-library-sources`.

Ein Test hält das fest: Ist `RUSTERPRET_GATE` gesetzt, kündigt der Server jede Datei außerhalb des
ausgelieferten Ordners an, die er prüft, bevor er eine vorbereitete Seite wiederverwendet, und
`a_reused_page_checks_its_own_files_and_no_source_of_the_library` sieht keine für eine Seite, die
eine atomare Operation, `Option::unwrap` und ein eigenes Modul aufruft. Ist die Korrektur
herausgenommen, sieht er `core/src/sync/atomic.rs`.

### Zeilen einer Seite, die wie ein Hinweis der Bibliothek lauten

Nach der Meldung der ersten Panic eines Prozesses schreibt der Standard-Hook einer Panic einen Hinweis
zu `RUST_BACKTRACE`, und in der für Miri vorbereiteten Bibliothek einen zweiten, zu `MIRIFLAGS`. Seit
0.1.0 ließ der Server beide in dem weg, was eine Seite ausgab: Sie nennen eine Umgebungsvariable, die
eine Seite nicht setzen kann, und ein Werkzeug, das nicht im Einsatz ist. Dazu schnitt er jede Zeile,
die mit ``note: run with `RUST_BACKTRACE=1` environment variable`` oder
`note: in Miri, you may have to set` begann, aus der gesamten Ausgabe, aus Standardausgabe und
Standardfehlerausgabe, mit und ohne Panic. Eine Seite, die
`note: in Miri, you may have to set MEIN TEXT` ausgab und 7 zurückgab, antwortete 7 mit einem leeren
`printed`, wo das native Programm die Zeile ausgibt. Der Agent „Rusterpret Debugger“ fand das am
2026-12-03 beim Lesen des Codes von `6cef8c3`. Das veröffentlichte 0.1.9 tut dasselbe: Eine Seite mit
drei solchen Zeilen antwortete 200 mit `"printed":""`, und das native Programm gab alle drei aus.

Der Interpreter lässt einen Schreibvorgang jetzt nur weg, wenn er auf die Standardfehlerausgabe geht,
genau einen der beiden Hinweise so enthält, wie der Hook ihn schreibt, mit Zeilenvorschub, und eine
Funktion von `std::panicking::default_hook` auf dem Stack der Seite liegt. Alles andere, was eine
Seite schreibt, erreicht `printed` und das Log unverändert, auch eine Zeile, die genau wie ein Hinweis
lautet, und auch die Meldung einer Panic, die wie einer beginnt.

### Weitere Formen von Aufrufen

Der Agent „Rusterpret Debugger“ schrieb 34 Fälle für die Formen von Aufrufen, die der Katalog von
0.1.4 noch nicht hatte, kompilierte sie nativ und verglich sie mit dem Interpreter auf `fa1d51d`:
eine `async fn`, die zurückkehrt, mit `?` vorzeitig zurückkehrt, eine Panic auslöst, nach `Pending`
freigegeben wird und freigegeben wird, bevor sie gepollt wurde; ein Aufruf über
`Arc<dyn Fn(i32) -> Result<…> + Send + Sync>` und über einen Klon davon; eine `extern "C"`-Funktion
der Seite hinter einem Zeiger, mit einem Ergebnis mit `#[repr(C)]`; eine Methode, die über `Deref`
und `DerefMut` erreicht wird; eine Default-Methode eines Traits, über `&dyn` aufgerufen; eine
generische Methode mit `where`-Klauseln für zwei Kombinationen von Typen; `#[track_caller]`, direkt
und hinter einem Funktionszeiger aufgerufen; Closures, die per Referenz und per veränderlicher
Referenz erfassen und zweimal laufen; und ein Ergebnis von 192 Bytes, als Wert zurückgegeben. Jeder
Fall hält die Reihenfolge seiner Aufrufe und Destruktoren fest, auch auf dem Weg eines Fehlers und
einer abgefangenen Panic. Die 33 Fälle, die zurückkehren, lieferten denselben Text wie das native
Programm, Destruktoren in derselben Reihenfolge, und der Funktionszeiger auf `#[track_caller]`
nannte die Zeile seiner Definition, wie nativ.

`tests/programs/forms.rs` enthält die neun Seiten dieser Fälle als Module einer Seite, mit 32 der
Eingaben, und `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order`
vergleicht jede mit derselben Funktion, in das Testprogramm kompiliert. Der 33. Fall und der 34.
sind `tests/programs/boundary.rs`: eine `extern "C"`-Funktion, die zurückkehrt, und eine, die eine
Panic auslöst. Eine Panic, die eine Funktion der C-ABI verlassen würde, bricht ein natives Programm
mit `SIGABRT` ab, nach der Meldung „panic in a function that cannot unwind“. Der Interpreter beendet
die Anfrage mit 500, `X-Rusterpret-Error: runtime` und „the program aborted“, die Ausgabe enthält
die Meldung der Panic, und der Server bedient die nächste Anfrage.
`a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program`
vergleicht beide Eingaben mit derselben Datei, als natives Programm gebaut.

### Tests

88 Tests, vier mehr als in 0.1.9:

- `a_panic_inside_the_library_names_the_place_the_native_program_names` kompiliert
  `tests/programs/places.rs` zu einem eigenen Programm und vergleicht dessen Ausgabe und dessen Ende
  mit denen der Seite für 24 Eingaben: 21 Panics in der Bibliothek, jede nicht abgefangen, einmal
  alle zusammen, abgefangen von einem Hook, der `PanicHookInfo::location` ausgibt, und zwei Eingaben
  ohne Panic.
- `a_reused_page_checks_its_own_files_and_no_source_of_the_library`,
  `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order` und
  `a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` sind
  oben beschrieben.

`tests/programs/printing.rs` hat fünf Eingaben mehr, 21 bis 25: Zeilen, die wie die Hinweise
beginnen, auf beiden Strömen, ohne Panic; den genauen Text beider Hinweise, von der Seite ausgegeben;
eine solche Zeile vor einer Panic, deren Meldung wie ein Hinweis beginnt; eine solche Zeile nach einer
abgefangenen Panic; und eine Panic, deren Meldung der Hinweis ist. `Process::told` entfernt den
Hinweis nicht mehr aus beiden Ausgaben. `Process::heard` entfernt ihn nur aus der nativen Ausgabe, den
ersten nach dem Bericht einer Panic, wo der Hook ihn schreibt. Ohne die Korrektur scheitert der Test
bei Eingabe 21 mit einem leeren `printed`.

`remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
nimmt seine Erwartung aus seiner eigenen Prüfung des Systems statt aus dem Vorhandensein von
`/proc/self/fd`, wie oben beschrieben.

Zwei Tests, `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` und
`the_process_number_is_the_server_and_no_output_is_a_terminal`, legten ihre Dateien seit 0.1.4 in
einem Ordner mit demselben Namen ab, `process`, und wenn einer von ihnen endete, entfernte er den
Ordner des anderen. Ein Lauf von 0.1.10 scheiterte daran. Der zweite nutzt jetzt `process-number`,
und ein Test, der den Namen eines Ordners nimmt, den ein anderer laufender Test hält, endet sofort
mit einer Meldung, die das sagt.

`tests/review/pages/d08-library-for-miri.rs` ist eine neue Seite des Reviews. Drei ihrer Eingaben
weichen unter Linux von nativem Rust ab und zwei auf einem Mac, und der vertiefte Lauf prüft die
Zahl. Der normale Test führt jede siebzehnte Seite aus, und die neue Seite ändert, welche Seiten das
sind. Eine davon ist jetzt `pages/m25-hash-order.rs`, deren eine abweichende Eingabe nur auf x86_64
gilt, wie unter „Fehler in 0.1.10 und was sie gelehrt haben“ beschrieben. Der Test nimmt die
erwartete Zahl einer Seite des Reviews jetzt aus drei Listen: der Zahl der Abweichungen auf jedem
System (`Review::DIFFERENT`) und den Eingaben, die abweichen, wo das native Programm eine `HashMap`
in Gruppen von 16 absucht (`Review::WIDER_GROUPS`, auf x86_64: eine von `m25-hash-order.rs`, alle
von `l17-allocator-accounting.rs` und `found2/02-hash-table-layout.rs`, acht der neuen
`found2/09-hash-capacity.rs`) oder `sse3` zur Laufzeit erkennt (`Review::DETECTED`, eine Eingabe
von `d08`, wo die Seite und das native Programm beide auf x86_64 laufen und der Prozessor `sse3`
hat). Für die Eingaben dieser beiden Listen verlangt der Test, dass genau diese abweichen, jede mit
200 beantwortet, damit ein Fehler anderer Art nicht an die Stelle des erwarteten Unterschieds treten
kann. Ein leeres `RUSTERPRET_TARGET` steht für den Host, wie beim Server.
`found2/09-hash-capacity.rs` fragt `HashSet::<u8>::with_capacity` und
`HashMap::<u64, u64>::with_capacity` nach ihrer Kapazität: Natives Rust auf x86_64 gibt der Menge
eine Kapazität von 14 für 1 bis 7 Elemente, der Interpreter 7, und die Map stimmt überein.
`pages/d07-process-identity.rs` rief `is_x86_feature_detected!` ohne ein `cfg` auf und
ließ sich für Apple Silicon nicht kompilieren, was ein Lauf jeder Seite des Reviews auf einem Mac
zeigte; sie fragt jetzt hinter `cfg(target_arch = "x86_64")` und antwortet auf x86_64 wie bisher.
Jede Seite des Reviews lässt sich jetzt für `aarch64-apple-darwin` kompilieren.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` gemessen, je drei Läufe, außer der
Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf pro Version, am
2026-12-03 zwischen 20:33 und 21:05, nach demselben Start der Maschine wie die Zahlen von 0.1.1 bis
0.1.9, auf dem Commit `58ec278`. Der Benchmark, die ersten Starts und die Phasen `pause` und `pages`
liefen abwechselnd gegen `rusterpret` 0.1.9, wie von crates.io installiert. Für die vier Wege der
Schnittstelle und für eine frische Installation sind die Zahlen von 0.1.9 die aus seinem eigenen
Abschnitt, früher am selben Tag gemessen. Die Messung `endurance` und die Phasen `written` und
`long` liefen nicht. Andere Prozesse verbrauchten während jedes Laufs, der sie zählt, 0.04 bis 0.08
Prozessoren. Die Zahlen stehen mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine frische Installation unter Linux** braucht 42 bis 43 Sekunden einmalige Einrichtung,
  gegenüber 42 bis 45 bei 0.1.9. Danach dauert die erste Anfrage nach einem Start des Servers 29.6
  bis 30.3 ms bei `examples/calculator.rs` und 47.8 bis 49.1 ms bei Seite und Modul von
  `examples/vorgaenge`, eine unveränderte Anfrage 0.28 ms und 0.38 bis 0.50 ms und die erste Anfrage
  nach einer Änderung 6.4 bis 6.5 ms und 22.4 bis 22.9 ms, gezählt ab dem Ende des Speicherns, mit
  einem Client in Python.
- **Seiten antworten so schnell wie in 0.1.9, innerhalb des Unterschieds zwischen zwei Builds.** Die
  Anfragen des Benchmarks, der Start, die erste Anfrage nach einer Änderung, das Schrittlimit und das
  Speichern eines Vorgangs dauern so lange wie in 0.1.9. `fib(27)` dauerte 33.78 bis 34.28 ms
  gegenüber 33.31 bis 33.48 ms, und `shapes.rs`, `math.rs` und `integers.rs` lagen bei denselben
  Schritten etwas höher. Nebeneinander lief `fib(27)` mit dem Commit, der jede Änderung von 0.1.10
  an der Schleife des Interpreters enthält, so schnell wie mit dem Code von 0.1.9, und mit dem Commit
  davor und dem Code der Veröffentlichung, auf dieselbe Weise gebaut, in jeder Runde 0.2 bis 3.6
  Prozent langsamer: Der Unterschied folgt dem Build und nicht dem Code.
- **Der Kandidat `38ea394` war langsamer, und die Ursache ist korrigiert,** wie unter „Eine
  vorbereitete Seite, die bei jeder Anfrage die Bibliothek las“ beschrieben.
- **Die vier Wege der Schnittstelle** dauern bei einer unveränderten Seite so lange wie im Abschnitt
  von 0.1.9, außer der HTTP-API bei der kleinen Seite, und nach einer Änderung in vier der acht
  Zeilen bis zu 0.6 ms länger; der Benchmark, der beide Versionen abwechselnd ausführt, findet nach
  einer Änderung keinen Unterschied.
- **Das Programm ist 1.4 Prozent größer:** 1,442,416 Bytes gegenüber 1,422,912 Bytes von 0.1.9, wie
  installiert. Der erste Start mit leerem Cache-Ordner dauert 14.51 bis 14.76 s, bis die Adresse
  ausgegeben wird, gegenüber 14.13 bis 14.83 s.

### Überprüfung von 0.1.10

- 88 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 87 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron.
- Jeder neue Fall wurde gegen den Code ausgeführt, den er korrigiert: Ohne die Korrektur der Stelle
  einer Panic weichen 20 der 21 Stellen von `places.rs` ab; ohne die Korrektur der Ausgabe scheitert
  der Test von `printing.rs` bei Eingabe 21 mit einem leeren `printed`; werden die Quellen der
  Bibliothek wieder unter die Dateien einer Seite aufgenommen, sieht der Wächter
  `core/src/sync/atomic.rs`. Der Test eines Ordners, der getauscht wird, nachdem er geöffnet wurde,
  lief unter Linux mit `/proc/self/fd` und, in einem Build, der nach Pfaden suchte, die es nicht
  gibt, mit dem Auflisten über den Pfad. Mit allen 171 Seiten des Reviews unter Linux und allen 172
  auf einem Mac prüfte der Test des Reviews die Eingaben, die nur auf einem Prozessor abweichen.
- Unabhängige Prüfungen durch den Agenten „Rusterpret Debugger“, auf der Linux-Maschine über echtes
  HTTP mit einem eigenen Build und einem leeren Cache-Ordner für jeden Server, und auf dem MacBook mit
  Apple M5 Max und macOS 27.0.1:
  - `8312749` auf dem Mac: 84 Tests bestanden und einer schlug fehl, die Seite `m25-hash-order.rs`
    des Reviews, deren erwartete Abweichung nur auf x86_64 gilt. Der Test eines späten Tauschs gab
    `bound false` und 501 für beide Ziele aus, die Ziele behielten jeden Eintrag, jeden Namen, jede
    Größe und jede Zeit, und der Link blieb: `/dev/fd/<n>` eines Ordners antwortet unter macOS mit
    `NotADirectory`. Ein Lauf jeder Seite des Reviews fand drei weitere Seiten, deren Erwartung nur
    auf x86_64 gilt, und `d07`, die sich für Apple Silicon nicht kompilieren ließ.
  - Ein Programm des Agenten auf dem Mac: `/.vol/<device>/<inode>` listet den Ordner auf, der
    geöffnet wurde, nach einem Tausch und nach einem Verschieben in einen anderen übergeordneten
    Ordner, mit seinem Gerät und seinem Inode.
  - `8445d13` auf dem Mac: `bound true` und `Err(NotADirectory)` für beide Ziele, wie nativ, die
    Ziele unverändert, der Link geblieben und der weggeschobene Ordner leer.
  - `662a14a`: auf dem Mac alle 171 Seiten des Reviews mit je 19 Eingaben, 2,993 gleich nativem Rust
    und 256 wie erwartet abweichend; unter Linux die Stellen von sechs Panics in der Bibliothek und
    vier Panics der Seite, jede mit dem Standard-Hook und mit einem Hook der Seite, in 20 Vergleichen
    Byte für Byte gleich nativem Rust, die Fälle 22 bis 31 von `files.rs`, ein `DirEntry`, nachdem
    sein Ordner umbenannt wurde, das Beispiel zum Speichern mit einem Neustart und einer gehaltenen
    Sperre und die 25 Pfade aus dem Ordner hinaus.
  - `fa1d51d` unter Linux: 34 weitere Formen von Aufrufen, nativ und interpretiert verglichen (siehe
    „Weitere Formen von Aufrufen“), und ein stiller Fehler dieses Kandidaten: Eine Seite, deren
    Ordner innerhalb der Quellen der Toolchain lag, antwortete weiter mit ihrem alten Modul (siehe
    „Eine vorbereitete Seite, die bei jeder Anfrage die Bibliothek las“).
  - `9a3a1d5` unter Linux: dieselbe Seite, innerhalb der Quellen der Toolchain und daneben
    ausgeliefert, antwortete `22`, Version 2, `fresh`, nachdem ihr Modul geändert wurde.
  - `664db9f`: auf dem Mac bestanden 87 Tests, und der Test der Dokumente schlug fehl, weil die
    Übersetzungen nicht fertig waren; alle 172 Seiten des Reviews stimmten überein, wo sie sollten,
    darunter `found2/09-hash-capacity.rs` mit allen 19 Eingaben; das native Programm von
    `boundary.rs` endete mit dem Signal 6 und die Seite mit 500 und danach 200. Unter Linux öffnete
    eine wiederverwendete Seite nur ihre eigene Datei, `numbers.rs` brauchte im Median 0.636 ms
    gegenüber 0.639 ms bei 0.1.9 in 50 Paaren, die Zeilen einer Seite, die wie ein Hinweis lauten,
    kamen Byte für Byte durch, und neun Antworten von `forms.rs` glichen dem nativen Programm.
  - `58ec278`, der Code der Veröffentlichung, auf dem Mac: 87 Tests bestanden, und der Test der
    Dokumente schlug an den Platzhaltern fehl, die die englischen Dokumente damals noch enthielten;
    der Test der Stellen einer Panic bestand.
- `uv run --no-project testctl.py full` lief auf einer isolierten Kopie von Commit `cc331ff` durch,
  dessen Code der veröffentlichte Code ist, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt:
  Formatierung und Lint des Programms und des Fuzz-Pakets, die 88 Tests, dieselben Tests mit der
  Standardbibliothek von macOS, unter Linux interpretiert (87 bestanden, einer mit seinem Grund
  ausgelassen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33 Prüfungen über jeden
  Transport), der vertiefte Zufallslauf mit dem neuen Seed 1796330163 und 20,000 Runden, der jede
  Seite des Reviews ausführt, drei Minuten Fuzzing für jedes der vier Ziele (in diesem Budget
  nichts gefunden) und `cargo package`. Aus einem früheren Lauf übernommen: nichts. Übersprungen:
  Miri und Loom, weil das Skript in `src/` kein `unsafe`, keine Atomics und kein `UnsafeCell`
  gefunden hat. Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet, und der Lauf sagt das.
  Ein erster Lauf von `quick` auf `92770e6` war bei einem Load Average von 12 zweimal gescheitert:
  einmal, weil zwei Tests den Namen ihres Ordners teilten (siehe „Tests“), einmal am Gate einer
  Analyse, die nicht innerhalb von 60 Sekunden ankam; diese Stelle bestand dreimal allein und in
  jedem späteren Lauf.
- Die Messungen liefen mit `measure.py` auf `58ec278`, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen
  Code ausgeführt und lieferte das Ergebnis, das die Tabelle nennt, auch das über die HTTP-API
  geschickte Formular. Eine Zeile wurde nicht wiederholt: das Öffnen einer Seite im Browser, weil
  der Browser dieser Maschine keine lokalen Adressen öffnen darf.

### Veröffentlichung von 0.1.10

Veröffentlicht am 2026-12-03: der Commit `f6ded2a` mit dem Tag `v0.1.10` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.10 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.10 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 13.4 Sekunden, der Build 9.8 Sekunden. Der erste Start des installierten Befehls dauerte 16.4 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/` aus einem frischen Klon: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,442,272 Bytes, 144 weniger als der Build im Checkout. Dem wurde nicht nachgegangen.
- Die Korrekturen mit dem installierten Befehl: Eine Seite, deren atomares `load` die Speicherordnung `Release` erhält, antwortete mit 500 und nannte `core/src/sync/atomic.rs:4322:24`, die Stelle, die natives Rust nennt, und dieselbe Seite mit `Relaxed` antwortete `1`; eine Seite, die `note: in Miri, you may have to set MEIN TEXT` ausgab und 7 zurückgab, antwortete `7`, und die Zeile stand im Log.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.9 enthielt, ersetzte es in 8.8 Sekunden durch 0.1.10. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab nach 15.4 Sekunden seine Adresse aus, und er lieferte für `hello.rs` `42`. Der Ordner von 0.1.9 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.10. 39.0 Sekunden insgesamt, 8.6 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 15.8 Sekunden dauerte, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `f6ded2a` mit dem Tag `v0.1.10`, bestand `cargo test` mit 88 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert.

### In 0.1.10 noch nicht unterstützt

Alles, was für 0.1.9 aufgeführt ist, gilt weiterhin, außer „Die endgültigen Tests von 0.1.9 sind
nicht auf einem Mac gelaufen“, was die Prüfung von 0.1.9 oben beantwortet, und „Unter macOS
beantwortet `remove_dir_all` einen Ordner, der getauscht wird, nachdem er geöffnet wurde, mit 501“,
was das Auflisten über `/.vol` auf dem APFS-Volume des MacBook beantwortet. Dazu kommt:

- **Zur Laufzeit erkannte Merkmale des Prozessors.** `is_x86_feature_detected!` und
  `is_aarch64_feature_detected!` melden ein Merkmal nur dort, wo das Ziel es beim Kompilieren
  einschaltet: auf x86_64 `sse2`, aber nicht `sse3`, auf Apple Silicon die Merkmale des M1, aber
  nicht die, die spätere Chips hinzufügen, etwa `i8mm`. Jedes andere Merkmal wird als fehlend
  gemeldet, auch wo der Prozessor es hat, deshalb nimmt eine Seite den Weg ihres Codes, der kein
  solches Merkmal braucht. Die für Miri vorbereitete Bibliothek erkennt zur Laufzeit nichts, und der
  Interpreter hat die Vektoroperationen nur weniger dieser Merkmale.
- **`mem::uninitialized` liefert die Bytes, die der Speicher vorher enthielt,** wo ein natives
  Programm ihn mit `0x01` füllt. Die Funktion ist als veraltet markiert, und für eine Ganzzahl, eine
  Gleitkommazahl, ein `bool` oder ein Array davon ist sie laut ihrer Dokumentation undefiniertes
  Verhalten.
- **`std::alloc::handle_alloc_error` beendet die Anfrage mit 501** bei
  `__rust_alloc_error_handler`, wo ein natives Programm ausgibt, dass die Allokation von so vielen
  Bytes gescheitert ist, und abbricht.
- **Eine `HashMap` und ein `HashSet` haben die Gruppen einer Tabelle ohne Vektorinstruktionen** auf
  x86_64: Ein `HashSet<u8>`, mit einer Kapazität von 1 bis 7 angelegt, hat eine Kapazität von 7, wo
  ein natives Programm 14 hat, eine Tabelle verlangt von ihrem Allokator 8 Bytes weniger, und eine
  Tabelle mit einem festen Hasher wird in anderer Reihenfolge durchlaufen. Rust legt nichts davon
  fest, und auf Apple Silicon stimmen sie überein.
- **`std::thread::available_parallelism` beendet die Anfrage mit 501** bei `sched_getaffinity`.
  Frühere Dokumente sagten, dass es Dateien des Systems liest: Die für Miri vorbereitete Bibliothek
  liest das Kontingent einer cgroup nicht, und beantwortete der Interpreter `sched_getaffinity`,
  sähe eine Seite in einem Container mit einem solchen Kontingent mehr Prozessoren als ein natives
  Programm.

### Fehler in 0.1.10 und was sie gelehrt haben

- **Ein Flag der Vorbereitung, nur dort gelesen, wohin ein Fehler führte.** Die Bibliothek wird
  seit 0.0.3 mit `--cfg miri` vorbereitet, und ihre Zweige wurden erst in 0.1.9 gelesen, nach einem
  stillen Fehler in `remove_dir_all`. Die Stellen einer Panic in einer atomaren Operation waren seit
  damals falsch, und kein Test fragte nach einer, weil die Vergleiche Panics der Seite und von
  Funktionen prüfen, die `#[track_caller]` nativ haben. Regel: Zu einem Flag, das ändert, wie die
  Bibliothek kompiliert wird, gehört eine Liste jedes Zweigs, den es wählt, für beide Systeme
  gelesen, und ein Fall für jeden Unterschied, den eine Seite sehen kann.
- **Eine Prüfung, die nichts herausnahm.** Die ersten Läufe, die `miri_spin_loop`,
  `miri_promise_symbolic_alignment`, `miri_backtrace_size` und den Beginn eines Unwindings aus der
  Tabelle nahmen, zeigten keine Änderung. Das Programm behält die Übersetzung der Funktionen, die
  jede Seite braucht, in einer Datei im Cache-Ordner, die nach dem Programm benannt ist, und diese
  Datei war vorher vom selben Build ohne die Änderung geschrieben worden. Mit einem leeren
  Cache-Ordner für jeden Lauf zeigten alle vier ihre Wirkung. Regel: Ein Build, der einen Aufruf
  herausnimmt, läuft mit einem eigenen Cache-Ordner, und ein Lauf, der keine Wirkung zeigt, wird so
  wiederholt, bevor er zählt.
- **Erwartungen von x86_64 im Review.** Seit 0.1.3 sagte `Review::DIFFERENT`, dass eine Eingabe
  von `pages/m25-hash-order.rs` von nativem Rust abweicht. Das gilt dort, wo natives Rust eine
  `HashMap` mit SSE2 in Gruppen von 16 Plätzen absucht; auf Apple Silicon sucht es mit NEON Gruppen
  von 8 ab, die Breite der generischen Gruppe, die die für Miri vorbereitete Bibliothek überall
  nimmt. Der normale Test führt jede siebzehnte Seite aus, die neue Seite `d08` schob die Seite in
  diese Stichprobe, und der erste Lauf auf einem Mac scheiterte, weil die Seite dort mit nativem Rust
  übereinstimmte. Der vertiefte Lauf des Reviews auf demselben Mac, der erste dort, fand zwei weitere
  Seiten, die nur auf x86_64 abweichen, `l17-allocator-accounting.rs` und
  `found2/02-hash-table-layout.rs`, fand, dass die neue Seite `d08` dort bei dem Merkmal
  übereinstimmt, nach dem sie fragt, und fand `d07-process-identity.rs`, die sich für Apple Silicon
  nicht kompilieren ließ. Regel: Eine
  Erwartung, die vom Prozessor abhängt, sagt das im Test, und auf eine neue Seite des Reviews folgt
  ein vertiefter Lauf des Reviews auf jedem geprüften System.
- **Ein Filter nach dem Anfang einer Zeile.** Um zwei Hinweise der Bibliothek aus dem Log zu lassen,
  schnitt der Server jede Zeile der Ausgabe ab, die wie einer davon begann, und die Vergleiche der
  Tests entfernten den Hinweis aus beiden Ausgaben, wo immer er stand, sodass kein Test eine
  abgeschnittene Zeile der Seite sehen konnte. Das Lesen der Zweige für Miri in dieser Version hielt
  den Hinweis für unsichtbar für eine Seite, weil der Filter bei der Panic wirkte, mit der er
  ausprobiert wurde. Regel: Was der Server aus der Ausgabe einer Seite weglässt, wird dort
  ausgewählt, wo es geschrieben wird, nach dem, der es schreibt, und ein Vergleich entfernt einen
  bekannten Unterschied nur aus der Ausgabe, die ihn hat.
- **Eine Datei, gelesen für eine Entscheidung der Übersetzung, wurde zu einer Datei der Seite.** Die
  Prüfung von `cfg_attr(miri, track_caller)` las den Quelltext der Bibliothek über den Dateilader
  der Seite, der vermerkt, was er liest, und jede Anfrage einer vorbereiteten Seite bildete danach
  den Hash von 1 MB Quelltext der Bibliothek. Die Tests bestanden, weil sie prüfen, was eine Seite
  antwortet, und nicht, was sie kostet; die Messung gegen die vorige Version fand es. Die erste
  Korrektur wählte die Dateien, die wegzulassen waren, danach aus, wo sie liegen, und eine Seite,
  die zwischen ihnen lag, verlor die Prüfung ihres eigenen Moduls. Regel: Was die Analyse für sich
  selbst liest, geht nicht über den Dateilader der Seite, eine Datei wird nach ihrer Herkunft aus
  der Liste einer Seite weggelassen und nie nach ihrem Ort, ein Test sieht, was eine
  wiederverwendete Seite prüft, und die Messung gegen die vorige Version läuft, bevor ein Kandidat
  endgültig genannt wird.
- **Ein Test, der schwieg, wenn er bestand.** Der Test eines Ordners, der getauscht wird, nachdem
  er geöffnet wurde, gab seine Ereignisse und den Zustand nur aus, wenn er scheiterte. Er bestand
  auf dem Mac, und so zeigte der Lauf weder den Status der Antwort noch die Reihenfolge des
  Entfernens, und ein eigener Beobachter des Agenten musste die Ordner lesen. Regel: Ein Test eines
  Wegs, der sich zwischen den Systemen unterscheidet, gibt in jedem Lauf seine Ereignisse, seinen
  Zustand und seine Antwort aus.

## 0.1.9 (2026-12-03)

0.1.9 beantwortet die übrigen Aufrufe für Dateien, die gewöhnlicher Anwendungscode macht: Eine Seite
kann einen Ordner auflisten, eine Datei kopieren, nach ihrem Arbeitsordner und nach der kanonischen
Form eines Pfads fragen, Rechte setzen und symbolische und harte Links anlegen und lesen. Jeder
dieser Aufrufe hält die Grenzen von 0.1.6 ein: Ein Pfad oder ein Link, der aus dem ausgelieferten
Ordner hinausführt, beendet die Anfrage mit 501, und solange die Schnittstelle für Programme
eingeschaltet ist, erreicht eine Seite nur, was die Schnittstelle erreicht. Das Warten auf eine
Dateisperre hat jetzt ein eigenes Limit, und eine Sperre, die eine Seite über ein zweites `File`
selbst hält, wird sofort gemeldet, statt ewig zu warten. Dieser Abschnitt hält außerdem fest, dass
der Agent „Rusterpret Debugger“ 0.1.8 auf einem MacBook mit Apple M5 Max geprüft hat: den
Kandidaten und die veröffentlichte Version, wobei jeder Test bestand. Derselbe Agent fand im ersten
Kandidaten von 0.1.9 einen stillen Fehler, einen Ordner, der nach seinem Umbenennen über einen
Deskriptor gelesen wurde, und die Korrektur ist Teil dieser Version. Die Operationen der
Schnittstelle für Programme sind unverändert. 0.1.9 wurde unter Linux entwickelt und getestet
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Auflisten, Kopieren, Links und der Arbeitsordner

0.1.8 beantwortete die Aufrufe der C-Bibliothek, die `std::fs` zum Lesen, Schreiben, Sperren,
Umbenennen und Entfernen macht. Eine Seite, die einen Ordner auflistete oder eine Datei kopierte,
endete bei ihrem ersten Aufruf des Systems mit 501. Der Interpreter beantwortet jetzt auch diese
Aufrufe, mit denselben Operationen der Standardbibliothek des Servers selbst, ein Fehler hat also den
Code und den Text, den das System liefert:

| Was die Seite aufruft | Linux | macOS |
| --- | --- | --- |
| `fs::read_dir`, `DirEntry` | `opendir`, `readdir64`, `dirfd`, `closedir`, `statx` relativ zum Ordner | `opendir`, `readdir`, `dirfd`, `closedir`, `fstatat` relativ zum Ordner |
| `fs::copy` | `fchmod`, `copy_file_range` und `sendfile64`, wo Ersteres nichts kopiert | `fclonefileat` und, wo das Ziel existiert, `fchmod`, `fcopyfile` und die drei Funktionen von `copyfile_state` |
| `fs::canonicalize` | `realpath` | `realpath$DARWIN_EXTSN` |
| `std::env::current_dir`, `std::path::absolute` | `getcwd` | `getcwd` |
| `fs::set_permissions`, `File::set_permissions` | `chmod`, `fchmod` | `chmod`, `fchmod` |
| `fs::read_link`, `symlink`, `fs::hard_link` | `readlink`, `symlink`, `linkat` | `readlink`, `symlink`, `linkat` |

Die Namen der Intel-Macs, `opendir$INODE64`, `readdir$INODE64` und `fstatat$INODE64`, stehen
ebenfalls in der Tabelle. Die Zeilen für macOS wurden mit der Standardbibliothek von macOS geprüft,
unter Linux interpretiert, nicht auf einem Mac. Wird `fstatat`, `fclonefileat` oder `fcopyfile` aus
der Tabelle genommen, endet derselbe Test bei dem Fall, der den Aufruf braucht, mit 501, diese
Aufrufe werden dort also erreicht. Unter Linux gilt dasselbe für `readdir64`, `copy_file_range` und
`sendfile64`.

Wie jeder davon beantwortet wird:

- **Ein Ordner** wird mit einem eigenen Deskriptor in der Tabelle der Anfrage geöffnet, wie es die
  C-Bibliothek tut, `dirfd` liefert also eine Nummer, und ein offener Ordner wird auf die 1,021
  offenen Dateien angerechnet. `readdir64` liefert die Einträge einzeln, zuerst `.` und `..`, die
  anderen in der Reihenfolge, in der das System sie auflistet, in einem `struct dirent`, das so
  angeordnet ist, wie das Ziel es anordnet: 280 Bytes mit dem Namen bei Byte 19 unter Linux, 1,048
  Bytes mit dem Namen bei Byte 21 und seiner Länge bei Byte 18 unter macOS. Die Art eines Eintrags
  ist die, die das System liefert, `DirEntry::file_type` braucht also keinen weiteren Aufruf.
  `DirEntry::metadata` fragt `statx` oder `fstatat` mit dem Deskriptor des Ordners und dem Namen.
  0.1.8 lehnte einen Pfad relativ zu einem offenen Ordner ab, und beide Aufrufe nehmen jetzt einen
  an. Wie sie an den offenen Ordner gebunden sind, beschreibt „Ein Ordner, der sich ändert, während
  er offen ist“.
- **Eine Kopie** geht unter Linux den Weg der Bibliothek: Sie öffnet beide Dateien, setzt die Rechte
  der Kopie mit `fchmod` und kopiert mit `copy_file_range`, das sie über ein schwaches Symbol
  findet, und mit `sendfile64`, wo `copy_file_range` nichts kopiert hat. Der Interpreter kopiert
  höchstens 1 MiB pro Aufruf, von der Position der einen Datei an die Position der anderen, und rückt
  beide weiter, wie es das System tut. Wie der Kernel beantwortet er eine Kopie innerhalb einer Datei,
  deren Bereiche sich überlappen, mit `EINVAL` und ein Ziel, das zum Anhängen geöffnet ist, mit
  `EBADF`. Unter macOS klont die Bibliothek die Datei zuerst mit `fclonefileat`. Der Interpreter
  beantwortet das mit einer neuen Datei, die den Inhalt, die Rechte ohne die Bits setuid und setgid
  und die Zeiten der Quelle hat, was `clonefile` verspricht, abgesehen davon, dass die Blöcke auf der
  Platte geteilt werden. Wo das Ziel existiert, ruft die Bibliothek `fcopyfile` auf, und der
  Interpreter tut, was `copyfile.c` von Apple tut: Er kopiert ab der aktuellen Position jeder Datei,
  kürzt das Ziel auf die kopierte Länge und setzt mit `COPYFILE_STAT` die Rechte und Zeiten der
  Quelle. Erweiterte Attribute und Zugriffssteuerungslisten werden nicht kopiert. Die
  Standardbibliothek hat keinen Aufruf, um sie zu lesen.
- **Ein kanonischer Pfad** kommt aus dem eigenen `fs::canonicalize` des Servers. Die C-Bibliothek
  gibt ihn in Speicher aus `malloc` zurück, wenn der Aufrufer keinen Puffer übergibt, und die
  Standardbibliothek gibt ihn mit `free` frei, deshalb nimmt der Interpreter diesen Speicher aus dem
  C-Allokator der Anfrage.
- **Der Arbeitsordner** einer Seite ist der ausgelieferte Ordner, oder der Ordner der Datei, wenn der
  Server eine einzelne Datei ausliefert, und dort begann ein relativer Pfad einer Seite schon bisher.
  `getcwd` liefert seinen kanonischen Pfad und beantwortet einen zu kleinen Puffer mit `ERANGE`,
  worauf die Bibliothek es mit einem größeren erneut versucht. Ein Test liefert einen Ordner aus,
  dessen Pfad länger ist als die 512 Bytes, mit denen die Bibliothek es zuerst versucht.
- **Links:** `readlink` liefert den Text eines Links, `symlink` legt einen an, und `linkat` legt
  einen harten Link an.
- **`fs::remove_dir_all`** funktioniert ebenfalls und braucht keinen eigenen Aufruf. Die
  Standardbibliothek wird mit `--cfg miri` für die Interpretation vorbereitet, und für Miri nimmt
  sie den portablen Weg, der die Ordner auflistet und jeden Eintrag über seinen Pfad entfernt. Ein
  natives Programm unter Linux nimmt einen anderen Weg, mit `openat`, `fdopendir` und `unlinkat`
  relativ zu den offenen Ordnern. Ändern sich die Ordner während des Aufrufs nicht, liefern beide
  dasselbe Ergebnis, und ein Test vergleicht beide an einem Baum mit Links, die aus ihm hinausführen.
  Wie der Interpreter das Ergebnis gleich hält, während sich Ordner ändern, beschreibt der nächste
  Abschnitt.

`tests/programs/files.rs` hat zehn Fälle mehr, 32 insgesamt, und jeder läuft zweimal nativ und
interpretiert: Ordner mit Dateien, Links und einem Link auf eine fehlende Datei, gelesen mit jedem
Teil von `DirEntry`; ein Ordner mit 120 Dateien, ganz gelesen und nach zwei Einträgen abgebrochen,
ein leerer Ordner, ein fehlender Ordner, eine Datei und ein leerer Pfad; Kopien von 5,000 Bytes,
auf eine längere Datei, einer leeren Datei, von 1,300,000 Bytes in mehreren Aufrufen, aus einer
fehlenden Datei, auf einen Ordner, aus einem Ordner und einer Datei auf sich selbst, was sie leert,
wie nativ; kanonische Pfade über `.`, `..` und einen Link, einer fehlenden Datei und über eine Datei;
Rechte einer Datei, über eine offene Datei und eines Ordners; Links, ein Link auf einen Ordner, ein
verwaister Link, dessen Ziel ein Schreiben anlegt, harte Links und Links, die schon existieren;
`fs::remove_dir_all`; ein Eintrag, über `DirEntry` gelesen, nachdem sein Ordner umbenannt wurde,
und nachdem ein anderer Ordner den alten Namen übernommen hat; `read_dir` auf einen Link auf eine
Datei, auf einen verwaisten Link und auf einen Link auf seinen eigenen Ordner; und
`fs::remove_dir_all`, während die Seite Auflistungen des Ordners darüber, des ausgelieferten
Ordners, des Ziels und aller drei zugleich offen hält, nachdem sie den Ordner darüber umbenannt und
einen neuen mit dem alten Namen angelegt hat. Jeder Fall vergleicht das Ergebnis, die Art eines
Fehlers, seinen Code und seinen Text. Natives Rust verspricht keine Reihenfolge der Einträge eines
Ordners, deshalb vergleicht der Fall, der einen Ordner auflistet, die Namen sortiert und sagt das in
seinem Ergebnis.

### Ein Ordner, der sich ändert, während er offen ist

Der erste Kandidat von 0.1.9, `8d5a0c0`, lieferte ein falsches Ergebnis ohne einen Fehler. Der Agent
„Rusterpret Debugger“ listete einen Ordner auf, behielt einen `DirEntry`, benannte den Ordner um und
fragte den Eintrag nach seinen Metadaten. Natives Rust unter Linux antwortet mit der Datei, die es
aufgelistet hat, 4 Bytes, weil die Bibliothek `statx` mit dem Deskriptor des offenen Ordners und dem
Namen fragt. Der Interpreter hatte den Pfad behalten, mit dem der Ordner geöffnet worden war, und
fragte diesen Pfad: Er antwortete `NotFound` und, sobald ein anderer Ordner den alten Namen
übernommen hatte, mit den 14 Bytes der Datei darin. Die Tests von 0.1.9 hatten Ordner aufgelistet,
aber keinen, der sich zwischen zwei Aufrufen änderte. Ein Pfad wird geprüft und dann verwendet, und
ein Deskriptor bleibt an das gebunden, was er geöffnet hat. Wo natives Rust einen Deskriptor hält,
muss also auch der Interpreter einen halten.

Zwei Aufrufe der Bibliothek arbeiten relativ zu einem offenen Ordner, und beide sind jetzt an ihn
gebunden:

- **`DirEntry::metadata` und `DirEntry::file_type`.** `statx` und `fstatat` mit einem einzelnen
  Namen fragen den offenen Ordner selbst, über `std::fs::Dir` der festgelegten Toolchain, das
  `statx` oder `fstatat` mit dem Deskriptor aufruft, den der Server hält, ohne `unsafe`. Wo der
  Aufruf einem Link folgt oder der Pfad mehr als einen Teil hat, wird der gespeicherte Pfad nur
  verwendet, solange er noch zum Gerät und zum Inode des offenen Ordners führt, und sonst endet die
  Anfrage mit 501 und nennt den Ordner.
- **`fs::remove_dir_all`.** Nativ öffnet es jeden Ordner relativ zu seinem übergeordneten Ordner,
  ohne einem Link zu folgen, und entfernt relativ zum offenen Ordner, sodass ein Ordner, der während
  der Arbeit gegen einen Link getauscht wird, nur den Link verliert (die Korrektur von
  CVE-2022-21658 in Rust 1.58.1). Die vorbereitete Bibliothek ist mit `--cfg miri` kompiliert und
  nimmt ihren portablen Weg, der über Pfade öffnet und entfernt. Der native Weg lässt sich nicht
  ausführen, weil die vorbereitete Bibliothek ihn nicht enthält, und die Funktion zu übernehmen,
  widerspräche der Regel, dass Bibliothekscode interpretiert und nicht neu geschrieben wird. Deshalb
  bindet der Interpreter den portablen Weg an offene Ordner: Solange
  `std::sys::fs::common::remove_dir_all_recursive` auf dem Stack der Seite liegt, merkt sich jede
  Auflistung diesen Aufruf und ihre Ebene, die Zahl seiner Frames auf dem Stack. Der Ordner, bei dem
  der Aufruf beginnt, die erste Ebene, wird über seinen Pfad geöffnet und am Ende entfernt, wie nativ.
  Ein Ordner einer tieferen Ebene wird relativ zur Auflistung der Ebene darüber im selben Aufruf
  geöffnet, ohne einem Link zu folgen, ein Link oder eine Datei, die an der Stelle des Ordners
  gefunden wird, wird über den offenen übergeordneten Ordner entfernt, und die Auflistung ist leer,
  was die native Funktion an dieser Stelle tut, und jedes `unlink` und `rmdir` eines Eintrags geht
  über den offenen Ordner seiner Ebene im selben Aufruf (`unlinkat`). Eine Auflistung, die die Seite
  schon vorher offen hielt, wird nie genommen, und wo keine Auflistung des Aufrufs passt, endet die
  Anfrage mit 501, statt auf den Pfad zurückzufallen. Ein Ordner wird über seinen Deskriptor
  aufgelistet, unter Linux über `/proc/self/fd/<n>`, und `ReadDir::dir` zeigt anhand von Gerät und
  Inode, dass die Auflistung den offenen Ordner liest. Wo `/proc` fehlt, wie unter macOS, wird der
  Ordner über seinen Pfad aufgelistet, und die Anfrage endet mit 501, wenn dieser Pfad nicht mehr
  zum offenen Ordner führt.

Eine erste Korrektur, `b4a3307`, prüfte stattdessen den Pfad vor jedem Schritt und antwortete mit
501, wo er sich geändert hatte. Die unabhängige Prüfung zeigte, dass die Prüfung eines Pfads und
seine Verwendung zwei Schritte sind, sodass ein Tausch zwischen ihnen nicht erkannt wird, und dass
dieselbe Korrektur `read_dir` auf einen Link auf eine Datei und auf einen verwaisten Link mit 501
beantwortete, wo natives Rust `NotADirectory` und `NotFound` liefert, die eine Seite behandeln kann.
Beides ist korrigiert: Die Schritte von `remove_dir_all` handeln über offene Ordner, und `read_dir`
auf einen solchen Link liefert wieder den Fehler des Systems. Die Bindung des nächsten Kandidaten,
`0be9066`, nahm als übergeordneten Ordner eines Schritts die neueste offene Auflistung der Anfrage,
deren Pfad passte, auch eine Auflistung, die die Seite vor dem Aufruf geöffnet hatte. Bei einer
Seite, die eine Auflistung von `sub` behielt, `sub` in `alt` umbenannte, ein neues `sub/x` anlegte
und es entfernte, wurde stattdessen `alt/x` entfernt, ohne einen Fehler. Die unabhängige Prüfung
fand das im Code, Fall 31 von `files.rs` zeigte es, und jetzt entscheiden die Ebene und der Aufruf
jeder Auflistung.

`RUSTERPRET_GATE`, das für die Tests Analysen anhielt, hält jetzt auch jeden Ordner an, den eine
Seite öffnet, und meldet ihn als `folder <path>`, und während `remove_dir_all` läuft, jedes Entfernen
als `unlink <path>` und `rmdir <path>`. Zwei neue Tests halten `remove_dir_all("baum")` auf einem
Baum an, dessen Ordner `baum/a` eine Datei und zwei Ordner mit je einer Datei enthält, tauschen
`baum/a` gegen einen Link, einmal auf einen anderen Ordner der Website und einmal auf einen Ordner
außerhalb, und vergleichen die Einträge und ihre Zeiten vorher und nachher. Jeder Test prüft zuerst
den Zustand der Ordner und zuletzt seine Antwort und gibt die Ereignisse des Gates und beide
Zustände aus, wenn eine Prüfung scheitert:

- **Getauscht, bevor er geöffnet wird:** Der Aufruf gibt `Ok(())` zurück, der Link wird entfernt,
  und das Ziel des Links und der weggeschobene Ordner behalten jeden Eintrag und jede Zeit.
- **Getauscht, nachdem er geöffnet wurde,** bei seinem ersten Entfernen: Unter Linux gibt der
  Aufruf `Err(NotADirectory)` zurück, der Ordner, der offen war, wird über seinen Deskriptor an
  seinem neuen Ort geleert, das Ziel des Links behält jeden Eintrag und jede Zeit, und der Link
  bleibt, weil der letzte Schritt, `rmdir` von `baum/a` über `baum`, auf den Link trifft. Unter
  macOS wird der nächste Ordner unterhalb von `baum/a` über seinen Pfad aufgelistet, der jetzt durch
  den Link führt, deshalb endet die Anfrage dort mit 501: Das Ziel behält jeden Eintrag und jede
  Zeit, der Ordner, der offen war, hat genau die Einträge verloren, die vorher über seinen
  Deskriptor entfernt wurden, und der Link bleibt. Natives Rust würde über den Deskriptor
  weitermachen. Der Test bestimmt die erwartete Antwort danach, ob `/proc/self/fd` existiert und ob
  nach dem Tausch ein Ordner unterhalb von `baum/a` geöffnet wurde, und prüft den Rest auf beiden
  Systemen gleich.

Beides sind die Ergebnisse, die der Code der nativen Funktion liefert. Einen nativen Lauf mit einem
Tausch im selben Moment gibt es in den Tests nicht, weil sich die native Standardbibliothek nicht
mitten in `remove_dir_all` anhalten lässt. Ohne die Bindung fand der zweite Test das Ziel des Links
leer. Ohne Tausch zeigt das Gate die Ordner `baum`, `baum/a`, `baum/a/tief` und `baum/a/zwei`,
nacheinander über ihre Pfade geöffnet, auf dem portablen Weg.

**Solange die Schnittstelle für Programme eingeschaltet ist, kann eine Seite keinen Link mehr anlegen
oder verschieben.** Jede Grenze einer Seite wird an einem Pfad geprüft, und dann wird der Pfad
verwendet. Eine Seite, die eigene Links anlegt, könnte zwei Anfragen so abpassen, dass ein Ordner
zwischen der Prüfung und der Verwendung gegen einen solchen Link getauscht wird, und ein Programm,
das Seiten über die Schnittstelle schreibt, könnte in diesem Moment außerhalb des Ordners zugreifen.
Deshalb enden mit `--api` oder `rusterpret mcp` `symlink` und das Umbenennen eines Links mit 501. Ein
Link, den der Mensch angelegt hat, bleibt und wird bei jeder Verwendung geprüft. Ohne die
Schnittstelle wird die Grenze bei jeder Verwendung geprüft, nicht an einen offenen Ordner gebunden:
Das schützt vor Versehen, nicht vor einer Seite, die mit ihren eigenen Links einen Wettlauf
veranstaltet.

Die Standardbibliothek wird seit 0.0.3 mit `--cfg miri` vorbereitet, was sie hier auf einen anderen
Weg führte. Die Zweige mit `cfg(miri)` in `std/src/sys/fs` und `std/src/sys/pal` der festgelegten
Standardbibliothek wurden für diese Version gelesen: `sys/fs` hat den von `remove_dir_all`, und
`sys/pal/unix` installiert den Handler für einen Stack-Überlauf nicht, was eine Seite nicht sieht,
weil der Interpreter eine Seite an seinem eigenen Stack-Limit beendet, und markiert `abort_internal`
mit `#[track_caller]`, was keine Meldung zeigt. Die übrigen Zweige der Standardbibliothek und die
von `core` und `alloc` sind offene Arbeit.

Was ein Lauf zeigt und was nur das Lesen: Die Ergebnisse oben, der Fall von `DirEntry` und die
Fehler von `read_dir` auf Links sind Läufe unter Linux, auch mit der Standardbibliothek von macOS,
unter Linux interpretiert. Dass die Schritte von `remove_dir_all` keine Lücke zwischen einer Prüfung
und ihrer Verwendung lassen, folgt aus den Aufrufen, die der Interpreter macht und die den offenen
Ordner nehmen, und wurde nicht mit einem Tausch mitten in einem Aufruf des Hosts angegriffen. Der
Weg ohne `/proc` lief unter Linux in einem Build, der für diese Prüfung gemacht wurde und in dem der
Interpreter und der Test nach `/proc/self/fdX` suchten: Der späte Tausch endete am Ordner
`baum/a/zwei` mit 501, die Ziele behielten jeden Eintrag und jede Zeit, und der verschobene Ordner
hatte die beiden Einträge verloren, die über seinen Deskriptor entfernt worden waren. Auf einem Mac
scheiterte der Test von `c83b156`, der noch die Antwort von Linux erwartete, mit 501 (siehe
„Überprüfung von 0.1.9“).

### Wo die Pfade der neuen Aufrufe enden

Jeder Pfad, den ein neuer Aufruf nimmt, wird wie in 0.1.6 aufgelöst, auch ein Pfad relativ zu einem
offenen Ordner:

- **Ein Pfad, der aus dem ausgelieferten Ordner hinausführt,** mit `..`, als absoluter Pfad oder
  über einen Link, beendet die Anfrage mit 501 und nennt den Pfad. Das gilt für den Ordner, den
  `read_dir` öffnet, für beide Pfade von `fs::copy` und `fs::hard_link`, für `fs::set_permissions`,
  für `fs::canonicalize` und für den Pfad eines neuen Links.
- **Ein Link, der hinausführt,** beendet die Anfrage mit 501, wenn eine Seite ihn liest, mit
  `fs::read_link`, `fs::symlink_metadata` oder `DirEntry::metadata`. Natives Rust würde den Link
  beschreiben, aber sein Text ist ein Pfad außerhalb des Ordners, den die Seite nicht verwenden
  könnte. Eine Seite kann einen Link nur auf eine Stelle innerhalb des Ordners anlegen: Ein Link,
  dessen Ziel hinausführt, wird nicht angelegt, und die Anfrage endet mit 501 und nennt das Ziel. Ein
  Ziel, das sich noch nicht auflösen lässt, etwa eine Datei, die später geschrieben wird, ist
  erlaubt, und die Grenze wird bei jeder Verwendung des Links erneut geprüft. Solange die
  Schnittstelle für Programme eingeschaltet ist, kann eine Seite überhaupt keinen Link anlegen oder
  verschieben, siehe den Abschnitt oben.
- **`read_dir` listet Namen auf.** Es liefert jeden Namen eines Ordners, darunter einen Link, der
  hinausführt, weil der Name im Ordner liegt und natives Rust ihn ebenfalls liefert. Zu lesen, worauf
  der Link führt, endet wie oben mit 501.
- **Solange die Schnittstelle für Programme eingeschaltet ist,** beendet ein Auflisten, das einen
  Namen erreicht, den die Schnittstelle nicht lesen darf, einen Namen, der mit einem Punkt beginnt,
  oder einen Link auf einen solchen Namen, die Anfrage mit 501 und nennt den Eintrag, wie es das
  Lesen dieser Datei täte. Den Eintrag wegzulassen, wäre ein Ergebnis, das natives Rust nicht
  liefert. Liefert der Server eine einzelne Datei aus, lässt sich der Ordner dieser Datei nicht
  auflisten, und `fs::canonicalize` liefert nur den Pfad dieser Datei. `getcwd` antwortet in jedem
  Modus: Der ausgelieferte Ordner ist keine Datei, und die Operation `about` der Schnittstelle nennt
  ihn bereits.

Der Test der Grenzen fragt 17 weitere Pfade an, die mit 501 enden müssen, prüft danach, dass die
Rechte der Datei außerhalb unverändert sind und dass kein Link, kein harter Link und keine Kopie
angelegt wurde, und fragt zehn Pfade innerhalb an, die antworten müssen. Der Test der Schnittstelle
listet einen Ordner mit `.env` darin auf und fragt nach dem kanonischen Pfad von `.env`, beides 501,
listet einen sichtbaren Ordner auf und listet mit einer einzelnen ausgelieferten Datei den Ordner
dieser Datei auf, was ebenfalls 501 ist.

### Das Warten auf eine Dateisperre hat ein Limit

0.1.8 vermerkte in seinem Log, wenn eine Anfrage auf eine Sperre wartete, und wartete dann so lange
wie nötig. Eine Sperre, die ein anderes Programm dauerhaft hielt, hielt dauerhaft einen Thread des
Servers, und eine Seite, die dieselbe Datei über zwei `File`s zweimal sperrte, wartete ewig, so wie
das native Programm hängen bliebe. Zwei Fragen waren zu entscheiden: ob ein Warten gegen die Limits
einer Anfrage zählt und was der Client sieht, wenn ein Warten endet.

- **Ein Warten zählt keine Schritte.** Das Budget einer Seite wird in Schritten, Aufrufen und
  Speicher gezählt, und Warten ist keine Arbeit. Zeit als Schritte zu zählen, würde die Antwort
  einer Seite von der Geschwindigkeit eines anderen Programms abhängig machen.
- **Ein Warten hat stattdessen ein Limit in Zeit:** 30 Sekunden, oder `--lock-limit` von 1 bis
  3600 Sekunden. Der Standardwert ist der Standardwert einer Vorbereitung und liegt unter den 60
  Sekunden, nach denen gängige Werkzeuge aufgeben. Eine Anfrage, die die Sperre vorher bekommt,
  macht weiter wie bisher.
- **Der Client sieht einen benannten Fehler.** Am Limit endet die Anfrage mit 500 und
  `X-Rusterpret-Error: runtime`, wie am Schrittlimit. Die Meldung nennt die Datei und das Limit,
  `the program waited 30 seconds for a lock of the file "…", the longest a request waits for one`,
  gefolgt vom Namen der Option, und das Log sagt
  `… gave up waiting for a file lock after 30 seconds`. Ein natives Programm würde weiter warten.
  Ein Warten ohne Ende ist keine Antwort, die ein Browser zeigen kann, und das Limit beendet es mit
  einer Meldung, die es benennt, statt mit einem Ergebnis.
- **Eine Sperre, die die Seite selbst hält,** über ein anderes `File` derselben Datei, wird sofort
  mit 501 beantwortet:
  `a lock of the file "…", which the program holds through another descriptor, so that it waits forever in a single thread`.
  Eine zweite Sperre eines `Mutex`, den die Seite hält, wird ebenso beantwortet. Der Interpreter
  weiß, welche Deskriptoren sich eine Sperre teilen, deshalb ändert eine Sperre, die über eine mit
  `try_clone` gemachte Kopie erneut genommen wird, die schon gehaltene Sperre, wie nativ.

Die Standardbibliothek hat kein Warten auf eine Sperre mit einem Limit. Ein Thread, der in `flock`
blockiert, lässt sich ohne ein Signal nicht wecken, das das Programm ohne `unsafe` nicht senden kann,
und ein zurückgelassener Thread würde den Deskriptor halten, bis die Sperre frei ist. Deshalb
versucht es der Interpreter erneut, nach 1 ms, dann jedes Mal nach doppelt so langer Zeit, bis zu
16 ms. Eine Anfrage, die wartet, kann eine freigegebene Sperre bis zu 16 ms später bekommen als ein
natives Programm, und ihr Warten erscheint nicht in `/proc/locks`, wo ein nativ Wartender erscheint.
Der Test, der zweimal gleichzeitig speichert, las unter Linux seit 0.1.8 zusätzlich zum Log
`/proc/locks` und liest jetzt nur das Log, wie er es auf einem Mac immer tat.

Ein neuer Test hält eine Sperre mit einem Server, der mit `--lock-limit 1` gestartet wurde: Die
Anfrage endet nach einer Sekunde mit 500 und der Meldung, das Log zeigt beide Zeilen, eine Anfrage,
deren Sperre freigegeben wird, während sie wartet, antwortet 200, eine Seite, die eine Datei zweimal
sperrt, antwortet in weniger als einer Sekunde mit 501, und eine Seite, die eine Datei und dann deren
mit `try_clone` gemachte Kopie sperrt, antwortet 200.

### 0.1.8 auf einem Mac

Der Agent „Rusterpret Debugger“ prüfte 0.1.8 am 2026-12-03 auf einem MacBook des Inhabers, das als
Modell `Mac17,6` ausgab, als Prozessor `Apple M5 Max`, 18 logische Prozessoren, 68,719,476,736 Bytes
(64 GiB) Arbeitsspeicher und macOS 27.0.1 (Build `26A434`) auf `arm64`. Es lief auf seinem Akku, bei
100 Prozent, und der Load Average der letzten Minute lag bei den vier Ablesungen vor und nach den
Schritten zwischen 2.94 und 3.54. Jede Zeit unten ist eine einzelne Beobachtung auf dieser Maschine
und keine Messung, deshalb steht keine davon in [`BENCHMARKS.md`](BENCHMARKS.md).

Zuerst, von 10:31 bis 10:39, der Kandidat `6d79c1b`, dessen Code der Code von 0.1.8 ist:
`git diff 6d79c1b v0.1.8 -- src tests` ist leer, und der Tag fügt die Versionsnummer und zwei Zeilen
von `measure.py` hinzu, die frühere Prüfung des Ports, die unter „Überprüfung von 0.1.8“ beschrieben
ist.

- **Die Tests:** `cargo test` endete mit dem Exit-Code 0: 80 bestanden, keiner fehlgeschlagen, der
  Benchmark und die Messung `endurance` ignoriert, in 110.94 Sekunden. Die beiden Tests, die mit
  0.1.7 auf diesem MacBook fehlschlugen, bestanden.
- **Die Schreibweise einer Adresse:** Im Test der Liste der Seiten antworteten alle 19 Adressen, die
  mit 404 antworten müssen, auch so, darunter `/UP` und `/UP.RS` für die Datei `UP.RS`, `/HELLO`,
  `/sub/PAGE`, `/a/SELF/x.txt` über einen Link und `/2024/PLAIN.txt`. `/Hello`, `/2024/plain.txt`
  und `/a/self/x.txt` antworteten mit 200. Der Name `cafe\u{301}.txt`, mit dem Akzent als eigenem
  Zeichen, so wie der Ordner ihn führt, antwortete als `/cafe%CC%81.txt` mit 200 und als
  `/caf%C3%A9.txt`, mit dem Akzent in einem Zeichen, mit 404. Die Prüfung von 0.1.8 hält also auf
  dem Dateisystem dieses Mac, das Groß- und Kleinschreibung nicht unterscheidet.
- **Zweimal gleichzeitig speichern:** Das Log des Servers zeigte zwei Zeilen
  `/vorgaenge waits for a file lock` vor den beiden Antworten `303` für A-101 und A-103. Beide
  Vorgänge waren nach dem Neustart da, das Formular für A-102 wurde mit 500 beantwortet, solange der
  Ordner schreibgeschützt war, und mit 303, sobald er wieder beschreibbar war. Der Mac hat kein
  `/proc/locks`, der Test sah das Warten also nur im Log.
- **`measure.py` des Kandidaten mit einem belegten Port:** Der Agent hielt den Port mit einem eigenen
  Server. `install --runs 1` endete mit dem Exit-Code 1 und der Meldung, dass der Port belegt ist,
  aber erst nach 325 Sekunden: 300 Sekunden Warten auf eine Last unter 0.9 (die Last war 3.11 zu
  Beginn und 3.58 am Ende des Wartens), dann rustup, die Toolchain und der Build. Das ist erneut der
  Fund der Prüfung von 0.1.8 unter Linux, den der Tag korrigiert.
- **`measure.py` mit einem freien Port:** `install --runs 1 --load 50 --starts 1 --calls 1 --changes 1`
  gab sein Warten aus, wartete 0 Sekunden bei einer Last von 3.27 und endete mit dem Exit-Code 0.
  Alle neun Antworten wurden geprüft und waren 200. `report` endete mit dem Exit-Code 0, und seine
  Tabelle der Wartevorgänge, ein Warten, das die Schwelle erreichte, stimmt mit `waits.tsv` überein.
- **Eine Nebenwirkung:** Vor den Tests führte der Agent `rustup toolchain list` im Checkout aus.
  Danach lag die festgelegte Toolchain in `~/.rustup` des Kontos auf dem Mac, um 10:32 installiert,
  weil rustup die Toolchain installiert, die eine `rust-toolchain.toml` nennt, wenn ein Befehl von
  ihm in diesem Ordner läuft. Die Tests selbst liefen mit einer eigenen Kopie der Toolchain.

Dann, von 10:45 bis 10:51, die veröffentlichte Version, der Tag `v0.1.8` (`29df9ba`, der auf den
Commit `b1f996b` zeigt):

- **Der Installer aus der README,** vom Tag auf GitHub heruntergeladen und Byte für Byte gleich mit
  `install.sh` des Tags, ausgeführt mit `/bin/zsh -f` unter `env -i`, mit einem leeren `HOME`,
  darin `RUSTUP_HOME` und `CARGO_HOME`, `PATH=/usr/bin:/bin:/usr/sbin:/sbin`, `SHELL=/bin/zsh`
  und einem eigenen `TMPDIR`: Er installierte rustup, die Toolchain und `rusterpret` 0.1.8, den Build
  in 9.53 Sekunden, und endete nach 27.74 Sekunden mit dem Exit-Code 0 und
  `Rusterpret 0.1.8 is installed.` rustup sagte, dass `HOME` nicht das Home-Verzeichnis des Nutzers
  ist, und machte weiter, wie unter Linux.
- **Die erste Seite:** `rusterpret serve hello.rs` gab seine Adresse 7.52 Sekunden nach dem Start
  aus, mit der Vorbereitung der Standardbibliothek, und antwortete nach 7.67 Sekunden mit `42`
  und 200. Nachdem `6 * 7` in `6 * 8` geändert worden war, antwortete dieselbe Adresse mit `48` und
  200 aus demselben Prozess, der denselben Port hielt.
- **Die Tests des Tags:** `cargo test` in einem sauberen Klon endete mit dem Exit-Code 0: 80
  bestanden, keiner fehlgeschlagen, zwei ignoriert, in 112.97 Sekunden.
- **Die frühere Prüfung des Ports:** Während ein Server des Agenten den Port hielt, endete
  `measure.py` mit der Phase `install` nach 0.25 Sekunden mit dem Exit-Code 1 und der Meldung, die
  den Port nennt, und in einem zweiten Lauf nach 0.20 Sekunden, beide Male vor dem Warten auf eine
  ruhige Maschine und bevor irgendetwas installiert war. Sein Ergebnisordner enthielt nur `log.txt`
  mit dieser Meldung. Das erste Steuerskript dieses Schritts erwartete außerdem, dass das eigene
  Home-Verzeichnis leer bleibt, was fehlschlug, weil das Python von macOS dort einen Cache schreibt.
  Das war ein Fehler des Steuerskripts, und der zweite Lauf prüfte, was der Schritt verlangt.

Auf einem Mac noch offen: der Benchmark gegen 0.1.7 auf einem ruhigen Mac, den der Inhaber dafür
freigibt, und die eigene Wiederholung der Schritte unter „Checking a Mac by hand“ in
`CONTRIBUTING.md` durch den Inhaber.

### Tests

84 Tests, vier mehr als in 0.1.8:

- `the_working_folder_of_a_page_is_the_served_folder_also_beyond_512_bytes` liefert einen Ordner
  aus, dessen Pfad mehr als 512 Bytes hat, und vergleicht `current_dir` und `path::absolute` mit
  seinem kanonischen Pfad.
- `a_file_lock_ends_a_request_at_its_limit_and_a_lock_the_page_holds_itself_is_reported`,
  `remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` und
  `remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
  sind oben beschrieben.

Fünf Tests prüfen mehr: `files_answer_like_native_rust` mit 32 Fällen statt 22,
`a_page_reaches_files_only_inside_its_folder` mit den neuen Aufrufen an der Grenze und einem
Auflisten, das liefert, was der Test selbst auflistet, statt 501,
`a_page_reaches_no_hidden_file_while_the_interface_is_on` mit Auflistungen, kanonischen Pfaden,
einem Link, den eine Seite nicht anlegen darf, einem Link des Menschen, den sie nicht verschieben,
aber lesen darf, und einer Datei, die sie verschieben darf, `command_line_rejects_bad_invocations`
mit drei falschen Verwendungen von `--lock-limit` und `rust_outside_the_scope_is_reported` mit
`std::env::set_current_dir` statt `fs::read_dir` als dem Aufruf, der nicht unterstützt wird. Einer
prüft weniger: `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` sieht das Warten
nur im Log, ohne `/proc/locks`.

Eine Seite des Reviews von 0.1.3 antwortet für eine weitere Eingabe wie das native Programm:
`pages/d05-runtime-services.rs` fragt `std::env::current_dir().is_ok()`, was 0.1.8 mit 501 und
0.1.9 mit `true` beantwortet, wie nativ. Die Zahl ihrer abweichenden Eingaben in
`Review::DIFFERENT` sank von 9 auf 8, weil 0.1.9 diese Eingabe richtig beantwortet, nicht weil eine
Prüfung gelockert wurde. Der normale Test führt jede siebzehnte Seite des Reviews aus; der
vertiefte Lauf von `testctl.py full` fand die geänderte Zahl.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` gemessen, je drei Läufe, außer der
Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf pro Version, am
2026-12-03 zwischen 12:32 und 13:01, nach demselben Start der Maschine wie die Zahlen von 0.1.1 bis
0.1.8, auf dem Commit `1e71aea`. Der Benchmark, die ersten Starts und die Phasen `pause` und `pages`
liefen abwechselnd gegen `rusterpret` 0.1.8, wie von crates.io installiert. Für die vier Wege der
Schnittstelle und für eine frische Installation sind die Zahlen von 0.1.8 die aus seinem eigenen
Abschnitt, zwei Tage zuvor gemessen. Die Messung `endurance` und die Phasen `written` und `long`
liefen nicht: Die Vorbereitung und die Analyseprozesse haben sich nicht geändert, und `written` und
`long` liefen auch für 0.1.8 nicht. Andere Prozesse verbrauchten während jedes Laufs, der sie
zählt, 0.03 bis 0.17 Prozessoren. Die Zahlen stehen mit ihrer Methode in
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine frische Installation unter Linux** braucht 42 bis 45 Sekunden einmalige Einrichtung,
  gegenüber 39 bis 43 bei 0.1.8, was vom Netz abhängt. Danach dauert die erste Anfrage nach einem
  Start des Servers 30.0 bis 30.4 ms bei `examples/calculator.rs` und 47.3 bis 48.4 ms bei Seite und
  Modul von `examples/vorgaenge`, eine unveränderte Anfrage 0.28 bis 0.29 ms und 0.50 bis 0.51 ms
  und die erste Anfrage nach einer Änderung 6.2 bis 6.4 ms und 22.2 bis 22.4 ms, gezählt ab dem Ende
  des Speicherns, mit einem Client in Python.
- **Seiten antworten so schnell wie in 0.1.8.** Die Anfragen des Benchmarks, der Start, `fib(27)`,
  das Schrittlimit und das Speichern eines Vorgangs dauern so lange wie in 0.1.8, mit 190.1 bis
  191.8 Millionen Schritten pro Sekunde gegenüber 188.6 bis 192.0 Millionen. Zehn der elf
  gewöhnlichen Seiten überlappen sich, alle bei denselben Schritten außer `system.rs`, dessen
  `HashMap` von zufälligen Bytes ausgeht. `collections.rs` lag in jedem Lauf des Benchmarks höher,
  1.062 bis 1.105 ms gegenüber 1.036 bis 1.051 ms; nebeneinander brauchten beide Versionen dieselbe
  Zeit.
- **Der Kandidat `703bb68` war langsamer, und die Ursache ist korrigiert.** Auf ihm dauerte
  `fib(27)` 35.0 bis 35.5 ms gegenüber 33.3 bis 34.3 ms bei 0.1.8, und das Schrittlimit kam 2.7 bis
  7.2 Prozent später. Nebeneinander, mit beiden Versionen auf dieselbe Weise gebaut, dauerte
  `fib(27)` 35.2 bis 35.4 ms gegenüber 31.4 bis 32.3 ms, 35.1 bis 35.5 ms mit `#[inline(never)]` an
  der Funktion, die Aufrufe des Systems beantwortet, und 31.4 bis 31.8 ms, sobald `Fault::Waited`
  ein Feld statt zwei hatte. `Fault` behielt seine 32 Bytes, aber mit zwei Feldern speicherte der
  Compiler die Art des Fehlers in einer Nische eines Felds von 8 Bytes statt in einem eigenen Tag,
  und jede Instruktion prüft sie. Auf `1e71aea` dauert `fib(27)` 33.33 bis 33.60 ms gegenüber
  33.28 bis 33.85 ms.
- **Die vier Wege der Schnittstelle** dauern so lange wie im Abschnitt von 0.1.8 oder kürzer: 14 der
  16 Mediane überlappen sich, zwei liegen niedriger.
- **Das Programm ist 4.2 Prozent größer:** 1,424,224 Bytes statt 1,366,728, und 1,424,248 Bytes
  mit der Prüfung des Layouts von `Fault`, die der endgültige Code hinzufügt. Der erste Start mit
  leerem Cache-Ordner dauert 13.98 bis 14.73 s, bis die Adresse ausgegeben wird, gegenüber 14.10 bis
  14.60 s.

### Überprüfung von 0.1.9

- 84 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 83 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron. Die Tests, die sich für 0.1.9 geändert haben, liefen auch mit der
  Standardbibliothek von macOS, unter Linux interpretiert.
- Jeder neue Fall wurde gegen den Kandidaten ausgeführt, den er korrigiert: Fall 29 von `files.rs`
  schlägt auf `8d5a0c0` mit dem Fund der unabhängigen Prüfung fehl, Fall 30 auf `b4a3307`, Fall 31
  auf `0be9066`, und der Test eines Ordners, der getauscht wird, nachdem er geöffnet wurde, findet
  das Ziel des Links leer, wenn die Bindung herausgenommen wird. Wird `fstatat`, `fclonefileat`,
  `fcopyfile`, `readdir64`, `copy_file_range` oder `sendfile64` aus der Tabelle der Aufrufe
  genommen, endet `files.rs` bei dem Fall, der den Aufruf braucht, mit 501. Eine Variante von
  `Fault` mit zwei Feldern lässt sich nicht kompilieren.
- Unabhängige Prüfungen durch den Agenten „Rusterpret Debugger“ über echtes HTTP auf der
  Linux-Maschine, mit einem eigenen Build und einem leeren Cache-Ordner für jeden Server:
  - `8d5a0c0`: nicht bestanden. Die Fälle 22 bis 29 von `files.rs` gleichen dem nativen Programm
    Byte für Byte, mit 168 Einträgen von `stat`, 7 Zielen von Links und 140 Hashes; alle 25 Pfade
    aus dem Ordner hinaus enden mit 501 und ändern außerhalb nichts; versteckte Einträge mit `--api`
    und eine einzelne ausgelieferte Datei verhalten sich wie beschrieben; das Limit einer Sperre
    endet nach 2.001 s mit 500 und beiden Zeilen des Logs, eine vorher freigegebene Sperre antwortet
    nach 0.403 s mit 200, die zweimal gehaltene Sperre antwortet nach 1.2 ms mit 501, und kein
    Deskriptor und keine Sperre bleibt zurück. Nicht bestanden: `DirEntry::metadata`, nachdem der
    Ordner umbenannt wurde (siehe „Ein Ordner, der sich ändert, während er offen ist“).
  - `b4a3307`: nicht bestanden. Der Fall von `DirEntry` gleicht dem nativen Programm. `read_dir` auf
    einen Link auf eine Datei und auf einen verwaisten Link endete mit 501, wo `8d5a0c0` wie nativ
    geantwortet hatte, und der letzte Schritt von `remove_dir_all` verwendete einen Pfad, der nur
    geprüft war.
  - `0be9066`: Fall 30 und die Regeln für Links mit und ohne `--api` bestanden, ebenso die 25 Pfade
    aus dem Ordner hinaus, das Limit einer Sperre, das Beispiel zum Speichern und die Adressen. Im
    Code fand der Agent, dass ein Schritt von `remove_dir_all` eine Auflistung nehmen konnte, die die
    Seite vorher geöffnet hatte.
  - `9ec5b14`: bestanden. Fall 31 in allen vier Formen, zwei Aufrufe nacheinander bei offener
    Auflistung, ein erster Aufruf, der mit `PermissionDenied` scheiterte, und ein zweiter, der den
    richtigen Baum entfernte, Fall 30, die Regeln für Links und die 25 Pfade aus dem Ordner hinaus.
    Im Code verlangte der Agent, dass das Kennzeichen eines Aufrufs über alle Aufrufe hinweg
    eindeutig ist, was `703bb68` tut.
  - `c83b156`, der Code der Veröffentlichung: bestanden. 44 Antworten von `files.rs` mit den
    Eingaben 0 bis 31 und der eigenen Seiten des Agenten für `DirEntry`, für offen gehaltene
    Auflistungen und für `remove_dir_all`, alle 200 und Byte für Byte gleich den nativen Programmen;
    das Limit einer Sperre nach 2.001 s mit 500, sein Body und die drei Zeilen, die das Log für
    diese Anfrage schrieb, Byte für Byte gleich denen von `9ec5b14`, eine vorher freigegebene Sperre
    nach 0.402 s mit 200 beantwortet, die zweimal gehaltene Sperre nach 1.2 ms mit 501, und danach
    dieselben Deskriptoren wie vorher und keine Sperre übrig; die 25 Pfade aus dem Ordner hinaus mit 501 und außerhalb
    nichts geändert; Links, angelegt und verschoben, mit und ohne `--api`; versteckte Einträge und
    eine einzelne ausgelieferte Datei; das Beispiel zum Speichern mit zwei Formularen, die warteten,
    einem Neustart und einem gescheiterten Schreiben; 19 Adressen in einer anderen Schreibweise mit
    404; und der Test der Dokumente. Nur im Code und im Build gelesen: das aus älteren Auflistungen
    genommene Kennzeichen eines Aufrufs und das Layout von `Fault`.
- Der Agent „Rusterpret Debugger“ prüfte `c83b156` am 2026-12-03 zwischen 13:28 und 13:36 auf dem
  MacBook mit Apple M5 Max, auf seinem Akku. `cargo test`: 83 bestanden, 1 fehlgeschlagen, 2
  ignoriert. Der fehlgeschlagene Test war der eines Ordners, der getauscht wird, nachdem er geöffnet
  wurde, und erwartete die Antwort von Linux; der Mac antwortete am Ordner `baum/a/tief` mit 501,
  wie sein Code es sagt, und der Test brach ab, bevor er die Ordner prüfte. Der Test ist dafür
  geändert (siehe „Ein Ordner, der sich ändert, während er offen ist“). Zehn Vergleiche von
  `files.rs` mit den Eingaben 22 bis 31 über HTTP, jeder mit einem eigenen Server, lieferten
  dieselben Bytes wie das native Programm auf dem Mac und dieselben Dateien, Namen, Arten, Modi,
  Inhalte, harten Links und Ziele von Links. Eine Sperre, die ein anderer Prozess hielt, beendete
  die Anfrage nach 2.008 s mit 500, `X-Rusterpret-Error: runtime` und der Meldung; eine Sperre, die
  freigegeben wurde, während die Anfrage wartete, antwortete mit 200; die zweimal gehaltene Sperre
  antwortete nach 1.1 ms mit 501; geteilte Sperren und eine mit `try_clone` gemachte Kopie
  antworteten mit 200. Beide Zeilen des Logs waren da.
- `uv run --no-project testctl.py full` lief auf einer isolierten Kopie von Commit `e036d9f` durch,
  dessen Code der veröffentlichte Code ist, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt:
  Formatierung und Lint des Programms und des Fuzz-Pakets, die 84 Tests, dieselben Tests mit der
  Standardbibliothek von macOS, unter Linux interpretiert (83 bestanden, einer mit seinem Grund
  ausgelassen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33 Prüfungen über jeden
  Transport), der vertiefte Zufallslauf mit dem neuen Seed 1796302578 und 20,000 Runden, der jede
  Seite des Reviews von 0.1.3 ausführt, drei Minuten Fuzzing für jedes der vier Ziele (in diesem
  Budget nichts gefunden) und `cargo package`. Aus einem früheren Lauf übernommen: nichts.
  Übersprungen: Miri und Loom, weil das Skript in `src/` kein `unsafe`, keine Atomics und kein
  `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet, und der
  Lauf sagt das. Ein erster Lauf von `full` auf `c83b156` hatte die geänderte Zahl der Seite
  `d05-runtime-services.rs` des Reviews gefunden, die unter „Tests“ beschrieben ist.
- Der geänderte Test eines Ordners, der getauscht wird, nachdem er geöffnet wurde, in `e036d9f`,
  lief nicht auf einem Mac: Der Mac war offline, als 0.1.9 veröffentlicht wurde. Seine Prüfung dort
  ist der erste Punkt der nächsten Version.
- Die Messungen liefen mit `measure.py` auf `1e71aea`, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen
  Code ausgeführt und lieferte das Ergebnis, das die Tabelle nennt, auch das über die HTTP-API
  geschickte Formular, das kein Skript der Tabelle abdeckt und das von Hand ausgeführt wurde. Eine
  Zeile wurde nicht wiederholt: das Öffnen einer Seite im Browser, weil der Browser dieser Maschine
  keine lokalen Adressen öffnen darf.

### Veröffentlichung von 0.1.9

Veröffentlicht am 2026-12-03: der Commit `75cfd9b` mit dem Tag `v0.1.9` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.9 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht. Der Mac war zu dieser Zeit offline, deshalb lief der geänderte Test eines späten Tauschs dort vor der Veröffentlichung nicht (siehe „Überprüfung von 0.1.9“).

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.9 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 9.3 Sekunden, der Build 7.7 Sekunden. Der erste Start des installierten Befehls dauerte 17.2 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/` aus einem frischen Klon: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,422,912 Bytes, 1,336 weniger als der Build im Checkout. Dem wurde nicht nachgegangen.
- Die neuen Aufrufe mit dem installierten Befehl: Eine Seite in einem neuen Ordner kopierte eine Datei, listete ihren Ordner auf und fragte nach ihrem Arbeitsordner, und sie antwortete `5 ["a.txt", "b.txt"] true`. Nach einem Start mit `--lock-limit 1` antwortete eine Seite, deren Sperre ein anderer Prozess hielt, nach 1.04 Sekunden mit 500, `X-Rusterpret-Error: runtime` und `the program waited 1 second for a lock of the file "daten/sperre"`, das Log zeigte `/warten waits for a file lock` und `/warten gave up waiting for a file lock after 1 second`, und sobald die Sperre freigegeben war, antwortete dieselbe Seite `gesperrt`.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.8 enthielt, ersetzte es in 8.1 Sekunden durch 0.1.9. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab nach 14.9 Sekunden seine Adresse aus, und er lieferte für `hello.rs` `42`. Der Ordner von 0.1.8 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.9. 30.4 Sekunden insgesamt, 7.8 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 14.4 Sekunden dauerte, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `75cfd9b` mit dem Tag `v0.1.9`, bestand `cargo test` mit 84 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert.

### In 0.1.9 noch nicht unterstützt

Alles, was für 0.1.8 aufgeführt ist, gilt weiterhin, außer „0.1.8 ist auf einem Mac noch nicht
geprüft“, was die Prüfung von 0.1.8 oben beantwortet. Dazu kommt:

- **Die endgültigen Tests von 0.1.9 sind nicht auf einem Mac gelaufen.** Der Agent „Rusterpret
  Debugger“ prüfte `c83b156`, dessen Programmcode der Code von 0.1.9 ist, auf dem MacBook mit Apple M5 Max:
  83 Tests bestanden, 1 schlug fehl und 2 wurden ignoriert, und der fehlgeschlagene Test erwartete
  eine Antwort, die nur unter Linux gilt. Der geänderte Test von `e036d9f` ist nicht auf einem Mac
  gelaufen, der offline war, als 0.1.9 veröffentlicht wurde. Was mit den Dateien geschieht, nachdem
  ein Ordner unter macOS spät getauscht wurde, zeigen der Code und der Weg ohne `/proc`, unter Linux
  ausgeführt, nicht ein Lauf auf einem Mac.
- **Das Wechseln des Arbeitsordners und die Zeiten einer Datei:** `std::env::set_current_dir`
  (`chdir`), `File::set_modified` und `File::set_times` (`futimens`) werden mit 501 beantwortet.
- **`copy_file_range` und `sendfile` mit eigenen Positionen** werden mit 501 beantwortet. Die
  Standardbibliothek übergibt sie nie.
- **`fs::copy` unter macOS kopiert keine erweiterten Attribute und keine
  Zugriffssteuerungslisten.** Eine Seite kann sie mit der Standardbibliothek nicht lesen.
- **Ein Warten auf eine Sperre** kann eine freigegebene Sperre bis zu 16 ms später bekommen als ein
  natives Programm.
- **Die Grenze wird an einem Pfad geprüft, dann wird der Pfad verwendet.** Ohne die Schnittstelle
  für Programme könnte eine Seite, die eigene Links anlegt und zwei Anfragen gegeneinander abpasst,
  einen Ordner zwischen der Prüfung und der Verwendung gegen einen solchen Link tauschen. Mit
  eingeschalteter Schnittstelle kann eine Seite keine Links anlegen und keine verschieben.
  `remove_dir_all` und `DirEntry` arbeiten über offene Ordner und sind nicht betroffen.
- **Unter macOS beantwortet `remove_dir_all` einen Ordner, der getauscht wird, nachdem er geöffnet
  wurde, mit 501,** wo natives Rust über den Deskriptor weiter entfernt. Ein Ordner wird dort über
  seinen Pfad aufgelistet, weil es kein `/proc/self/fd` gibt, und ein Auflisten, dessen Pfad nicht
  mehr zum offenen Ordner führt, endet mit 501. Nichts wird an der falschen Stelle entfernt.
- **Eine Datei ohne Endung nimmt die Adresse einer gleichnamigen Seite ein.** Ein Test dieser Version
  schrieb seine Daten in eine Datei `doppelt` neben der Seite `doppelt.rs`, und von da an lieferte
  `/doppelt` die leere Datei aus, statt die Seite auszuführen. Welche der beiden antwortet, ist noch
  zu entscheiden.

### Fehler in 0.1.9 und was sie gelehrt haben

- **Ein Vergleich ohne Änderung zwischen zwei Aufrufen.** `files.rs` verglich jeden neuen Aufruf mit
  nativem Rust, aber kein Fall benannte einen Ordner zwischen dem Auflisten und der Frage an einen
  Eintrag um oder ersetzte ihn, und der erste Kandidat behielt einen Pfad, wo die Bibliothek einen
  Deskriptor behält. Die unabhängige Prüfung fand das. Regel: Wo natives Rust einen Deskriptor hält,
  ändert ein Fall zwischen zwei Aufrufen, was der Pfad benennt, und vergleicht das Ergebnis.
- **Die Bibliothek gelesen ohne die Flags, mit denen sie vorbereitet wird.** Der Plan für
  `fs::remove_dir_all` kam aus dem Code der Bibliothek für Linux, der `openat` und `unlinkat` nimmt.
  Die Bibliothek wird mit `--cfg miri` für die Interpretation vorbereitet, und damit nimmt die
  Funktion den portablen Weg, der nicht gegen einen getauschten Ordner geschützt ist. Der erste
  Kandidat kündigte die Funktion als funktionierend an, weil der Test ohne Änderung bestand. Regel:
  Ein Weg durch die Standardbibliothek wird mit den `cfg` der Vorbereitung gelesen, `miri`
  eingeschlossen; dass ein Aufruf erreicht wird, zeigt der Test, der mit 501 endet, wenn der Aufruf
  aus der Tabelle genommen wird; und wo der Weg vom nativen abweicht, stört ein Test ihn dort, wo
  sich die beiden Wege unterscheiden.
- **Eine Prüfung an einem Pfad, wo natives Rust sich an einen offenen Ordner bindet.** Die Korrektur
  `b4a3307` stellte vor jedem Schritt von `remove_dir_all` sicher, dass der Pfad noch zum offenen
  Ordner führte, und verwendete dann den Pfad. Eine Prüfung und eine Verwendung sind zwei Schritte,
  und ein Ordner, der zwischen ihnen getauscht wird, wird nicht gesehen. Die unabhängige Prüfung fand
  das beim Lesen des Codes. Regel: Wo natives Rust relativ zu einem offenen Ordner arbeitet, ruft
  auch der Interpreter das System relativ zu einem offenen Ordner auf, und die Prüfung eines Pfads
  ist nur dort die Antwort, wo es keinen solchen Aufruf gibt, mit 501, wenn sie scheitert.
- **Ein Handle, über seinen Pfad genommen.** Die erste Bindung von `remove_dir_all` suchte den
  offenen Ordner eines Schritts über den Pfad des Schritts und fand einen Ordner, den die Seite
  früher unter diesem Pfad geöffnet hatte. Regel: Ein offener Ordner, der für einen Schritt der
  Bibliothek steht, gehört zu diesem Aufruf der Bibliothek, und er wird über den Aufruf und seine
  Ebene gefunden, nie allein über einen Pfad.
- **Eine Erwartung von Linux in einem Test für beide Systeme.** Der Test eines Ordners, der
  getauscht wird, nachdem er geöffnet wurde, erwartete die Antwort von Linux, wo der Interpreter
  einen Ordner über `/proc` auflistet. Auf einem Mac listet er über den Pfad auf und antwortet mit
  501, wie der Code es sagt, und der Test scheiterte an seiner Prüfung der Antwort, bevor er die
  Ordner prüfte, sodass der Lauf auf dem Mac weder zeigte, dass nichts an der falschen Stelle
  entfernt wurde, noch das Gegenteil. Regel: Ein Test, der einen Weg berührt, der sich zwischen den
  Systemen unterscheidet, leitet seine Erwartung aus dem ab, was er sieht, prüft den Zustand vor der
  Antwort und gibt den Zustand aus, wenn er scheitert.
- **Eine Korrektur eines Fehlerwegs, nur an ihrem eigenen Fall geprüft.** `b4a3307` beantwortete ein
  gescheitertes `opendir` auf einen Link mit 501, für den Tausch, für den es geschrieben war, und
  auch für einen Link auf eine Datei und einen verwaisten Link, die sich nie änderten, wo natives
  Rust einen Fehler liefert, den eine Seite behandelt. `8d5a0c0` hatte beide richtig beantwortet.
  Regel: Eine Änderung eines Fehlerwegs führt die Fälle dieses Fehlers, die mit der Änderung nichts
  zu tun haben, vor dem Fall aus, für den sie geschrieben wurde.
- **Ein Feld in einer Variante eines Fehlers, das jede Instruktion verlangsamte.**
  `Fault::Waited(String, u64)` behielt die Größe des Fehlers einer Instruktion, änderte aber, wo der
  Compiler seine Art speichert, und `fib(27)` dauerte nebeneinander 9 bis 13 Prozent länger, im
  Benchmark 2 bis 7 Prozent. Der Benchmark gegen die vorige Version zeigte es, ein Vergleich von
  Programmen, die auf dieselbe Weise gebaut waren, grenzte es auf die Änderung von `Fault` ein, und
  `offset_of!` zeigte das verschobene Feld. Regel: Was jede Instruktion zurückgibt, behält sein
  Layout, `Fault::LAID_OUT` prüft es, wenn das Programm kompiliert wird, und einer langsameren Zeile
  des Benchmarks wird vor der Veröffentlichung bis zu ihrer Ursache nachgegangen.
- **Testdaten an der Adresse ihrer eigenen Seite.** Eine Seite eines Tests schrieb ihre Daten in eine
  Datei mit dem Namen der Seite und ohne Endung, und die nächste Anfrage bekam diese Datei statt der
  Seite. Regel: Die Daten einer Seite in einem Test haben eine Endung oder liegen in einem eigenen
  Ordner.

## 0.1.8 (2026-12-01)

0.1.8 ändert die Stellen, die die Prüfung von 0.1.7 auf einem Mac gefunden hat. Eine Adresse findet
eine Datei jetzt nur in der Schreibweise, die in ihrem Ordner steht, sodass auf dem Dateisystem
eines Mac, das Groß- und Kleinschreibung nicht unterscheidet, `/UP` die Seite `UP.RS` nicht mehr
erreichen sollte und die Liste der Seiten und die Antworten dort übereinstimmen sollten wie unter
Linux. Eine Anfrage, die auf eine gehaltene Dateisperre trifft, sagt das im Log des Servers, sodass
der Test, der zweimal gleichzeitig speichert, das Warten im Log sieht und `/proc/locks` von Linux
nicht mehr braucht. Beides ist unter Linux geprüft, auf einem Mac noch nicht.
`measure.py` sagt, worauf es wartet und wie lange es gewartet hat, nimmt die Schwelle der Last als
Option, prüft den Port, bevor es einen Server startet, und zeigt, warum ein Server geendet hat.
Dieser Abschnitt hält außerdem fest, was der Agent „Rusterpret Debugger“ bei der Prüfung von 0.1.7
auf einem MacBook mit Apple M5 Max gefunden hat. Die Operationen der Schnittstelle für Programme
sind unverändert. 0.1.8 wurde unter Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04).

### Eine Adresse in ihrer genauen Schreibweise

Auf dem Mac bekam der Test der Liste der Seiten 400 statt 404 für `/UP`. Der Server suchte `UP.rs`,
das Dateisystem des Mac fand `UP.RS`, und der Server bereitete die Datei vor, obwohl die Liste der
Seiten diese Datei ohne Adresse nennt, weil `.RS` nicht die Endung einer Seite ist. Ebenso hätte
`/INDEX` `index.rs` gefunden, `/sub/PAGE` die Seite `sub/page.rs` und eine Adresse mit einem
Buchstaben mit Akzent in der anderen seiner zwei Formen die Datei mit der ersten. Der Quelltext
einer Seite wurde nie ausgeliefert.

Jetzt muss jeder Teil einer Adresse so geschrieben sein, wie er im Ordner steht:

- Der Server vergleicht den kanonischen Pfad der gefundenen Datei mit der Adresse. Wo beide gleich
  sind, wird nichts weiter gelesen. Unter macOS genügt das: `realpath` ersetzt jeden Teil, der kein
  Link ist, durch den Namen, den das Dateisystem führt, und erfragt ihn mit `getattrlist` (in Apples
  Quelltext der C-Bibliothek, `stdlib/FreeBSD/realpath.c`, mit dem Kommentar, dass das auf
  Dateisystemen ohne Unterscheidung von Groß- und Kleinschreibung zählt: „matters on case-insensitive
  filesystems“).
- Unter Linux behält `realpath` die Schreibweise der Anfrage, ein Ordner, der Groß- und
  Kleinschreibung nicht unterscheidet, würde den Unterschied also nicht zeigen. Für jeden Teil der
  Adresse fragt der Server, ob es den Namen mit vertauschten Groß- und Kleinbuchstaben gibt. Auf
  einem gewöhnlichen Dateisystem von Linux gibt es ihn nicht, und nichts weiter wird gelesen.
- Wo der kanonische Pfad abweicht, weil ein Link auf dem Weg liegt oder die Schreibweise eine andere
  ist, und wo es den vertauschten Namen gibt oder der Name keinen Buchstaben hat, liest der Server
  die Ordner auf dem Weg und nimmt die Adresse nur an, wenn jeder Teil Byte für Byte einer ihrer
  Einträge ist.
- Die Weiterleitung von `/blog` nach `/blog/` braucht ebenfalls die genaue Schreibweise des Ordners.

Die Liste der Seiten bezieht ihre Adressen über dieselbe Funktion, sie und die Antworten können also
nicht voneinander abweichen. Was das kostet, wurde unter Linux mit 0.1.7 und 0.1.8 nebeneinander
gemessen, 2,000 Anfragen pro Adresse, abwechselnd, zweimal (`research/2026-12-01-spelling` und
`BENCHMARKS.md`): höchstens 10 µs mehr für eine Seite oder eine Datei, 13 bis 14 µs mehr für eine
Datei über einen Link und 0.32 bis 0.33 ms mehr für eine Seite, die über einen Link auf einen Ordner
mit 1,000 Dateien erreicht wird, der auf dem Weg gelesen wird. Einen Ordner bei jeder Anfrage zu
lesen, hätte im Median 10 µs bei 14 Einträgen und 240 µs bei 1,000 gekostet (`folders.rs` dort),
deshalb wird er nur dort gelesen, wo der kanonische Pfad die Schreibweise nicht zeigen kann.

Unter Linux lässt sich der Unterschied nicht zeigen: Der Test besteht auch mit 0.1.7. Ein Ordner,
der Groß- und Kleinschreibung nicht unterscheidet, ließ sich auf der Linux-Maschine nicht anlegen,
die ihrem Runner unprivilegierte Namespaces und FUSE verweigert. Nur eine Prüfung auf einem Mac kann
ihn zeigen, und „Überprüfung von 0.1.8“ sagt, wie weit diese Prüfung gekommen ist.

### Eine Anfrage, die auf eine Dateisperre wartet

Eine Seite sperrt eine Datei mit `File::lock`. Hält eine andere Anfrage oder ein anderes Programm
die Sperre, versucht es der Server jetzt einmal, ohne zu warten, schreibt
`/vorgaenge waits for a file lock` (mit der Adresse der Anfrage) in sein Log und wartet dann wie
zuvor. Die Seite sieht keinen Unterschied: Der Versuch, der nicht wartet, ändert nichts, wenn er
scheitert, und die Seite macht weiter, sobald sie die Sperre hält. Das Log zeigt, warum eine Anfrage
nicht antwortet, was vorher unsichtbar war, weil eine Sperre keine Frist hat.

Der Test, der zweimal gleichzeitig speichert, las bisher `/proc/locks`, um zu sehen, dass beide
Anfragen auf die Sperre warten, die der Test hält. macOS hat kein `/proc`, der Test schlug dort also
fehl. Er wartet jetzt auf jedem System auf zwei solche Zeilen des Logs, prüft dann, dass keine
Antwort angekommen und nichts gespeichert ist, und liest `/proc/locks` zusätzlich dort, wo es
existiert. Gegen 0.1.7 ausgeführt, das keine solche Zeile schreibt, schlägt der Test nach 60
Sekunden fehl, mit „the server never logged `/vorgaenge waits for a file lock`“.

### `measure.py` sagt, worauf es wartet

Auf dem Mac wartete die Phase `install` vor ihrem ersten Lauf 5 Minuten und vor jedem weiteren eine
Minute, ohne etwas auszugeben, weil der Load Average eines Mac in Benutzung oft über 0.9 liegt, und
ein Server, der vor seiner Adresse endete, nannte keinen Grund. Jetzt:

- Vor jedem Warten auf eine ruhige Maschine nennt eine Zeile den Zweck, die Schwelle, die Last und
  die längste Wartezeit, und danach sagt eine Zeile, wie lange gewartet wurde und ob die Schwelle
  erreicht wurde. `--load` setzt die Schwelle, standardmäßig 0.9.
- Jedes Warten ist eine Zeile von `waits.tsv` im Ergebnisordner, und die Phase `report` zeigt eine
  Tabelle der Wartevorgänge und jeden, bei dem die Schwelle nicht erreicht wurde.
- Der Port wird vor der ersten Phase geprüft und erneut vor dem Start jedes Servers. Ein belegter
  Port beendet die Messung mit einer Meldung, die ihn nennt.
- Ein Server, der endet, bevor er seine Adresse ausgibt, wird mit seinem Exit-Code und den letzten
  20 Zeilen seiner Standardausgabe und seiner Standardfehlerausgabe gemeldet.

### 0.1.7 auf einem Mac

Der Agent „Rusterpret Debugger“ prüfte 0.1.7 am 2026-12-01 auf einem MacBook mit Apple M5 Max, 18
logischen Prozessoren, 64 GiB Arbeitsspeicher und macOS 27.0.1, am Stromnetz, unter geteilter Last:
In 49 Ablesungen, eine pro Minute von 17:09 bis 17:57, während der Kandidat geprüft wurde, lag der
Load Average der letzten Minute zwischen 2.83 und 7.29, nie unter der Schwelle von 0.9 von
`measure.py`. Der Inhaber führte `cargo test` eines Kandidaten von 0.1.7 auf einem Mac des Inhabers
mit Apple Silicon aus, mit dem Ergebnis, das das Changelog von 0.1.7 nennt.

- **Der Installer aus der README**, vom Tag `v0.1.7` auf GitHub, in einem leeren Home-Verzeichnis
  nur mit `HOME`, `PATH` und `SHELL`: Er installierte rustup, die Toolchain und `rusterpret` 0.1.7
  in 142.36 Sekunden und endete mit `Rusterpret 0.1.7 is installed.` Der erste Start dauerte 8.55
  Sekunden bis zur Adresse. `hello.rs` antwortete `42` und, nachdem `6 * 7` in `6 * 8` geändert
  worden war, `48`, aus demselben Prozess, ohne Neustart.
- **Die Tests des Tags `v0.1.7`:** 80 ausgeführt, 78 bestanden, 2 fehlgeschlagen, 2 ignoriert. Die
  beiden Fehlschläge sind die, die diese Version angeht: `/proc/locks` und `/UP`. Der Test der
  Dokumente bestand.
- **Das Beispiel zum Speichern** auf dem Kandidaten `9396fd0`, dessen Code der von 0.1.7 ist: Zwei
  Formulare für A-101 nacheinander wurden beide mit `303` und `Location: /vorgaenge?erledigt=A-101`
  beantwortet, die Datei enthielt `A-101` einmal, A-101 war nach einem Stopp mit SIGINT und einem
  neuen Start erledigt, und bei schreibgeschütztem Ordner wurde das Formular für A-102 mit 500 und
  `Permission denied (os error 13)` beantwortet, während die Datei und die Liste blieben, wie sie
  waren. Zwei Anfragen an derselben Sperre wurden dort nicht ausprobiert.
- **Drei frische Installationen gemessen** mit der Phase `install` auf demselben Kandidaten: 13,299
  Antworten, alle geprüft und alle 200. Die Zahlen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).
- **0.1.6 führt auf einem Mac die meisten Seiten nicht aus.** In allen neun Versuchen des Benchmarks
  gegen 0.1.6 beantwortete dessen Server das Testprogramm `system.rs` mit 501, weil 0.1.6
  `CCRandomGenerateBytes` nicht beantwortet, das die Standardbibliothek von macOS für die Schlüssel
  jeder `HashMap` mit `RandomState` aufruft. 0.1.7 beantwortet es, und sein Benchmark lief durch.
  Der Benchmark von 0.1.7 gegen 0.1.6 ließ sich auf dem Mac also nicht vergleichen. Der nächste
  Vergleich dort ist 0.1.8 gegen 0.1.7, auf einem ruhigen Mac.

### Tests

80 Tests, wie in 0.1.7. Zwei davon prüfen mehr:

- `pages_lists_what_answers_and_follows_no_link_to_a_folder` hat drei Dateien mehr, `Hello.rs`,
  `cafe\u{301}.txt` mit dem Akzent als eigenem Zeichen und `2024/plain.txt`, und fragt 17 weitere
  Adressen an, die mit 404 antworten müssen, weil sie eine Datei oder einen Ordner anders schreiben,
  als es im Ordner steht, darunter `/up`, `/hello`, `/readme`, `/SUB/page`, `/sub/PAGE`, `/SUB`,
  `/a/SELF/x.txt` über einen Link und `/caf%C3%A9.txt` mit dem Akzent in einem Zeichen. `/Hello`,
  `/cafe%CC%81.txt`, `/2024/plain.txt` und `/a/self/x.txt` über einen Link müssen antworten. Unter
  Linux besteht der Test auch mit 0.1.7, weil das Dateisystem dort Groß- und Kleinschreibung
  unterscheidet.
- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` wartet auf zwei Zeilen
  `/vorgaenge waits for a file lock` im Log, bevor er die Sperre freigibt, und liest `/proc/locks`
  nur dort, wo es existiert.
- Die neuen Teile von `measure.py` liefen einmal in einem Probelauf unter Linux: ein Port, den ein
  anderes Programm hält, ein Server, der für eine Datei gestartet wird, die es nicht gibt, und
  Wartezeiten mit einer Schwelle von 100 und von 0.01. Der Agent „Rusterpret Debugger“ führte sie
  unabhängig noch einmal aus (siehe „Überprüfung von 0.1.8“).

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` gemessen, je drei Läufe, außer der
Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf pro Version, am
2026-12-01 zwischen 23:01 und 23:58, nach demselben Start der Maschine wie die Zahlen von 0.1.1 bis
0.1.7. Der Benchmark, die ersten Starts und die Phasen `pause` und `pages` liefen abwechselnd gegen
`rusterpret` 0.1.7, wie von crates.io installiert. Für die vier Wege der Schnittstelle und für die
Messung `endurance` sind die Zahlen von 0.1.7 die aus seinem eigenen Abschnitt, acht Stunden zuvor
gemessen. Andere Prozesse verbrauchten während jedes Laufs, der sie zählt, 0.03 bis 0.06
Prozessoren. Die Kosten der Prüfung der Schreibweise wurden danach mit einem eigenen Programm
gemessen, 0.1.7 und 0.1.8 nebeneinander. Die Zahlen stehen mit ihrer Methode in
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine frische Installation unter Linux** braucht 39 bis 43 Sekunden einmalige Einrichtung,
  gegenüber 41 bis 44 bei 0.1.7, was vom Netz abhängt. Danach dauert die erste Anfrage nach einem
  Start des Servers 29.3 bis 30.1 ms bei `examples/calculator.rs` und 47.1 bis 47.5 ms bei Seite und
  Modul von `examples/vorgaenge`, eine unveränderte Anfrage 0.28 bis 0.29 ms und 0.39 bis 0.51 ms
  und die erste Anfrage nach einer Änderung 5.9 bis 6.3 ms und 22.2 bis 22.6 ms, gezählt ab dem Ende
  des Speicherns, mit einem Client in Python.
- **Seiten antworten so schnell wie in 0.1.7.** Die Anfragen des Benchmarks, der Start, `fib(27)`,
  das Schrittlimit und das Speichern eines Vorgangs dauern so lange wie in 0.1.7, außer einer Zeile,
  die unten genannt ist. Die Vorbereitungen von `endurance`, im Abstand von acht Stunden gemessen,
  dauern so lange oder bis zu 1.7 Prozent länger, und der Speicher ist derselbe. `math.rs` und
  `integers.rs` waren in jedem Lauf 1.5 bis 4.5 Prozent schneller, bei denselben Schritten.
- **Die Prüfung der Schreibweise kostet höchstens 0.010 ms** für eine Seite oder eine Datei, 0.013
  bis 0.014 ms für eine Datei über einen Link und 0.32 bis 0.33 ms für eine Seite über einen Link auf
  einen Ordner mit 1,000 Dateien. Die Liste des Beispiels zum Speichern lag in jedem Lauf des
  Benchmarks 0.02 bis 0.03 ms höher; nebeneinander dauerte sie so lange wie in 0.1.7.
- **MCP über die Standardeingabe** brauchte 0.102 bis 0.107 ms für eine unveränderte kleine Seite,
  gegenüber 0.085 bis 0.089 ms im Abschnitt von 0.1.7, acht Stunden zuvor gemessen. Nebeneinander
  brauchten die beiden Versionen dieselbe Zeit.
- **Das Programm ist 0.5 Prozent größer:** 1,366,728 Bytes statt 1,359,824. Der erste Start mit
  leerem Cache-Ordner dauert 14.60 bis 14.80 s, bis die Adresse ausgegeben wird, in jedem Paar 0.0
  bis 0.4 s länger als bei 0.1.7.

### Überprüfung von 0.1.8

- 80 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 79 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron.
- Die zwei geänderten Tests liefen auch gegen 0.1.7: Der Test der Ablage schlägt dort nach 60
  Sekunden fehl, weil 0.1.7 keine Zeile schreibt, wenn eine Anfrage auf eine Sperre wartet, und der
  Test der Liste der Seiten besteht dort, weil das Dateisystem der Linux-Maschine Groß- und
  Kleinschreibung unterscheidet.
- `uv run --no-project testctl.py full` lief auf einer isolierten Kopie von Commit `39cb19e` durch,
  dessen Code der veröffentlichte Code ist, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt:
  Formatierung und Lint des Programms und des Fuzz-Pakets, die 80 Tests, dieselben Tests mit der
  Standardbibliothek von macOS, unter Linux interpretiert (79 bestanden, einer mit seinem Grund
  ausgelassen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33 Prüfungen über jeden
  Transport), der vertiefte Zufallslauf mit dem neuen Seed 1796166105 und 20,000 Runden, drei
  Minuten Fuzzing für jedes der vier Ziele (in diesem Budget nichts gefunden) und `cargo package`.
  Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, weil das Skript in `src/`
  kein `unsafe`, keine Atomics und kein `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein
  Zeitplan ist nicht eingerichtet, und der Lauf sagt das.
- Eine unabhängige Prüfung durch den Agenten „Rusterpret Debugger“ über echtes HTTP auf der
  Linux-Maschine, mit einem eigenen Build von `39cb19e`, dessen Code der veröffentlichte Code ist,
  und einem leeren Cache-Ordner für jeden Server: die erste Seite des README, `42` und `48` aus
  demselben Prozess; zwei Formulare für die Ablage, gesendet, während der Agent die Sperre selbst
  hielt, die zwei Zeilen `/vorgaenge waits for a file lock` ins Log brachten, vor der Freigabe der
  Sperre kein Byte als Antwort bekamen, dann mit `303` beantwortet wurden und beide Vorgänge einmal
  speicherten, und ein drittes Formular, das nichts hinzufügte; acht Adressen in einer anderen
  Schreibweise einer Datei, eines Ordners oder eines Links, alle 404, während die richtigen
  Schreibweisen und die Links antworteten und jede Adresse von `pages` antwortete; und die drei neuen
  Teile von `measure.py`: ein belegter Port, ein Server, der vor seiner Adresse endet, und eine
  Schwelle der Last mit ihrem Bericht. Alle sechs Punkte bestanden. Ein Fund: Ein belegter Port wurde erst nach
  fünf Minuten und 28 Sekunden gemeldet, nach dem Warten auf eine ruhige Maschine, der Toolchain und
  dem Build, weil der Port nur vor jedem Server geprüft wurde. `measure.py` prüft ihn jetzt vor der
  ersten Phase und bricht sofort ab; dafür wurde kein Code des Programms geändert. Der erste Start
  einer frischen Installation von `39cb19e` mit leerem Cache-Ordner dauerte dort 14.90 s bis zur
  Adresse, davon 14.89 s für die Vorbereitung der Standardbibliothek.
- Auf einem Mac noch nicht geprüft: `cargo test` und die neuen Teile von `measure.py` des
  Kandidaten `c524216`, der `6d79c1b` mit der früheren Prüfung des Ports ist, soll der Agent
  „Rusterpret Debugger“ dort ausführen, sobald der Inhaber den Mac freigibt. Unter Linux besteht der
  Test der Liste der Seiten auch mit 0.1.7, deshalb zeigt noch kein Lauf, ob `/UP` auf einem Mac
  jetzt mit 404 antwortet.
- Die Messungen liefen mit `measure.py` auf dem Code, der veröffentlicht wird, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen
  Code ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war, und
  lieferte das Ergebnis, das die Tabelle nennt. Der erste Start des installierten Befehls dauerte
  dort 15.9 s, während `testctl.py full` daneben lief. Eine Zeile wurde nicht wiederholt: das Öffnen
  einer Seite im Browser, weil der Browser dieser Maschine keine lokalen Adressen öffnen darf.
- Nicht ausgeführt: alles unter Windows, ein echter Browser, ein an den MCP-Server angeschlossenes
  Produkt mit einem Assistenten, die Phasen `written` und `long` von `measure.py`, eine Messung über
  mehrere Stunden, mehr als vier Clients gleichzeitig, ein Ordner unter Linux, der Groß- und
  Kleinschreibung nicht unterscheidet, und der Benchmark auf einem ruhigen Mac.

### Veröffentlichung von 0.1.8

Veröffentlicht am 2026-12-02: der Commit `b1f996b` mit dem Tag `v0.1.8` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.8 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.8 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 10.2 Sekunden, der Build 8.7 Sekunden. Der erste Start des installierten Befehls dauerte 17.5 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/` aus einem frischen Klon: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,366,816 Bytes, 88 mehr als der Build im Checkout. Dem wurde nicht nachgegangen.
- Speichern mit dem installierten Befehl, auf einer Kopie von `examples/ablage/` aus dem frischen Klon: Während die Prüfung die Sperre der Ablage selbst hielt, wurden zwei Formulare für A-101 und A-103 gesendet. Das Log des Servers zeigte zwei Zeilen `/vorgaenge waits for a file lock`, und vor der Freigabe der Sperre kam keine Antwort. Dann wurden beide mit `303 See Other` und ihrer `Location` beantwortet, und beide Vorgänge wurden einmal gespeichert. Ein drittes Formular für A-101 wurde mit `303` beantwortet und fügte nichts hinzu.
- Der offizielle TypeScript-Client für MCP, mit dem installierten Befehl auf einer Kopie von `examples/site`: elf Tools, drei Prompts, die Dateien des Ordners als Ressourcen und `42` vom Tool `run` für `/double` mit `x=21`; mit einem Port dasselbe und `42` von `curl`, während der Client verbunden war.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.7 enthielt, ersetzte es in 7.8 Sekunden durch 0.1.8. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab nach 14.8 Sekunden seine Adresse aus, und er lieferte für `hello.rs` `42`. Der Ordner von 0.1.7 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.8. 31.0 Sekunden insgesamt, 7.7 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, dessen erster Start 15.0 Sekunden dauerte, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `b1f996b` mit dem Tag `v0.1.8`, bestand `cargo test` mit 80 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert. 0.1.8 ist auf einem Mac noch nicht geprüft; der Agent „Rusterpret Debugger“ führt dort den Kandidaten `c524216` aus, sobald der Inhaber den Mac freigibt.

### In 0.1.8 noch nicht unterstützt

Alles, was für 0.1.7 aufgeführt ist, gilt weiterhin, außer „Auf einem Mac nur durch die eigenen
Tests geprüft“, „Eine Adresse auf einem Dateisystem, das Groß- und Kleinschreibung ignoriert“ und
„Ein Test braucht Linux“, die der erste Punkt unten ersetzt. Für die zweite Plattform:

- **0.1.8 ist auf einem Mac noch nicht geprüft.** 0.1.7 wurde dort von Hand geprüft. Ob `/UP` auf
  einem Mac jetzt mit 404 antwortet, ob der Test, der zweimal gleichzeitig speichert, dort besteht,
  und wie schnell 0.1.8 auf einem ruhigen Mac gegenüber 0.1.7 ist, ist erst bekannt, wenn ein Lauf
  auf einem Mac es zeigt.
- **Die Schreibweise einer Adresse, wo keine Prüfung sie erreicht hat.** Unter Linux nimmt ein
  Ordner, der Groß- und Kleinschreibung nicht unterscheidet, den Weg, der die Ordner liest. Dieser
  Weg lief unter Linux nur für Namen ohne Buchstaben und für Links, weil sich dort kein solcher
  Ordner anlegen ließ. Ein Dateisystem des Mac, auf dem `getattrlist` nicht den Namen liefert, der
  im Ordner steht, und ein Dateisystem, das die Form von Buchstaben mit Akzent ignoriert, aber nicht
  die Groß- und Kleinschreibung, wurden nicht ausprobiert.
- **Eine Adresse über einen Link liest die Ordner auf ihrem Weg.** Bei einem Link auf einen Ordner
  mit 1,000 Dateien dauerte das auf der Linux-Maschine 0.32 bis 0.33 ms mehr pro Anfrage.

### Fehler in 0.1.8 und was sie gelehrt haben

- **Ein Test, der nur auf seinem eigenen Dateisystem hielt.** Der Test der Liste der Seiten fragte
  `/UP` an und bestand unter Linux in jeder Version, weil die Dateisysteme dort Groß- und
  Kleinschreibung unterscheiden. Der Server verließ sich darauf, ohne es zu sagen, und der erste
  Lauf auf einem Mac zeigte es. Regel: Wo der Server aus einem Namen eine Datei macht, vergleicht er
  den gefundenen Namen mit dem angefragten, und der Test fragt die Schreibweisen an, die ein anderes
  Dateisystem annehmen würde.
- **Eine Maschine, benannt ohne ihre eigene Ausgabe.** Das Changelog von 0.1.7 nannte den Mac, auf
  dem der Lauf des Inhabers stattfand, ein MacBook mit Apple M5, obwohl keine Ausgabe dieses Mac das
  sagte, und eine Nachricht davor hatte einen Mac Studio genannt. Welcher Mac es war, ist nicht
  bekannt, deshalb heißt er jetzt ein Mac des Inhabers mit Apple Silicon. Regel: Eine Maschine wird
  nach dem benannt, was sie selbst ausgegeben hat, etwa mit `sysctl -n hw.model`, und sonst nur so
  weit, wie es bekannt ist.
- **Ein Warten ohne Zeile.** `measure.py` wartete bis zu fünf Minuten auf eine ruhige Maschine, ohne
  etwas auszugeben, und auf einem Mac in Benutzung sah das wie ein Hänger aus. Regel: Ein Warten,
  das länger als ein paar Sekunden dauern kann, sagt, worauf es wartet und wie lange höchstens, und
  danach, wie lange es gedauert hat.
- **Eine Prüfung, die zu spät kam.** Die erste Korrektur von `measure.py` prüfte den Port vor jedem
  Server, und die Phase `install` startet ihren ersten Server nach der Toolchain und dem Build,
  sodass sich ein belegter Port erst nach mehr als fünf Minuten zeigte. Die unabhängige Prüfung fand
  das. Regel: Was sich vor der langen Arbeit prüfen lässt, wird vor ihr geprüft, auch wenn es später
  noch einmal geprüft wird.

## 0.1.7 (2026-12-01)

0.1.7 bereitet die zweite Plattform vor und misst die erste. Die Standardbibliothek von macOS auf Apple
Silicon lässt sich jetzt unter Linux interpretieren: Ein Schalter lässt den Server die Bibliothek von
`aarch64-apple-darwin` vorbereiten und jede Seite für dieses Ziel analysieren, und die vertieften
Testläufe führen die Tests auf diese Weise aus. Was diese Bibliothek vom System verlangt, wird
beantwortet: ihre Aufrufe für Dateien, ihre Zufallszahlen, ihr Mutex und die Semaphore, mit der sie
einen Thread parkt, und die NEON-Reduktionen, die `is_ascii` verwendet. `Instant` folgt einer eigenen
Uhr, die nie zurückgeht. `measure.py` misst eine frische Installation Schritt für Schritt, von rustup
bis zur ersten Anfrage nach einer Änderung, und hält jede Antwort fest. Unter Linux lief all das für
diese Version. Auf einem Mac hat der Inhaber die Tests eines Kandidaten von Hand ausgeführt, und
alle bestanden außer dreien, die unter „Überprüfung von 0.1.7“ genannt sind. Der Rest der Prüfung
auf einem Mac ist offen, mit den Schritten in `CONTRIBUTING.md`, und ihr Ergebnis geht in eine
spätere Version ein.
Die Operationen der Schnittstelle für Programme sind unverändert. 0.1.7 wurde unter Linux entwickelt
und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Die Standardbibliothek von macOS, unter Linux interpretiert

Mit `RUSTERPRET_TARGET=aarch64-apple-darwin` bereitet der Server die Standardbibliothek für dieses
Ziel vor, in einem eigenen Ordner im Cache-Ordner, dessen Name auf
`-for-aarch64-apple-darwin` endet, und die Analyseprozesse analysieren jede Seite für dieses Ziel.
Die MIR, die der Interpreter dann ausführt, ist die MIR von macOS: andere Funktionen der
C-Bibliothek, andere Konstanten, andere Layouts und die NEON-Pfade von `core`. Sie läuft unter Linux,
was das System antwortet, kommt also von Linux, übersetzt, wo die beiden Systeme Dinge verschieden
nummerieren. Das ist keine Prüfung von macOS. Es findet, was die Bibliothek von macOS erreicht, bevor
ein Mac zur Hand ist, und jeder Aufruf, der so gefunden wurde, wird jetzt beantwortet. Der Schalter
ist für Tests. Ohne ihn ändert sich nichts.

Die Aufrufe, die die Bibliothek von macOS gemacht hat, und was der Interpreter für sie tut:

- `CCRandomGenerateBytes` und `getentropy`: Zufallsbytes, aus derselben Quelle wie `getrandom` unter
  Linux, für die Schlüssel von `HashMap`.
- `pthread_mutex_lock`, `pthread_mutex_trylock` und `pthread_mutex_unlock`, mit `init`, `destroy`
  und den Attributen, die nichts tun: der `Mutex` der Bibliothek unter macOS. Eine Anfrage läuft auf
  einem Thread, der Interpreter verzeichnet also, welche Mutexe gehalten werden. `trylock` auf einen
  gehaltenen antwortet `EBUSY`, und ein zweites `lock` auf einen gehaltenen, das ewig warten würde,
  beendet die Anfrage mit 501.
- `dispatch_semaphore_create`, `dispatch_semaphore_wait`, `dispatch_semaphore_signal`,
  `dispatch_time` und `dispatch_release`: wie die Bibliothek unter macOS einen Thread parkt. Der
  Zähler wird im Speicher der Anfrage gehalten. Ein Warten ohne Frist bei einem Zähler von null, das
  kein anderer Thread beenden könnte, beendet die Anfrage mit 501, und ein Warten mit Frist antwortet,
  dass die Zeit abgelaufen ist.
- `__error` und `strerror_r`: der Ort von `errno` und der Text eines Fehlers, wie
  `__errno_location` und `__xpg_strerror_r` unter Linux. Der Text wird beim Host mit der Nummer des
  Hosts erfragt.
- `_tlv_atexit`: die Destruktoren thread-lokaler Werte, wie `__cxa_thread_atexit_impl` unter Linux.
- `pthread_threadid_np`: die Nummer des Threads, die Prozessnummer, wie unter Linux.
- `simd_reduce_max` und `simd_reduce_min` über Lanes aus Ganzzahlen werden in Code übersetzt, weil
  `vmaxvq_u8` von NEON in `is_ascii` sie verwendet.

### Dateien unter macOS

Die fünfzehn Aufrufe für Dateien, die 0.1.6 beantwortet, sind die von Linux. Unter macOS öffnet die
Standardbibliothek eine Datei mit `open`, fragt ihre Daten mit `fstat`, `stat` und `lstat` und
`struct stat` statt `statx` ab, positioniert mit `lseek`, kürzt mit `ftruncate` und macht `sync_all`
und `sync_data` mit `fcntl` und `F_FULLFSYNC` (51) dauerhaft. Das sind jetzt Einträge der
Host-Tabelle, neben den Aufrufen von Linux, und `struct stat` wird Feld für Feld so geschrieben, wie
macOS es anordnet, mit der Zeit der Erstellung. Der Entwurf dieser Aufrufe wurde im Worktree des
Zweigs für die Plattform geschrieben und nie gebaut. Für diese Version wurde er gebaut und geprüft.

Die beiden Systeme nummerieren Dinge verschieden, und der Interpreter übersetzt an der Grenze:

- Die Flags von `open` und die Befehle von `fcntl` werden mit den Nummern des Ziels gelesen und in
  die des Hosts übersetzt: `O_CREAT` ist `0x200` unter macOS und `0o100` unter Linux,
  `F_DUPFD_CLOEXEC` ist 67 und 1030. Ein Flag, für das der Host keine Entsprechung hat, beendet die
  Anfrage mit 501 und nennt die Flags.
- Ein Fehler des Hosts wird der Seite mit der Nummer mitgeteilt, die das Ziel ihm gibt: `EWOULDBLOCK`
  ist 35 unter macOS und 11 unter Linux, `ENOTEMPTY` 66 und 39. Dreizehn Nummern werden übersetzt,
  die von Fehlern der Aufrufe für Dateien, die die beiden Systeme verschieden nummerieren, entnommen
  aus libc 0.2.191, das die Standardbibliothek der festgelegten Toolchain verwendet. `strerror_r`
  übersetzt die Nummer zurück, bevor es den Host nach dem Text fragt.
- Das Ziel wird einmal pro Prozess gelesen, nicht bei jeder Anfrage.

Auf einem Mac sind Host und Ziel dasselbe, und nichts wird übersetzt: Die Flags von `open` gehen so
an das System, wie die Seite sie übergeben hat, wie unter Linux für Linux, ein Flag außerhalb der
Tabelle, etwa `O_LARGEFILE`, wird also wie in 0.1.6 weitergegeben. Für macOS unter Linux
interpretiert, antworten die 22 Fälle von `files.rs` wie das native Programm unter Linux, nachdem
die Fehlernummern in seiner Ausgabe in die von macOS geändert wurden. Wird `F_FULLFSYNC` aus der
Tabelle genommen, endet derselbe Test bei der Eingabe 10 mit 501, der Aufruf wird also erreicht.

### Der Schlüssel der Thread-Bibliothek

`pthread_key_t` hat unter Linux vier Bytes und unter macOS acht, und `pthread_key_create` schrieb
vier. Ein Schlüssel, dessen Variable vor dem Aufruf nicht null war, behielt die oberen vier Bytes
dessen, was dort stand, ein falscher Wert ohne Fehler. Die Notizen des Zweigs für die Plattform
hielten das fest, und für diese Version ist es korrigiert: Der Schlüssel wird in der Breite des Ziels
geschrieben. `process.rs` setzt seine Schlüssel zuerst auf den größten Wert und sagt, ob sie klein
sind, wie sie es nativ sind, und mit der alten Breite antwortet die Bibliothek von macOS, unter Linux
interpretiert, `false`, wo natives Rust `true` antwortet. Unter Linux ändert sich nichts.

### `Instant` mit einer eigenen Uhr

`clock_gettime` beantwortete jede Uhr mit der Systemzeit, ein `Instant` folgte also der Wanduhr und
konnte zurückgehen, wenn die Uhr gestellt wurde. Nur `CLOCK_REALTIME`, die Nummer 0 unter Linux und
unter macOS, liest jetzt die Systemzeit. Jede andere Uhr zählt ab dem Beginn der Anfrage, beginnend
bei einem Tag, sodass ein `Instant` um bis zu einen Tag zurückgesetzt werden kann, wie nativ auf
einer Maschine, die einen Tag lang gelaufen ist.

### Eine frische Installation, gemessen

Die Roadmap verlangt Zahlen zum Vergleichen: die Installation aus einer frischen Umgebung und,
getrennt voneinander, die erste Anfrage nach dem Start des Servers, die erste Anfrage nach einer
Änderung und wiederholte Anfragen der vorbereiteten Seite, wobei die einmalige Einrichtung gesondert
ausgewiesen wird. Die Phase `install` von `measure.py` tut das. Der Agent „Rusterpret Debugger“
prüfte ihre erste Fassung, bevor eine Zahl aus ihr übernommen wurde, und fand fünf Dinge, die ihre
Zahlen unmöglich nachrechenbar gemacht hätten:

- Sie baute das Programm und startete die ältere Version, bevor sie begann, was die Caches aufwärmte
  und ein zweites Programm brauchte. Außerdem gab sie dem Server die Umgebung der Sitzung, in der
  `RUSTERPRET_TARGET` oder `RUSTERPRET_GATE` gesetzt sein konnten. Die Phase baut jetzt nichts, und
  jeder Schritt und der Server bekommen die bereinigte Umgebung.
- Sie sah die Antworten nicht an: Die erste und die unveränderten Anfragen warfen den Body weg, und
  die „Änderung“ war ein Kommentar, der alte und der neue Body waren also beide `16`. Jede Antwort
  wird jetzt auf ihren Status, ihre Version, die Art ihrer Vorbereitung und ihren Body geprüft, jede
  Änderung ist ein neuer Wert, und jede Antwort ist eine Zeile einer Rohdatei.
- Der erste Start enthielt die Vorbereitung der Standardbibliothek, und die Zeit eines Neuladens
  begann, bevor die Datei geschrieben war. Beides ist jetzt getrennt.
- Der Median war der obere der beiden mittleren Werte, die Methode des p95 war nicht genannt, und
  die Toolchain stand fest im Skript und fehlte im Bericht. Der Median ist jetzt
  `statistics.median`, der Bericht nennt die Methode des p95, `rustc -vV`, den Commit und die Quelle
  der Beispiele.
- Auf einem System ohne `/proc`, wie macOS, wäre das Skript beim ersten anderen Prozess
  abgebrochen: Ein Attribut und eine Methode hatten denselben Namen. Das ist korrigiert, und ein
  Probelauf führte unter Linux den Weg aus, den macOS nimmt.

### Tests

80 Tests, zwei mehr als in 0.1.6:

- `reductions_over_vector_lanes_answer_like_native_rust` führt `tests/programs/lanes.rs` aus, das
  Vektoren von sechs Ganzzahltypen mit `vmaxvq` und `vminvq` auf `aarch64` und anderswo mit
  Iteratoren reduziert und `is_ascii` abfragt. Für `aarch64-apple-darwin` unter Linux interpretiert,
  stimmt es bei jeder Stichprobe mit dem nativen Lauf auf x86_64 überein.
- `instant_follows_a_clock_of_its_own_like_native_rust` vergleicht mit nativem Rust, dass ein
  `Instant` nicht die Systemzeit ist, dass es über viele Ablesungen nicht zurückgeht und dass es um
  eine Minute zurückgesetzt werden kann. Mit der alten Uhr weicht die erste Antwort ab.
- Geändert: `files_answer_like_native_rust` ändert die Fehlernummern der nativen Ausgabe in die von
  macOS, wenn der Schalter ein Ziel von Apple nennt. `files.rs` öffnet außerdem unter Linux auf
  x86_64 in seinem Fall 17 eine Datei mit `O_LARGEFILE`. `process.rs` setzt die Schlüssel der
  Thread-Bibliothek zuerst auf den größten Wert und sagt, ob sie klein sind.
- `testctl.py` hat einen neuen Bereich, `foreign-target`, in `nightly` und `full`: alle Tests mit
  `RUSTERPRET_TARGET=aarch64-apple-darwin`. Ein Test wird mit seinem Grund ausgelassen, weil er
  Vektorcode von x86_64 mit dem nativen Lauf auf x86_64 vergleicht. Der Test, der den Aufruf zum
  Auflisten eines Ordners nennt, lief dort ebenfalls, sobald `open` beantwortet war, und wird nicht
  mehr ausgelassen.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` gemessen, je drei Läufe, außer der
Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf pro Version, nach
demselben Start der Maschine wie die Zahlen von 0.1.1 bis 0.1.6. Der Benchmark, die ersten Starts
und die Phasen `pause` und `pages` liefen abwechselnd gegen `rusterpret` 0.1.6, wie von crates.io
installiert. Für die vier Wege der Schnittstelle und für die Messung `endurance` sind die Zahlen
von 0.1.6 die aus seinem eigenen Abschnitt, am Tag zuvor gemessen. Andere Prozesse verbrauchten
während jedes Laufs, der sie zählt, 0.02 bis 0.04 Prozessoren. Ein Vergleich wurde danach mit einem
eigenen Programm gemessen: die Anfrage auf eine wiederverwendete Version, nebeneinander. Die Zahlen
stehen mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine frische Installation unter Linux** braucht 41 bis 44 Sekunden einmalige Einrichtung:
  rustup in 0.7 s, die Toolchain von 1.5 GB in 19 bis 22 s, `cargo install` in 6.6 bis 6.7 s und
  die Standardbibliothek in 14.2 bis 14.5 s beim ersten Start. Die erste Anfrage danach dauert 106
  bis 111 ms.
- **Arbeiten mit dem installierten Befehl:** Nach einem Start des Servers mit der vorbereiteten
  Bibliothek dauert die erste Anfrage 29.3 bis 29.7 ms bei `examples/calculator.rs` und 46.9 bis
  47.2 ms bei Seite und Modul von `examples/vorgaenge`. Eine unveränderte Anfrage dauert 0.27 bis
  0.29 ms und 0.37 bis 0.50 ms, die erste Anfrage nach einer Änderung 6.0 bis 6.2 ms und 22.0 bis
  22.7 ms, gezählt ab dem Ende des Speicherns, mit einem Client in Python.
- **Seiten antworten so schnell wie in 0.1.6.** Eine Anfrage nach einer Änderung, `fib(27)`, das
  Schrittlimit, der Start, die Ablage und die vier Wege der Schnittstelle dauern so lange wie in
  0.1.6, die Vorbereitungen von `endurance` so lange oder etwas kürzer, und der Speicher ist
  derselbe. Eine Zeile lag in jedem Lauf des Benchmarks höher, eine Anfrage auf eine
  wiederverwendete Version einer Seite mit 7 Zeilen, 0.161 bis 0.204 ms gegenüber 0.142 bis
  0.160 ms. Nebeneinander, in vier Runden mit 5,000 Anfragen, war 0.1.7 in zwei Runden langsamer
  und in zwei schneller.
- **Drei Testprogramme waren in jedem Lauf schneller,** bei denselben Schritten: `math.rs` um 2.2
  bis 5.5 Prozent, `integers.rs` um 0.4 bis 2.0 Prozent und `abstractions.rs` um 0.2 bis 12.1
  Prozent. Nichts von dem, was sie ausführen, hat 0.1.7 geändert.
- **Das Programm ist 1.6 Prozent größer:** 1,359,824 Bytes statt 1,338,992, gebaut in 6.58
  Sekunden statt 6.46. Der erste Start mit leerem Cache-Ordner dauert 14.57 bis 14.74 s, bis die
  Adresse ausgegeben wird, wie zuvor.

### Überprüfung von 0.1.7

- 80 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 79 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron.
- Neue und geänderte Tests gegenüber 0.1.6: die zwei neuen Tests und die Änderungen, die oben
  aufgeführt sind. Alle vergleichen mit nativem Rust: `lanes.rs` und `instant.rs` mit denselben
  Funktionen, nativ aufgerufen, `files.rs` und `process.rs` mit eigenen nativen Programmen.
- `uv run --no-project testctl.py full` lief auf einer isolierten Kopie von Commit `4086c12` durch,
  dessen Code der veröffentlichte Code ist, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt:
  Formatierung und Lint des Programms und des Fuzz-Pakets, die 80 Tests, dieselben Tests mit der
  Standardbibliothek von macOS, unter Linux interpretiert (79 bestanden, einer mit seinem
  Grund ausgelassen), die Prüfung mit dem offiziellen TypeScript-Client für MCP (33 Prüfungen über
  jeden Transport), der vertiefte Zufallslauf mit dem neuen Seed 1796141905 und 20,000 Runden, drei
  Minuten Fuzzing für jedes der vier Ziele (in diesem Budget nichts gefunden) und `cargo package`.
  Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, weil das Skript in `src/`
  kein `unsafe`, keine Atomics und kein `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein
  Zeitplan ist nicht eingerichtet, und der Lauf sagt das.
- Eine unabhängige Prüfung durch den Agenten „Rusterpret Debugger“ über echtes HTTP, mit einem
  eigenen Build auf `0db80f3`, dessen Code der veröffentlichte Code ist: eine frische Installation
  mit leerem `CARGO_HOME` und `RUSTUP_HOME`, die erste Seite des README, eine Änderung des Moduls
  von `examples/vorgaenge` mit einem Typfehler und seiner Korrektur, wiederverwendete Versionen und
  ein Neustart, das Speichern von `examples/ablage` mit zwei Formularen, an der Sperre angehalten,
  ein wiederholtes Formular, ein Neustart, ein schreibgeschützter Ordner und `--api`, dasselbe
  Speichern mit der Standardbibliothek von macOS, unter Linux interpretiert, `WouldBlock` mit der
  Nummer 35 für macOS und 11 für Linux, und 20 Zeilen der Rohdateien der Phase `install`, aus denen
  sie Median und p95 einer Tabellenzeile nachrechnete. Alle sieben Kriterien bestanden.
- Die Messungen liefen mit `measure.py` auf dem Code, der veröffentlicht wird, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war, und lieferte
  das Ergebnis, das die Tabelle nennt. Der erste Start des installierten Befehls dauerte dort 17.8 s,
  während `testctl.py full` daneben lief. Eine Zeile wurde nicht wiederholt: das Öffnen einer Seite
  im Browser, weil der Browser dieser Maschine keine lokalen Adressen öffnen darf.
- Auf einem Mac hat der Inhaber `cargo test` des Kandidaten `9396fd0` ausgeführt, dessen Code der
  veröffentlichte Code ist, auf einem Mac des Inhabers mit Apple Silicon: 82 Tests, 77 bestanden,
  3 fehlgeschlagen, 2 ignoriert.
  `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` liest `/proc/locks`, das
  macOS nicht hat. `documents_and_installer_stay_in_step` schlug wie unter Linux fehl, weil dieser
  Commit mitten in einer Übersetzungsrunde lag. Und
  `pages_lists_what_answers_and_follows_no_link_to_a_folder` bekam 400 statt 404 für `/UP`, weil das
  Dateisystem des Mac Groß- und Kleinschreibung nicht unterscheidet (siehe „Noch nicht
  unterstützt“). Die Korrekturen kommen in 0.1.8.
- Nicht ausgeführt: der Rest der Prüfung auf einem Mac, alles unter Windows, ein echter Browser, ein
  an den MCP-Server angeschlossenes Produkt mit einem Assistenten, die Phasen `written` und `long`
  von `measure.py`, eine Messung über mehrere Stunden, mehr als vier Clients gleichzeitig, ein
  Speichern auf einer Platte ohne bewegliche Teile oder auf einem Netzwerkdateisystem.

### Veröffentlichung von 0.1.7

Veröffentlicht am 2026-12-01: der Commit `5131bab` mit dem Tag `v0.1.7` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.7 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.7 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 9.2 Sekunden, der Build 7.4 Sekunden. Der erste Start des installierten Befehls dauerte 15.3 Sekunden, bis die Adresse ausgegeben wurde, mit der Vorbereitung der Standardbibliothek. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/` aus einem frischen Klon: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,359,928 Bytes, 104 mehr als der Build im Checkout. Dem wurde nicht nachgegangen.
- Speichern mit dem installierten Befehl: Auf einer Kopie von `examples/ablage/` beantwortete er das Formular für A-101 mit `303 See Other` und `Location: /vorgaenge?erledigt=A-101`, schrieb `A-101` in `.daten/erledigt.txt` und zeigte A-101 als erledigt, nachdem er mit SIGINT gestoppt und erneut gestartet worden war. Als `.daten` schreibgeschützt war, wurde das Formular für A-102 mit 500 und `Permission denied (os error 13)` beantwortet, und die Liste und die Datei blieben, wie sie waren. Mit `--api` gestartet, wurde dasselbe Formular mit 501 beantwortet.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.6 enthielt, ersetzte es in 7.9 Sekunden durch 0.1.7. Der erste Start danach bereitete die Standardbibliothek erneut vor und gab nach 15.4 Sekunden seine Adresse aus, und er lieferte für `hello.rs` `42`. Der Ordner von 0.1.6 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.7. 29.2 Sekunden insgesamt, 7.6 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `5131bab` mit dem Tag `v0.1.7`, bestand `cargo test` mit 80 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert. Die Schnittstelle für Programme hat sich in 0.1.7 nicht geändert und wurde mit dem installierten Befehl nicht ausprobiert. Auf dem Mac führt der Inhaber den Installer als nächsten Schritt der Prüfung von Hand aus.

### In 0.1.7 noch nicht unterstützt

Alles, was für 0.1.6 aufgeführt ist, gilt weiterhin, außer „Nur Linux“: Die Aufrufe von macOS für
Dateien werden jetzt beantwortet und so geprüft, wie dieser Abschnitt sagt. Für die zweite
Plattform:

- **Auf einem Mac nur durch die eigenen Tests geprüft.** Die Aufrufe von macOS sind mit seiner
  Standardbibliothek geprüft, unter Linux interpretiert, und der Inhaber hat die Tests eines
  Kandidaten auf einem Mac ausgeführt, von denen drei fehlschlugen. Wie schnell ein Mac ist und ob
  der Installer dort funktioniert, ist offen, bis der Inhaber den Rest der Prüfung meldet.
- **Eine Adresse auf einem Dateisystem, das Groß- und Kleinschreibung ignoriert.** Auf einem Mac,
  dessen Dateisystem Groß- und Kleinschreibung standardmäßig nicht unterscheidet, findet die Adresse
  `/UP` die Seite `UP.RS`, die die Liste der Seiten ohne Adresse nennt, und ebenso würde `/INDEX`
  `index.rs` finden. Der Quelltext einer Seite wird weiterhin nie ausgeliefert.
- **Dreizehn Fehlernummern werden zwischen Linux und macOS übersetzt,** die der Aufrufe für Dateien,
  die die beiden Systeme verschieden nummerieren. Jede andere Nummer geht unverändert durch, was nur
  zählt, wenn die Bibliothek von macOS unter Linux interpretiert wird.
- **Ein Test braucht Linux:** Der Test, der zweimal gleichzeitig speichert, liest `/proc/locks`, um
  zu sehen, dass beide Anfragen auf die Sperre warten. macOS hat kein `/proc`.

### Fehler in 0.1.7 und was sie gelehrt haben

- **Ein Entwurf, der nie gebaut wurde.** Die Aufrufe von macOS für Dateien wurden am 2026-11-30 im
  Worktree des Zweigs für die Plattform geschrieben und dort gelassen, weder committet noch
  kompiliert, als diese Sitzung endete. Gefunden wurden sie, weil die Notizen dieser Sitzung gelesen
  wurden, bevor irgendeine Arbeit begann, nach der Regel aus 0.1.0. Zum ersten Mal gebaut,
  kompilierte der Entwurf, und der erste Lauf der Aufrufe von macOS für Dateien unter Linux fand
  sofort seinen ersten Fehler: Die Fehlernummer wurde für die Seite übersetzt, aber ihr Text wurde
  bei Linux mit der Nummer von macOS erfragt, sodass `ENOTEMPTY` „Object is remote“ lautete. Regel:
  Eine Nummer, die von einem System ins andere wechselt, wird in beide Richtungen übersetzt, und der
  Vergleich zeigt die Nummer und den Text.
- **Eine Messung, die ihre Antworten nicht ansah.** Die erste Fassung der Phase `install` maß die
  Zeit von Anfragen, warf die Bodys weg und änderte einen Kommentar, ein falscher Body wäre also
  gemessen worden, als wäre er richtig. Die Prüfung durch den Agenten „Rusterpret Debugger“ fand
  das, bevor eine Zahl aus der Phase übernommen wurde. Regel: Eine Messung prüft jede Antwort, die
  sie misst, hält sie als Rohzeile fest, und eine Änderung, die sie misst, ändert einen Wert.
- **Ein Weg für ein anderes System, der nie lief.** Der Ausweichweg von `measure.py` für Systeme
  ohne `/proc` wäre beim ersten anderen Prozess abgebrochen, weil ein Attribut und eine Methode
  denselben Namen hatten. Er wurde für den Mac geschrieben und nie ausgeführt. Regel: Ein Weg, der
  für eine andere Plattform geschrieben ist, wird einmal auf dieser ausgeführt, nachgestellt, bevor
  er als funktionierend beschrieben wird.
- **Derselbe Fehler noch einmal, am selben Tag.** Die Optionen, die einen Versuchslauf der Phase
  `install` verkleinern, setzen ein Attribut `starts`, und `starts` ist auch eine Phase. Der
  Versuchslauf führte nur `install` aus, deshalb war die Messung für die Veröffentlichung der erste
  Lauf, der die Phase `starts` verlangte, und sie endete dort mit einem `TypeError`, nach
  `benchmarks` und `pause`, die sie behalten hatte. Die Anzahlen heißen jetzt anders, die übrigen
  Phasen liefen noch einmal ab dem Beginn von `starts`, und `measure.py` prüft, bevor es beginnt,
  dass jede verlangte Phase eine Methode ist. Regel: Ein Fehler, der gerade an einer Stelle
  korrigiert wurde, wird in der ganzen Datei gesucht, und eine Prüfung, die ihn findet, läuft vor
  der langen Arbeit.
- **Eine Übersetzung, die Linux veränderte.** Die erste Fassung der Tabelle der Flags übersetzte
  jedes `open`, auch unter Linux für Linux, ein Flag außerhalb der Tabelle, das 0.1.6 weitergab,
  hätte die Anfrage also mit 501 beendet. Gefunden wurde das, weil die Änderung vor der Messung noch
  einmal gelesen wurde, und Fall 17 von `files.rs` öffnet jetzt eine Datei mit einem solchen Flag.
  Regel: Eine Übersetzung zwischen zwei Systemen tut nichts, wenn sie dasselbe System sind.
- **Eine Breite, von einer Plattform abgelesen.** Der Schlüssel der Thread-Bibliothek wurde mit der
  Breite von Linux geschrieben. Die Tests bestanden mit der Bibliothek von macOS, weil ihre Schlüssel
  vorher null waren. Regel: Ein Wert, den der Interpreter für das System schreibt, hat die Breite des
  Ziels, und ein Test füllt den Speicher, in den er geschrieben wird, vorher mit etwas anderem als
  null.

## 0.1.6 (2026-11-30)

0.1.6 lässt eine Seite behalten, was ihr geschickt wird. Eine Seite liest und schreibt mit `std::fs`
Dateien unterhalb des Ordners, den der Server ausliefert, und was sie geschrieben hat, ist bei der
nächsten Anfrage und nach einem Neustart des Servers da. `examples/ablage/` markiert Vorgänge mit
einem Formular als erledigt und hält sie in einer Datei fest. Zwei Clients, die gleichzeitig senden,
bekommen ihre Bestätigung beide erst, wenn ihr Vorgang gespeichert ist, ein zweimal gesendetes
Formular speichert seinen Vorgang einmal, die Liste zeigt beide Vorgänge, nachdem der Server hart
beendet und wieder gestartet wurde, und ein Schreiben, das fehlschlägt, wird mit seinem Grund
beantwortet, während die zuvor gespeicherte Liste lesbar bleibt. 0.1.6 korrigiert außerdem, was eine
Anfrage bekommt, die eintrifft, während ihre Seite vorbereitet wird und gerade ein Modul der Seite
gespeichert wurde, und die 503 an der Frist einer Vorbereitung sagt jetzt, wie lange die Anfrage auf
einen freien Analyseprozess gewartet hat. Die Operationen der Schnittstelle für Programme sind
unverändert. 0.1.6 wurde unter Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04) und ist weder auf einem Mac noch unter Windows gelaufen.

### Was zum Speichern fehlte

0.1.5 verarbeitete ein Formular und behielt nichts. Die kleinste Seite, die einen Vorgang speichert,
zeigte, was fehlte: `std::fs::write` endete bei seinem ersten Aufruf der C-Bibliothek, `open64`,
mit 501. Sonst fehlte für das Beispiel nichts. Das Anlegen des Ordners, die Sperre, die neue Datei,
das Umbenennen und `sync_all` sind gewöhnliche Funktionen der Standardbibliothek, und der
Interpreter führt die Bibliothek aus ihrer MIR aus. Was ihm fehlte, waren die Aufrufe, die die
Bibliothek für Dateien an das System richtet.

Drei andere Wege wurden erwogen und nicht gewählt:

- **Ein eigener Speicher von Rusterpret,** eine Funktion, die eine Seite mit einem Schlüssel und
  einem Wert aufruft. Eine Seite, die ihn verwendet, kompiliert nativ nicht mehr, und jede Seite der
  Tests wird mit derselben, von `rustc` gebauten Datei verglichen.
- **Eine Datenbank wie SQLite.** Sie ist eine in C geschriebene Bibliothek, und der Interpreter führt
  keinen fremden Code aus.
- **Ein Wert, den der Server zwischen zwei Anfragen behält.** Er ist bei einem Neustart verloren, und
  ein `static` beginnt in jeder Anfrage mit seinem Anfangswert.

Deshalb beantwortet 0.1.6 die Aufrufe, die die Standardbibliothek für Dateien macht, und das Format
der Daten, die Sperre und was ein Vorgang ist, bleiben im Rust-Code der Seite.

### Dateien in einer Seite

Der Interpreter beantwortet 15 Funktionen der C-Bibliothek, die `std::fs` unter Linux aufruft:
`open64`, `read`, `write`, `close`, `fsync`, `fdatasync`, `flock`, `lseek64`, `ftruncate64`,
`statx`, `mkdir`, `rmdir`, `unlink`, `rename` und `fcntl` für das, was die Bibliothek davon verlangt.
Er beantwortet sie mit denselben Operationen der Standardbibliothek des Servers selbst, ein Fehler
hat also den Code und den Text, den das System liefert, wie in einem nativen Programm. Was eine Seite
damit verwenden kann:

- `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`, `File::create_new`,
  `OpenOptions` mit `append`, `truncate`, `create` und Lesen und Schreiben zugleich, `Read`,
  `Write` und `Seek` auf einer Datei, `BufReader` und `BufWriter`, `set_len`, `try_clone`
- `fs::metadata` und `File::metadata`: die Länge, die Art, die Rechte und die Zeiten
- `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`, `fs::rename`
- `sync_all` und `sync_data`, für eine Datei und für einen Ordner
- `File::lock`, `lock_shared`, `try_lock`, `try_lock_shared` und `unlock`

Eine Anfrage hat ihre eigene Tabelle offener Dateien. Die Nummern beginnen bei 3, wie in einem neuen
Prozess, höchstens 1,021 Dateien sind gleichzeitig offen, und jede noch offene Datei wird geschlossen,
wenn die Anfrage endet, auch nach einer Panic oder an einem Limit. Eine Sperre, die die Anfrage hält,
endet mit ihr.

**Eine Seite erreicht die Dateien unterhalb ihres Ordners.** Ein relativer Pfad beginnt bei dem
Ordner, den der Server ausliefert, auch für eine Seite in einem Unterordner, oder beim Ordner der
Datei, wenn der Server eine einzelne Datei ausliefert. Ein Pfad, der hinausführt, mit `..`, als
absoluter Pfad oder über einen symbolischen Link, beendet die Anfrage mit 501, wie alles andere, was
der Interpreter nicht ausführt, und die Antwort nennt den Pfad:

```text
rusterpret: runtime error in `run`: the program reached the file "../outside.txt", which lies outside the served folder: a page reaches only files below its folder
```

Ein Pfad innerhalb des Ordners wird so aufgelöst, wie das System ihn auflöst: Vor jedem `..` wird
der bis dahin erreichte Ordner nachgeschlagen, `missing/../file` wird also nicht gefunden, und
`file.txt/` ist kein Ordner, wie in einem nativen Programm. Einem symbolischen Link innerhalb des
Ordners wird gefolgt, auch einem, dessen Ziel noch nicht existiert, solange das Ziel im Ordner liegt.
Eine Datei, die weder eine reguläre Datei noch ein Ordner ist, etwa eine Named Pipe, wird mit 501
gemeldet, wenn die Seite sie öffnet.

Der Server liefert keine Datei aus, deren Pfad einen Teil hat, der mit einem Punkt beginnt. Eine
Seite hält ihre Daten deshalb in einem Ordner wie `.daten`, den ein Browser nicht abrufen kann.

### Dateien, solange die Schnittstelle eingeschaltet ist

Solange die Schnittstelle für Programme eingeschaltet ist, mit `--api` oder mit `rusterpret mcp`,
wird eine Seite nur aus Dateien kompiliert, die die Schnittstelle selbst lesen kann: nur aus der
ausgelieferten Datei, wenn der Server eine einzelne Datei ausliefert, sonst aus den Dateien
unterhalb des Ordners, deren Namen und Ordner nicht mit einem Punkt beginnen. Diese Regel aus 0.1.2
hindert ein Programm, das Seiten schreibt, daran zu lesen, was der Mensch ihm nie gezeigt hat, etwa
`.env` oder `.git`. Eine laufende Seite, die Dateien liest, hätte sie umgehen können, deshalb gilt
dieselbe Regel jetzt für `std::fs`: Solange die Schnittstelle eingeschaltet ist, beendet ein Pfad
mit einem Teil, der mit einem Punkt beginnt, die Anfrage mit 501:

```text
rusterpret: runtime error in `run`: the program reached the file ".env", which the interface for programs may not read: while that interface is on, a page reaches only the files the interface reaches, the served file alone or the files below the served folder whose names and folders do not start with a dot
```

Liefert der Server eine einzelne Datei aus, liest die Schnittstelle nur diese Datei, und solange sie
eingeschaltet ist, erreicht auch eine laufende Seite nur diese Datei, nicht die übrigen Dateien ihres
Ordners. `examples/ablage` hält seine Daten in `.daten` und speichert mit `rusterpret serve`. Mit
eingeschalteter Schnittstelle beantwortet es ein Formular mit dieser 501. Eine Seite, die auch über
die Schnittstelle speichern soll, hält ihre Daten in einem Ordner ohne Punkt, den der Server dann
auch an einen Browser ausliefert. Ohne die Schnittstelle erreicht eine Seite jede Datei unterhalb
des Ordners.

### Das Beispiel: Vorgänge, die erledigt bleiben

`examples/ablage/` hat zwei Dateien. `vorgaenge.rs` listet unter `/vorgaenge` drei Vorgänge auf,
jeden offenen mit einem Button „Erledigt“, und speichert einen Vorgang in `pub fn post`.
`speicher.rs` hält die Nummern der erledigten Vorgänge in `.daten/erledigt.txt` fest, eine pro
Zeile. So wird ein Vorgang gespeichert:

1. `create_dir_all(".daten")`, danach `File::lock` auf `.daten/sperre`. Eine zweite Anfrage wartet
   hier, bis die erste fertig ist.
2. Die Liste lesen. Steht der Vorgang darin, aufhören: Ein zweimal gesendetes Formular speichert
   nichts ein zweites Mal.
3. Die ganze Liste in eine neue Datei `.daten/erledigt.txt.neu` schreiben, sie mit `sync_all`
   sichern und mit `rename` über die Liste legen. Danach `sync_all` des Ordners, damit das
   Umbenennen auf der Platte steht.
4. Erst dann gibt `post` `303 See Other` mit `Location: /vorgaenge?erledigt=A-101` zurück. Der
   Server sendet eine Antwort, wenn die Funktion zurückgekehrt ist, der Browser bekommt die
   Bestätigung also, nachdem der Vorgang gespeichert ist.

Lesen braucht keine Sperre. Das Umbenennen ersetzt die Liste in einem Schritt, ein Leser sieht also
die alte Liste oder die neue, nie einen Teil. Schlägt ein Schritt fehl, antwortet `post` mit 500 und
dem Grund, und die gespeicherte Liste bleibt, wie sie war, denn sie wird immer nur durch eine
vollständige neue ersetzt.

Die Sperre ist nötig, weil der Server jede Anfrage auf einem eigenen Thread ausführt, jede mit ihrem
eigenen Interpreter. Zwei Anfragen, die gleichzeitig speichern, würden beide die alte Liste lesen,
und das zweite Umbenennen würde den Vorgang der ersten verwerfen. Eine mit `flock` genommene Sperre
gehört zu einer offenen Datei, zwei Anfragen desselben Servers schließen einander also aus, wie es
zwei Prozesse täten.

### Eine Anfrage nach der Änderung eines Moduls

Neuer Inhalt einer Seite wird einmal vorbereitet. Anfragen, die während der Vorbereitung eintreffen,
warten darauf und teilen ihr Ergebnis (`X-Rusterpret-Prepared: shared`). Ob eine Anfrage auf eine
laufende Vorbereitung warten durfte, entschied allein der Text der Seite. Das Ergebnis hängt aber
auch von den Modulen und eingebundenen Dateien der Seite ab, und ein wiederverwendetes Ergebnis wird
gegen sie geprüft, ein geteiltes wurde es nicht. Die Prüfung von 0.1.4 hat es gefunden: Die Analyse
einer Seite `a.rs` mit `mod shared;` wurde angehalten, `shared.rs` wurde mit `2` statt `1`
gespeichert, und eine Anfrage, die nach dem Speichern kam, bekam `1`, Version 1, `shared`. Erst die
Anfrage danach bekam `2`. 0.1.4 und 0.1.5 haben diesen Fehler.

Wenn die Vorbereitung endet, prüft eine wartende Anfrage jetzt die Dateien, aus denen ihr Ergebnis
gebaut wurde. Hat sich eine davon geändert, nimmt die Anfrage das Ergebnis nicht und fragt die Seite
erneut an: Die erste der wartenden Anfragen startet eine neue Vorbereitung, die anderen warten
darauf. Eine Anfrage prüft das einmal, denn die Vorbereitung, auf die sie dann wartet, hat nach
ihrem Eintreffen begonnen, ihr Ergebnis ist also nie älter als die Anfrage. Die Anfrage, die die
erste Vorbereitung gestartet hat, bekommt weiter deren Ergebnis, denn sie kam vor dem Speichern. Ein
Ausfall des Compilerprozesses erreicht weiterhin jede wartende Anfrage ohne neue Vorbereitung, denn
ein solches Ergebnis verzeichnet keine Dateien.

### Die Meldung an der Frist einer Vorbereitung

Die Frist einer Vorbereitung, 30 Sekunden oder `--analysis-limit`, umfasst das Warten auf einen
freien Analyseprozess und die Analyse zusammen, und höchstens vier Analysen laufen gleichzeitig. War
die Frist erreicht, sagte die 503, die Analyse der Seite habe länger gedauert als die Frist, auch
bei einer Seite, die 2.6 von 3 Sekunden auf einen freien Prozess gewartet hatte. Auch das hat die
Prüfung von 0.1.4 gefunden. Die 503 nennt jetzt beide Teile, zum Beispiel
`p4.rs was not prepared within the limit of 3 s: 2624 ms went to waiting for a free analysis process and 381 ms to the analysis, which was stopped`.
Ist die Frist schon vorbei, wenn ein Prozess frei wird, wird die Seite nicht analysiert, der Prozess
geht in den Vorrat zurück, statt beendet zu werden, und die 503 sagt, dass innerhalb der Frist kein
Analyseprozess frei wurde. Noch kein Test hat diese letzte Meldung
erreicht: Im Test wurde jedes Mal vor Ablauf der Frist ein Prozess frei. Das README sagte an zwei
Stellen, die Frist sei die Zeit einer Analyse; jetzt nennt es auch das Warten.

### Tests

78 Tests, sechs mehr als in 0.1.5:

- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` liefert `examples/ablage/`
  aus und kompiliert es in das Testprogramm. Der Test hält die Sperre des Speichers selbst, sendet
  `A-101` und `A-103` gleichzeitig und wartet, bis `/proc/locks` zeigt, dass beide Anfragen des
  Servers auf diese Sperre warten. Dann hat keine von beiden eine Antwort, und nichts ist
  gespeichert. Wenn der Test die Sperre freigibt, bekommen beide 303, und jeder Client findet seinen
  Vorgang in der Datei in dem Moment, in dem seine Antwort eintrifft. Danach folgen die Bestätigung,
  dasselbe Formular noch einmal (303, und die Datei behält zwei Zeilen), der Server, hart beendet und
  auf demselben Port mit demselben Ordner wieder gestartet, die Liste ohne Parameter (A-101 und
  A-103 erledigt, A-102 offen), der Ordner der Daten schreibgeschützt gemacht und A-102 gesendet
  (500 mit `Permission denied (os error 13)` und ohne `X-Rusterpret-Error`, die Liste lesbar und die
  Datei unverändert) und A-102 noch einmal gesendet, sobald der Ordner beschreibbar ist, womit der
  Vorgang gespeichert wird. Jede Antwort wird mit dem verglichen, was dieselben Funktionen nativ für
  einen eigenen Ordner zurückgeben.
- `files_answer_like_native_rust` führt `tests/programs/files.rs`, 22 Fälle mit Dateien, als natives
  Programm in einem eigenen Ordner und als Seite aus, zweimal hintereinander, und vergleicht den
  Text: Ordner, Lesen und Schreiben, fehlende Dateien, `create_new`, Anhängen, Umbenennen, Entfernen,
  Metadaten, Sperren, Positionieren und `set_len`, `sync_all` einer Datei und eines Ordners, 200,000
  Bytes, gepufferte Zeilen, ein als Datei gelesener Ordner, `try_clone`, Schreiben in eine zum Lesen
  geöffnete Datei, ungültiges UTF-8, `..` und ein Schrägstrich am Ende. Ergebnisse, die Arten der
  Fehler, ihre Codes und ihre Texte stimmen überein.
- `a_page_reaches_files_only_inside_its_folder` liest und schreibt außerhalb des Ordners über `..`,
  einen absoluten Pfad, einen symbolischen Link und einen Link auf eine fehlende Datei und erwartet
  jedes Mal 501 mit dem Pfad und die Datei außerhalb unverändert. Innerhalb des Ordners schreibt er
  mit `..`, mit einem absoluten Pfad und über einen Link auf eine fehlende Datei und erwartet 501 für
  eine Named Pipe. Er prüft außerdem, dass `fs::read_dir` als nicht unterstützt gemeldet wird.
- `a_page_reaches_no_hidden_file_while_the_interface_is_on` startet den Server mit `--api` und
  erwartet 501 mit dem Grund für ein Formular an `examples/ablage` und für das Lesen von `.env`, und
  dass nichts angelegt wird. Eine Seite, die ihre Daten in `daten/` hält, speichert einen Vorgang über
  `run` der HTTP-API mit einem Formular, und die Datei und die Liste zeigen ihn. Ein Server für eine
  einzelne Datei mit `--api` beantwortet eine Seite, die die Datei neben sich liest, mit 501 und eine
  Seite, die sich selbst liest, mit ihrem Text.
- `request_after_a_module_change_never_gets_the_older_module` hält die Analyse von `a.rs` am Gate an,
  speichert `shared.rs`, sendet drei Anfragen und prüft, dass alle drei `2` in Version 2 bekommen,
  eine `fresh` und zwei `shared`, und dass die Anfrage danach `reused` bekommt. Mit dem Code von 0.1.4
  schlägt er fehl.
- `a_saved_waker_resumes_a_pending_future_like_native_rust`: Ein Future beantwortet sein erstes
  `poll` mit `Pending` und behält den Waker, die Seite weckt ihn einmal und pollt erneut. Nativ und
  interpretiert gibt die Seite `first=Pending before=0 after=1 second=Ready(42)` zurück.
- Geändert: `rust_outside_the_scope_is_reported` verwendete das Lesen einer Datei als Beispiel für
  einen Aufruf, der nicht unterstützt wird. Jetzt verwendet er `fs::read_dir`.
  `waiting_for_an_analysis_process_counts_against_the_limit` hält vier Seiten am Gate an, bevor er
  die fünfte anfragt, wie in der Prüfung, und prüft, dass die 503 der fünften mindestens eine Sekunde
  Warten nennt oder sagt, dass kein Prozess frei wurde.
  `analysis_that_never_ends_is_stopped_at_the_limit` prüft die neue Meldung.
  `a_form_is_posted_redirected_and_confirmed_like_native_rust` erwartet den neuen Satz von
  `examples/formular`, der nicht mehr sagt, dass diese Version nichts speichert.
- Der Benchmark hat drei neue Zeilen für den Speicher. Ein älteres Programm, das nicht speichern
  kann, lässt sie aus.

### Gemessen

Die Zahlen wurden auf der Linux-Testmaschine mit `measure.py` gemessen, je drei Läufe, außer der
Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf pro Version, nach
demselben Start der Maschine wie die Zahlen von 0.1.1 bis 0.1.5. Der Benchmark, die ersten Starts
und die Phasen `pause` und `pages` liefen abwechselnd gegen `rusterpret` 0.1.5, wie von crates.io
installiert. Für die vier Wege der Schnittstelle und für die Messung `endurance` sind die Zahlen
von 0.1.5 die aus seinem eigenen Abschnitt, am selben Tag drei Stunden früher gemessen. Andere
Prozesse verbrauchten während jedes Laufs 0.02 bis 0.07 Prozessoren. Zwei Vergleiche wurden danach
mit eigenen Programmen gemessen: die native Zeit des Speicherns sowie `math.rs` und der Start
nebeneinander. Die Zahlen stehen mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Das Speichern eines Vorgangs dauert 66.4 bis 67.1 ms, und nativ 67.1 ms.** Dieselbe
  `speicher.rs`, mit `rustc -C opt-level=3` kompiliert und in einem Ordner auf derselben Platte
  aufgerufen, braucht ebenso lange, weil die beiden `sync_all` auf eine Festplatte warten, die sich
  dreht. Ein Formular für einen Vorgang, der schon gespeichert ist, dauert 0.47 bis 0.50 ms, die
  Liste 0.40 bis 0.43 ms.
- **Seiten antworten so schnell wie in 0.1.5.** Eine Anfrage nach einer Änderung dauert 6.37 bis
  6.61 ms gegenüber 6.43 bis 6.54 ms bei einer Seite mit 7 Zeilen und 36.65 bis 37.18 ms gegenüber
  36.29 bis 36.84 ms bei 196 Zeilen, die vier Wege der Schnittstelle dauern so lange wie zuvor oder
  kürzer, und `fib(27)` und das Schrittlimit so lange wie zuvor.
- **Drei der elf Testprogramme sind in jedem Lauf langsamer:** `math.rs` um 4.1 bis 7.1 Prozent und
  `integers.rs` um 1.1 bis 3.5 Prozent bei denselben Schritten, und `system.rs` um 0.8 bis 3.2
  Prozent. Keines davon öffnet eine Datei. `math.rs` wurde noch einmal nebeneinander gemessen:
  Derselbe Quellcode von 0.1.5, in einem Checkout gebaut, war schon 2.6 bis 4.0 Prozent langsamer
  als das installierte 0.1.5, und 0.1.6 lag 1.5 bis 4.3 Prozent über diesem Build. Ein Versuch, der
  den Code für Dateien aus der Funktion auslagerte, die die Aufrufe der Bibliothek beantwortet, war
  noch langsamer und wurde nicht übernommen.
- **Der Prozessstart liegt im Benchmark etwa 0.46 ms höher,** 7.24 bis 7.39 ms gegenüber 6.79 bis
  6.93 ms. Nebeneinander gestartet, ohne die Schritte, die der Benchmark vor jedem Start ausführt,
  dauern beide gleich lange, 6.37 bis 6.52 ms gegenüber 6.34 bis 6.48 ms. Der Unterschied im
  Benchmark ist nicht erklärt.
- **Der Speicher ist derselbe** in `endurance`: Der Server belegte 45.2 bis 46.0 MiB mit vier
  Clients, und alle Prozesse zusammen erreichten 593 MiB gegenüber 598 MiB. Mit 24 Seiten belegt der
  Server auf 0.1 MiB genau dasselbe. Im Benchmark belegte der Server 1.7 bis 1.9 MiB weniger als der
  von 0.1.5.
- **Das Programm ist 1.4 Prozent größer:** 1,338,992 Bytes statt 1,321,072, gebaut in 6.46 Sekunden
  statt 6.37. Der erste Start bereitet die Standardbibliothek in 14.44 bis 14.74 s vor, wie zuvor.

### Überprüfung von 0.1.6

- 78 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 77 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron.
- Neue und geänderte Tests gegenüber 0.1.5: die sechs neuen und die vier geänderten, die oben
  aufgeführt sind. Drei der neuen vergleichen mit nativem Rust: das Speichern von `examples/ablage`
  mit denselben Funktionen, im Testprozess aufgerufen, die 22 Fälle von `files.rs` mit einem eigenen
  nativen Programm und der Waker mit derselben Funktion, nativ aufgerufen.
- `uv run --no-project testctl.py full` lief auf einer isolierten Kopie von Commit `00af3ca` durch,
  dessen Code der veröffentlichte Code ist, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt:
  Formatierung und Lint des Programms und des Fuzz-Pakets, die 78 Tests, die Prüfung mit dem
  offiziellen TypeScript-Client für MCP (33 Prüfungen über jeden Transport), der vertiefte
  Zufallslauf mit dem neuen Seed 1796070099 und 20,000 Runden, drei Minuten Fuzzing für jedes der
  vier Ziele (in diesem Budget nichts gefunden) und `cargo package`. Aus einem früheren Lauf
  übernommen: nichts. Übersprungen: Miri und Loom, weil das Skript in `src/` kein `unsafe`, keine
  Atomics und kein `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein Zeitplan ist nicht
  eingerichtet, und der Lauf sagt das.
- Eine unabhängige Prüfung durch eine zweite Sitzung, den Agenten „Rusterpret Debugger“, über echtes
  HTTP mit einem eigenen Build: Auf `c1418e0` bestanden die sechs Kriterien der Abnahme und drei
  weitere. Nach den Korrekturen prüfte sie `f095aaf`, dessen Code der veröffentlichte Code ist: zwei
  Formulare gleichzeitig, an der Sperre angehalten, mit zwei wartenden Anfragen in `/proc/locks`,
  beide erst bestätigt, als sie gespeichert waren, ein wiederholtes Formular, ein hartes Beenden und
  ein Neustart, die Liste ohne Parameter, ein fehlgeschlagenes Schreiben, die Grenzen des Ordners,
  die versteckten Dateien und die einzelne ausgelieferte Datei, solange die Schnittstelle
  eingeschaltet ist, und nach den Anfragen kein übrig gebliebener Dateideskriptor und keine Sperre.
  Alles bestand.
- Die Messungen liefen mit `measure.py` auf dem Code, der veröffentlicht wird, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war, darunter
  `examples/ablage` mit `curl`: gespeichert, mit Strg+C gestoppt, erneut gestartet, ein
  schreibgeschützter Ordner und derselbe Ordner mit `--api`. Eine Zeile wurde nicht wiederholt: das
  Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen Adressen öffnen, die
  Formulare wurden also von `curl` und von den Tests gesendet, die senden, was ein Browser sendet,
  aber nicht von einem Browser.
- Nicht ausgeführt: alles unter macOS, alles unter Windows, ein echter Browser, ein an den
  MCP-Server angeschlossenes Produkt mit einem Assistenten, die Phasen `written` und `long` von
  `measure.py`, eine Messung über mehrere Stunden, mehr als vier Clients gleichzeitig, ein Speichern
  auf einer Platte ohne bewegliche Teile oder auf einem Netzwerkdateisystem.

### Veröffentlichung von 0.1.6

Veröffentlicht am 2026-11-30: der Commit `e4a8895` mit dem Tag `v0.1.6` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.6 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.6 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 8.2 Sekunden, der Build 7.2 Sekunden. Der erste Start des installierten Befehls bereitete die Standardbibliothek in 14.7 Sekunden vor. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/` aus einem frischen Klon: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,343,264 Bytes, 4,272 mehr als der Build im Checkout. Das paketierte Crate, gebaut aus einem Ordner des Checkouts, hat die Größe des Builds im Checkout, also kommt der Unterschied vom Bauen in cargos Ordner heruntergeladener Crates; bei 0.1.5 waren es 120 Bytes. Dem wurde nicht weiter nachgegangen.
- Speichern mit dem installierten Befehl: Auf einer Kopie von `examples/ablage/` beantwortete er das Formular für A-101 mit `303 See Other` und `Location: /vorgaenge?erledigt=A-101`, schrieb `A-101` in `.daten/erledigt.txt` und zeigte A-101 als erledigt, nachdem er mit SIGINT gestoppt und erneut gestartet worden war. Als `.daten` schreibgeschützt war, wurde das Formular für A-102 mit 500 und `Permission denied (os error 13)` beantwortet, und die Liste und die Datei blieben, wie sie waren. Mit `--api` gestartet, wurde dasselbe Formular mit 501 und dem Grund beantwortet, und nichts wurde geschrieben.
- Die Schnittstelle des installierten Befehls: Als `rusterpret mcp` auf einer Kopie von `examples/site` gestartet, antwortete er dem offiziellen TypeScript-Client für MCP mit elf Tools, drei Prompts und den Dateien des Ordners, und `run` gab für `/double` mit `x=21` `42` zurück. Mit `--port` gestartet, nannte das Tool `about` die Adresse, und `curl` bekam dort `42`, während der Client verbunden war.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.5 enthielt, ersetzte es in 7.4 Sekunden durch 0.1.6. Der erste Start danach bereitete die Standardbibliothek erneut vor, in 14.6 Sekunden, und lieferte für `hello.rs` `42`. Der Ordner von 0.1.5 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.6. 28 Sekunden insgesamt, 7.1 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, auf `e4a8895` mit dem Tag `v0.1.6`, bestand `cargo test` mit 78 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert. Dieselbe Prüfung auf einem Mac wurde nicht ausgeführt: Ein Mac-Runner ist für 0.1.7 in Aussicht.

### In 0.1.6 noch nicht unterstützt

Alles, was für 0.1.5 aufgeführt ist, gilt weiterhin, außer dass eine Seite jetzt Daten behalten kann.
Für Dateien:

- **Noch nicht beantwortet,** und mit 501 und dem Namen der Funktion gemeldet: das Auflisten eines
  Ordners (`fs::read_dir`), `fs::copy`, `fs::canonicalize`, das aktuelle Verzeichnis, das Setzen von
  Rechten, das Anlegen von Links und die Standardeingabe.
- **Nichts außerhalb des Ordners,** auch nicht über einen Link und auch nicht, um mit
  `fs::symlink_metadata` einen Link anzusehen, der hinausführt.
- **Nur Linux.** Unter macOS ruft die Standardbibliothek für Dateien andere Funktionen auf (`open`,
  `fstat`, `lseek`), und 0.1.6 beantwortet nur die, die sie unter Linux aufruft.
- **Eine Sperre hat keine Frist.** Eine Anfrage wartet auf eine Sperre, solange eine andere sie hält,
  und Warten zählt keine Schritte, das Schrittlimit beendet es also nicht. Eine Seite, die dieselbe
  Sperre zweimal nimmt, wartet ewig, wie ein natives Programm, und behält ihren Thread des Servers.
  Dasselbe gilt für eine Sperre, die ein anderes Programm der Maschine hält.
- **Die Daten sind Dateien des Ordners.** Der Server sichert sie nicht und ändert ihr Format nicht,
  wenn sich die Seite ändert.

### Fehler in 0.1.6 und was sie gelehrt haben

- **Eine Ablehnung, die wie eine Antwort aussah.** Die erste Fassung beantwortete einen Pfad
  außerhalb des Ordners mit „permission denied“. Ein Programm kann diesen Fehler behandeln, und
  natives Rust liefert einen anderen: Die Seite der Prüfung, die `/definitely/not/here` liest,
  bekommt nativ `NotFound`. Gefunden wurde es, als die Seiten der Prüfung, die Dateien verwenden,
  erneut ausgeführt wurden, bevor irgendetwas als fertig committet war. Ein solcher Pfad beendet die
  Anfrage jetzt mit 501. Regel: Wo Rusterpret bewusst weniger tut als natives Rust, endet die Anfrage
  mit dem Grund, und es antwortet nie mit einem Wert, den natives Rust nicht liefern würde.
- **Ein Versprechen des README wurde gelesen, nachdem der Code geschrieben war.** Dateien für Seiten
  wurden geschrieben, getestet und einmal committet, bevor der Abschnitt des README darüber, was eine
  Seite lesen kann, solange die Schnittstelle eingeschaltet ist, erneut gelesen wurde. Er versprach,
  dass ein Programm, das Seiten über die Schnittstelle schreibt, keine Dateien mit einem Punkt am
  Anfang lesen kann, und die neuen Aufrufe brachen dieses Versprechen für die Zeit, in der eine Seite
  läuft. Gefunden wurde es, als das README auf den neuen Stand gebracht wurde, bevor die Version
  gemessen oder veröffentlicht wurde. Ein Übersetzer fand einen zweiten Fall, als er diesen Satz
  prüfte: Bei einer einzelnen ausgelieferten Datei liest die Schnittstelle nur diese Datei, aber eine
  laufende Seite erreichte jede Datei ohne Punkt im Ordner der Datei, und für eine Datei im
  Home-Verzeichnis ist das das Home-Verzeichnis. Das wurde korrigiert, bevor die Version
  veröffentlicht wurde, und die Messung wurde neu gestartet. Regel: Eine neue Fähigkeit einer
  laufenden Seite wird vor ihrem ersten Commit gegen jeden Satz der Dokumente darüber geprüft, was
  eine Seite erreichen kann.
- **Ein Pfad, nach seinem Text aufgelöst.** Dieselbe erste Fassung löste `..` auf, indem sie den Teil
  davor entfernte. So wurde `missing/../file` geschrieben, wo natives Rust nichts findet, und ein
  Schrägstrich am Ende fiel weg. Gefunden wurde es, als die Gründe für dieses Changelog
  aufgeschrieben wurden, und eine Prüfung dieser Fassung durch eine zweite Sitzung fand einen dritten
  Fall: Ein Link auf eine fehlende Datei außerhalb des Ordners wurde mit `NotFound` beantwortet,
  statt gemeldet zu werden. Regel: Was das System über einen Pfad entscheidet, wird das System
  gefragt, Schritt für Schritt, und jede solche Regel bekommt einen Fall im Vergleich mit nativem
  Rust.
- **Eine Frage mit zwei Antworten.** Ob ein vorbereitetes Ergebnis noch zu einer Anfrage passt,
  wurde an zwei Stellen entschieden: für ein wiederverwendetes Ergebnis nach dem Text der Seite und
  den Dateien, aus denen es gebaut wurde, für ein geteiltes allein nach dem Text. Die zweite Stelle
  entstand später und übernahm nur die Hälfte der ersten. Regel: Wo ein Cache an mehr als einer
  Stelle entscheidet, ob ein Inhalt derselbe ist, verwendet jede Stelle dieselbe Prüfung, und ein
  Test ändert eine Datei, von der die Seite abhängt, während eine Vorbereitung läuft.
- **Ein Test hat eine Zeile des Logs verloren.** Die erste Fassung des Tests für das Modul wartete
  auf drei Logzeilen der einen Art und danach auf zwei der anderen. Die Hilfe, die das Log liest, verwirft
  jede Zeile, die nicht passt. Im ersten Lauf der ganzen Suite kam eine Zeile der zweiten Art
  zwischen zwei der ersten und wurde verworfen, und der Test schlug fehl. Er wartet jetzt nur auf
  die zwei Zeilen, die er braucht. Regel: Ein Test wartet auf Logzeilen mehrerer Threads in einer
  Suche, nie in zwei Runden mit einer Hilfe, die verwirft, was sie überspringt.

## 0.1.5 (2026-11-30)

0.1.5 lässt eine Seite ein HTML-Formular beantworten. Ein Entwickler schreibt eine `.rs`-Seite mit
einem Button, der Browser schickt das Formular mit `POST` an dieselbe Adresse, die Seite antwortet
mit ihrem eigenen Status und einer `Location`, und der Browser folgt zu einer Bestätigung. Wer die
Seite ändert und neu lädt, sieht den neuen Code im laufenden Server, wie bei jeder anderen Seite.
Seiten, die nur `pub fn run` haben, antworten wie bisher. Auch die Schnittstelle für Programme
sendet ein Formular: `run` und `evaluate` nehmen `form` an, und `describe` meldet das Formular einer
Seite. 0.1.5 wurde unter Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04)
und ist weder auf einem Mac noch unter Windows gelaufen.

### Eine Seite beantwortet ein Formular

Wie eine Seite ein Formular beantwortet, wurde aus der Seite abgeleitet, die ein Entwickler schreiben
würde: `examples/formular/vorgang.rs`. Diese Seite zeigt einen Vorgang mit einem Button „Erledigt“,
wenn sie mit `GET` gefragt wird, nimmt die Nummer des Vorgangs aus dem Formular, antwortet mit
`303 See Other` und `Location: /vorgang?erledigt=A-101` und zeigt unter dieser Adresse eine
Bestätigung. Sie brauchte drei Dinge, und genau diese fügt 0.1.5 hinzu:

- **`pub fn post`.** Neben `run` darf eine Seite `pub fn post` deklarieren, die eine `POST`-Anfrage
  an ihre Adresse beantwortet. Ihre Parameter werden über ihren Namen aus dem Formular gelesen, mit
  denselben Typen und denselben Regeln wie die Parameter von `run`, die aus der Adresse gelesen
  werden. Welche Funktion läuft, verrät der Seite die Methode, sie kennt sie also ohne einen
  Parameter dafür. Eine private `fn post` bleibt eine gewöhnliche Funktion der Seite.
- **`Option<&str>` als Parameter.** Die Seite zeigt unter derselben Adresse das Formular ohne
  `erledigt` und die Bestätigung mit diesem Parameter. Ein Parameter dieses Typs ist `None`, wenn
  der Wert fehlt, statt mit 400 beantwortet zu werden.
- **Eine Seitenantwort.** Eine Funktion darf ein Struct mit den Feldern `status: u16`,
  `location: Option<String>` und `body: String` zurückgeben, in beliebiger Reihenfolge und unter
  beliebigem Namen. Der Server sendet den Status, eine `Location`, falls es eine gibt, und den Body
  als HTML. Das sind Typen der Standardbibliothek, dieselbe Datei kompiliert also weiterhin nativ,
  und die Tests vergleichen sie mit nativem Rust.

Die Übersetzung liest das Layout dieser Typen beim Compiler ab: wo die Felder des Structs liegen und
wie `None` in einem `Option<&str>` und einem `Option<String>` geschrieben wird. Über das Layout wird
nichts angenommen. Ein Struct mit anderen Feldern oder anderen Typen oder ein Layout, das der Server
so nicht lesen kann, wird abgelehnt, wenn die Seite vorbereitet wird, mit der Regel in der Meldung.

### Ein Formular nur von der eigenen Adresse

Ein Formular ändert etwas, ab der nächsten Version Daten. Deshalb nimmt der Server ein Formular nur
an, wenn `Host` seine eigene Adresse nennt, `127.0.0.1:<port>` oder `localhost:<port>`, wenn ein
`Origin`, falls der Browser einen sendet, dieselbe nennt, und wenn `Sec-Fetch-Site` weder
`cross-site` noch `same-site` ist. Sonst antwortet er mit 403. Eine andere Website, die im selben
Browser geöffnet ist, kann einer Seite deshalb kein Formular schicken, und ein Name, der über das DNS
eines anderen auf die Maschine zeigt, ebenso wenig. Die Regel ist dieselbe, die die Schnittstelle
für Programme seit 0.1.2 verwendet, und beide verwenden jetzt denselben Code.

### Grenzen eines Formulars

Für einen Body prüfte der Server schon bisher diese Limits: 4 MiB für die Schnittstelle für
Programme, 5 Sekunden für eine stockende Verbindung, 400 für einen Body, der vor seiner
`Content-Length` endet, 400 für `Transfer-Encoding`. Ein Formular ist enger begrenzt, weil niemand
nachweisen muss, wer er ist, um eines zu senden:

- **64 KiB.** Eine größere `Content-Length` wird mit 413 beantwortet, bevor ein Byte des Bodys
  gelesen wird.
- **Nur `application/x-www-form-urlencoded`.** Andere Typen, auch `multipart/form-data`, werden mit
  415 beantwortet. Ein `POST` ohne Body und ohne Typ ist ein leeres Formular.
- **Die Dekodierung** folgt der Query einer Adresse: `+` ist ein Leerzeichen, `%XX` ein Byte, und
  das Ergebnis muss UTF-8 sein. Ein doppelt angegebenes Feld, ein Feld, das kein gültiges UTF-8 ist,
  und ein fehlendes Feld werden mit 400 und dem Namen des Felds beantwortet.
- **Die Antwort der Seite wird geprüft.** Ihr Status muss einer von 17 sein, die der Server zu
  benennen weiß, eine `Location` muss ein Pfad auf diesem Server sein, der mit einem einzelnen `/`
  beginnt und nur sichtbare ASCII-Zeichen enthält, und ein Status von 300 bis 399 braucht eine. Eine
  Seite, die anders antwortet, bekommt 500 mit dem Grund, wie bei einem Laufzeitfehler.

### Ein Formular über MCP und die HTTP-API

Was ein Mensch im Browser tut, tut ein Programm über die Schnittstelle. `run` nimmt `form` an, ein
Objekt mit Feldern nach ihrem Namen. Damit wird die Seite mit `POST` gefragt, `pub fn post`
antwortet, und das Ergebnis enthält den Status und die Header, darunter `Location`, wie jedes
Ergebnis von `run`. `evaluate` nimmt `form` für einen Quelltext an, der nicht auf der Platte liegt,
und `describe` meldet die Parameter von `post` unter `form`. Das gilt gleichermaßen für die
HTTP-API, für MCP über HTTP und für MCP über die Standardeingabe, und ein Test vergleicht die drei.

- **Die Antwort ist die der Seite.** Die Schnittstelle folgt keiner Weiterleitung. Ein Programm
  liest `Location` und fragt diese Adresse mit `get` ab.
- **Es gelten dieselben Limits.** Ein Formular von mehr als 64 KiB wird mit 413 beantwortet, eines
  an eine Seite ohne `pub fn post` oder an eine Datei mit 405, ein fehlendes Feld mit 400. Das
  Formular wird nicht ein zweites Mal auf seinen Origin geprüft: Über HTTP hat die Schnittstelle
  die Anfrage bereits geprüft, mit ihrem Token und ihrer eigenen Prüfung von `Host` und `Origin`,
  und über die Standardeingabe kommt die Anfrage von dem Programm, das den Server gestartet hat.
- **`arguments` und `form` schließen einander aus,** weil `post` nur das Formular liest.

### Seiten, die es schon gab

Eine Seite mit `pub fn run` und Query-Parametern antwortet wie bisher, und die Tests, die solche
Seiten mit nativem Rust vergleichen, laufen unverändert. Drei Antworten haben sich absichtlich
geändert:

- **Ein `POST` an eine Seite** wurde mit 405 beantwortet, bevor irgendetwas anderes betrachtet
  wurde. Jetzt ist er ein Formular. Von einem anderen Host gesendet, wird er mit 403 beantwortet,
  ohne den Typ eines Formulars mit 415 und an eine Seite ohne `pub fn post` wie bisher mit 405 und
  `Allow: GET`.
- **Eine andere Methode als `GET` und `POST`** wird mit 405 und `Allow: GET, POST` beantwortet.
- **Ein `POST` an die Schnittstelle für Programme, während sie ausgeschaltet ist,** wird wie bisher
  mit 405 beantwortet, und sein Body wird nicht gelesen.

### Tests

72 Tests, zwei mehr als in 0.1.4:

- `a_form_is_posted_redirected_and_confirmed_like_native_rust` liefert `examples/formular/` aus und
  kompiliert `vorgang.rs` in das Testprogramm. Er vergleicht Status, `Location`, Typ und Body von
  `GET /vorgang`, des `POST`, der Bestätigung, zu der die Weiterleitung führt, und ihres Neuladens,
  eines unbekannten Vorgangs und von vier falschen Nummern mit dem, was dieselben Funktionen nativ
  zurückgeben, und prüft im Log, dass das Neuladen kein Formular gesendet hat. Er sendet außerdem
  eine Nummer, die mit `%2D` geschrieben ist, ein Formular ohne die Nummer und eines mit doppelt
  angegebener Nummer, fragt `describe` und `run` der Schnittstelle, schickt das Formular über `run`
  der Schnittstelle und vergleicht die Antwort mit der über HTTP, fragt eine alte Seite mit einer
  Query ab und ändert `vorgang.rs`, während der Server läuft.
- `form_values_and_bodies_have_defined_limits` tut dasselbe mit `tests/programs/form.rs`, dessen
  Antwort-Struct seine Felder in anderer Reihenfolge hat: Dekodierung von `+`, von `%XX` und von
  UTF-8, ein fehlendes `Option<&str>`, eine Ganzzahl und ein `bool` aus einem Formular, 400 für jede
  Art falscher Felder, 500 für einen Status, den der Server nicht sendet, für eine `Location`, die
  woandershin führt, und für eine Weiterleitung ohne eine solche. Er sendet Formulare von einem
  anderen Origin, vom Origin `null`, mit `Sec-Fetch-Site: cross-site`, an einen anderen Host und
  ohne `Host` (jeweils 403), mit drei anderen Typen (415), ohne Typ (415), mit 65,537 Bytes (413),
  mit genau 65,536 Bytes (201), einen Body, der zu früh endet (400), einen, der stockt (408), und
  einen in Chunks (400), ein Formular an eine Seite ohne `pub fn post`, an eine Seite mit einer
  privaten `fn post`, an eine Datei und an keine Seite, und ein `PUT`.
- `mcp_over_http_agrees_with_stdio_and_with_the_api` sendet zehn weitere Aufrufe über die drei Wege
  und vergleicht sie: `describe` einer Seite mit einem Formular, ein Formular, das mit 303
  beantwortet wird, eines mit Zeichen, die kodiert werden müssen, ein leeres, Formulare an eine
  Seite ohne `pub fn post`, an eine Datei und an keine Seite, `arguments` zusammen mit `form`, ein
  `form`, das kein Objekt ist, und ein Formular an eine Adresse der Schnittstelle selbst.
  `mcp_results_fit_the_schemas_the_tools_announce` prüft die Ergebnisse von `describe`, `run` und
  `evaluate` mit einem Formular gegen ihre Schemas und gegen das, was die Funktionen nativ
  zurückgeben. Die Prüfung mit dem offiziellen TypeScript-Client für MCP schreibt eine Seite mit
  `pub fn post`, schickt ihr ein Formular und erwartet 303 mit der `Location`: 33 Prüfungen über
  jeden Transport.
- `http_edges_are_answered` erwartet jetzt 403 für einen `POST` mit fremdem `Host` und 405 für einen
  mit dem richtigen `Host`, `api_is_closed_without_its_switch_its_token_and_its_own_origin` 415 für
  einen großen `POST` ohne Typangabe an eine Seite, der weiterhin nicht gelesen wird, und
  `rust_outside_the_scope_is_reported` den neuen Text der Regel für einen Einstiegspunkt.

### Gemessen

Alle Zahlen wurden auf der Linux-Testmaschine mit `measure.py` gemessen, je drei Läufe, außer der
Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf pro Version, nach
demselben Start der Maschine wie die Zahlen von 0.1.1 bis 0.1.4. Der Benchmark, die ersten Starts
und die Phasen `pause` und `pages` liefen abwechselnd gegen `rusterpret` 0.1.4, wie von crates.io
installiert. Für die vier Wege der Schnittstelle und für die Messung `endurance` sind die Zahlen
von 0.1.4 die aus seinem eigenen Abschnitt, am selben Tag etwa vier Stunden früher gemessen. Um 17:00
lief auf der Maschine etwa eine Minute lang eine Prüfung aus einer anderen Sitzung; `measure.py`
wiederholte die beiden Läufe, die sie gestört hatte. Die Zahlen stehen mit ihrer Methode in
[`BENCHMARKS.md`](BENCHMARKS.md). Keine der gemessenen Seiten hat `pub fn post`: Die Zahlen zeigen,
was Formulare die Seiten kosten, die es schon gab.

- **Seiten antworten so schnell wie in 0.1.4.** Eine Anfrage nach einer Änderung dauert 6.34 bis
  6.54 ms gegenüber 6.33 bis 6.55 ms bei einer Seite mit 7 Zeilen und 36.35 bis 36.86 ms gegenüber
  36.49 bis 36.69 ms bei 196 Zeilen, und die elf Testprogramme dauern so lange wie zuvor.
- **Ein Lauf des Benchmarks von 0.1.5 war bei allem langsamer, was nur rechnet,** 174.2 Millionen
  Schritte pro Sekunde gegenüber 182.0 bis 184.3 Millionen in jedem anderen Lauf beider Versionen.
  Ein direkter Vergleich danach, beide Programme abwechselnd angefragt, ergab für `fib(27)` bei
  beiden dieselbe Zeit, 34.51 und 34.52 ms gegenüber 34.62 und 34.40 ms. Der Interpreter hat sich
  nicht geändert.
- **Zwei Zahlen der Schnittstelle liegen höher als die von 0.1.4, die vier Stunden früher gemessen
  wurden:** ein unveränderter Aufruf der kleinen Seite auf den drei Wegen der Schnittstelle, um
  0.002 bis 0.017 ms, und eine Änderung der großen Seite, wie ein Browser sie anfragt, über die
  HTTP-API und über MCP über HTTP, um 0.2 bis 0.5 ms. Der Benchmark, der beide Versionen
  abwechselnd gemessen hat, zeigt bei einer Änderung keinen Unterschied.
- **Der Speicher ist derselbe** beim Server, mit 45.1 bis 45.5 MiB bei vier Clients, und mit 24
  Seiten. Alle Prozesse zusammen erreichten mit vier Clients 598 MiB gegenüber 574 MiB, weil bei
  derselben Ablesung mehr Analyseprozesse nahe an ihrer höchsten Größe lagen, 140 MiB in beiden
  Versionen.
- **Das Programm ist 2 Prozent größer:** 1,321,072 Bytes statt 1,291,024, gebaut in 6.4 Sekunden
  statt 6.1. Der erste Start bereitet die Standardbibliothek in 14.53 bis 14.75 s vor, wie zuvor.

### Überprüfung von 0.1.5

- 72 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 71 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron.
- Neue und erweiterte Tests gegenüber 0.1.4: die beiden neuen und die fünf erweiterten, die oben
  aufgeführt sind. Die beiden neuen kompilieren die Seiten mit Formular in das Testprogramm und
  vergleichen jede Antwort mit dem, was dieselben Funktionen nativ zurückgeben.
- `uv run --no-project testctl.py full` lief auf dem endgültigen Stand durch, auf einer isolierten
  Kopie, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt: Formatierung und Lint des Programms und
  des Fuzz-Pakets, die 72 Tests, die Prüfung mit dem offiziellen TypeScript-Client (33 Prüfungen
  über jeden Transport), der vertiefte Zufallslauf mit neuem Seed, drei Minuten Fuzzing für jedes
  der vier Ziele (in diesem Budget nichts gefunden) und `cargo package`. Aus einem früheren Lauf
  übernommen: nichts. Übersprungen: Miri und Loom, weil das Skript in `src/` kein `unsafe`, keine
  Atomics und kein `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein Zeitplan ist nicht
  eingerichtet, und der Lauf sagt das.
- Die Messungen liefen mit `measure.py` auf dem Code, der veröffentlicht wird, wie oben beschrieben.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war, darunter das
  Formular aus `examples/formular/` mit `curl` und über die HTTP-API. Eine Zeile wurde nicht
  wiederholt: das Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen
  Adressen öffnen, das Formular wurde also von `curl` und von den Tests gesendet, die senden, was
  ein Browser sendet, aber nicht von einem Browser.
- Nicht ausgeführt: alles unter macOS, alles unter Windows, ein echter Browser, ein an den
  MCP-Server angeschlossenes Produkt mit einem Assistenten, die Phasen `written` und `long` von
  `measure.py`, eine Messung über mehrere Stunden, mehr als vier Clients gleichzeitig.

### Veröffentlichung von 0.1.5

Veröffentlicht am 2026-11-30: der Commit `6e1049b` mit dem Tag `v0.1.5` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.5 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.5 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 9.2 Sekunden, der Build 8.2 Sekunden. Der erste Start des installierten Befehls bereitete die Standardbibliothek in 15.4 Sekunden vor. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/`: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,321,192 Bytes, etwas mehr als der Build im Checkout, weil die hineinkompilierten Pfade länger sind.
- Die Formulare des installierten Befehls: Auf einer Kopie von `examples/formular/` beantwortete er `/vorgang` mit dem Formular, das Formular mit `303 See Other` und `Location: /vorgang?erledigt=A-101`, die Bestätigung zweimal, `id=B-7` und ein Formular ohne die Nummer mit 400 und ein Formular von `http://example.com` mit 403. Ein in `vorgang.rs` geänderter Text erschien bei der nächsten Anfrage.
- Die Schnittstelle des installierten Befehls: Als `rusterpret mcp` auf einer Kopie von `examples/site` gestartet, antwortete er dem offiziellen TypeScript-Client für MCP mit elf Tools, drei Prompts und den Dateien des Ordners, und `run` gab für `/double` mit `x=21` `42` zurück. Mit `--port` gestartet, nannte das Tool `about` die Adresse, und `curl` bekam dort `42`, während der Client verbunden war.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.4 enthielt, ersetzte es in 7.1 Sekunden durch 0.1.5. Der erste Start danach bereitete die Standardbibliothek erneut vor, in 14.8 Sekunden. Der Ordner von 0.1.4 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.5. 29 Sekunden insgesamt, 6.8 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys bestand `cargo test` mit 72 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert. Dieselbe Prüfung auf einem Mac ist derzeit nicht möglich: Für dieses Projekt gibt es keinen Mac.

### In 0.1.5 noch nicht unterstützt

Alles, was für 0.1.4 aufgeführt ist, gilt weiterhin. Für Formulare:

- **Nichts wird gespeichert.** Eine Seite behält zwischen zwei Anfragen nichts, ein Formular wird
  also verarbeitet, und sein Ergebnis ist nach der Antwort verloren. Eine Speicherung, die eine
  Anfrage und einen Neustart des Servers überdauert, ist der nächste Schritt.
- **Keine Dateien und kein `multipart/form-data`,** keine Cookies und keine anderen Header als
  `Location`.
- **`Option` nur um `&str`.** Eine optionale Ganzzahl oder ein optionales `bool` wird noch nicht
  unterstützt.

### Fehler in 0.1.5 und was sie gelehrt haben

- **Ein neuer Name stieß mit einer alten Seite zusammen.** Die erste Fassung von `post` nahm jede
  Funktion dieses Namens auf der obersten Ebene einer Seite als Einstiegspunkt eines Formulars. Eine
  Seite aus der Zeit vor 0.1.5 mit einer Hilfsfunktion `fn post`, einem so gewöhnlichen Wort wie in
  „Blogpost“, wäre dann beim Vorbereiten abgelehnt worden. Es fiel auf, als die Änderung noch einmal
  an der Regel gelesen wurde, dass Seiten, die es schon gab, wie bisher antworten, und bevor
  irgendetwas als fertig committet war. Jetzt ist nur `pub fn post` ein Einstiegspunkt, und ein Test
  hält eine Seite mit einer privaten `fn post` fest. Regel: Ein Name, nach dem der Server zu suchen
  beginnt, wird gegen die Seiten geprüft, die ihn schon verwenden könnten, und ein Test hält eine
  solche Seite fest.

## 0.1.4 (2026-11-30)

0.1.4 macht die erste Anfrage nach einer Änderung schneller und beantwortet mehr von dem, was ein
Prozess das System fragt. Der Analyseprozess schickt die übersetzten Bibliotheksfunktionen einer
Seite einmal zum Server statt bei jeder Vorbereitung, und eine Änderung der kleinsten Seite wird in
6.3 bis 6.6 ms beantwortet statt in 10.0 bis 10.2 ms. `std::process::exit`, `std::process::id()`,
`is_terminal()` und die Texte von Systemfehlern funktionieren, und startet eine Seite einen Thread,
nennt die Antwort genau das. Ein neuer Katalog vergleicht 22,400 Aufrufe mit nativem Rust, und ein
viertes Fuzz-Ziel vergleicht die Werte von Parametern damit, wie Rust sie liest. Beim Schreiben
dieses Ziels zeigte sich, dass ein vorzeichenloser Parameter `-0` annahm. Die Schnittstelle für
Programme ist unverändert. 0.1.4 wurde unter Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) und ist weder
auf einem Mac noch unter Windows gelaufen.

### Behaltene Bibliotheksfunktionen werden einmal geschickt

Ein Analyseprozess behält die Bibliotheksfunktionen, die er übersetzt hat, damit die nächste
Vorbereitung einer Seite sie nicht noch einmal übersetzt. Bis 0.1.3 trug trotzdem jede vorbereitete
Seite sie alle zum Server: Der Analyseprozess kopierte sie und schickte sie durch die Pipe, und der
Server las sie wieder ein, 973 Funktionen bei jeder Vorbereitung der kleinsten Seite. Die Messung
von 0.1.3 ergab etwa 0.004 ms für jede von ihnen.

Jetzt schickt der Analyseprozess sie, wenn eine Seite zum ersten Mal vorbereitet wird, und danach
nur noch die, die er hinzugefügt hat. Der Server behält, was er von jeder Seite hat, und der
Interpreter findet eine Funktion entweder dort oder unter den Funktionen der Vorbereitung. Server
und Analyseprozess zählen beide mit: Der Server sagt mit jedem Auftrag, wie viele er für die Seite
von diesem Analyseprozess hat, und der Analyseprozess schickt nur dann von dort an, wenn seine
eigene Zahl dieselbe ist. Sonst schickt er alles, wie bisher. Das geschieht, wenn ein anderer
Analyseprozess die Seite vorbereitet, wenn der Analyseprozess die Seite vergessen hat
(er behält 16) und wenn er von vorn begonnen hat, weil seine Bibliotheksfunktionen über ihr Limit
gewachsen waren. Damit der erste Fall selten bleibt, gibt der Server eine Seite dem Analyseprozess,
der ihre Funktionen hält, wann immer dieser frei ist, und einem anderen nur, wenn er beschäftigt
ist. Eine Seite mit eigenem globalem Allokator behält nichts und schickt ihre Funktionen jedes Mal.
Die Logzeile einer Vorbereitung sagt, wie viele geschickt wurden, zum Beispiel
`ready, 973 library functions kept, 1 translated, 974 sent` beim ersten Mal und
`ready, 974 library functions kept, 0 translated, 0 sent` nach einer Änderung.

Die Messung bestätigt die für 0.1.3 gefundene Ursache: Eine Änderung der Seite mit 7 Zeilen dauert
6.33 bis 6.57 ms statt 10.04 bis 10.17 ms, 3.5 bis 3.8 ms weniger, und für die 973 behaltenen
Funktionen waren 3.9 ms erwartet worden. Der Interpreter, der eine Funktion jetzt in zwei Listen
sucht, ist so schnell wie zuvor.

### Eine Seite, die den Prozess beendet

`std::process::exit` wurde mit 501 beantwortet, weil die Bibliothek die C-Bibliothek fragt, wo die
Variable `errno` des Threads liegt, bevor sie den Prozess beendet. Der Interpreter beantwortet das
jetzt, und ebenso das Ende des Prozesses selbst: Die Bibliothek schreibt die Standardausgabe
hinaus, die Destruktoren der thread-lokalen Werte laufen, so wie die C-Bibliothek sie bei `exit`
ausführt, und die Anfrage wird mit 500 und `the program ended the process with exit code 3`
beantwortet. Was die Seite ausgegeben hat, steht wie gewohnt im Log. Ein Test vergleicht fünf
Fälle mit dem nativen Programm, darunter einen, in dem ein Destruktor eines thread-lokalen Werts
nach `exit` noch etwas ausgibt.

### Dienste des Systems

- **Der Ort von `errno`.** Jede Anfrage hat einen, vier Bytes auf ihrem Heap, anfangs null.
  `io::Error::last_os_error()` funktioniert.
- **Der Text eines Systemfehlers.** Wird ein `io::Error` angezeigt, der eine Fehlernummer des
  Systems trägt, wie ihn `io::Error::from_raw_os_error(2)` erzeugt, wird die C-Bibliothek nach dem
  Text dazu gefragt. Der Interpreter fragt die C-Bibliothek des Servers, über die
  Standardbibliothek des Servers, die Seite liest also `No such file or directory (os error 2)`
  wie ein natives Programm auf derselben Maschine. Im Interpreter selbst steht der Text nicht.
- **`strlen`**, das die Bibliothek aufruft, um einen solchen Text zu lesen.
- **`std::process::id()`** antwortet mit der Prozessnummer des Servers. Die Seite läuft in diesem
  Prozess, und eine Panic-Meldung nennt sie schon als Nummer des Threads. Ein natives Programm
  antwortet mit seiner eigenen.
- **`is_terminal()`** antwortet `false` für Standardeingabe, Standardausgabe und
  Standardfehlerausgabe. Was eine Seite ausgibt, geht ins Log des Servers, nicht auf ein Terminal.
- **Fremde Funktionen werden auch über den Namen gefunden, unter dem sie gelinkt werden.** Die
  Bibliothek deklariert den Ort von `errno` als `errno_location` und linkt ihn als
  `__errno_location`, den Text eines Fehlers als `strerror_r`, gelinkt als `__xpg_strerror_r`.

### Der Start eines Threads wird benannt

Eine Seite, die einen Thread startet, wurde mit 501 und dem Namen `getenv` beantwortet, weil die
Bibliothek die Variable `RUST_MIN_STACK` liest, bevor sie den Thread startet. Jetzt enden
`std::thread::spawn`, `thread::Builder::spawn` und `std::thread::scope` mit
`the program reached the start of a thread, which is not supported yet`.

### Ein vorzeichenloser Parameter lehnt ein Minuszeichen ab

`?count=-0` wurde für einen Parameter `count: u8` als null angenommen. Rust selbst lehnt den Text
ab: `"-0".parse::<u8>()` ist ein Fehler, weil ein vorzeichenloser Typ kein Vorzeichen außer `+`
annimmt. Die Antwort ist jetzt 400, wie für `-1`. Gefunden wurde es, während das Orakel des neuen
Fuzz-Ziels geschrieben wurde.

### Ein Katalog der Aufrufe

Was die Arithmetik in 0.1.0 bekam, haben jetzt die Aufrufe. `tests/programs/calls.rs` enthält 20
Arten von Aufrufen, vom direkten Aufruf über Funktionszeiger aus Funktionen und aus Closures,
Closures hinter `impl Fn`, `&dyn Fn`, `&mut dyn FnMut`, `Box<dyn FnOnce>` und `Rc<dyn Fn>`,
Methoden eines Traits mit statischem Dispatch, über `&dyn`, `Box<dyn>` und `Rc<dyn>`, auf einem
Typ der Größe null, nach einer Umwandlung in den zweiten Supertrait und mit `self: Box<Self>`, bis
zu einer Funktion mit `#[track_caller]` und einem Funktionszeiger in einem Struct und in einem
Array. Jede wird mit zehn Argumentlisten aufgerufen: ein Wert; zwei Werte; ein Wert der Größe null
vor zwei Werten; `()` zwischen zwei Werten; zwei Werte zwischen einem `u128`, einem `f32` und einem
`char`; ein Array von 96 Bytes zwischen zwei Werten; ein `&str`, eine Referenz und ein Wert; ein
Slice zwischen zwei Werten; eine `Box`, ein Wert und ein Wert der Größe null; und ein Tupel aus zwei
Werten mit einem `i8`. Jede Liste wird mit 28 Typen gefüllt, von `()` und jeder
Ganzzahlgröße über Gleitkommazahlen, `char`, Tupel mit Padding, Structs, Enums mit Daten, Arrays,
`&str`, `String`, `Vec`, `Box`, `Rc<str>`, Slices und `Option` mit einer Nische bis `Result`. Mit
je vier Werten sind das 22,400 Fälle, und jeder wird mit derselben Datei verglichen, in den
Testprozess kompiliert. Der normale Lauf nimmt jeden 29. Fall, der vertiefte Lauf alle, was 45
Sekunden dauert. Alle 22,400 stimmen überein. 0.1.2 kann die Datei gar nicht ausführen, weil es
`Rc<dyn Trait>` ablehnt, wenn die Seite vorbereitet wird. Das veröffentlichte 0.1.3 wurde nach 120
zufällig gewählten Fällen gefragt und beantwortete alle wie natives Rust.

### Ein viertes Fuzz-Ziel

Das Ziel `inputs` nimmt den Wert eines Parameters aus einer Query und vergleicht, wie der
Interpreter ihn liest und wie Rust ihn liest: `str::parse` für die acht Ganzzahltypen bis 64 Bit
und für `bool`, dazu der Text unverändert. Es prüft außerdem, dass ein Wert nach Prozentkodierung
und erneutem Lesen wieder derselbe ist. Die anderen drei Ziele erreichen die Werte einer Query nur
über die Anfragezeile.

### Tests

70 Tests, fünf mehr als in 0.1.3:

- `kept_library_functions_are_sent_once_per_page_and_analysis_process` bereitet eine Seite vor,
  ändert sie, bereitet 16 weitere Seiten vor, damit der Analyseprozess die erste vergisst, ändert
  die erste noch einmal und macht aus der letzten eine Seite mit eigenem globalem Allokator und
  wieder zurück. Er liest aus dem Log, wie viele Bibliotheksfunktionen jede Vorbereitung geschickt
  hat, und prüft jede Antwort.
- `a_page_returns_to_the_analysis_process_that_keeps_its_functions` hält den ersten
  Analyseprozess am Gate an, während eine zweite Seite vorbereitet wird, sodass zwei
  Analyseprozesse je eine Seite behalten, und ändert dann beide Seiten sechsmal abwechselnd. Keine
  Änderung darf eine Bibliotheksfunktion schicken.
- `the_process_number_is_the_server_and_no_output_is_a_terminal`.
- `a_page_that_ends_the_process_prints_what_the_native_program_prints` kompiliert
  `tests/programs/exit.rs` nativ, führt es für fünf Werte aus und vergleicht den Exit-Code und die
  Ausgabe mit der Antwort und der Ausgabe der Seite.
- `catalogue_of_calls_answers_like_native_rust` führt den Katalog oben aus.
- `library_functions_are_translated_once_per_analysis_process` prüft jetzt auch, wie viele
  Funktionen jede Vorbereitung geschickt hat, `rust_outside_the_scope_is_reported` erwartet die
  neue Meldung für einen Thread, der mit `spawn` und mit `scope` gestartet wird, und
  `parameters_are_taken_from_the_address_by_name` erwartet 400 für `-0` als `u8` und nimmt `+2`
  an.
- Bei den Dateien des Reviews stimmt `pages/d03-io-errors.rs` jetzt für alle 19 Eingaben mit dem
  nativen Programm überein, `pages/d02-environment.rs` weicht bei 4 statt 5 ab und
  `pages/e02-output-more.rs` bei 2 statt 3. 141 der 170 Dateien stimmen bei jeder Eingabe überein.

### Gemessen

Alle Zahlen wurden auf der Linux-Testmaschine gemessen, während sie ruhig war, mit `measure.py`,
je drei Läufe, außer der Phase `pause` mit 15 Starts pro Zeile und der Phase `pages` mit einem Lauf
pro Version, nach demselben Start der Maschine wie die Zahlen von 0.1.1 bis 0.1.3. Der Benchmark,
die ersten Starts und die Phasen `pause` und `pages` liefen abwechselnd gegen `rusterpret` 0.1.3,
wie von crates.io installiert. Für die vier Wege der Schnittstelle und für die Messung `endurance`
sind die Zahlen von 0.1.3 die aus seinem eigenen Abschnitt, am Abend davor gemessen. Andere
Prozesse verbrauchten während der Läufe 0.02 bis 0.03 Prozessoren. Die Zahlen stehen mit ihrer
Methode in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine Anfrage nach einer Änderung dauert 3.4 bis 5.2 ms weniger:** 6.33 bis 6.57 ms gegenüber
  10.04 bis 10.17 ms bei einer Seite mit 7 Zeilen, 7.99 bis 8.22 ms gegenüber 11.60 bis 12.00 ms
  bei 59 Zeilen, 36.13 bis 36.40 ms gegenüber 40.89 bis 41.28 ms bei einem Programm mit 196 Zeilen
  und 25.09 bis 25.21 ms gegenüber 28.88 bis 29.30 ms bei der Seite mit einem Modul. Über die
  HTTP-API und über MCP ist es genauso.
- **Vorbereitungen in der Messung `endurance` dauern 9 bis 14 Prozent weniger:** 36.2 ms
  gegenüber 40.8 bis 41.5 ms mit einem Client auf einer ruhigen Maschine, 102 bis 104 ms gegenüber
  114 bis 116 ms auf einer ausgelasteten Maschine.
- **Der Interpreter ist so schnell wie in 0.1.3.** `fib(27)` braucht 34.21 bis 34.97 ms gegenüber
  34.14 bis 34.73 ms, und eine unveränderte Anfrage, die erste Anfrage eines frischen Prozesses und
  die elf Testprogramme dauern so lange wie zuvor.
- **Der Server belegt weniger Speicher:** 45 bis 46 MiB mit vier Clients gegenüber 51 bis 57 MiB,
  alle Prozesse zusammen 517 bis 574 MiB gegenüber 616 bis 674 MiB. Mit 24 Seiten belegt er so viel
  wie zuvor, etwa 3 MiB für jede, weil jede Seite beim ersten Mal noch ihre eigene Kopie der
  behaltenen Funktionen bekommt.
- **Das Programm ist 3 Prozent größer:** 1,291,024 Bytes statt 1,254,856, gebaut in 6.1 Sekunden
  statt 5.8. Der erste Start bereitet die Standardbibliothek in 14.16 bis 14.66 s vor, wie zuvor.
- **Nichts wurde deutlich langsamer.** Die erste Anfrage eines frischen Prozesses lag im Benchmark
  höher, 34.81 bis 36.15 ms gegenüber 34.41 bis 35.24 ms. Sie wurde noch einmal direkt gemessen,
  100 Starts jedes Programms abwechselnd, dreimal, und die Mediane lagen höchstens 0.11 ms
  auseinander. Das 95. Perzentil des Starts, bis der Port offen ist, liegt höher, 7.8 bis 10.0 ms
  gegenüber 7.2 bis 7.5 ms, während sich die Mediane überlappen, 6.58 bis 6.93 ms gegenüber 6.60
  bis 6.71 ms. Der Start des Servers hat sich in 0.1.4 nicht geändert, und dem wurde nicht weiter
  nachgegangen. Ein unveränderter Aufruf der großen Seite liegt auf drei der vier Wege 0.002 bis
  0.005 ms höher, gegenüber Zahlen von 0.1.3, die am Abend davor gemessen wurden.

### Überprüfung von 0.1.4

- 70 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 69 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron.
- Neue Tests gegenüber 0.1.3: die fünf oben aufgeführten. Einer vergleicht mit einem nativen
  Programm, das der Test mit `rustc` baut, einer mit 22,400 Fällen einer Datei, die in das
  Testprogramm kompiliert ist.
- `uv run --no-project testctl.py full` lief auf dem endgültigen Stand durch, auf einer isolierten
  Kopie, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt: Formatierung und Lint des Programms und
  des Fuzz-Pakets, die 70 Tests, die Prüfung mit dem offiziellen TypeScript-Client über beide
  Transporte, der vertiefte Zufallslauf mit neuem Seed (jeder Fall der Kataloge der Arithmetik und
  der Aufrufe, jede der 70 Dateien des Compilers, jede der 170 Dateien des Reviews mit ihren 19
  Eingaben und je 20,000 Runden für die anderen Vergleiche und für Zufallsanfragen, in diesem
  Budget nichts gefunden), drei Minuten Fuzzing für jedes der vier Ziele (in diesem Budget nichts
  gefunden) und `cargo package`. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und
  Loom, weil das Skript in `src/` kein `unsafe`, keine Atomics und kein `UnsafeCell` gefunden hat.
  Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet, und der Lauf sagt das.
- Die Messungen liefen mit `measure.py` auf dem Code, der veröffentlicht wird: der Benchmark dreimal
  gegen das installierte 0.1.3 und dreimal gegen 0.1.4, abwechselnd, die erste Anfrage nach einer
  Pause mit 15 Starts pro Zeile, der erste Start dreimal pro Version, drei Läufe der Phase
  `interface`, drei Läufe der Messung `endurance` und ein Lauf der Phase `pages` pro Version. Jede
  Zahl, die die Dokumente für 0.1.4 nennen, stammt aus diesen Läufen, außer dem direkten Vergleich
  der ersten Anfrage, der sagt, wie er gemessen wurde.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war. Eine Zeile wurde
  nicht wiederholt: das Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen
  Adressen öffnen.
- Nicht ausgeführt: alles unter macOS, alles unter Windows, ein an den MCP-Server angeschlossenes
  Produkt mit einem Assistenten, die Phasen `written` und `long` von `measure.py`, eine Messung über
  mehrere Stunden, mehr als vier Clients gleichzeitig.

### Veröffentlichung von 0.1.4

Veröffentlicht am 2026-11-30: der Commit `e604164` mit dem Tag `v0.1.4` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.4 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.4 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 7.4 Sekunden, der Build 6.6 Sekunden. Der erste Start des installierten Befehls bereitete die Standardbibliothek in 14.7 Sekunden vor. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/`: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,291,176 Bytes, etwas mehr als der Build im Checkout, weil die hineinkompilierten Pfade länger sind.
- Die Schnittstelle des installierten Befehls: Als `rusterpret mcp` auf einer Kopie von `examples/site` gestartet, antwortete er dem offiziellen TypeScript-Client für MCP mit elf Tools, drei Prompts und den Dateien des Ordners, und `run` gab für `/double` mit `x=21` `42` zurück. Mit `--port` gestartet, nannte das Tool `about` die Adresse, und `curl` bekam dort `42`, während der Client verbunden war.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.3 enthielt, ersetzte es in 6.7 Sekunden durch 0.1.4. Der erste Start danach bereitete die Standardbibliothek erneut vor, in 14.4 Sekunden. Der Ordner von 0.1.3 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.4. 29 Sekunden insgesamt, 6.7 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys bestand `cargo test` mit 70 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert. Dieselbe Prüfung auf einem Mac ist derzeit nicht möglich: Für dieses Projekt gibt es keinen Mac.

### In 0.1.4 noch nicht unterstützt

Alles, was für 0.1.3 aufgeführt ist, gilt weiterhin, außer `std::process::exit`,
`std::process::id()`, `is_terminal()`, dem Text eines Systemfehlers und
`io::Error::last_os_error()`.

### Fehler in 0.1.4 und was sie gelehrt haben

- **Eine Änderung, durch die jede fremde Funktion geht, wurde mit dem Fall geprüft, für den sie
  gemacht war.** Fremde Funktionen über den Namen zu finden, unter dem sie gelinkt werden, brachte
  `__errno_location` zum Laufen, und der Test dafür bestand. Es ließ auch jede Panic mit 501
  enden, weil die Funktion, die eine Panic meldet, unter einem anderen Namen gelinkt wird. Der
  nächste Test mit einer Panic zeigte es, bevor irgendetwas als fertig committet war. Jetzt wird
  zuerst der Name versucht, unter dem gelinkt wird, und danach der Name des Items. Regel: Auf eine
  Änderung an einem Weg, den alle Aufrufe einer Art nehmen, folgt vor dem nächsten Schritt die
  ganze Suite, nicht der Test des neuen Falls.
- **Ein Bereich, mit anderen Ablesungen verglichen, und ein Satz über einen Weg, auf alle
  bezogen.** Der erste Entwurf der gemessenen Zahlen verglich alle Prozesse von 0.1.4 nach 20,004
  Vorbereitungen mit denen von 0.1.3 über jede Ablesung ab 4,004, und er gab den Unterschied auf dem
  Weg des Browsers als den jedes Weges an. Die Übersetzer fanden beides, als sie die Zahlen mit den
  Tabellen abglichen. Regel: Ein Bereich, der einem anderen gegenübergestellt wird, stammt aus
  denselben Ablesungen, und ein Satz über mehrere Zeilen einer Tabelle wird an jeder Zeile geprüft.

## 0.1.3 (2026-11-30)

0.1.3 korrigiert den Interpreter. Mehrere seiner Fehler lieferten falsche Ergebnisse ohne jede
Meldung. Die zwei schlimmsten: Eine Closure, die als Funktionszeiger verwendet wurde, bekam ihre
Argumente um eine Stelle verschoben, und ein Trait-Objekt, das in seinen zweiten Supertrait
umgewandelt wurde, rief die falsche Methode auf. Beide stecken in jeder Version seit 0.0.3, was
durch Ausführen von 0.0.3, 0.1.0, 0.1.1 und 0.1.2 geprüft wurde. Der erste wurde zufällig gefunden,
während ein kleinerer Fehler aus der Liste der offenen Arbeiten korrigiert wurde, und er führte zu
einem Review dessen, wie der Interpreter Funktionen aufruft und wie eine Anfrage endet. Dieses
Review fand mehr: Panic-Meldungen, die die falsche Zeile nannten, gewöhnliche Bibliotheksaufrufe
wie `collect::<Result<Vec<_>, _>>()` und `text.contains("fox")`, die mit 501 beantwortet wurden,
einen globalen Allokator der Seite, der nie aufgerufen wurde, und Werte auf dem Stack, die nicht
ausgerichtet waren. Die Schnittstelle für Programme ist unverändert. 0.1.3 wurde unter Linux
entwickelt und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) und ist weder auf einem Mac noch
unter Windows gelaufen.

### Eine als Funktionszeiger verwendete Closure lieferte ein falsches Ergebnis

```rust
pub fn run(x: i32) -> i32 {
    let first: fn(i32, i32) -> i32 = |a, b| a * 10 + b;
    let second: fn(i32) -> i32 = |a| a + 1;
    first(x, 3) * 1000 + second(x)
}
```

Natives Rust antwortet `53006` für `x=5` und `73008` für `x=7`. Rusterpret 0.1.2 antwortete für
beide `30004`, mit Status 200.

- **Die Ursache.** Der Interpreter übergab die Argumente eines Aufrufs der aufgerufenen Funktion
  nach ihrer Position. Eine Closure, die nichts einfängt, ist ein Wert der Größe null, und die
  Funktion, die der Compiler für sie erzeugt, nimmt diesen Wert als ersten Parameter. Ein Aufruf
  über einen Funktionszeiger übergibt ihn nicht. So landete das erste Argument an der Stelle des
  leeren Werts, jedes weitere Argument eine Stelle zu früh, und der letzte Parameter wurde nie
  geschrieben. Die Funktion las dort, was ein früherer Aufruf auf dem Stack hinterlassen hatte,
  oder null auf einem frischen Stack.
- **Die Korrektur.** Ein Wert der Größe null belegt in einem Aufruf keine Stelle, weder beim
  Aufrufer noch bei der aufgerufenen Funktion, wie in der Aufrufkonvention von Rust selbst. Das
  gilt für jeden Aufruf: direkt, über einen Zeiger, über ein Trait-Objekt und bei den Argumenten
  einer Closure, die der Compiler als Tupel übergibt.
- **Wer betroffen war.** Jedes Programm, das eine Closure in einen Funktionszeiger umwandelt: eine
  Tabelle von `fn`-Werten, die als Closures geschrieben sind, ein Callback-Parameter vom Typ
  `fn(...)`, dem eine Closure übergeben wird, und `thread_local!`, weil die Standardbibliothek die
  Zugriffsfunktion jedes thread-lokalen Werts als genau so einen Zeiger hält. So wurde der Fehler
  gefunden: Eine Seite mit zwei thread-lokalen Werten endete mit
  `invalid memory access at address 0x1`, und die `1` war der Wert des ersten, vom zweiten als
  Zeiger gelesen.
- **Warum kein Test es gesehen hatte.** Die Tests der Funktionszeiger verwendeten Funktions-Items,
  `fn name`, und nie eine Closure. Das README sagte über seine Tabelle der Sprache, jede Zeile sei
  durch einen Test abgedeckt, der mit nativem Rust vergleicht. Das stimmte für jede Zeile und nicht
  für jede Form, die eine Zeile hat.

### Ein in seinen zweiten Supertrait umgewandeltes Trait-Objekt rief die falsche Methode auf

```rust
trait Named {
    fn name(&self) -> String;
}

trait Measured {
    fn size(&self) -> i32;
}

trait Figure: Named + Measured {}

struct Disc(i32);

impl Named for Disc {
    fn name(&self) -> String {
        String::from("disc")
    }
}

impl Measured for Disc {
    fn size(&self) -> i32 {
        self.0
    }
}

impl Figure for Disc {}

pub fn run(x: i32) -> i32 {
    let figure: &dyn Figure = &Disc(x);
    let measured: &dyn Measured = figure;
    measured.size()
}
```

Natives Rust antwortet `x`. Rusterpret 0.1.2 antwortete für 5, 7 und 21 `4`, mit Status 200.

- **Die Ursache.** Ein Trait-Objekt trägt einen Zeiger auf die Tabelle seiner Methoden. Die Tabelle
  von `Figure` beginnt wie die Tabelle seines ersten Supertraits, eine Umwandlung in `Named` kann
  den Zeiger also behalten. Für jeden anderen Supertrait enthält die Tabelle von `Figure` einen
  Zeiger auf eine eigene Tabelle, und die Umwandlung muss ihn laden. Der Interpreter behielt in
  jedem Fall den alten Zeiger, `size` wurde also an der Stelle gesucht, an der die Tabelle von
  `Figure` `name` hat.
- **Die Korrektur.** Die Umwandlung fragt den Compiler, an welcher Stelle der Tabelle der Zeiger
  für den Supertrait liegt, und lädt ihn von dort, wie es die Codeerzeugung des Compilers selbst
  tut. Dieser zweite Fehler wurde beim Lesen dieses Codes nach dem ersten gefunden, nicht durch
  eine fehlschlagende Seite.
- **Wer betroffen war.** Jedes Programm, das ein Trait-Objekt in einen anderen Supertrait als den
  ersten umwandelt, mit `&dyn`, `Box<dyn>` oder einem anderen Zeiger. Die Umwandlung gehört seit 1.86
  zum stabilen Rust.

### `Box<dyn FnOnce>` lässt sich aufrufen

Eine geboxte Closure der Art `FnOnce` endete mit Status 500 und `invalid memory access`, mit einer
Closure, die etwas einfängt, ebenso wie mit einer, die nichts einfängt. Ihr Aufruf bewegt einen Wert
unbekannter Größe aus der Box, und der Interpreter übergab diesen Wert, als hätte er eine Größe. Ein
solcher Wert wird jetzt als das übergeben, was er in kompiliertem Rust ist: ein Zeiger auf ihn
zusammen mit seiner Tabelle der Methoden.

### `Rc<dyn Trait>`, `Arc<dyn Trait>` und `Rc<[T]>`

Die Umwandlung eines `Rc` oder eines `Arc` auf einen Wert in einen auf ein Trait-Objekt oder auf
einen Slice wurde mit 501 beantwortet. In der festgelegten Toolchain ist der Zeiger in ihnen ein
Pattern-Typ, ein Zeiger, der nie null ist, und die Umwandlung sah nicht durch ihn hindurch. Jetzt
tut sie es. `Box<dyn Trait>` und Referenzen waren nicht betroffen.

### Panic-Meldungen nannten die falsche Zeile

```rust
            value
                .or(None)
                .unwrap()
```

Bei einem Aufruf, der als Methode geschrieben ist, nahm der Interpreter die Stelle, an der der ganze
Ausdruck beginnt, als Stelle des Aufrufs, und der Compiler nimmt die Stelle des Methodennamens. In
einer einzelnen Zeile verschiebt das die Spalte. In einer Kette über mehrere Zeilen nennt es eine
andere Zeile: Sind diese drei Zeilen die Zeilen 27 bis 29 einer Datei und ist `value` `None`, meldet
natives Rust `29:18`, und Rusterpret 0.1.2 meldete `27:13`. Betroffen war jedes `unwrap`, `expect`,
`borrow_mut` und `Location::caller()` hinter einem Methodenaufruf. Der Interpreter nimmt jetzt die
Stelle, die die Codeerzeugung des Compilers nimmt.

Zwei weitere Fehler mit der Stelle des Aufrufers:

- **Eine Methode mit `#[track_caller]`, über ein Trait-Objekt aufgerufen,** endete mit Status 500
  und `invalid memory access`. Es genügte, ein `&dyn Index<usize, Output = u32>` außerhalb seiner
  Grenzen zu indizieren, weil `Index::index` dieses Attribut trägt. Bei einem Aufruf über eine
  Tabelle der Methoden übergab der Aufrufer seine Stelle nicht.
- **`#[track_caller]` an `run` selbst** wurde mit `internal interpreter error` beantwortet. Nichts
  im Programm ruft `run` auf, es bekommt jetzt also die Stelle seiner eigenen Definition, wie eine
  Funktion, die über einen Zeiger aufgerufen wird.

### Konstruktoren der Bibliothek als Funktionen

`Some`, `Ok`, `Err`, `Wrapping`, `Reverse` und die anderen Konstruktoren von Typen der Bibliothek
wurden, als Funktionswert verwendet wie in `.map(Some)`, mit 501 und „for which the compiler has no
MIR“ beantwortet. Die Bibliothek tut das in gewöhnlichem Code selbst, deshalb wurden auch diese mit
501 beantwortet: `collect::<Result<Vec<_>, _>>()`, `collect::<Option<Vec<_>>>()`,
`.cycle().skip(n)` und `.chain(..).nth(n)`, die letzten beiden nur, wenn sie weit genug
überspringen. Der Compiler hält den Rumpf eines Konstruktors in der Form, die er für die Auswertung
zur Kompilierzeit verwendet, und der Interpreter nimmt ihn jetzt von dort. Konstruktoren der eigenen
Typen der Seite hatten funktioniert.

### Die Suche in Text erreichte Vektorbefehle

`text.contains("fox")` wurde mit 501 und dem Namen `simd_splat` beantwortet, wenn das Muster 2 bis
32 Bytes hatte und der Text mindestens 15 Bytes mehr als das Muster, und `is_ascii()` mit 501 und
`simd_or` ab 64 Bytes. Auf x86_64 durchsucht die Bibliothek solche Texte mit Vektorbefehlen, auch
in der Form, in der Rusterpret sie vorbereitet. Der Interpreter führt die Vektoroperationen, die
die Bibliothek verwendet, jetzt aus, ein Element nach dem anderen: die arithmetischen und die
bitweisen Operationen, die Vergleiche, `simd_splat`, `simd_bitmask`, `simd_shuffle`, `simd_select`,
`simd_cast`, die Reduktionen mit AND, OR und XOR, die sättigende Addition und Subtraktion sowie das
Lesen und Schreiben eines einzelnen Elements. Damit funktionieren `find`, `rfind`, `matches`,
`split` und `replace` mit einem Textmuster auf langen Texten, und ebenso 22 Funktionen aus
`std::arch::x86_64` für SSE2, die das Testprogramm aufruft. Vektoroperationen darüber hinaus, zum
Beispiel auf Gleitkommazahlen, werden weiterhin mit 501 beantwortet.

### Ein globaler Allokator der Seite wurde nie aufgerufen

Eine Seite mit `#[global_allocator]` lief mit dem Allokator des Interpreters, und ein zählender
Allokator zählte nichts: Natives Rust antwortet `1` für ein einzelnes `Box::new`, Rusterpret 0.1.2
antwortete `0`. Der Interpreter ruft jetzt für jede Allokation den Allokator der Seite auf, und
dieser Allokator kann die Arbeit an `std::alloc::System` weitergeben. Eine solche Seite wird ohne
die behaltenen Bibliotheksfunktionen vorbereitet, weil diese für den Allokator des Interpreters
übersetzt wurden, ihre Vorbereitung dauert also länger.

### Auf mehr als 16 Bytes ausgerichtete Werte auf dem Stack

Ein lokaler Wert eines Typs mit `#[repr(align(128))]` lag an einer Adresse, die kein Vielfaches von
128 war: Natives Rust antwortet `0` für den Rest, Rusterpret 0.1.2 antwortete `32` oder `96`. Auf
dem Heap und in einem `static` stimmte die Adresse. Eine Funktion mit einem solchen Wert bekommt
ihren Teil des Stacks jetzt an einer passenden Adresse, bis 4096 Bytes. Darüber wird die Seite mit
501 beantwortet.

### Thread-lokale Werte mit einem Destruktor

Ein `thread_local!`, dessen Typ einen Destruktor hat, zum Beispiel eine `RefCell<Vec<T>>` oder eine
`RefCell<String>`, wurde mit 501 und dem Namen `pthread_key_create` beantwortet, wenn der Fehler mit
dem Funktionszeiger die Seite nicht schon vorher beendete. Die Standardbibliothek meldet den
Destruktor eines solchen Werts bei der C-Bibliothek an, über `__cxa_thread_atexit_impl`, und wo
diese Funktion fehlt, mit einem Schlüssel der Thread-Bibliothek, und genau das nannte die 501. Der
Interpreter übernimmt den ersten Aufruf jetzt selbst: Er behält die angemeldeten Destruktoren und
führt sie aus, wenn die Anfrage endet, den zuletzt angemeldeten zuerst, und das ist die Reihenfolge
der C-Bibliothek am Ende des Haupt-Threads. Thread-lokale Werte ohne Destruktor hatten schon vorher
funktioniert.

### Eine Anfrage beginnt und endet wie ein Prozess

Jede Anfrage läuft in eigenem Speicher, wie ein Programm, das für sie gestartet wird. Was die
Laufzeitumgebung der Standardbibliothek um `main` herum tut, fehlte um `run` herum:

- **Vor `run`** merkt sich die Bibliothek, welcher Thread der Haupt-Thread ist, die erste Anweisung
  von `std::rt::init`. Der Interpreter ruft jetzt die zwei Funktionen dieser Anweisung auf,
  `thread::current_id` und `thread::main_thread::set`. Eine Panic-Meldung beginnt mit
  `thread 'main'` wie in einem nativen Programm, wo vorher `thread '<unnamed>'` stand.
- **Nach `run`** führt die Bibliothek `std::rt::cleanup` aus, das hinausschreibt, was im Puffer der
  Standardausgabe übrig ist. Der Interpreter ruft es jetzt auf, wenn `run` zurückgekehrt ist und
  wenn eine Panic `run` verlassen hat, die beiden Fälle, in denen ein natives Programm es tut.
  Danach führt er die Destruktoren der thread-lokalen Werte aus. **Was eine Seite ohne
  Zeilenvorschub am Ende ausgibt, geht nicht mehr verloren**, ein Fund des Reviews von 0.1.2.
- **Der Wert einer Panic, die `run` verlässt, wird freigegeben**, mit seinem Destruktor, vor dem
  Aufräumen, wie es die Laufzeitumgebung mit einer Panic tut, die `main` verlässt. Vorher wurde er
  nie freigegeben.
- **Nicht nach einem Abort**, wie in einem nativen Programm, und nicht, wenn der Interpreter selbst
  eine Seite stoppt, an einem Limit oder an etwas, das er nicht ausführen kann. Was dann im Puffer
  stand, wird nicht geschrieben.
- **`std::thread::current()` funktioniert** und nennt den Thread `main` mit der `ThreadId` 1, wie in
  einem nativen Programm. Es wurde mit 501 beantwortet. Die Bibliothek allokiert das Handle eines
  Threads mit dem Allokator des Systems und meldet dessen Aufräumen mit einem Schlüssel der
  Thread-Bibliothek an, und beides sind Aufrufe der C-Bibliothek. Der Interpreter übernimmt jetzt
  `malloc`, `calloc`, `realloc`, `free` und `posix_memalign` selbst, auf seinem eigenen Heap, wobei
  die Größe eines Blocks vor ihm abgelegt ist, und ebenso `pthread_key_create`,
  `pthread_setspecific` und `pthread_getspecific`. Damit lässt sich auch `std::alloc::System` in
  einer Seite verwenden. Der Destruktor eines Schlüssels wird nie ausgeführt: Auch ein natives
  Programm führt ihn am Ende seines Haupt-Threads nicht aus, wie das Testprogramm zeigt.
- **Der Preis.** Jede Anfrage führt 439 Schritte der Bibliothek um die Seite herum aus, 75 davor und
  364 danach. `doubled.rs`, die kleinste Seite des Benchmarks, hat 447 Schritte, wo sie 8 hatte. Was
  das an Zeit kostet, steht unter „Gemessen“. Die Funktionen, die um eine Seite herum laufen, sind
  in der Bibliothek privat und werden über ihren Pfad gefunden. Ein Analyseprozess sucht sie einmal
  und behält sie bei den übersetzten Bibliotheksfunktionen.

### Kleinere Korrekturen

- **Eine abgefangene Panic hält keinen Speicher mehr fest.** Für die Antwort auf eine Panic, die
  die Seite verlässt, schreibt der Interpreter die Meldung jeder Panic in einen eigenen Text, und
  diesen Text, der etwa die doppelte Länge der Meldung belegt, gab er nie frei. Nach 20
  abgefangenen Panics mit einer Meldung von 10,000 Bytes waren noch 402,040 Bytes belegt, und eine
  Seite, die 5,000 davon abfing, endete am Limit des Heaps, wo natives Rust zurückkehrt. Der Text
  wird jetzt freigegeben, sobald der Interpreter ihn gelesen hat.
- **`std::env::args()` und `std::env::vars()` werden mit 501 beantwortet.** Sie lieferten nichts,
  als wäre die Seite ein Prozess ohne Argumente und ohne Umgebung, wo ein natives Programm
  mindestens seinen eigenen Namen hat. Die Frage nach einer einzelnen Variablen mit `std::env::var`
  wurde schon vorher mit 501 beantwortet, und die drei verhalten sich jetzt gleich.
- **`Backtrace::capture()` liefert einen Backtrace mit dem Status `Disabled`**, wie ein natives
  Programm, wenn weder `RUST_LIB_BACKTRACE` noch `RUST_BACKTRACE` gesetzt ist. Es wurde mit 501
  beantwortet, weil die Bibliothek nach der ersten dieser Variablen fragt und der Interpreter nur
  für die zweite antwortete. Jetzt sagt er von beiden, dass sie nicht gesetzt sind.
- **`fetch_max`, `fetch_min` und `fetch_nand` der atomaren Typen**, `std::hint::spin_loop()` und
  `std::thread::yield_now()` funktionieren. Sie wurden mit 501 beantwortet.

### Zwei Prüfungen gegen diese Art von Fehler

Der erste Fehler blieb verborgen, weil nichts Aufrufer und aufgerufene Funktion miteinander verglich
und weil der Parameter, der nie geschrieben wurde, oft null lieferte. Zwei Dinge stehen jetzt
dagegen:

- **Die Zahl der Argumente wird geprüft.** Wird eine Seite vorbereitet, wird jeder direkte Aufruf in
  ihr mit der Funktion verglichen, die er aufruft, und ein Aufruf über einen Zeiger wird verglichen,
  wenn er geschieht. Ein Unterschied beendet die Vorbereitung oder die Anfrage mit
  `internal interpreter error`, statt weiterzulaufen. Als die alte Art, Argumente zu übergeben, zur
  Probe wieder eingebaut wurde, antwortete die Seite oben
  `a call through a pointer with the wrong number of arguments` statt `30004`. Fremde Funktionen mit
  einer variablen Zahl von Argumenten, von denen die Bibliothek eine aufruft, sind die Ausnahme.
- **Die Tests laufen mit markiertem Speicher.** Ist die Umgebungsvariable `RUSTERPRET_MARK` gesetzt,
  enthält jedes Byte des Stacks und des Heaps, das das Programm nicht geschrieben hat, `0xA5` statt
  null, damit ein Wert, der gelesen wird, ohne geschrieben worden zu sein, nicht zufällig plausibel
  ist. Die Tests setzen sie für jeden Server, den sie starten. Ohne sie ist der Speicher null, wie
  bisher, und ein Test prüft beides.

### Tests

65 Tests, neun mehr als in 0.1.2:

- `closures_as_function_pointers_and_thread_locals_answer_like_native_rust` führt
  `tests/programs/pointers.rs` für 128 feste Werte von `x` und 100 Zufallswerte mit Seed aus und
  vergleicht jede Antwort mit derselben, nativ kompilierten Datei: Closures als Funktionszeiger mit
  keinem, einem, zwei und drei Argumenten verschiedener Größe, mit einem Tupel, mit Argumenten der
  Größe null an jeder Position, Funktionszeiger in einem Struct, in einem Array, in einem Static
  und als Ergebnis einer Funktion, ein Funktionszeiger und ein Funktions-Item, übergeben, wo eine
  Closure erwartet wird, `Box<dyn Fn>`, `Box<dyn FnOnce>` mit und ohne eingefangene Werte, eine
  Liste geboxter Closures, aufgerufen über eine `Box<dyn FnMut>`, `&dyn Fn`, `Rc<dyn Fn>`,
  `Arc<dyn Fn>`, `Rc<dyn Trait>`, `Rc<[T]>`, ein Trait-Objekt, das als Referenz und als Box in
  seinen ersten und in seinen zweiten Supertrait umgewandelt wird, auf 64 und auf 4096 Bytes
  ausgerichtete Werte auf dem Stack, auf dem Heap und als Argumente sowie vier thread-lokale Werte,
  zwei davon mit einem Destruktor.
- `caller_locations_and_constructors_as_functions_answer_like_native_rust` tut dasselbe mit
  `tests/programs/callers.rs`: die Zeile und die Spalte von `Location::caller()` hinter
  Methodenaufrufen in einer Zeile und in einer Kette über mehrere Zeilen, hinter einem
  Funktionszeiger und hinter Trait-Objekten mit und ohne `#[track_caller]`, ein Index außerhalb der
  Grenzen über `&dyn Index`, `#[track_caller]` an `run`, die Konstruktoren `Some`, `Ok`, `Wrapping`,
  `Reverse` und `ControlFlow::Break` als Funktionen, `collect` in `Result` und in `Option`,
  `cycle().skip(n)`, `chain(..).nth(n)` sowie `fetch_max`, `fetch_min` und `fetch_nand`.
- `searches_in_text_and_vectors_of_the_processor_answer_like_native_rust` tut dasselbe mit
  `tests/programs/text.rs`: zehn Muster in einem Text von 113 Bytes und im Dreifachen dieses Texts
  mit `contains`, `find`, `rfind`, `matches` und `split`, `is_ascii` auf sechs Texten und Slices
  beiderseits von 64 Bytes sowie 22 Funktionen aus `std::arch::x86_64` auf Vektoren von 16 Bytes.
- `a_page_prints_what_the_native_program_prints_until_its_end` kompiliert
  `tests/programs/printing.rs` zu einem nativen Programm mit einem `main`, das `run` aufruft,
  startet es für jeden von 21 Fällen mit Standardausgabe und Standardfehlerausgabe in einer Datei
  und vergleicht den Exit-Code und diese Datei mit dem Status, der Antwort und der Ausgabe der
  Seite. Unter den Fällen: Ausgabe ohne Zeilenvorschub, nach einer Zeile, länger als der Puffer,
  gemischt mit der Standardfehlerausgabe, mit einer Sperre, die nie zurückgegeben wird, über einen
  `BufWriter`, von der Seite geleert, um eine abgefangene Panic herum, aus einem Destruktor, vor
  einer Panic, die die Seite mit und ohne Meldung verlässt, aus den Destruktoren thread-lokaler
  Werte in beiden Reihenfolgen der Anmeldung und nach einer Panic, ein `unwrap` am Ende einer Kette
  über drei Zeilen, eine Panic in einer generischen Funktion der Bibliothek und eine Panic, deren
  Wert einen Destruktor hat. Der Vergleich lässt zwei Dinge aus, die sich von Natur aus
  unterscheiden: die Zahl in Klammern nach dem Namen des Threads in einer Panic-Meldung und die
  Zeile `note: run with RUST_BACKTRACE=1`, die der Interpreter nicht ausgibt.
- `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` vergleicht
  `tests/programs/process.rs` auf dieselbe Weise mit dem nativen Programm, in 7 Fällen: der Name und
  die `ThreadId` des aktuellen Threads, zwei Schlüssel der Thread-Bibliothek mit einem Destruktor,
  der nicht laufen darf, Blöcke in sechs Größen und Ausrichtungen von `std::alloc::System`,
  allokiert, genullt, vergrößert, verkleinert und zurückgegeben, und eine Panic, nachdem das Handle
  des Threads erzeugt wurde.
- `a_global_allocator_of_the_page_is_called_like_in_the_native_program` vergleicht
  `tests/programs/allocator.rs` in 8 Fällen mit dem nativen Programm: wie oft der Allokator der
  Seite gebeten wird, Speicher zu allokieren, genullten Speicher zu allokieren, die Größe zu ändern
  und freizugeben, und für wie viele Bytes, während eine `Box`, ein wachsender `Vec`, ein genullter
  Puffer, Texte, eine Liste von Texten und ein `Rc` erzeugt und freigegeben werden, und wie viele
  Blöcke nach 20 abgefangenen Panics übrig sind.
- Der Test für nicht Unterstütztes, `rust_outside_the_scope_is_reported`,
  erwartet jetzt auch 501 für `std::env::args()` und für `std::env::vars()` sowie den Status
  `Disabled` von `Backtrace::capture()`.
- `memory_nobody_wrote_is_marked_in_the_tests_and_zero_otherwise` liest Speicher, der gerade
  allokiert wurde, mit und ohne `RUSTERPRET_MARK`.
- `a_value_aligned_beyond_a_page_on_the_stack_is_reported` erwartet 501 für einen lokalen Wert, der
  auf 8192 Bytes ausgerichtet ist.
- `pages_of_the_review_answer_like_native_rust_where_they_did` führt die 170 Dateien des unten
  beschriebenen Reviews aus, die in `tests/review/` liegen. Er kompiliert jede zu einem nativen
  Programm, führt es und die Seite mit 19 Eingaben aus und vergleicht, wie beide enden, was sie
  zurückgeben und was sie ausgeben. Bei 140 Dateien muss jede Eingabe übereinstimmen. Bei den
  anderen 30 hält der Test fest, wie viele Eingaben abweichen, und schlägt fehl, wenn sich diese
  Zahl in die eine oder die andere Richtung ändert. Der normale Lauf nimmt jede siebzehnte Datei,
  der vertiefte Lauf alle, was 17 Minuten dauert.

### Ein unabhängiges Review der Aufrufe und des Endes einer Anfrage

Nach den ersten Korrekturen griff ein Reviewer, der den Interpreter nicht geschrieben hatte, das
gebaute Programm an, wie vor 0.1.2, diesmal nicht an der Schnittstelle, sondern an der Sprache. Der
Reviewer hatte ein Werkzeug, das eine Seite zu einem nativen Programm kompiliert, es ausführt,
dieselbe Seite durch den Interpreter laufen lässt und vergleicht, wie beide enden, was sie
zurückgeben und was sie ausgeben. In 94 Seiten zu jeder Art, eine Funktion aufzurufen, zu den Formen
von Argumenten und Ergebnissen, zur Reihenfolge der Auswertung und der Destruktoren, zu
thread-lokalen Werten und zum Ende einer Anfrage fand der Reviewer elf Unterschiede:

| Fund | Art | In 0.1.3 |
| --- | --- | --- |
| die Stelle eines Methodenaufrufs in `Location::caller()` und in Panic-Meldungen | falsches Ergebnis | korrigiert |
| ein globaler Allokator der Seite wird nie aufgerufen | falsches Ergebnis | korrigiert |
| auf mehr als 16 Bytes ausgerichtete Werte auf dem Stack | falsches Ergebnis | korrigiert |
| eine Methode mit `#[track_caller]` über ein Trait-Objekt | Status 500 für gültiges Rust | korrigiert |
| `#[track_caller]` an `run` | Status 500 für gültiges Rust | korrigiert |
| der Wert einer Panic, die die Seite verlässt, wird nicht freigegeben | fehlende Ausgabe | korrigiert |
| der Pfad der Bibliothek in einer Panic-Meldung | anderer Text | bleibt, siehe unten |
| Konstruktoren der Bibliothek als Funktionen | 501 | korrigiert |
| Vektoroperationen in der Bibliothek | 501 | korrigiert für das, was die Bibliothek bei Text verwendet |
| das Crate einer Seite heißt in `type_name` und `module_path!` `rusterpret_source` | anderer Text | bleibt, siehe unten |
| die Ausgabe einer Seite in einer Antwort der Schnittstelle endet nach 1 MiB | so vorgesehen | bleibt, `printed_bytes` nennt die ganze Länge |

Die beiden Fehler, die der Entwickler vor dem Review gefunden hatte, die Closure als Funktionszeiger
und die Umwandlung in den zweiten Supertrait, wurden dem Reviewer genannt, mit dem Auftrag, ihre
Umgebung hart zu testen. Dort wurde nichts weiter gefunden. Was das Review erreicht hat und der
Interpreter weiterhin mit 501 ablehnt, steht in der Liste dessen, was nicht unterstützt wird.

In einem zweiten Durchgang ließ der Reviewer die Aufrufe hinter sich und schrieb, was in einer Seite
stünde: 34 Programme mit 100 bis 250 Zeilen, darunter eine Tabelle von Datensätzen, eine
Template-Engine, ein Leser und ein Schreiber für JSON, ein Konverter für Markdown, ein Kalender,
Geldbeträge mit Rundung, Textlayout mit Unicode, ein Suchindex und ein kleiner regulärer Ausdruck,
jedes mit 12 Eingaben. 403 dieser Vergleiche stimmten mit nativem Rust überein, und 5 endeten am
Schrittlimit. Dann folgten die Methoden der Bibliothek, mit langen Eingaben: die Suche in Texten
von bis zu 1,000 Bytes, die Klassifikation jedes Zeichens bis `0x40000`, die Familie von `sort` für
bis zu 1,500 Elemente, die Collections gegen ein Modell, etwa 70 Iteratoren an je 12 Positionen,
das Formatieren und Parsen von Ganzzahlen und von etwa 4,000 Gleitkommazahlen. Von den Seiten des
ersten Durchgangs liefen 78 erneut, mit 1,705 Vergleichen, die übereinstimmten. Dieser Durchgang
fand:

| Fund | Art | In 0.1.3 |
| --- | --- | --- |
| eine abgefangene Panic hält den Speicher ihrer Meldung fest | Status 500 nach vielen Panics | korrigiert |
| `std::env::args()` und `std::env::vars()` liefern nichts | falsches Ergebnis | korrigiert zu 501 |
| `Backtrace::capture()` | 501 | korrigiert |
| eine `HashMap` mit einem festen Hasher wird in anderer Reihenfolge durchlaufen | anderes Ergebnis, wo Rust keines festlegt | bleibt, siehe unten |
| `Backtrace::force_capture()` hat den Status `Unsupported` | anderes Ergebnis | bleibt, siehe unten |
| ein globaler Allokator der Seite sieht bei einer Panic mehr Allokationen | anderes Ergebnis | bleibt, siehe unten |
| der Text einer `TypeId` eines Bibliothekstyps | anderer Text | bleibt, siehe unten |
| der Pfad der Bibliothek in einer Panic-Meldung hat in einem nativen Programm zwei Formen | anderer Text | bleibt, siehe unten |

Die Seiten beider Durchgänge und das kleinste Programm zu jedem Unterschied liegen im Repository,
in `tests/review/`, und von jetzt an führt ein Test sie aus. Das Werkzeug des Reviewers und das
Ergebnis eines Laufs liegen in `research/2026-11-29-review/`. Noch einmal ausgeführt auf dem Code,
der veröffentlicht wird, mit 19 Eingaben für jede der 170 Dateien, stimmen 2,931 von 3,230
Vergleichen überein. `results.md` in diesem Ordner führt die 299 auf, die es nicht tun, jeweils mit
dem Grund: 69 werden mit 501 beantwortet, 85 zeigen, was verschieden bleibt (der Pfad der
Bibliothek, der Name des Crates, die Tabelle einer `HashMap`, ein erzwungener Backtrace, der Text
einer `TypeId`), 76 zählen die Allokationen einer Panic oder einer `HashMap`, 41 geben mehr zurück
oder aus, als die Schnittstelle in einer Antwort zurückgibt, 27 enden am Schrittlimit, und einer
lässt sich nicht vergleichen.

### Gemessen

Alle Zahlen wurden auf der Linux-Testmaschine gemessen, während sie ruhig war, mit `measure.py`,
abwechselnd gegen `rusterpret` 0.1.2, wie von crates.io installiert, je drei Läufe, nach demselben
Start der Maschine wie die Zahlen von 0.1.1 und 0.1.2. Andere Prozesse verbrauchten während der
Läufe 0.02 bis 0.05 Prozessoren. Die Zahlen stehen mit ihrer Methode in
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Der Interpreter ist so schnell wie in 0.1.2.** `fib(27)` braucht 33.19 bis 33.83 ms gegenüber
  33.36 bis 33.44 ms.
- **Eine unveränderte Anfrage dauert 0.006 bis 0.021 ms länger,** auf dem Weg des Browsers, über
  die HTTP-API und mit MCP gleichermaßen: 0.377 bis 0.378 ms gegenüber 0.370 bis 0.371 ms bei einer
  kleinen Seite über die API. Das ist der Preis der 439 Schritte um jede Seite.
- **Eine Anfrage nach einer Änderung dauert 0.1 bis 1.1 ms länger:** 9.98 bis 10.07 ms gegenüber
  9.68 bis 9.89 ms bei einer Seite mit 7 Zeilen und 41.15 bis 41.21 ms gegenüber 40.40 bis 40.80 ms
  bei einem Programm mit 196 Zeilen. Eine Ursache wurde gesucht und gefunden: Eine vorbereitete
  Seite trägt jede behaltene Bibliotheksfunktion vom Analyseprozess zum Server, und 0.1.3 behält
  von Anfang an 973, wo es in 0.1.2 924 waren. Ein direkter Vergleich ergab etwa 0.004 ms für jede
  behaltene Funktion, in beiden Versionen, das sind 0.2 ms für die 49 zusätzlichen. Das erklärt die
  kleinen Seiten. Bei den größeren erklärt es einen Teil, und der Rest wurde nicht eingegrenzt. In
  dieser Version ist das nicht korrigiert. Es ist der erste Punkt der offenen Arbeiten.
- **Die erste Anfrage eines frisch gestarteten Servers dauert 34.6 bis 34.9 ms gegenüber 33.5 bis
  34.3 ms,** aus demselben Grund.
- **Eine Anfrage, die das Schrittlimit stoppt, dauert 520 bis 525 ms gegenüber 512 bis 516 ms.**
  Die Ursache wurde nicht eingegrenzt.
- **Der Speicher liegt etwas höher.** Mit vier Clients belegt der Server 51 bis 57 MiB gegenüber
  45 bis 56 MiB und alle Prozesse zusammen 616 bis 674 MiB gegenüber 574 bis 653 MiB.
- **Das Programm ist 3 Prozent größer:** 1,254,856 Bytes statt 1,213,016, gebaut in 5.8 Sekunden
  statt 5.6. Der erste Start bereitet die Standardbibliothek in 13.70 bis 14.55 s vor, wie zuvor.
- **Eine erste Serie** allein des Benchmarks war am Nachmittag gelaufen, auf einem früheren Stand.
  Sie zeigte beide Kosten, und danach wurde der Analyseprozess so geändert, dass er die Funktionen
  um eine Seite herum einmal sucht statt bei jeder Vorbereitung. Die zweiten Kosten hat das nicht
  beseitigt.

### Überprüfung von 0.1.3

- 65 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 64 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron und lehnt einen Platzhalter ab, der in einem Dokument stehen geblieben ist.
- Neue Tests gegenüber 0.1.2: die neun oben aufgeführten. Vier davon vergleichen mit einem nativen
  Programm, das der Test mit `rustc` baut, drei mit derselben Datei, in das Testprogramm
  kompiliert.
- `uv run --no-project testctl.py full` lief auf dem endgültigen Stand durch, auf einer isolierten
  Kopie, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt: Formatierung und Lint des Programms und
  des Fuzz-Pakets, die 65 Tests, die Prüfung mit dem offiziellen TypeScript-Client (32 Prüfungen
  über jeden Transport), der vertiefte Zufallslauf mit neuem Seed (jeder Fall des Katalogs der
  Arithmetik, jede der 70 Dateien des Compilers, jede der 170 Dateien des Reviews mit ihren 19
  Eingaben und je 20,000 Runden für die anderen Vergleiche und für Zufallsanfragen, in diesem
  Budget nichts gefunden), drei Minuten Fuzzing für jedes der drei Ziele (in diesem Budget nichts
  gefunden) und `cargo package`. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und
  Loom, weil das Skript in `src/` kein `unsafe`, keine Atomics und kein `UnsafeCell` gefunden hat.
  Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet, und der Lauf sagt das.
- Das oben beschriebene Review: zwei Durchgänge eines Reviewers, der den Code nicht geschrieben
  hatte, mit dem gebauten Programm und einem Werkzeug, das mit nativem Rust vergleicht. Das
  Programm hat sich seit dem Build, den der Reviewer zuletzt ausgeführt hat, nicht geändert.
- Die Messungen liefen mit `measure.py` auf dem Code, der veröffentlicht wird: der Benchmark dreimal
  gegen das installierte 0.1.2 und dreimal gegen 0.1.3, abwechselnd, die erste Anfrage nach einer
  Pause mit 15 Starts pro Zeile, der erste Start dreimal pro Version, drei Läufe der Phase
  `interface` und drei Läufe der Messung `endurance`. Jede Zahl, die die Dokumente für 0.1.3
  nennen, stammt aus diesen Läufen, außer den Zahlen, die sie als die der ersten Serie und des
  direkten Vergleichs der behaltenen Bibliotheksfunktionen bezeichnen.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war. Eine Zeile wurde
  nicht wiederholt: das Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen
  Adressen öffnen.
- Nicht ausgeführt: alles unter macOS, alles unter Windows, ein an den MCP-Server angeschlossenes
  Produkt mit einem Assistenten, ein Client der Revision `2026-07-28`, den jemand anderes
  geschrieben hat, die Phasen `written`, `pages` und `long` von `measure.py`, eine Messung über
  mehrere Stunden, mehr als vier Clients gleichzeitig.

### Veröffentlichung von 0.1.3

Veröffentlicht am 2026-11-30: der Commit `19c4e2f` mit dem Tag `v0.1.3` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.3 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht. Die Version war am Abend des 2026-11-29 fertig, und ihr vollständiger Testlauf bestand damals. Das Release wartete bis zum nächsten Tag, weil der Entwickler dazwischen nicht arbeiten konnte, und der vollständige Testlauf wurde auf dem veröffentlichten Commit wiederholt.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.3 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 8.6 Sekunden, der Build 7.6 Sekunden. Der erste Start des installierten Befehls bereitete die Standardbibliothek in 19.7 Sekunden vor, während auf dem Rechner andere Arbeit lief. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/`: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,254,872 Bytes, etwas mehr als der Build im Checkout, weil die hineinkompilierten Pfade länger sind.
- Die Schnittstelle des installierten Befehls: Als `rusterpret mcp` auf einer Kopie von `examples/site` gestartet, antwortete er dem offiziellen TypeScript-Client für MCP mit elf Tools, drei Prompts und den Dateien des Ordners, und `run` gab für `/double` mit `x=21` `42` zurück. Mit `--port` gestartet, nannte das Tool `about` die Adresse, und `curl` bekam dort `42`, während der Client verbunden war.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.2 enthielt, ersetzte es in 6.6 Sekunden durch 0.1.3. Der erste Start danach bereitete die Standardbibliothek erneut vor, in 14.8 Sekunden. Der Ordner von 0.1.2 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.3. 54 Sekunden insgesamt, 6.5 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys bestand `cargo test` mit 65 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert. Dieselbe Prüfung auf einem Mac ist derzeit nicht möglich: Für dieses Projekt gibt es keinen Mac.

### In 0.1.3 noch nicht unterstützt

Alles, was für 0.1.2 aufgeführt ist, gilt weiterhin, außer der verlorenen Ausgabe ohne
Zeilenvorschub und, von den Vektoroperationen, den oben genannten. Gefunden, während diese Version
entstand, und in ihr nicht korrigiert:

- **`std::process::exit` wird mit 501 beantwortet.** Die Ausgabe wird vorher hinausgeschrieben, wie
  in einem nativen Programm, aber was die Anfrage antworten soll, wenn eine Seite den Prozess
  beendet, ist nicht entschieden.
- **Was im Puffer der Standardausgabe stand, als der Interpreter eine Seite stoppte, wird nicht
  geschrieben.**
- **Eine Panic-Meldung hat keine Zeile zu `RUST_BACKTRACE`,** und die Zahl in Klammern nach dem
  Namen des Threads ist die Prozessnummer des Servers.
- **Das Crate einer Seite heißt `rusterpret_source`.** `std::any::type_name` und `module_path!`
  zeigen diesen Namen, wo ein nativer Build den Namen der Datei zeigt.
- **`Backtrace::force_capture()` liefert einen Backtrace mit dem Status `Unsupported`**, wo ein
  natives Programm einen aufzeichnet.
- **Eine `HashMap` mit einem festen Hasher wird in anderer Reihenfolge durchlaufen als in einem
  nativen Programm,** und sie belegt eine andere Menge Speicher. Die Bibliothek wird in der Form
  vorbereitet, die sie für Miri hat, und in dieser Form ist die Tabelle einer `HashMap` ohne
  Vektorbefehle angelegt. Rust legt die Reihenfolge nicht fest, und mit dem Standard-Hasher
  unterscheidet sie sich ohnehin von Lauf zu Lauf.
- **Ein globaler Allokator der Seite sieht bei einer Panic mehr Allokationen,** sechs, wo ein
  natives Programm drei vornimmt: Der Interpreter schreibt die Meldung in einen Text für seine
  eigene Antwort.
- **Die Zahl im Text einer `TypeId`** eines Typs der Bibliothek, wie `{:?}` sie zeigt, ist eine
  andere als in einem nativen Programm, weil die Bibliothek in einer anderen Form vorbereitet wird
  als der, die ausgeliefert wird.
- **Eine Panic in der Bibliothek nennt immer die Datei im Ordner der Toolchain.** Ein natives
  Programm tut das bei Bibliothekscode, der zusammen mit dem Programm kompiliert wird, also bei den
  generischen und den Inline-Funktionen, und nennt
  `/rustc/5f4effd579500175af844241eb179e756190f1e7/library/…` bei Code, der mit der Bibliothek
  kompiliert wurde. `Vec::swap_remove` mit einem zu großen Index ist ein Fall der zweiten Art. Die
  Bibliothek mit umgeschriebenen Pfaden vorzubereiten, wurde ausprobiert und zurückgenommen, weil
  es den Unterschied umkehrt: Dann weichen die generischen Funktionen ab.
- **Vom Review erreicht und mit 501 beantwortet:** `Condvar` und `Barrier`, die im System warten,
  `std::thread::available_parallelism()`, `std::process::id()`, das Lesen der Standardeingabe,
  `is_terminal()`, der Text eines Systemfehlers (das Anzeigen eines `io::Error`, der mit
  `from_raw_os_error` erzeugt wurde, und `io::Error::last_os_error()`), `async`-Closures und andere
  Vektoroperationen als die oben genannten.
- **Vom zweiten Durchgang des Reviews erreicht und mit 501 beantwortet:** `std::thread::sleep` mit
  einer Dauer größer als null, `env::current_dir()`, `env::temp_dir()`, `env::set_var`,
  `env::current_exe()`, `thread::park_timeout`, `Path::exists()`, der Name eines Hosts in
  `to_socket_addrs` und `Command`.
- **Ein Wert auf dem Stack kann auf höchstens 4096 Bytes ausgerichtet sein.**

### Fehler in 0.1.3 und was sie gelehrt haben

- **Eine Zeile wurde in der Form getestet, die einem gerade einfiel.** Funktionszeiger wurden mit
  Funktions-Items getestet, geboxte Closures mit `Fn`, geteilte Zeiger ohne Trait-Objekte,
  thread-lokale Werte ohne Destruktor, Umwandlungen in einen Supertrait mit einem einzigen
  Supertrait. Jedes davon hat eine zweite Form, die die Sprache anders behandelt, und jede zweite
  Form war fehlerhaft. Zwei davon lieferten falsche Ergebnisse. Regel: Ein Feature wird in jeder
  Form getestet, die die Sprache dafür hat, entnommen aus der Referenz und nicht aus dem Gedächtnis,
  wie die Arithmetik in 0.1.0. Die Aufrufe sind der nächste Katalog.
- **Eine ehrliche 501 kann trotzdem ein Loch mitten in gewöhnlichem Code sein.**
  `text.contains("fox")` und `collect::<Result<Vec<_>, _>>()` wurden korrekt abgelehnt, mit dem
  Namen dessen, was fehlte, und in keiner Version hatte ein Test nach ihnen gefragt, weil die
  Testprogramme kurze Texte verwendeten und nie in ein `Result` sammelten. Regel: Die Testprogramme
  schreibt nicht nur der Entwickler. Ein Reviewer mit dem Auftrag, das Rust zu schreiben, das in
  einer Seite stünde, findet die Aufrufe, die der Entwickler nicht macht.
- **Das Programm des Reviewers wurde ersetzt, während der Reviewer arbeitete.** Der Entwickler
  kopierte während des zweiten Durchgangs zweimal ohne ein Wort einen neueren Build darüber, und
  vier Funde ließen sich mitten in der Arbeit des Reviewers nicht mehr reproduzieren. Der Reviewer
  bemerkte die Zeit der Datei und ließ alles noch einmal laufen. Regel: Das Programm im Review wird
  zwischen zwei Durchgängen ersetzt oder mit einer Nachricht an den Reviewer, die die Zeit nennt.
- **Eine Übersetzung, geschrieben nach dem Aussehen des Typs.** Die Umwandlung eines Trait-Objekts
  behielt den Zeiger auf die Tabelle, weil beide Typen Trait-Objekte sind. Der eigene Code des
  Compilers für dieselbe Umwandlung ist kurz und sagt, wann das richtig ist. Regel: Wo der
  Interpreter tut, was die Codeerzeugung des Compilers tut, wird zuerst dieser Code gelesen, am
  festgelegten Commit.
- **Eine falsche Antwort, die auf einem sauberen Stack richtig aussah.** Der Parameter, der nie
  geschrieben wurde, lieferte null, solange nichts den Stack vorher benutzt hatte, und null war oft
  der richtige Wert. Der Fehler zeigte sich erst, wenn ein früherer Aufruf dort etwas anderes
  hinterlassen hatte. Regel: Die Tests laufen mit Speicher, der markiert statt genullt ist, damit
  das Lesen dessen, was niemand geschrieben hat, keinen plausiblen Wert ergeben kann.
- **Die Behauptung war größer als der Beleg.** Das README sagte, jede Zeile seiner Tabelle sei durch
  einen Vergleich mit nativem Rust abgedeckt. Eine Zeile mit einer einzigen getesteten Form ist
  nicht abgedeckt. Der Satz sagt jetzt, was verglichen wird.

## 0.1.2 (2026-11-29)

0.1.2 gibt Rusterpret eine Schnittstelle für Programme: einen MCP-Server und eine HTTP-API. Was ein
Mensch mit Rusterpret von Hand tut, kann jetzt auch ein Assistent oder ein Skript tun. Der
Interpreter und der Teil der Sprache, den er ausführt, sind die von 0.1.1. Es wurde unter Linux
entwickelt und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) und ist weder auf einem Mac noch
unter Windows gelaufen.

### Elf Operationen

| Operation | Was ein Mensch stattdessen von Hand tut |
| --- | --- |
| `about` | die ersten Zeilen lesen, die der Server ausgibt |
| `pages` | in den Ordner schauen |
| `describe` | die Seite öffnen und die Diagnose lesen oder die Signatur von `run` lesen |
| `run` | die Adresse einer Seite mit Werten in der Query öffnen |
| `get` | eine beliebige Adresse öffnen |
| `evaluate` | eine Datei speichern, sie öffnen und wieder löschen |
| `read` | eine Datei im Editor öffnen |
| `write` | eine Datei im Editor speichern oder ein Bild in den Ordner kopieren |
| `move` | eine Datei umbenennen oder verschieben |
| `remove` | eine Datei oder einen leeren Ordner löschen |
| `log` | das Terminal lesen, in dem der Server läuft |

- **Eine Implementierung, drei Zugänge.** Die HTTP-API, MCP über die Standardeingabe und MCP über
  HTTP rufen für jede Operation dieselbe Funktion auf, und eine Seite wird durch die Funktion
  ausgeführt, die auch die Anfrage eines Browsers beantwortet. Ein Test macht dieselben Aufrufe über
  alle drei Zugänge und vergleicht die Ergebnisse.
- **Eine Seite, die scheitert, ist ein Ergebnis.** `run`, `get` und `evaluate` geben den Status
  zurück, den ein Browser bekommt, mit der Diagnose oder der Meldung der Panic im Body. Ein Fehler
  ist nur, was die Schnittstelle selbst ablehnt, mit einer von fünf Arten: `invalid`,
  `unauthorized`, `denied`, `missing` und `failed`.
- **`describe` sagt, was eine Seite annimmt.** Es bereitet die Seite so vor, wie eine Anfrage es
  täte, und gibt die Parameter von `run` mit ihren Rust-Typen und je einem Beispielwert zurück,
  dazu, was `run` zurückgibt, die Dateien, aus denen die Seite gebaut wurde, und die Diagnose des
  Compilers, wenn sie nicht kompiliert.
- **`evaluate` führt Quelltext aus, der nicht auf der Platte liegt.** Der Text wird wie eine Seite
  von einem Analyseprozess analysiert, seine Module werden aus dem ausgelieferten Ordner gelesen,
  und nichts davon wird behalten.
- **`read` und `write` übertragen jede Datei.** Text wird als Text übertragen. Eine Datei, die kein
  reiner Text ist, wird in base64 übertragen, und `encoding` sagt, welches von beiden es ist.
- **`log` gibt zurück, was das Terminal zeigt.** Der Server behält jetzt die letzten 2,000 Zeilen
  seines Logs, höchstens 512 KiB Text, in einem Ring, der einmal beim Start des Servers angelegt
  wird. Ein Aufrufer, der die Nummer der letzten Zeile mitgibt, die er gesehen hat, bekommt
  nur, was danach kam. Eine Zeile von mehr als 1,024 Bytes wird abgeschnitten und endet mit der
  Angabe ihrer ganzen Länge, eine Seite, die viel ausgibt, kann also den Speicher des Servers nicht
  füllen.
- **Dateien bleiben im ausgelieferten Ordner.** Ein Pfad, der ihn verlässt, ein Name, der mit einem
  Punkt beginnt, und ein Link, der nach außen führt, werden abgelehnt. `move` ersetzt nichts, und
  `remove` nimmt eine einzelne Datei oder einen einzelnen leeren Ordner, kein einzelner Aufruf
  zerstört also mehr als eine Datei. Wird statt eines Ordners eine einzelne Datei ausgeliefert, kann
  nur diese Datei gelesen und geschrieben werden.

### Der MCP-Server

- **`rusterpret mcp <folder>`** spricht MCP über Standardeingabe und Standardausgabe, und so startet
  ein Client einen lokalen Server. Nichts lauscht auf einem Port. Das Log geht auf die
  Standardfehlerausgabe.
- **`rusterpret mcp <folder> --port <port>`** liefert die Website zusätzlich an einen Browser aus,
  ein Mensch sieht also die Seiten, die ein Assistent schreibt. `about` gibt die Adresse zurück.
- **Tools.** Die elf Operationen, jede mit einem Eingabeschema und einem Ausgabeschema. Ein Ergebnis
  kommt als `structuredContent` und als dasselbe JSON in einem Textblock. Eine abgelehnte Operation
  ist ein Ergebnis mit `isError` und ohne `structuredContent`, weil das Ausgabeschema das
  erfolgreiche Ergebnis beschreibt und ein Client dagegen prüft.
- **Ressourcen.** Jede Datei des ausgelieferten Ordners unter ihrer `file://`-Adresse und eine
  Vorlage für eine Datei über ihren Pfad.
- **Prompts.** `new-page`, `fix-page` und `explain-page` führen einen Assistenten durch die Tools.
  Ein Test prüft, dass es jedes Tool und jedes Feld eines Ergebnisses gibt, das ein Prompt nennt.
- **Zwei Generationen des Protokolls.** Eine Anfrage, deren `_meta` die Revision `2026-07-28` nennt,
  wird ohne Handshake beantwortet, mit `resultType`, Cache-Hinweisen und der Identität des Servers.
  Jede andere Anfrage wird so beantwortet, wie es die Revisionen mit `initialize` erwarten:
  `2025-11-25`, `2025-06-18`, `2025-03-26` und `2024-11-05`.
- **Über HTTP** antwortet derselbe Server unter `/.rusterpret/mcp`, mit einer JSON-Antwort für jedes
  `POST`, das eine verlangt, und mit Status 202 ohne Body für die anderen. Die Header
  `MCP-Protocol-Version`, `Mcp-Method` und `Mcp-Name` der neueren Revision müssen mit dem Body
  übereinstimmen.
- **Nicht vorhanden:** Benachrichtigungen, `subscriptions/listen` und `resources/subscribe`,
  Sampling, Elicitation, Completion und Tasks. Von einer geänderten Datei erfährt ein Client, wenn
  er erneut fragt.

### Die HTTP-API

- **`--api` schaltet sie ein.** Ohne den Schalter antwortet jede Adresse unterhalb von
  `/.rusterpret/` wie bisher: mit 404 für `GET` und 405 für jede andere Methode.
- **Ein Token ist nötig.** `RUSTERPRET_TOKEN` setzt es. Ohne die Variable liest Rusterpret bei jedem
  Start 16 Bytes aus der Zufallsquelle des Systems und gibt sie als Token aus.
- **`GET` oder `POST`.** Eine Operation, die nichts ändert, nimmt eine Query oder ein JSON-Objekt
  an. Eine Operation, die Dateien ändert, nimmt nur `POST` an. `GET /.rusterpret/api` listet die
  Operationen mit ihren Schemas auf.
- **Anfragen haben jetzt einen Body.** Der Server liest für eine Adresse der Schnittstelle einen
  Body von bis zu 4 MiB, und erst nachdem die Anfrage die Prüfungen von Token, Host und Origin
  bestanden hat. Ohne `--api` wird überhaupt kein Body gelesen, und eine Seite nimmt weiterhin nur
  `GET` an.
- **Was eine Antwort enthält, ist begrenzt.** Ein Body und der Text, den eine Seite ausgegeben hat,
  werden bei 1,048,576 Bytes abgeschnitten, eine längere Datei lehnt `read` ab, und `write` nimmt so
  viel an, wie `read` zurückgibt. Der Server behält von einer Zeile seines Logs bis zu 1,024 Bytes.

### Wer die Schnittstelle erreichen kann

Der Server lauscht wie bisher nur auf `127.0.0.1`. Eine Webseite, die in einem Browser auf demselben
Rechner geöffnet ist, kann Anfragen an diese Adresse senden. Die Schnittstelle über HTTP beantwortet
deshalb nur eine Anfrage, die das Token trägt, an `127.0.0.1` oder `localhost` mit dem Port des
Servers gerichtet ist und keinen anderen Origin nennt. Der Vergleich des Tokens hört nicht beim
ersten abweichenden Byte auf. MCP über die Standardeingabe braucht nichts davon: Nur der Prozess,
der Rusterpret gestartet hat, hält dessen Eingabe.

### Eine Seite liest nichts außerhalb des Ordners, solange die Schnittstelle eingeschaltet ist

Rust-Quelltext kann beim Kompilieren andere Dateien und die Umgebung einbinden, mit `include_str!`,
`include_bytes!`, `#[path]` und `option_env!`. Ein Programm, das über die Schnittstelle Seiten
schreibt, hätte damit jede Datei des Nutzers lesen können, und die Variablen der Umgebung des
Servers, darunter das Token. Solange die Schnittstelle eingeschaltet ist, mit `--api` oder mit
`rusterpret mcp`, gilt:

- **Die Analyse liest nur, was die Schnittstelle lesen kann:** Dateien im ausgelieferten Ordner,
  deren Name nicht mit einem Punkt beginnt, und wenn eine einzelne Datei ausgeliefert wird, nur
  diese Datei. Jede andere Datei, auch hinter einem Link im Ordner, wird mit einem Grund abgelehnt,
  und der Compiler meldet, dass er sie nicht lesen konnte. Ein Pfad wird zuerst in seine einfache
  Form gebracht, mit `..` lässt sich also nicht erfragen, ob es anderswo einen Ordner gibt. Die
  Quellen der Standardbibliothek bleiben lesbar, weil Diagnosen sie zitieren.
- **Die Analyseprozesse starten mit einer leeren Umgebung.**
- **Ohne die Schnittstelle ändert sich nichts.** `rusterpret serve` ohne `--api` kompiliert Seiten
  wie bisher.
- **Test.** Ein Test fragt auf sechs Wegen nach einer Datei außerhalb des Ordners und auf fünf nach
  einer versteckten Datei, über die API, über eine von der API geschriebene Seite und über MCP, mit
  einem Ordner und mit einer einzelnen Datei, und prüft, dass der Inhalt nie erscheint. Er prüft
  auch, dass dieselbe Seite mit dem Inhalt antwortet, wenn die Schnittstelle ausgeschaltet ist.

### JSON, von Hand geschrieben

Rusterpret hat keine Abhängigkeiten, es liest und schreibt JSON also selbst. Der Leser ist streng:
Er lehnt einen Namen ab, der in einem Objekt zweimal vorkommt, ein halbes Surrogatpaar, eine Zahl,
die JSON nicht erlaubt, und mehr als 64 verschachtelte Ebenen. Eine Zahl bleibt der Text, mit dem
sie geschrieben wurde, und wird nie zu einer Gleitkommazahl, ein Wert für den Parameter einer Seite
kommt also so an, wie der Aufrufer ihn geschrieben hat.

### Tests

- **Zehn neue Tests,** insgesamt 56: die Operationen über die API, die geschlossene Schnittstelle
  (Schalter, Token, `Host`, `Origin`, Methode, Medientyp, ein Body, der nicht gelesen wird),
  Verschieben und Löschen, MCP über die Standardeingabe in beiden Generationen, MCP über HTTP gegen
  Standardeingabe und API, jedes Ergebnis gegen das Ausgabeschema, das sein Tool ankündigt, die
  Prompts, `mcp` mit einem Port, die Dateien und Variablen, nach denen eine Seite beim Kompilieren
  fragt, und die Liste der Seiten mit Links im Kreis, Namen, die nirgends antworten, und Seiten,
  deren Datei verschwunden ist.
- **Die Ergebnisse prüft ein zweiter Leser gegen die Schemas.** Der Test hat einen eigenen
  JSON-Leser und eine eigene Schemaprüfung, über die Ausgabe des Programms urteilt also nicht der
  Leser des Programms.
- **Zwei weitere Fuzz-Ziele.** `json`: Was der JSON-Leser liest, wird geschrieben und erneut gelesen
  und ergibt denselben Wert, und base64 und Prozentkodierung geben zurück, was hineingegeben wurde.
  `message`: Ganze MCP-Nachrichten und ganze Anfragen an die HTTP-Schnittstelle laufen gegen eine
  Website im temporären Ordner, und Lesen, Schreiben, Verschieben und Löschen werden dabei
  ausgeführt. Nach jeder Eingabe müssen die Dateien außerhalb der Website und die versteckten
  Dateien in ihr so sein, wie sie waren, und jede Antwort muss eine Zeile gültiges JSON sein.
- **Der offizielle Client.** `tests/reference/check.mjs` steuert den Server mit dem TypeScript-SDK
  für MCP, Version 1.32.2, über beide Transporte: je 32 Prüfungen. Dieser Client prüft jedes
  Ergebnis mit einem eigenen Validator gegen das Ausgabeschema des Tools. Das SDK ist nicht Teil des
  Repositorys, `testctl.py` führt diesen Bereich also dort aus, wo es installiert ist, und meldet
  ihn anderswo als übersprungen.

### Ein unabhängiges Review vor der Veröffentlichung

Bevor 0.1.2 veröffentlicht wurde, las ein zweiter Reviewer, der den Code nicht geschrieben hatte,
den Code und griff das gebaute Programm an: als Webseite im Browser, als Client ohne das Token und
als Client, der es hat. Die Zugriffsprüfungen hielten. Vierzehn Punkte wurden gefunden. Alle sind
korrigiert, und jeder hat einen Test:

| Fund | Korrektur |
| --- | --- |
| Über `evaluate` lieferte `include_str!(".env")` eine versteckte Datei des Ordners und bei einer einzelnen ausgelieferten Datei jede Datei des Ordners um sie herum | die Analyse liest nur, was `read` zurückgibt |
| `pages` und die Liste der Ressourcen endeten nicht, wenn Links im Ordner im Kreis führten | ein Ordner, der ein Link ist, wird aufgelistet und nicht betreten |
| Der Server behielt das vorbereitete Programm jeder Seite für immer, auch von Seiten, die gelöscht wurden | ein vorbereitetes Programm wird aufgegeben, wenn seine Datei verschwunden ist. `about` sagt, wie viele gehalten werden |
| Ein Name, der mit `@` beginnt, ließ den Compiler eine Datei mit Argumenten lesen | ein solcher Name erreicht den Compiler als `./@…` |
| `describe` und `pages` nannten Dateien in einer Form, die `read` ablehnt: absolute Pfade, der Name von der Kommandozeile, ein Name ohne seinen Ordner | sie nennen Dateien so, wie `read` sie annimmt |
| Die Antwort auf einen zu großen Body kam nicht an, wenn der Client den Body wirklich sendete | der Server liest bis zu 8 MiB dessen, was er nicht verwendet, bevor er schließt, und beantwortet `Expect: 100-continue` |
| `..` hinter einem Ordner außerhalb der Website verriet, ob es diesen Ordner gibt | ein Pfad wird in seine einfache Form gebracht, bevor das Dateisystem nach irgendetwas gefragt wird |
| Ein Link im Ordner auf eine versteckte Datei öffnete diese Datei für `read` und `write` | der Name, zu dem ein Link führt, wird geprüft wie der Name, nach dem gefragt wurde |
| Die Analyse behielt vier Variablen der Umgebung | sie behält keine |
| Ein Body, der bei 1,048,576 Bytes mitten in einem Zeichen abgeschnitten wurde, kam in base64 | abgeschnitten wird am Zeichen davor |
| `read` gab ein Megabyte Nullbytes als sechs Megabyte Text zurück, den `write` ablehnte | Text mit solchen Steuerzeichen kommt in base64 |
| `pages` nannte Adressen, die nicht antworten, für `UP.RS` und für ein Programm neben einer Datei desselben Namens | jede Adresse wird bei demselben Code erfragt, der eine Anfrage beantwortet. Eine Datei ohne Adresse hat keine |
| Die Revision `2025-03-26` wurde angeboten, und ihre Arrays von Nachrichten wurden abgelehnt | Arrays werden beantwortet |
| Ein Header-Wert mit einem Tabulator wurde wortlos verworfen | ein Tabulator ist Teil eines Werts |

Das Fuzz-Ziel `message` fand danach einen weiteren Fehler, und zwar in seiner eigenen Prüfung: Es
erwartete eine einzelne Antwort, wo ein Array von Nachrichten ein Array von Antworten bekommt. Die
Eingabe bleibt als Starteingabe und als Fall der Tests erhalten.

Das korrigierte Programm ging zurück an den Reviewer, der die vierzehn Korrekturen bestätigte und
acht kleinere Punkte fand, die meisten davon in den Korrekturen selbst:

- **Ein Array von Nachrichten konnte eine Antwort beliebiger Größe verlangen.** Ein Array enthält
  jetzt höchstens 16 Nachrichten.
- **Eine abgelehnte Datei blieb abgelehnt.** Eine Seite, die nach einer Datei gefragt hatte, die sie
  nicht lesen darf, behielt ihre Diagnose, als die Datei lesbar wurde. Eine solche Seite wird jetzt
  von jeder Anfrage erneut vorbereitet.
- **Eine irreführende Diagnose.** Bei einer einzelnen ausgelieferten Datei wurde `mod helper;` mit
  dem Rat beantwortet, eine Datei anzulegen, die es gibt. Die Diagnose endet jetzt mit den Dateien,
  die nicht gelesen wurden.
- **`pages` nannte keine Adresse für eine Datei, deren voller Name antwortet,** für `twin.html`
  neben einer Datei `twin`. Es versucht jetzt die kurze Adresse und dann die volle.
- **Eine Nachricht der Revision `2026-07-28` in einem Array übersprang den Vergleich mit den
  Headern.** Diese Revision kennt keine Arrays, eine solche Nachricht wird dort also abgelehnt.
- **`move` konnte einen Link so umlenken, dass er nach außen führte,** und danach konnte ihn nichts
  mehr anfassen. `move` verschiebt jetzt keine Links mehr, und `remove` löscht einen Link selbst,
  wohin er auch führt.
- **Die Analyse konnte jede Datei der Toolchain lesen,** nicht nur die Quellen der
  Standardbibliothek. Jetzt sind es nur noch diese Quellen.
- **Was eine Seite ohne Zeilenvorschub am Ende ausgibt, geht verloren.** Das ist älter als die
  Schnittstelle und wird in 0.1.2 nicht korrigiert. Es steht unter den bekannten Grenzen.

Ein dritter Durchgang bestätigte diese Korrekturen und fand noch zwei Dinge. Die Zeile, die die
Dateien nennt, die dem Compiler nicht gezeigt wurden, erschien auch bei einem vertippten Dateinamen,
weil der Compiler für einen Vorschlag einen Ordner weiter oben nachsieht: Die Zeile sagt jetzt, was
geschehen ist, und nicht, warum die Seite scheitert. Und eine Benachrichtigung der Revision
`2026-07-28` in einem Array wurde beantwortet, was mit einer Benachrichtigung nie geschieht.

### Gemessen

Alle Zahlen wurden auf der Linux-Testmaschine gemessen, während sie ruhig war, mit `measure.py`,
abwechselnd gegen `rusterpret` 0.1.1, wie von crates.io installiert, je drei Läufe, nach demselben
Start der Maschine wie die Zahlen von 0.1.1. Andere Prozesse verbrauchten während der Läufe 0.02 bis
0.06 Prozessoren. Die Zahlen stehen mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Eine Anfrage dauert so lange wie in 0.1.1.** Die erste Anfrage eines frisch gestarteten Servers
  dauert 33.7 bis 34.4 ms gegenüber 33.5 bis 34.1 ms, eine Anfrage nach einer Änderung 9.4 bis
  9.9 ms bei einer Seite mit 7 Zeilen und 40.2 bis 41.1 ms bei einem Programm mit 196 Zeilen.
- **`fib(27)` fiel 1 bis 3 Prozent langsamer aus,** 33.73 bis 33.85 ms gegenüber 32.91 bis 33.40 ms,
  und die Seite mit einem Modul 0.1 bis 0.7 ms. Der Interpreter hat denselben Quellcode, und die
  Ursache wurde nicht eingegrenzt. Eine erste Serie mit einem anderen Build von 0.1.2 hatte das für
  `fib(27)` nicht gezeigt.
- **Ein Aufruf über die Schnittstelle kostet kaum mehr als die Anfrage eines Browsers:** 0.02 bis
  0.08 ms mehr über die HTTP-API, 0.05 bis 0.11 ms mehr mit MCP über HTTP. MCP über die
  Standardeingabe ist der schnellste Weg, mit 0.08 bis 0.10 ms bei einer kleinen Seite, weil keine
  Verbindung geöffnet wird.
- **Eine Änderung über die Schnittstelle kostet etwa, was sie von Hand kostet.** `write` und `run`
  dauern zusammen 9.3 bis 10.7 ms bei einer kleinen Seite und 41.3 bis 42.3 ms bei 196 Zeilen. Die
  Datei zu speichern und wie ein Browser anzufragen, dauert 10.2 ms und 41.0 bis 41.2 ms.
- **Der Speicher liegt dort, wo er war,** nachdem die erste Serie den Server mit vier Clients bei 75
  bis 80 MiB gezeigt hatte (siehe die Fehler unten). In der veröffentlichten Form belegt der Server
  dort 45 bis 56 MiB, gegenüber 46 bis 54 MiB in 0.1.1, und alle Prozesse zusammen 574 bis 653 MiB
  gegenüber 592 bis 644 MiB.
- **Das Programm ist 30 Prozent größer:** 1,213,016 Bytes statt 934,160, gebaut in 5.6 Sekunden
  statt 3.9. Der erste Start bereitet die Standardbibliothek in 14.13 bis 14.63 s vor, wie zuvor.

### Überprüfung von 0.1.2

- 56 Tests in `tests/acceptance.rs`, alle unter Linux. Davon starten 55 das echte Programm und
  sprechen mit ihm über HTTP oder über seine Standardeingabe, einer hält die sechs Sprachen und den
  Installer synchron und lehnt einen Platzhalter ab, der in einem Dokument stehen geblieben ist. Die
  Vergleiche mit nativem Rust sind die von 0.1.0.
- Neue Tests gegenüber 0.1.1: die zehn oben aufgeführten Tests der Schnittstelle. Wo ein Test der
  Schnittstelle eine Seite ausführt, vergleicht er die Antwort mit derselben Datei, nativ
  kompiliert, wie es die Tests der Seiten tun.
- `uv run --no-project testctl.py full` lief auf dem endgültigen Stand durch, auf einer isolierten
  Kopie, mit gesetztem `RUSTERPRET_REFERENCE`. Ausgeführt: Formatierung und Lint des Programms und
  des Fuzz-Pakets, die 56 Tests, die Prüfung mit dem offiziellen TypeScript-Client (32 Prüfungen
  über jeden Transport), der vertiefte Zufallslauf mit neuem Seed (jeder Fall des Katalogs der
  Arithmetik, jede der 70 Dateien des Compilers und je 20,000 Runden für die anderen Vergleiche und
  für Zufallsanfragen, in diesem Budget nichts gefunden), drei Minuten Fuzzing für jedes der drei
  Ziele (in diesem Budget nichts gefunden) und `cargo package`. Aus einem früheren Lauf übernommen:
  nichts. Übersprungen: Miri und Loom, weil das Skript in `src/` kein `unsafe`, keine Atomics und
  kein `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet, und
  der Lauf sagt das.
- Das oben beschriebene Review: drei Durchgänge eines Reviewers, der den Code nicht geschrieben
  hatte, mit dem gebauten Programm. Nach dem dritten Durchgang änderte sich das Programm an zwei
  Stellen, im Wortlaut einer Zeile einer Diagnose und in der Antwort auf eine Benachrichtigung in
  einem Array, und beide haben einen Test.
- Die Messungen liefen mit `measure.py` auf dem Code, der veröffentlicht wird: der Benchmark dreimal
  gegen das installierte 0.1.1 und dreimal gegen 0.1.2, abwechselnd, drei Läufe der Messung
  `endurance`, der erste Start dreimal pro Version, die erste Anfrage nach einer Pause mit 15 Starts
  pro Zeile und drei Läufe der Phase `interface`. Jede Zahl, die die Dokumente für 0.1.2 nennen,
  stammt aus diesen Läufen, außer den Zahlen, die sie als die der ersten Serie bezeichnen und als
  die des kurzen Laufs der Phase `long`, der den Speicher des Servers verglichen hat.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war. Eine Zeile wurde
  nicht wiederholt: das Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen
  Adressen öffnen.
- Nicht ausgeführt: alles unter macOS, alles unter Windows, ein an den MCP-Server angeschlossenes
  Produkt mit einem Assistenten, ein Client der Revision `2026-07-28`, den jemand anderes
  geschrieben hat, die Phasen `written` und `pages` von `measure.py` und dessen Phase `long` über
  mehr als 8,000 Vorbereitungen, eine Messung über mehrere Stunden, mehr als vier Clients
  gleichzeitig.

### Veröffentlichung von 0.1.2

Veröffentlicht am 2026-11-29: der Commit `1236962` mit dem Tag `v0.1.2` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.2 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.2 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 7.4 Sekunden, der Build 6.0 Sekunden. Der erste Start des installierten Befehls bereitete die Standardbibliothek in 15.5 Sekunden vor, während auf dem Rechner andere Arbeit lief. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/`: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 1,213,952 Bytes, etwas mehr als der Build im Checkout, weil die hineinkompilierten Pfade länger sind.
- Die Schnittstelle des installierten Befehls: Als `rusterpret mcp` auf einer Kopie von `examples/site` gestartet, antwortete er dem offiziellen TypeScript-Client für MCP mit elf Tools, drei Prompts und den Dateien des Ordners, und `run` gab für `/double` mit `x=21` `42` zurück. Mit `--port` gestartet, nannte das Tool `about` die Adresse, und `curl` bekam dort `42`, während der Client verbunden war.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.1 enthielt, ersetzte es in 6.3 Sekunden durch 0.1.2. Der erste Start danach bereitete die Standardbibliothek erneut vor, in 14.9 Sekunden. Der Ordner von 0.1.1 blieb im Cache-Ordner neben dem neuen, mit 101 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.2. 27 Sekunden insgesamt, 6.1 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys bestand `cargo test` mit 56 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert. Dieselbe Prüfung auf einem Mac ist derzeit nicht möglich: Für dieses Projekt gibt es keinen Mac.

### In 0.1.2 noch nicht unterstützt

Alles, was für 0.1.1 aufgeführt ist, gilt weiterhin. 0.1.2 fügt der Sprache nichts hinzu. Für die
Schnittstelle:

- **Was eine Seite ohne Zeilenvorschub am Ende ausgibt, geht verloren,** es sei denn, die Seite
  leert den Puffer ihrer Standardausgabe. Das Review der Schnittstelle hat es gefunden, und es gilt
  auch für das Log des Servers.
- **Kein Assistent war angeschlossen.** Der MCP-Server wurde von seinen eigenen Tests und vom
  offiziellen TypeScript-Client geprüft, der die Revision `2025-11-25` spricht. Kein Produkt mit
  einem Assistenten wurde ausprobiert, und ein fremder Client, der `2026-07-28` spricht, stand nicht
  zur Verfügung.
- **Keine Benachrichtigungen.** Der Server sagt keinem Client, dass sich eine Datei geändert hat.
- **Eine Seite nimmt nur `GET` an,** die Schnittstelle kann einer Seite also keinen Body senden.
- **Lange Listen werden abgeschnitten.** `pages` und die Ressourcen listen höchstens 5,000 Dateien
  auf und sagen, wenn es mehr gibt. Nach dem Rest lässt sich nicht fragen.

### Fehler in 0.1.2 und was sie gelehrt haben

- **Ein Log, das den Speicher der Anfrage-Threads festhielt.** Die erste Form des Logs behielt jede
  Zeile als eigene kleine Allokation, vorgenommen in dem Thread, der die Anfrage beantwortete. Diese
  Allokationen leben lange, und sie lagen zwischen den großen kurzlebigen desselben Threads, der
  Allokator konnte also nichts von diesem Speicher zurückgeben. Mit vier Clients belegte der Server
  75 bis 80 MiB statt 46 bis 54 MiB, das sind 21 bis 34 MiB mehr. Die Messung `endurance` zeigte
  es, ein Lauf ohne die behaltenen Zeilen bestätigte die Ursache, und das Log ist jetzt ein Ring,
  der einmal angelegt wird. Die Regel von 0.1.1 hat gegriffen: Was eine Version schlechter macht,
  wird angesehen, bevor sie veröffentlicht wird. Neue Regel: Was lange lebt, wird nicht Stück für
  Stück auf dem Weg einer Anfrage allokiert.
- **Drei Läufe in einer Datei.** Die Phase von `measure.py` für die Schnittstelle wurde mit einem
  Lauf ausprobiert und dann auf drei umgestellt. Eine Schleifenvariable trug den Namen der
  Variablen, die die Ergebnisdatei benannte, jeder Lauf wurde also in dieselbe Datei geschrieben,
  und zwei von drei gingen verloren. Die Phase lief erneut. Regel: Ein Messskript läuft einmal in
  seiner endgültigen Form, bevor das ruhige Zeitfenster dafür verbraucht wird.
- **Eine Grenze, die dieselbe Person geschrieben und getestet hat.** Die Regel, dass eine Seite
  nichts außerhalb des Ordners liest, wurde mit einem Test geschrieben, der auf sechs Wegen nach
  einer Datei außerhalb fragte, und alle sechs wurden abgelehnt. Eine versteckte Datei im Ordner war
  nicht darunter, obwohl die Operation `read` genau das ablehnt. Der Reviewer fragte zuerst nach
  `.env`. Regel: Code, der Eingaben von einem Programm annimmt, wird vor der Veröffentlichung von
  jemandem angegriffen, der ihn nicht geschrieben hat, und eine Grenze wird gegen alles getestet,
  was die benachbarte Grenze ablehnt.
- **Ein Statuscode, den der Client nicht lesen konnte.** Die erste Fassung beantwortete jeden
  JSON-RPC-Fehler über HTTP mit Status 400. Der offizielle Client liest einen Fehler nur aus einer
  Antwort mit Status 200 und meldete eine abgebrochene Verbindung statt „unknown tool“. Die eigenen
  Tests waren durchgelaufen, weil sie erwarteten, was das Programm tat. Regel: Ein Protokoll wird
  vor der Veröffentlichung mit einer Implementierung geprüft, die jemand anderes geschrieben hat.
- **Eine Prüfung, die die Reihenfolge von Namen verglich.** Die Prüfung der Fähigkeiten verglich
  zwei JSON-Objekte als Text und scheiterte, obwohl beide dieselben Felder enthielten. Regel: Eine
  Prüfung vergleicht, was das Protokoll festlegt, und die Reihenfolge der Felder eines Objekts
  gehört nicht dazu.
- **Ein Ausgabeschema ändert, was ein Fehler enthalten darf.** Mit den Schemas konnte eine
  abgelehnte Operation ihren Grund nicht mehr als `structuredContent` zurückgeben: Der Client prüft
  dieses Feld gegen das Schema des erfolgreichen Ergebnisses und hätte jede Ablehnung
  zurückgewiesen. Gefunden wurde das beim Lesen der Quellen des Clients, bevor die Schemas
  geschrieben wurden, nicht durch einen fehlschlagenden Test.

## 0.1.1 (2026-11-29)

0.1.1 härtet 0.1.0 und führt denselben Teil der Sprache aus. Es macht das Einzige wieder schnell,
was 0.1.0 langsamer gemacht hatte, die erste Anfrage eines frisch gestarteten Servers, es holt die
Skripte der Messungen ins Repository, und es korrigiert einen Hinweis des Installers. Es wurde unter
Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) und ist weder auf einem Mac
noch unter Windows gelaufen.

### Die erste Anfrage wartet nicht mehr auf die Bibliotheksfunktionen einer Panic

Seit 0.1.0 übersetzt jeder Analyseprozess bei seinem Start die Bibliotheksfunktionen einer Panic,
etwa 900 davon, damit jede Seite von ihnen ausgehen kann. Das dauerte etwa 80 ms, und eine Anfrage,
die in dem Moment eintraf, in dem der Server seinen Port geöffnet hatte, wartete darauf: 112 bis
116 ms statt der 34 bis 35 ms von 0.0.3, in der Messung von 0.1.0.

Ein Analyseprozess schreibt diese übersetzten Funktionen jetzt in den Cache-Ordner, neben die
vorbereitete Standardbibliothek, und der nächste Analyseprozess liest sie, statt sie zu übersetzen.

- **Die Datei gehört zu einem Programm und einer Bibliothek.** Ihr Name enthält einen Hash des
  Programms `rusterpret`, das sie geschrieben hat, und sie liegt im Ordner der Bibliothek, aus der
  sie übersetzt wurde. Ein anderer Build des Programms liest sie nicht.
- **Eine beschädigte Datei kostet nichts als Zeit.** Die Datei endet mit einem Hash ihres Inhalts.
  Eine Datei, deren Hash nicht passt, wird ignoriert, die Funktionen werden wie bisher übersetzt,
  und die Datei wird ersetzt. Sie wird zuerst unter einem anderen Namen geschrieben und dann
  umbenannt, kein Prozess liest also eine halb geschriebene Datei.
- **Die drei neuesten Dateien werden behalten,** damit Builds, die während der Entwicklung
  aufeinander folgen, den Ordner nicht füllen.
- **Was es kostet.** Die Übersetzung beim Start war zugleich die erste Arbeit des Compilers in
  diesem Prozess gewesen. Ohne sie dauert die erste Vorbereitung eines Analyseprozesses 25.9 bis
  26.7 ms statt 22.1 bis 24.4 ms, wenn die Anfrage 0.2 Sekunden oder mehr nach dem Start kommt. Nur
  diese eine Vorbereitung ist betroffen.
- **Test.** Ein Test startet einen Server mit einem eigenen Cache-Ordner und prüft, dass die Datei
  entsteht, dass ein zweiter Server sie liest und nicht erneut schreibt und dass eine beschädigte
  Datei und eine Datei mit einem geänderten Byte ersetzt werden. Die Seite des Tests fängt Panics
  ab, die gelesenen Funktionen sind also die, die auch laufen.

### Die Messungen liegen im Repository

Die Zahlen von 0.1.0 wurden mit Skripten gemessen, die außerhalb des Repositorys lagen. `measure.py`
fasst sie zusammen: Es lässt den Benchmark im Wechsel mit einem älteren Programm laufen, stellt vor
jedem Lauf den Zustand des Page Cache her, zählt zusammen, was die anderen Prozesse der Maschine
verbrauchen, und misst den ersten Start, die erste Anfrage nach einer Pause sowie den Speicher mit
vielen Seiten und über 100,000 Vorbereitungen. Seine letzte Phase gibt den niedrigsten und den
höchsten Wert der Läufe aus, und das sind die Zeilen der Tabellen in
[`BENCHMARKS.md`](BENCHMARKS.md). `CONTRIBUTING.md` beschreibt jede Phase mit ihrer Dauer. Die Zahlen
von 0.1.1 wurden mit `measure.py` selbst gemessen.

### Der Installer nennt den richtigen Ordner

Mit `--root <folder>` ausgeführt, endete der Installer mit dem Hinweis, `~/.cargo/bin` in den PATH
aufzunehmen, obwohl der Befehl in `<folder>/bin` installiert worden war. Das hat die
Installationsprüfung von 0.1.0 gefunden. Der Hinweis nennt jetzt den Ordner, der angegeben wurde.

### Gemessen

Alle Zahlen wurden auf der Linux-Testmaschine gemessen, während sie ruhig war, mit `measure.py`,
abwechselnd gegen `rusterpret` 0.1.0, wie von crates.io installiert, je drei Läufe, nach demselben
Start der Maschine wie die Zahlen von 0.1.0. Andere Prozesse verbrauchten während der Läufe 0.03 bis
0.08 Prozessoren. Die Zahlen stehen mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md).

- **Die erste Anfrage eines frisch gestarteten Servers dauert 33.5 bis 33.8 ms statt 114.5 bis
  115.5 ms.** Das ist wieder die Zeit von 0.0.3, die bei 34.3 bis 35.1 ms lag.
- **Eine Anfrage, die 0.2 Sekunden oder mehr nach dem Start eintrifft, dauert 25.9 bis 26.7 ms statt
  22.1 bis 24.4 ms,** weil sie jetzt die erste Arbeit des Compilers im Analyseprozess ist.
- **Ein frischer Analyseprozess braucht 86 bis 94 ms für seine erste Vorbereitung eines Programms
  mit 196 Zeilen statt 156 bis 158 ms,** und bis dahin belegt er 30 MiB statt 123 bis 124 MiB.
- **Eine Anfrage nach einer Änderung dauert so lange wie in 0.1.0:** 9.8 bis 9.9 ms bei einer Seite
  mit 7 Zeilen, 40.8 bis 41.3 ms bei einem Programm mit 196 Zeilen und 28.7 bis 29.1 ms bei einer
  Seite mit einem Modul.
- **Das Interpretieren hat denselben Quellcode, und zwei Programme fielen langsamer aus.** `fib(27)`
  braucht 33.3 bis 33.5 ms, wie in 0.1.0. `integers.rs` und `math.rs`, die beiden Testprogramme, die
  am meisten rechnen, liegen in zwei von drei Läufen 0.3 bis 2.7 Prozent über 0.1.0 und im dritten
  8.7 bis 11.8 Prozent. Das installierte 0.1.0 und der Build von 0.1.1 im Checkout sind verschiedene
  Builds, und der Build von 0.1.0 im Checkout hatte ebenso weit über seinem installierten Build
  gelegen, wie es die beiden gewöhnlichen Läufe tun. Der eine langsame Lauf jedes Programms ist
  nicht erklärt.
- **Auf einer ausgelasteten Maschine,** auf der jeder der 32 Prozessoren ausgelastet wird, dauert
  eine Vorbereitung des Programms mit 196 Zeilen 113 bis 116 ms statt 41 bis 42 ms, und die
  langsamste von 4,500 dauerte 160 ms.
- **Der Speicher mit vier Clients liegt dort, wo er war:** Der Server und seine vier Analyseprozesse
  belegten zusammen über 20,004 Vorbereitungen 592 bis 644 MiB, gegenüber 587 bis 658 MiB in 0.1.0.
  Mit einem Client hatte der Analyseprozess 121 bis 142 MiB statt 126.3 bis 126.5 MiB. Er wächst
  nicht, und warum sich seine Größe jetzt bewegt, wurde nicht untersucht.
- **Der erste Start bereitet die Standardbibliothek in 14.15 bis 14.62 s vor,** wie zuvor. Die
  Binärdatei belegt 934,160 Bytes statt 902,376 und die Datei im Cache-Ordner 716,455 Bytes.

### Überprüfung von 0.1.1

- 46 Tests in `tests/acceptance.rs`, alle unter Linux. Davon laufen 45 gegen den echten Server über
  echtes HTTP, einer hält die sechs Sprachen und den Installer synchron und lehnt einen Platzhalter
  ab, der in einem Dokument stehen geblieben ist. Der neue Test ist der für die Datei im
  Cache-Ordner. Die Vergleiche mit nativem Rust sind die von 0.1.0.
- `uv run --no-project testctl.py full` lief auf dem endgültigen Stand durch, auf einer isolierten
  Kopie. Ausgeführt: Formatierung und Lint des Programms und des Fuzz-Pakets, die 46 Tests, der
  vertiefte Zufallslauf mit neuem Seed (jeder Fall des Katalogs der Arithmetik, jede der 70 Dateien
  des Compilers und je 20,000 Runden für die anderen Vergleiche und für Zufallsanfragen, in diesem
  Budget nichts gefunden), drei Minuten Fuzzing des HTTP-Parsers (in diesem Budget nichts gefunden)
  und `cargo package`. Aus einem früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, weil
  das Skript in `src/` kein `unsafe`, keine Atomics und kein `UnsafeCell` gefunden hat.
  Unvollständig: nichts. Ein Zeitplan ist nicht eingerichtet, und der Lauf sagt das.
- Die Messungen liefen mit `measure.py` auf dem Code, der veröffentlicht wird: der Benchmark dreimal
  gegen das installierte 0.1.0 und dreimal gegen 0.1.1, abwechselnd, drei weitere Läufe mit einer
  gerade geschriebenen Bibliothek, drei Läufe der Messung `endurance`, der erste Start dreimal pro
  Version und die erste Anfrage nach einer Pause mit 15 Starts pro Zeile. Jede Zahl, die die
  Dokumente für 0.1.1 nennen, stammt aus diesen Läufen. Eine erste Serie war gemessen worden, bevor
  die Datei den Hash ihres Inhalts bekam. Sie wird nicht genannt.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war. Eine Zeile wurde
  nicht wiederholt: das Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen
  Adressen öffnen.
- Nicht ausgeführt: alles unter macOS, alles unter Windows, die Phasen `pages` und `long` von
  `measure.py` (der Speicher mit 24 Seiten und über 100,000 Vorbereitungen, zuletzt für 0.1.0
  gemessen), eine Messung über mehrere Stunden, mehr als vier Clients gleichzeitig und Fuzzing von
  etwas anderem als dem HTTP-Parser.

### Veröffentlichung von 0.1.1

Veröffentlicht am 2026-11-29: der Commit `dc3f250` mit dem Tag `v0.1.1` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.1 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.1 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 5.2 Sekunden, der Build 4.4 Sekunden. Mit `--root` nennt der Installer am Ende jetzt den Ordner, in den der Befehl installiert wurde. Der erste Start des installierten Befehls bereitete die Standardbibliothek in 14.8 Sekunden vor, während auf dem Rechner andere Arbeit lief. Vor der Veröffentlichung hatte er in den drei gemessenen Starts 14.15 bis 14.62 Sekunden gedauert und mit dem paketierten Crate 14.71 Sekunden, und das README nennt beides als eine Spanne. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/`: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 934,376 Bytes, etwas mehr als der Build im Checkout, weil die hineinkompilierten Pfade länger sind. Nach dem ersten Start lagen im Cache-Ordner die vorbereitete Bibliothek und die Datei der übersetzten Bibliotheksfunktionen.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.1.0 enthielt, ersetzte es in 4.8 Sekunden durch 0.1.1. Der erste Start danach bereitete die Standardbibliothek erneut vor, in 14.8 Sekunden. Der Ordner von 0.1.0 blieb im Cache-Ordner neben dem neuen, mit 100 MB und 101 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.1. 27 Sekunden insgesamt, 4.4 Sekunden für den Build. Der Installer von rustup meldete erneut, dass das Home-Verzeichnis nicht das des Nutzers war, und machte weiter. Ohne `--root` endet der Installer mit dem Hinweis, `~/.cargo/bin` in den PATH aufzunehmen, und dorthin wurde der Befehl auch installiert. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys bestand `cargo test` mit 46 Tests.

Abgesehen von cargos eigener Ablage heruntergeladener Crates wurde außerhalb der Verzeichnisse dieser Prüfung auf dem Rechner nichts verändert. Dieselbe Prüfung auf einem Mac ist derzeit nicht möglich: Für dieses Projekt gibt es keinen Mac.

### In 0.1.1 noch nicht unterstützt

Alles, was für 0.1.0 aufgeführt ist, gilt weiterhin. 0.1.1 fügt der Sprache nichts hinzu.

### Fehler in 0.1.1 und was sie gelehrt haben

- **Zahlen aus Skripten, die sonst niemand hat.** Die Messungen von 0.1.0 stammten aus Skripten in
  einem temporären Ordner, und das Arbeitsdokument beschrieb in Worten, was sie taten. Das Dokument
  sagt auch, dass nichts vom Projekt außerhalb des Repositorys aufbewahrt wird. Regel: Ein Skript,
  das eine veröffentlichte Zahl liefert, wird committet, bevor die Zahl veröffentlicht wird.
- **Sehenden Auges langsamer gemacht und vor der Veröffentlichung nicht behoben.** 0.1.0 wurde mit
  einer ersten Anfrage veröffentlicht, die dreimal so langsam war wie in 0.0.3. Das Changelog sagte
  das, und die offenen Arbeiten nannten den Ausweg. Der Ausweg kostete eine Stunde, wenige Stunden
  nach der Veröffentlichung. Regel: Bevor eine Version veröffentlicht wird, wird alles, was sie
  langsamer macht, noch einmal daraufhin angesehen, ob es eine Korrektur gibt, die in dieselbe
  Version passt.
- **Eine Versionsnummer, die der Inhaber nicht erwartet hatte.** 0.1.0 folgte auf 0.0.3, weil die
  geltende Regel dem Entwickler erlaubte, eine neue Minor-Nummer zu vergeben, wenn ein Meilenstein
  der Roadmap erreicht war. Der Inhaber hatte 0.0.4 erwartet und bezeichnete den Sprung als falsch.
  Eine veröffentlichte Nummer lässt sich nicht zurücknehmen, 0.1.0 bleibt also. Regel: Jedes Release
  bekommt die nächste Patch-Nummer, ohne Lücke, und eine neue Minor-Nummer braucht die ausdrückliche
  Freigabe des Inhabers.

## 0.1.0 (2026-11-29)

0.1.0 wurde unter Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Es ist
weder auf einem Mac noch unter Windows gelaufen.

0.1.0 ist die erste Version mit einer Minor-Nummer. Die Roadmap vergibt eine solche Nummer, wenn eine
Serie ihren Nachweis erbracht hat, und mit dieser Version haben das zwei getan: Die Basis von 0.0.x
ist gehärtet, und die Arithmetik von 0.1.x ist gegen natives Rust belegt. Zwei Sitzungen haben
gleichzeitig daran gearbeitet, jede auf einem eigenen Branch: die eine an der Härtung und am Nachweis,
die andere am Unwinding und an einer schnelleren Vorbereitung. Die Branches wurden zusammengeführt,
und alles Folgende wurde auf dem zusammengeführten Code getestet und gemessen.

### Die Arithmetik ist belegt

Die Serie 0.1.x der Roadmap verlangt einen Katalog von Randwerten je Typ und eine native Referenz mit
denselben Überlaufprüfungen.

- **Ein Katalog mit 25,456 Fällen.** `tests/programs/arithmetic.rs` enthält die zwölf Ganzzahltypen
  mit 28 Gruppen von Operationen auf 8 × 8 Randwerten, Negation und Betrag der vorzeichenbehafteten
  Typen, Casts aus jedem Ganzzahltyp, `f32` und `f64` mit zehn Gruppen auf 12 × 12 Randwerten
  einschließlich NaN, der Unendlichkeiten und beider Nullen, dazu Zeichen, Wahrheitswerte,
  zusammengesetzte Zuweisungen, Verschiebungen um Werte anderer Typen, `Wrapping`, `Saturating` und
  `NonZero`. In 2,952 der Fälle bricht natives Rust mit einer Panic ab, mit zwölf verschiedenen
  Meldungen (der Überlauf eines Operators, Division durch null, `MIN / -1`, eine zu weite
  Verschiebung, der Logarithmus von null), und dort muss die Meldung dieselbe sein. Kein Fall weicht
  ab.
- **Der Katalog findet echte Fehler.** Eine frühere Form des Katalogs mit 24,624 Fällen lief auch
  gegen den Arbeitsstand vom Nachmittag des 2026-11-28, vor den Korrekturen für `f32` und die
  mathematischen Funktionen, die 0.0.3 enthält. Dort meldete sie 1,218 Abweichungen in 22 Gruppen,
  sie hätte diese Fehler also ebenfalls gefunden.
- **Die eigenen Testdateien des Compilers.** `tests/suite/numbers-arithmetic` enthält die 70
  Rust-Dateien aus `tests/ui/numbers-arithmetic` des Compilers am festgelegten Commit, unverändert.
  Ein Test kompiliert jede davon nativ mit den Flags des Interpreters (Edition 2024,
  Überlaufprüfungen und Debug-Assertions eingeschaltet), führt sie aus und fragt Rusterpret nach
  derselben Datei mit angehängtem Einstiegspunkt. Beide müssen auf dieselbe Weise enden: mit Erfolg,
  mit derselben Panic in derselben Zeile und Spalte oder mit einer Diagnose. 66 der 70 stimmen
  überein. Die anderen vier sind im Test aufgeführt, mit dem, was Rusterpret antwortet, und das ist
  bei jeder von ihnen Status 501: Zwei starten Threads, eine verwendet `f16` und `f128`, eine
  verwendet die Fast-Math-Intrinsics. Keine davon ist ein falsches Ergebnis.
- **Mit 0.0.3 stimmten nur 59 überein.** Sechs Dateien brauchen das Crate `test` für dessen
  `black_box`, und die vorbereitete Standardbibliothek enthielt dieses Crate nicht. Jetzt enthält sie
  es. Eine Datei braucht `catch_unwind`, das seit dieser Version funktioniert.
- **Wie oft sie laufen.** Der normale Testlauf führt jeden 29. Fall des Katalogs und jede siebte
  Datei aus. Der vertiefte Lauf, `random-deep` von `testctl.py`, führt alle aus.

Jede Version bereitet bei ihrem ersten Start eine eigene Standardbibliothek vor, 0.1.0 tut das nach
einem Update also einmal, wie es eine neue Installation tut. Der Ordner einer älteren Version bleibt
im Cache-Ordner, bis er von Hand gelöscht wird.

Was die Nummer 0.1.0 sagt: Die Arithmetik der stabilen Sprache auf dem festgelegten Compiler verhält
sich überall, wo sie verglichen wurde, wie natives Rust, mit denselben Überlaufprüfungen, unter Linux
auf x86_64. Was sie offen lässt: Unter macOS oder Windows ist nichts gelaufen, `f16`, `f128` und die
Fast-Math-Intrinsics werden mit 501 beantwortet, und Arithmetik in Threads gehört nicht dazu, weil
Threads nicht dazugehören.

### Eine Analyse, die nie endet, wird gestoppt

Bisher wartete eine Anfrage so lange auf ihre Analyse, wie die Analyse dauerte. Ein Analyseprozess,
der hing, hielt seine Anfragen für immer fest.

- **Eine Frist.** Eine Vorbereitung darf 30 Sekunden dauern oder so lange, wie
  `--analysis-limit <seconds>` es sagt, von 1 bis 3600. Die Zeit zählt ab dem Moment, in dem die
  Anfrage einen Analyseprozess anfordert, das Warten auf einen freien gehört also dazu.
- **Nach der Frist** wird der Analyseprozess beendet und ersetzt. Die wartende Anfrage und jede
  Anfrage, die mit ihr gewartet hat, bekommen dieselbe Antwort: Status 503 der Art `compiler`, mit der
  Frist und der Option, die sie ändert. Das Ergebnis wird nicht behalten, die nächste Anfrage versucht
  es also erneut, mit einem neuen Analyseprozess. Vorbereitete Seiten antworten die ganze Zeit weiter.
- **Ohne `unsafe`.** Der Austausch mit dem Analyseprozess läuft in einem Scoped Thread, und der
  Thread der Anfrage wartet an einem Kanal mit Timeout. Eine Messung der Sitzung, die das gebaut hat,
  fand in einer Vorbereitung keine Kosten dieses Threads. Sie steht in
  [`BENCHMARKS.md`](BENCHMARKS.md).
- **Warum 30 Sekunden.** Die langsamste gemessene Vorbereitung dauerte 1.04 Sekunden: die erste eines
  frischen Analyseprozesses, als die vorbereitete Bibliothek nicht im Page Cache lag. War jeder
  Prozessor der Maschine ausgelastet, dauerte die langsamste Vorbereitung eines Programms mit 196
  Zeilen 158 ms. 30 Sekunden sind mehr als das 28-Fache der ersten und mehr als das 180-Fache der
  zweiten und weniger als die 60 Sekunden, nach denen gängige Werkzeuge eine Anfrage aufgeben.
- **Tests.** Zwei Tests halten Analysen am Gate an. Im ersten schließen sich Anfragen der angehaltenen
  Analyse einer Seite an, während eine vorbereitete Seite weiter antwortet. Im zweiten fordern fünf
  Seiten vier Analyseprozesse an, die fünfte wartet also zuerst auf einen Prozess, und alle fünf enden
  an der Frist.

### Kleinere Härtungen

- **Der Port wird geöffnet, bevor die Standardbibliothek vorbereitet wird.** Beim allerersten Start
  bereitete der Server etwa 15 Sekunden lang die Standardbibliothek vor und versuchte erst dann den
  Port, ein belegter Port wurde also erst nach diesen 15 Sekunden gemeldet. Ein Test startet den
  Server mit leerem Cache-Ordner auf einem belegten Port. Vor der Änderung scheiterte der Test nach
  14.7 Sekunden, jetzt besteht er in 0.1 Sekunden.
- **Ein Server endet mit dem Test, der ihn gestartet hat.** Ein abgebrochener Test ließ seinen Server
  und die Analyseprozesse zurück. Ist `RUSTERPRET_TETHER` gesetzt, liest der Server seine
  Standardeingabe in einem Thread und endet, wenn die Eingabe geschlossen wird. Die Tests starten
  jeden Server so. Ohne die Variable ändert eine geschlossene Eingabe nichts, und auch das prüft ein
  Test.
- **Die Last einer Messung endet mit ihrem Test.** Die Messung `endurance` lastet jeden Prozessor mit
  je einem Prozess aus. Diese Prozesse sehen jetzt in jeder Runde nach ihrem Elternprozess. Ein
  abgebrochener Test hatte 32 von ihnen weiterlaufen lassen.

### Der HTTP-Parser wird gefuzzt, und zwei Fehler der Weiterleitung sind korrigiert

Das Paket `fuzz/` enthält ein Fuzz-Ziel für libFuzzer, das `src/main.rs` einbindet. Der Typ `Fuzz`,
den es nur gibt, wenn das Programm für das Fuzzing gebaut wird, parst die Anfragezeile, löst die
Adresse gegen eine kleine Website mit versteckten Dateien, einer Datei außerhalb des Ordners und
hinausführenden Links auf und baut die Antwort. Eine feste Liste sagt, welche Dateien gewählt werden
dürfen, die Prüfung wiederholt also nicht die Logik, die sie prüft. Eine Weiterleitung muss auf dem
Server bleiben, und keine Zeile des Kopfes darf ein Steuerzeichen enthalten. `cargo-fuzz` wird nicht
gebraucht: Das Ziel wird mit cargo und den Coverage-Flags des Compilers gebaut. Das Fuzz-Paket ist
nicht Teil des veröffentlichten Crates, das weiterhin keine Abhängigkeiten hat.

Der erste Fund kam nach etwa 40,000 Eingaben. Es waren die beiden Fehler, die das Changelog von 0.0.3
als bekannt aufführt, beide seit 0.0.1 vorhanden: Ein Zeilenvorschub in der Adresse erreichte den
Header `Location` einer Ordner-Weiterleitung als eigene Header-Zeile, und `//blog` wurde auf `//blog/`
weitergeleitet, was ein Browser als Namen eines Hosts liest.

**Korrektur.** Der Parser lehnt eine Anfragezeile mit einem Steuerzeichen, mit einer anderen Version
als `HTTP/1.0` und `HTTP/1.1` oder mit leerer Methode ab und antwortet mit 400. Eine Weiterleitung
beginnt mit genau einem Schrägstrich. Jeder Header-Wert verliert seine Steuerzeichen an einer einzigen
Stelle, woher er auch stammt.

**Tests.** Drei Starteingaben für den Fuzzer, acht Anfragezeilen, die mit 400 beantwortet werden
müssen, zwei Weiterleitungen und eine Seite, deren Dateiname einen Zeilenvorschub enthält.

**Ein zweiter Fund war ein Fehler des Fuzz-Ziels selbst.** In einem Lauf von `full` auf den fertigen
Dokumenten, nach insgesamt 37 Millionen Eingaben, fragte der Fuzzer nach `/sub/page.html`. In seiner
Website steht neben dieser Datei ein Programm `page.rs`. Das Programm antwortet unter `/sub/page`,
und die Datei wird weiterhin unter ihrem eigenen Namen ausgeliefert. So ist es seit 0.0.1, und ein
Test verlangt es. Die feste Liste des Fuzz-Ziels erlaubte das nicht, der Fuzzer meldete also eine
Datei, die nicht gewählt werden darf. Die Liste wurde korrigiert, die Eingabe bleibt als zwei
Starteingaben erhalten, so wie der Fuzzer sie geschrieben hat und als vollständige Anfrage, und das
README sagt in einem eigenen Satz, was mit einer solchen Datei geschieht.

### Eine Panic wickelt den Stack ab

Bisher beendete eine Panic die Anfrage sofort: Destruktoren liefen nicht, und `catch_unwind` führte
seine Closure aus, konnte aber nichts abfangen. Jetzt wickelt eine Panic den Stack ab wie in nativem
Rust.

- **Die eigene Panic-Behandlung der Bibliothek läuft.** Der Interpreter nimmt die Meldung weiterhin
  aus dem `PanicInfo` der Bibliothek, für die Antwort auf eine nicht abgefangene Panic. Dann übergibt
  er die Panic dem Handler der Bibliothek: Der Hook läuft (der Standard-Hook gibt die Meldung aus, die
  ins Log des Servers geht), und die Panic-Runtime beginnt das Unwinding.
- **Der Interpreter führt das Unwinding aus.** Die Cleanup-Blöcke der MIR werden wie jeder andere
  Block übersetzt. Jeder Aufruf, der abwickeln kann, kehrt an eine eigene Stelle zurück, und eine
  Funktion führt eine Tabelle von diesen Stellen zu ihrem Cleanup. Das Unwinding verlässt Frame um
  Frame, bis einer einen Eintrag hat, führt dessen Cleanup aus und geht weiter, bis `catch_unwind` die
  Panic entgegennimmt oder die Seite verlassen ist.
- **Was funktioniert:** `catch_unwind`, `resume_unwind`, `panic_any`, Payloads vom Typ `&str`,
  `String` und jedes anderen Typs, Destruktoren in der nativen Reihenfolge,
  `std::thread::panicking()` in einem Destruktor, `set_hook` und `take_hook`. Eine Panic in einem
  Destruktor während des Unwindings bricht die Anfrage ab, wie sie ein natives Programm abbricht.
- **Eine nicht abgefangene Panic antwortet wie bisher,** mit Status 500 und der Meldung, nachdem ihre
  Destruktoren gelaufen sind.
- **Die Hauptschleife des Interpreters hat sich nicht geändert.** Das Starten, das Fortsetzen und das
  Abfangen einer Panic sind Host-Aufrufe, keine neuen Arten von Instruktionen, und die Tabelle der
  Landestellen liegt außerhalb der Instruktionen. 0.0.3 hatte gezeigt, dass eine weitere Art von
  Instruktion 10 Prozent kostet.
- **Tests.** `tests/programs/unwinding.rs` beendet einen verschachtelten Aufruf auf sechs Arten (eine
  Panic mit einem Text, mit einem formatierten Text, mit einer Zahl als Payload, ein Index außerhalb
  der Grenzen, ein Überlauf, eine Rückkehr), mit Destruktoren auf dem Weg, die festhalten, ob sie
  während des Unwindings laufen, und mit einer Panic, die abgefangen und erneut ausgelöst wird. Es
  wird für 128 feste Eingaben und 100 Zufallseingaben mit Seed mit nativem Rust verglichen. Drei
  weitere Seiten prüfen eine nicht abgefangene Panic (der Destruktor läuft, der Hook schreibt seine
  Zeile ins Log), eine Panic in einem Destruktor während des Unwindings (die Anfrage wird abgebrochen)
  und einen von der Seite gesetzten Hook.

Was der Interpreter dafür selbst bereitstellt, und warum:

| Operation | Warum sie nicht aus der MIR der Bibliothek kommen kann | Geprüft durch |
| --- | --- | --- |
| Der Beginn des Unwindings (`_Unwind_RaiseException`) | der Unwinder ist eine fremde Bibliothek, die Maschinen-Frames durchläuft | `unwinding.rs`, verglichen mit nativem Rust |
| `gettid`, über `syscall` | ein Aufruf des Betriebssystems, beantwortet mit der Prozessnummer des Servers. Der Standard-Hook gibt sie aus | der Test einer nicht abgefangenen Panic liest die Zeile des Hooks im Log |
| `getenv` für `RUST_BACKTRACE` | ein Aufruf des Betriebssystems. Der Interpreter antwortet, dass die Variable nicht gesetzt ist. Jede andere Variable beendet die Anfrage weiterhin mit 501 | derselbe Test und eine Seite, die eine andere Variable liest |
| Die Größe und die Frames eines Backtraces (`miri_backtrace_size`, `miri_get_backtrace`) | die Bibliothek ist mit `--cfg miri` vorbereitet und fragt deshalb Miri nach einem Backtrace. Rusterpret antwortet an dessen Stelle, mit einem leeren Backtrace | der Test mit einer Panic in einem Destruktor |

Eine Funktion, die die Bibliothek nur deklariert und in einem anderen ihrer Crates definiert, etwa
`__rust_start_panic`, wird mit ihrer Definition verbunden, wie es ein Linker täte. Der Standard-Hook
fügt seinem Text zwei Hinweise zu Backtraces hinzu. Rusterpret hat keinen Backtrace, die Hinweise
werden im Log also weggelassen.

### Bibliotheksfunktionen werden einmal übersetzt

Jede Vorbereitung übersetzte die Bibliotheksfunktionen, die eine Seite erreicht, von Neuem, obwohl sie
von einer Vorbereitung zur nächsten dieselben sind. In 0.0.3 waren das bei einem Programm mit 196
Zeilen 547 von 581 Funktionen und 24 von 55 ms. Ein Analyseprozess behält jetzt die Übersetzung jeder
Bibliotheksfunktion, deren Instanz keinen Typ der Seite nennt, mit den Konstanten und Statics, die sie
verwendet, und die nächste Vorbereitung dieser Seite geht von diesem Vorrat aus. Ein Programm wird
weiterhin als Ganzes an den Server geschickt. Die Anfrage nach dem Programm mit 196 Zeilen wurde 15
bis 16 ms schneller, nicht 24: Die behaltenen Funktionen zu finden und dem Programm zu übergeben,
kostet einen Teil dessen, was gespart wird.

- **Pro Seite.** Ein Vorrat für alle Seiten zusammen ließ jedes Programm jede behaltene Funktion
  mittragen: Nach zehn verschiedenen Programmen unter einem Namen enthielt er 3,138 Funktionen, und
  die kleinste Seite wurde 3 ms langsamer vorbereitet. Deshalb hat jede Seite einen eigenen Vorrat,
  für die sechzehn Seiten, die ein Analyseprozess zuletzt vorbereitet hat.
- **Ein Grundstock.** Mit dem Unwinding braucht jede Seite etwa 900 Bibliotheksfunktionen für eine
  Panic. Ein Analyseprozess bereitet bei seinem Start eine kleine Seite vor und nimmt das Ergebnis als
  Anfang jedes Vorrats.
- **Im Log sichtbar.** Eine Vorbereitung sagt, wie viele Bibliotheksfunktionen behalten und wie viele
  übersetzt wurden, und ein Test liest das.
- **Gemessen und nicht übernommen:** der inkrementelle Modus des Compilers (`-Cincremental`). Er
  spart die Typprüfung, 10 ms bei einem Programm mit 196 Zeilen, nur dann, wenn sich keine Zeile vor
  der Änderung verschiebt, und er kostet bei jeder Vorbereitung 4 bis 5 ms für das Schreiben seines
  Zustands.

### Vertiefte Tests laufen auf einer isolierten Kopie

`testctl.py` führt `nightly` und `full` auf einem Snapshot des Arbeitsverzeichnisses aus, mit
versionierten und unversionierten Dateien, ausgecheckt als git-Worktree in `.teststatus/deep`. Eine
Änderung während eines langen Laufs erreicht ihn nicht, und ein Ergebnis gehört nur dann zu einem
Commit, wenn das Arbeitsverzeichnis sauber war. In jedem Lauf durchsucht das Skript `src/` nach
`unsafe`, Atomics und `UnsafeCell` und meldet, dass Miri und Loom weiterhin nichts zu prüfen haben, es
prüft Formatierung und Lint des Fuzz-Pakets, und es meldet, ob ein Zeitplan aktiv ist. `nightly` und
`full` fuzzen den HTTP-Parser drei Minuten lang und fügen die Eingaben einem Korpus hinzu, der
erhalten bleibt. Kein Zeitplan ist aktiv: Die Läufe beginnen, wenn jemand sie startet.

### Gemessen

Alle Zahlen wurden auf der Linux-Testmaschine gemessen, während sie ruhig war, nach demselben Start
der Maschine wie die Zahlen von 0.0.3, und sie stehen mit ihrer Methode in
[`BENCHMARKS.md`](BENCHMARKS.md). Der Benchmark lief abwechselnd gegen das installierte 0.0.3 und
gegen den neuen Build, je drei Läufe. Ein Skript startete jeden Lauf, verdrängte davor die
vorbereiteten Bibliotheken aus dem Page Cache und zählte zusammen, was alle anderen Prozesse der
Maschine währenddessen verbrauchten: 0.03 bis 0.04 Prozessoren.

- **Die erste Anfrage nach einer Änderung an einer kleinen Seite dauert halb so lange.** 9.8 bis
  10.0 ms statt 19.1 bis 19.4 ms bei einer Seite mit 7 Zeilen. Ihr 95. Perzentil liegt bei 10.5 bis
  11.1 ms, das erste Ziel der Roadmap, 15 ms, wird für kleine Seiten also erreicht. Ein Programm mit
  196 Zeilen braucht 40.8 bis 41.7 ms statt 56.6 bis 56.8 ms und eine Seite mit einem Modul 29.6 bis
  30.1 ms statt 33.7 bis 33.8 ms. Beide verfehlen das Ziel weiterhin.
- **Die allererste Anfrage wurde langsamer.** Eine Anfrage, die in dem Moment eintrifft, in dem der
  Server seinen Port geöffnet hat, dauert 112 bis 116 ms statt 34 bis 35 ms, weil ein Analyseprozess
  jetzt bei seinem Start die Bibliotheksfunktionen einer Panic übersetzt. Eine Anfrage, die 0.2
  Sekunden später eintrifft, dauert 22 ms, gegenüber 31 ms in 0.0.3.
- **Das Interpretieren hat sich nicht verändert.** `fib(27)` braucht 32.7 bis 34.0 ms, eine
  vorbereitete Seite mit 7 Zeilen 0.15 bis 0.17 ms und eine gewöhnliche vorbereitete Seite 0.2 bis
  1.0 ms, wie in 0.0.3. Jedes Programm außer dem kleinsten führt 1.2 bis 1.9 Prozent mehr Schritte
  aus, weil auf einen Aufruf, nach dem etwas aufzuräumen ist, ein weiterer Schritt folgt.
- **Der Page Cache entscheidet über bis zu 3.7 ms jeder Vorbereitung.** Eine Vorbereitung ist 0.5 bis
  3.7 ms langsamer, wenn die Analyseprozesse die vorbereitete Bibliothek als Erste berührt haben, als
  wenn ihre Dateien vorher als Ganzes geschrieben oder gelesen wurden. Der Vergleich zeigt für beide
  Versionen den langsameren Zustand. Die Zahlen im Abschnitt von 0.0.3 liegen zwischen den beiden.
- **Auf einer ausgelasteten Maschine,** auf der jeder der 32 Prozessoren ausgelastet wird, dauert
  eine Vorbereitung des Programms mit 196 Zeilen 114 bis 115 ms statt 42 ms, und die langsamste von
  4,500 dauerte 158 ms.
- **Der Speicher bleibt in einem Band.** Eine Seite, 5,000-mal geändert, lässt den Server bei 34.5 MiB
  und seinen Analyseprozess bei 126.5 MiB. Mit vier Clients auf vier Seiten hatten der Server und
  seine vier Analyseprozesse zusammen über 100,000 Vorbereitungen zwischen 613 und 660 MiB, ohne
  Trend. 0.0.3 hatte in den ersten 20,000 desselben Laufs 527 bis 610 MiB, der größte Teil dieses
  Speichers gehört also dem Compiler.
- **Eine vorbereitete Seite kostet mehr Speicher als zuvor.** Der Server hält 2.8 MiB für jede
  vorbereitete Seite statt 1.2 MiB, weil jedes Programm jetzt die Bibliotheksfunktionen einer Panic
  mitträgt. Ein Analyseprozess hält 25 bis 60 MiB mehr eigenen Speicher als in 0.0.3, für die
  Bibliotheksfunktionen, die er behält.
- **Der erste Start bereitet die Standardbibliothek in 14.3 bis 14.5 s vor,** wie zuvor. Die
  Bibliothek belegt 100 MB statt 98 MB und die Binärdatei 902,376 Bytes statt 757,920.

### Überprüfung von 0.1.0

- 45 Tests in `tests/acceptance.rs`, alle unter Linux. Davon laufen 44 gegen den echten Server über
  echtes HTTP, einer hält die sechs Sprachen und den Installer synchron und lehnt einen Platzhalter
  ab, der in einem Dokument stehen geblieben ist. Elf Testprogramme werden nativ in den Test
  kompiliert und interpretiert, jedes für 128 feste Eingaben und 100 Zufallseingaben mit Seed,
  einschließlich der Eingaben, bei denen natives Rust mit einer Panic abbricht: `unwinding.rs` ist das
  neue. Der Katalog der Arithmetik und die 70 Dateien des Compilers sind zwei weitere Vergleiche mit
  nativem Rust, und `exotic.rs` und `hook.rs` haben feste Erwartungen.
- Neue Tests gegenüber 0.0.3: der Katalog, die Dateien des Compilers, eine Analyse, die nie endet, das
  Warten auf einen Analyseprozess, ein Server, dessen Starter weg ist, ein belegter Port beim ersten
  Start, die abgelehnten Anfragezeilen und die Weiterleitungen, Bibliotheksfunktionen, die über
  Änderungen und Seiten hinweg behalten werden, abgefangene Panics mit ihren Destruktoren und eine
  Seite, die die Umgebung liest oder einen Thread startet.
- `uv run --no-project testctl.py full` lief auf dem endgültigen Stand durch, auf einer isolierten
  Kopie. Ausgeführt: Formatierung und Lint des Programms und des Fuzz-Pakets, die 45 Tests, der
  vertiefte Zufallslauf mit neuem Seed (jeder Fall des Katalogs, jede der 70 Dateien und je 20,000
  Runden für die anderen Vergleiche und für Zufallsanfragen, in diesem Budget nichts gefunden), drei
  Minuten Fuzzing des HTTP-Parsers (in diesem Budget nichts gefunden) und `cargo package`. Aus einem
  früheren Lauf übernommen: nichts. Übersprungen: Miri und Loom, weil das Skript in `src/` kein
  `unsafe`, keine Atomics und kein `UnsafeCell` gefunden hat. Unvollständig: nichts. Ein Zeitplan ist
  nicht eingerichtet, und der Lauf sagt das.
- Zwei frühere Läufe von `full` scheiterten. Der erste, bevor die Dokumente geschrieben wurden,
  scheiterte im vertieften Zufallslauf: Er fand den Eintrag der Liste abweichender Dateien, den das
  Unwinding falsch gemacht hatte (siehe die Fehler unten). Der zweite, auf den fertigen Dokumenten,
  scheiterte im Fuzzer, der den oben beschriebenen Fehler in der Liste seines eigenen Ziels gefunden
  hatte. Die normalen Tests bestanden beide Male. Zwischen dem zweiten und dem letzten Lauf änderten
  sich nur diese Liste, zwei Starteingaben und die Dokumente, und das gebaute Programm ist Byte für
  Byte dasselbe wie das gemessene.
- Der Benchmark lief dreimal gegen 0.0.3 und dreimal gegen 0.1.0, abwechselnd, auf dem Code, der
  veröffentlicht wird. Neun weitere Läufe maßen die Zustände des Page Cache, drei Läufe die Messung
  `endurance` und zwei Skripte den Speicher über 100,000 Vorbereitungen und mit 24 Seiten. Der erste
  Start mit leerem Cache-Ordner wurde dreimal pro Version gemessen und die erste Anfrage nach einer
  Pause mit 15 Starts pro Zeile. Jede Zahl, die die Dokumente für 0.1.0 nennen, stammt aus diesen
  Läufen.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war. Eine Zeile wurde
  nicht wiederholt: das Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen
  Adressen öffnen.
- Nicht ausgeführt: alles unter macOS, alles unter Windows, eine Messung über mehrere Stunden, mehr als
  vier Clients gleichzeitig und Fuzzing von etwas anderem als dem HTTP-Parser.

### Veröffentlichung von 0.1.0

Veröffentlicht am 2026-11-29: der Commit `1b03fe3` mit dem Tag `v0.1.0` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.1.0 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.1.0 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 5.6 Sekunden, der Build 4.2 Sekunden. Der erste Start des installierten Befehls bereitete die Standardbibliothek in 14.6 Sekunden vor, etwas mehr als die 14.3 bis 14.5 Sekunden, die vor der Veröffentlichung gemessen wurden. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/`: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 902,496 Bytes, etwas mehr als der Build im Checkout, weil die hineinkompilierten Pfade länger sind. Mit `--root` endet der Installer weiterhin mit dem Hinweis, `~/.cargo/bin` in den PATH aufzunehmen, und dieser Hinweis nennt in dem Fall den falschen Ordner.
- Ein Update: Dieselbe Zeile, ausgeführt für ein Verzeichnis, das `rusterpret` 0.0.3 enthielt, ersetzte es in 4.7 Sekunden durch 0.1.0. Der erste Start danach bereitete die Standardbibliothek erneut vor, in 14.6 Sekunden. Der Ordner von 0.0.3 blieb im Cache-Ordner neben dem neuen, mit 98 MB und 100 MB.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.1.0. 50 Sekunden insgesamt, 4.4 Sekunden für den Build. Der Installer von rustup meldete, dass das Home-Verzeichnis nicht das des Nutzers war, und genau das tut die Nachstellung, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys bestand `cargo test` mit 45 Tests.

Außerhalb der Verzeichnisse dieser Prüfung wurde auf dem Rechner nichts verändert. Dieselbe Prüfung auf einem Mac ist derzeit nicht möglich: Für dieses Projekt gibt es keinen Mac.

### In 0.1.0 noch nicht unterstützt

- Ein Backtrace für eine Panic.
- Dateien, Verzeichnisse, die Umgebung, Prozesse und Sockets. Wird eines davon erreicht, lautet die
  Antwort 501.
- Threads. Atomics, `Mutex`, `OnceLock` und `Arc` funktionieren auf dem einen Thread, den eine Anfrage
  hat. Eine Seite, die einen Thread startet, wird mit 501 und dem Namen `getenv` beantwortet, weil das
  die erste fremde Funktion ist, die die Bibliothek auf ihrem Weg zu einem Thread erreicht.
- `async`-Closures und eine Runtime aus einem Crate. `async fn`, `.await` und von Hand geschriebene
  Futures funktionieren mit einem in der Seite geschriebenen Executor, wie `waiting.rs` zeigt.
- Zustand zwischen Anfragen. Jede Anfrage beginnt mit frischem Speicher, ein `static` hat also wieder
  seinen Anfangswert. Ein nativer Server würde ihn behalten.
- Andere Crates als die Standardbibliothek. Damit auch Build-Skripte und prozedurale Makros.
- Fremde Funktionen außer denen in den Tabellen dieses Changelogs, Inline-Assembler, SIMD, `f16`,
  `f128` und die Fast-Math-Intrinsics.
- Erkennung von undefiniertem Verhalten. Die bibliothekseigenen Prüfungen unsicherer Vorbedingungen
  sind abgeschaltet.
- Text, der mit `print!` ohne Zeilenende am Ende einer Anfrage geschrieben wird, geht verloren.
- Eine Uhr, die nie zurückgeht. `Instant` wird aus der Systemzeit beantwortet.
- macOS und Windows. Nichts von 0.1.0 ist auf einem der beiden gelaufen.

### Fehler in 0.1.0 und was sie gelehrt haben

- **Um Ruhe gebeten, dann Lärm gemacht.** Für die Messungen von 0.0.3 wurde die andere Sitzung des
  Projekts gebeten, nichts Schweres zu starten. Eine Stunde später ließ dieselbe Sitzung, die darum
  gebeten hatte, zwanzig Minuten lang Builds und Tests laufen, während die andere maß, und fragte erst
  danach. Eine ganze Serie der anderen Sitzung musste wiederholt werden. Regel: Bevor irgendetwas
  rechnet, nachsehen, ob eine Messung läuft, und fragen, auch bei einem Build von wenigen Sekunden und
  einem Test auf einem Thread.
- **Ein Name, zwei Funktionen.** Der Schlüssel im Vorrat übersetzter Bibliotheksfunktionen war der
  Symbolname. Eine Funktion, die die Bibliothek nur deklariert, und die Funktion, die sie definiert,
  haben mit Absicht denselben Symbolnamen, der Panic-Handler wurde also unter dem Schlüssel seiner
  eigenen Deklaration gefunden und rief sich selbst auf, bis zum Tiefenlimit. Regel: Ein Schlüssel,
  der für eine Identität steht, wird gegen die Paare geprüft, die ihn mit Absicht teilen.
- **Ein Vorrat für alle.** Die erste Form des Vorrats war einer pro Analyseprozess. Er wuchs mit jeder
  Seite, und jedes Programm trug ihn ganz mit. Regel: Was behalten wird, wird mit vielen verschiedenen
  Seiten gemessen, nicht mit der einen Seite des Benchmarks.
- **Eine Liste von Ausnahmen, die ihren Grund überlebt hat.** Die Liste der Dateien des Compilers, die
  nicht wie die nativen Programme enden, nannte eine Datei, die `catch_unwind` braucht. Das Unwinding
  kam auf dem anderen Branch dazu, und der normale Testlauf blieb grün, weil er jede siebte Datei
  ausführt und diese Datei nicht dazugehört. Regel: Kommt eine Fähigkeit dazu, werden die Listen
  dessen, was bekanntermaßen abweicht, vollständig ausgeführt, bevor etwas über das Ergebnis
  geschrieben wird.
- **„Von Hand“ in einer Tabelle von Prüfungen.** Der erste Text zum Unwinding sagte, die Zeile des
  Panic-Hooks im Log sei von Hand geprüft worden, und die Antworten für eine Seite, die die Umgebung
  liest, und für eine, die einen Thread startet, wurden nur für das README ausgeführt. Die Regel von
  0.0.3 sagt, dass ein Satz, der ein Verhalten verspricht, einen Test hat. Alle drei sind jetzt Tests.
  Regel, schärfer: „Von Hand“ in einer Liste von Prüfungen ist eine Aufgabe, keine Prüfung.
- **Ein Platzhalter in einem committeten Dokument.** Das Arbeitsdokument wurde mit einem Platzhalter
  an der Stelle committet, an der eine Zahl noch zu messen war, und die Sitzung, die es geschrieben
  hatte, verstummte vor der Messung. Regel: Eine Zahl, die noch nicht gemessen ist, wird als Satz
  geschrieben, der das sagt. Der Test der Dokumente lehnt jetzt einen Platzhalter ab, der in einem von
  ihnen stehen geblieben ist.
- **Zwei Sitzungen, eine Version.** Eine Sitzung hatte 0.1.0 vorbereitet und hörte auf, als zwei
  Dateien geändert und nicht committet waren. Die andere übernahm die Änderungen als eigenen Commit,
  mit einer Nachricht, die sagt, woher sie stammen, und baute das Release aus beidem. Regel: Eine
  Sitzung committet, was sie hat, bevor sie eine lange Messung beginnt, damit das, was sie
  zurücklässt, ein Commit ist und kein Arbeitsverzeichnis.
- **Ein Vergleich im falschen Profil.** Zwei Vergleichstests wurden mit `--release` ausgeführt und
  scheiterten: Weil das Release-Profil keine Überlaufprüfungen hat, hatte die native Referenz mit
  Umbruch gerechnet, wo der Interpreter bei einem Überlauf mit einer Panic abbrach. Am Interpreter war
  nichts falsch. Regel: Die Tests laufen in dem Profil, das das Arbeitsdokument nennt, und das
  Arbeitsdokument sagt jetzt, warum.
- **Ein Orakel, das einem Test widersprach.** Die Liste des Fuzz-Ziels, die sagt, welche Dateien
  ausgeliefert werden dürfen, wurde aus einer Vorstellung davon geschrieben, was „verdeckt“ bedeutet.
  Ein Test von 0.0.1 sagt, was es bedeutet, und er sagt etwas anderes. Es brauchte 37 Millionen
  Eingaben, bis der Fuzzer nach der einen Datei fragte, bei der sich die beiden unterscheiden, eine
  Stunde vor der geplanten Veröffentlichung. Regel: Das Orakel eines Fuzz-Ziels wird mit den
  vorhandenen Tests desselben Verhaltens verglichen, bevor es läuft.
- **Ein Warten, das sich selbst fand.** Die Messungen sollten beginnen, sobald ein Fuzzing-Lauf eines
  anderen Projekts auf derselben Maschine beendet war. Der wartende Befehl suchte einen Prozess über
  einen Teil seiner Kommandozeile, und dieser Teil stand auch in der Kommandozeile des wartenden
  Befehls, er hätte also für immer gewartet. Das fiel nach zehn Minuten auf, bevor der andere Lauf
  endete. Es ist der vierte Fehler dieser Art im Projekt. Regel: Ein Befehl findet Prozesse nie über
  einen Text, den seine eigene Kommandozeile enthält.
- **Ein Befehl, der seine eigene Shell beendet hat.** Eine übrig gebliebene Messung wurde über einen
  Teil ihrer Kommandozeile beendet. Das Muster passte auch auf die Shell, die den Befehl ausführte. Die
  Shell endete mit ihr, und die Schritte danach liefen nie. Die Regel gab es für Server, auf Tests
  wurde sie nicht angewendet. Regel: Ein Prozess wird über seine Nummer beendet, und die Nummer kommt
  aus einer Suche, die sich nicht selbst finden kann.
- **Prozesse, die ihren Test überlebt haben.** Die Messung lastet jeden Prozessor mit 32 kleinen
  Prozessen aus. Als der Test von außen beendet wurde, liefen sie weiter, und die nächste Messung
  wäre auf einer ausgelasteten Maschine gelaufen, ohne es zu sagen. Ein Server, dessen Test von außen
  beendet wurde, blieb genauso zurück. Jetzt prüft jeder der Lastprozesse, ob sein Elternprozess noch
  existiert. Und die Tests halten die Standardeingabe des Servers, den sie starten: Ist
  `RUSTERPRET_TETHER` gesetzt, endet der Server, wenn diese Eingabe geschlossen wird, und das
  geschieht, sobald der Test weg ist, egal wie er endete. Ein Test deckt beides ab, einen
  angebundenen Server und einen, der weiter ausliefert, nachdem seine Eingabe geschlossen wurde.
- **Eine kopierte Datei trug eine fremde Änderung mit.** Eine Änderung wurde auf einer getrennten
  Kopie des letzten Commits geprüft. Eine ganze Datei wurde aus dem gemeinsamen Ordner dorthin
  kopiert, und sie brachte eine Versionsnummer mit, die eine andere Sitzung gerade erhöht hatte. Die
  Prüfung scheiterte aus dem falschen Grund. Regel: Eine Änderung kommt als Patch ihrer eigenen Zeilen
  in eine Testkopie, nie als Kopie einer Datei.
- **Zwei Spalten, die von den Nachbarn abhingen.** Die Tabelle der Speichermessung hatte zuerst eine
  Spalte für die anteilige Größe des Prozessbaums und dann eine für seine private Größe. Beide
  änderten sich mit dem, was andere Prozesse auf der Maschine taten, obwohl die gemessenen Prozesse
  dieselbe Arbeit verrichteten: Zwischen zwei Ablesungen fiel die erste von 169 auf 120 MiB, und die
  zweite stieg von 64 auf 108 MiB. Beide zählen Speicherseiten der Compiler-Bibliothek, und ob eine
  solche Speicherseite als geteilt gilt, hängt davon ab, wer die Datei sonst noch geöffnet hat. Die
  Spalte enthält jetzt den anonymen Speicher, den die gemessenen Prozesse selbst allokiert haben.
- **Ein Vorsprung, der der Page Cache war.** Der erste Vergleich des Härtungs-Branches allein, der an
  einer Vorbereitung nichts ändert, zeigte ihn bei jeder Vorbereitung zwei Millisekunden schneller als
  0.0.3, in drei von drei Läufen. Es lag nicht am Branch. Die Bibliothek des einen Builds war Minuten
  zuvor geschrieben worden und die des anderen nach einem Neustart von der Festplatte wieder
  eingelesen, und Linux bedient die beiden unterschiedlich. Eine frische Kopie jeder der beiden
  Bibliotheken machte beide Builds gleich schnell, und das Verdrängen einer Bibliothek aus dem Page
  Cache machte ihren Build langsam. Regel: Bevor zwei Builds verglichen werden, werden ihre
  vorbereiteten Bibliotheken in denselben Zustand gebracht, und ein Unterschied, der keine Ursache im
  Code hat, wird zerlegt, bevor er aufgeschrieben wird.
- **Dokumente, zweimal geschrieben.** Die Sitzung, die die Basis gehärtet hat, hatte ihren Teil des
  Changelogs und der Benchmarks entworfen, in allen sechs Sprachen, außerhalb des Repositorys. Die
  Sitzung, die die Branches zusammengeführt hat, las die Commits und nicht diese Entwürfe. Sie schrieb
  die Dokumente neu, ließ sie neu übersetzen und fand die Entwürfe eine Stunde vor der
  Veröffentlichung. Fünf der Lehren oben, zwei Angaben zum Katalog und eine Messung wurden zu diesem
  Zeitpunkt aus ihnen übernommen. Regel: Was eine Sitzung für eine Version vorbereitet, wird auf ihrem
  Branch committet, auch wenn es nicht fertig ist, und eine Sitzung, die Arbeit übernimmt, liest
  zuerst die Notizen der anderen.

## 0.0.3 (2026-11-28)

0.0.3 wurde unter Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Es ist
nicht auf einem Mac gelaufen, und seit dem Tag seiner Veröffentlichung liegt die einzige Arbeitskopie
des Projekts auf der Linux-Maschine.

0.0.3 ist der Schritt von einem winzigen Teil der Sprache zu gewöhnlichem Rust. Eine Funktion mit
eigenen Datentypen, Modulen und Bibliothekscode wird unverändert übernommen: Structs, Enums, `match`,
Referenzen, Moves und Destruktoren, Arrays, Slices, `Vec`, `String`, `Option`, `Result` und `?`,
Generics, Traits und Trait-Objekte, Closures, Iteratoren und `for`, `async fn` und `.await`, alle
Ganzzahltypen, Gleitkommazahlen und `char`, `format!` vollständig. Der Interpreter von 0.0.1 und 0.0.2
wurde ersetzt, nicht erweitert.

### Ein neuer Interpreterkern

Der Interpreter von 0.0.2 kannte zehn Arten typisierter Werte, und ein Fehler kam genau daher: ein Typ
mit zwei Darstellungen. Der neue Kern hat überhaupt keine typisierten Werte. Der Speicher ist ein Block
von Bytes pro Anfrage, und ein Wert sind die Bytes, die der Compiler für ihn vorgibt.

- **Layouts kommen vom Compiler.** Größe, Ausrichtung, Feld-Offsets, das Tag eines Enums und seine
  Nischen werden bei `layout_of` erfragt, nie von Rusterpret entschieden. `Option<&T>` ist ein einziger
  Zeiger, wie in nativem Rust, weil derselbe Code es berechnet.
- **Funktionen werden pro Instanz übersetzt.** Ausgehend von `run` wird jede erreichbare Funktion mit
  eingesetzten generischen Argumenten übersetzt, wie es die native Kompilierung tut. Aufrufe von
  Trait-Methoden löst der Compiler auf. Aufrufe über `dyn` lesen die Funktion aus der Vtable, und das
  ist die Vtable des Compilers selbst, in das Speicherabbild kopiert.
- **Der Speicher ist flach.** Eine Nullseite, dann Konstanten, Statics und Vtables, dann der Stack,
  dann der Heap. Ein Zeiger ist eine Adresse in diesem Block, eine Referenz auf eine lokale Variable
  ist die Adresse ihres Slots im Frame. Jeder Zugriff wird gegen den Block als Ganzes geprüft, kein
  Programm kann also den Speicher des Servers berühren. Ein Zugriff über einen wilden Zeiger innerhalb
  des Blocks wird nicht erkannt: Undefiniertes Verhalten wird nicht diagnostiziert.
- **Instruktionen arbeiten auf Slots.** Operanden sind Offsets in den aktuellen Frame oder in die
  Konstanten, die meisten Operationen brauchen zur Laufzeit also keine Zeigerarithmetik.

### Die Standardbibliothek läuft aus ihrer eigenen MIR

`Vec`, `String`, `format!`, Iteratoren, Sortieren, `BTreeMap`, `HashMap`, `Rc`, `RefCell` und das
Parsen von Zahlen sind keine Kopien, die für den Interpreter angefertigt wurden. Sie sind die
Standardbibliothek, interpretiert.

Die Standardbibliothek, die mit einer Toolchain ausgeliefert wird, enthält MIR nur für generische und
Inline-Funktionen. Deshalb bereitet Rusterpret einmal seine eigene vor: Beim ersten Start baut es die
Standardbibliothek aus der Komponente `rust-src` mit `cargo check -Zbuild-std`, mit
`-Zalways-encode-mir`, damit jede Funktion ihre MIR behält, und mit `--cfg miri`, damit die Bibliothek
prozessorspezifischen Code meidet. Maschinencode wird nicht erzeugt. Die Abhängigkeiten der
Standardbibliothek stammen aus den Kopien in `rust-src`, der Schritt braucht also kein Netz. Auf der
Linux-Testmaschine dauert er etwa 15 Sekunden und belegt 98 MB im Cache-Ordner (`~/.cache/rusterpret`
oder `RUSTERPRET_CACHE`). Er geschieht, bevor der Server seine erste Anfrage beantwortet, nie während
einer Anfrage.

Was der Interpreter selbst bereitstellt, und warum:

| Operation | Warum sie nicht aus der MIR der Bibliothek kommen kann | Gegen natives Rust geprüft durch |
| --- | --- | --- |
| Allokation (`__rust_alloc`, `__rust_dealloc`, `__rust_realloc`, genullt) | der Allokator ist eine fremde Funktion hinter der Bibliothek | jedes Testprogramm, das `Vec` oder `String` verwendet |
| Das Ende einer Panic (`panic_impl`) | der Handler gehört zur Laufzeitumgebung. Die Meldung erzeugt weiterhin Bibliothekscode: Der Interpreter ruft `to_string` auf dem `PanicInfo` der Bibliothek selbst auf | Meldungen von Überlauf, Division, Index, `unwrap`, `expect`, `assert_eq!`, `unreachable!` |
| Compiler-Intrinsics, etwa 60 davon (Größen, Zeiger-Offsets, Bitzählung, sättigende Arithmetik, Atomics auf einem Thread, `write_bytes`, `copy`) | sie haben per Definition keinen Rumpf | `numbers.rs`, `collections.rs`, `shapes.rs` |
| Mathematische Funktionen, 33 davon, jede für `f64` und für `f32` (`sqrt`, `floor`, `pow`, `sin`, `mul_add`, `powi` und die anderen) | die Bibliothek ruft dafür die C-Bibliothek oder eine Routine des Compilers auf | `math.rs`: jede davon für beide Breiten, Bit für Bit verglichen |
| Zufallsbytes für `HashMap` (`getrandom`) | ein Aufruf des Betriebssystems | `system.rs`, das eine `HashMap` und ein `HashSet` füllt |
| `write` auf Standardausgabe und Standardfehlerausgabe | ein Aufruf des Betriebssystems. Der Text von `println!` geht ins Log des Servers | der Parametertest liest das Log |
| `clock_gettime` | ein Aufruf des Betriebssystems. Beide Uhren der Bibliothek werden aus der Systemzeit beantwortet, `Instant` geht also zurück, wenn die Uhr der Maschine zurückgestellt wird | `clock.rs` und ein Test, der die Sekunden, die eine Seite liest, mit der Uhr des Tests vergleicht |

Alles andere, was das Programm verlassen würde, etwa eine Datei öffnen, die Umgebung lesen oder einen
Thread starten, beendet die Anfrage mit Status 501 und nennt die Funktion, die erreicht wurde.

### Panics sind die der Bibliothek

Ein Überlauf hat keine von Rusterpret geschriebene Meldung mehr. Die Prüfung in der MIR ruft dieselbe
Bibliotheksfunktion auf wie in einem nativen Debug-Build, und die Anfrage endet mit dem, was diese
Funktion sagt:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Die Tests vergleichen diese Meldung mit der Meldung des nativ kompilierten Programms, für jede Eingabe,
bei der natives Rust mit einer Panic abbricht. Eine Panic beendet die Anfrage. Der Stack wird nicht
abgewickelt: Destruktoren laufen nach einer Panic nicht, und `catch_unwind` führt seine Closure aus,
kann aber nichts abfangen.

### Parameter nach Namen

`run` nimmt seine Parameter anhand ihrer Namen aus der Adresse. Ganzzahlen jeder Breite bis 64 Bit,
`bool` und `&str` werden angenommen. Ein fehlender Parameter, ein Wert außerhalb des Bereichs seines
Typs und ein doppelt angegebener Wert werden mit 400 und einem Satz beantwortet, der den Parameter
nennt und, bei einem fehlenden, ein Beispiel mit der Adresse der Seite selbst. Ein Parameter, den die
Seite nicht erwartet, wird ignoriert. `run` darf jeden Ganzzahltyp, `String` oder `&'static str`
zurückgeben.

### Mehrere Dateien

Eine Seite darf Module deklarieren (`mod records;`) und Dateien einbinden (`include_str!`). Der
Analyseprozess liest sie selbst und meldet jede Datei, die er gelesen hat, und jede Datei, die er
gesucht und nicht gefunden hat, jeweils mit einem Hash ihres Inhalts. Bevor eine vorbereitete Seite
wiederverwendet wird, werden diese mit der Festplatte verglichen. Also:

- eine Änderung an einem gemeinsam genutzten Modul bereitet jede Seite, die es verwendet, erneut vor,
  und keine andere Seite
- eine Moduldatei, die fehlte und jetzt existiert, wird gefunden: Der Compiler hatte nach `later.rs`
  und `later/mod.rs` gesucht, beide sind als fehlend gemerkt, und die Seite wird erneut vorbereitet,
  sobald eine davon auftaucht
- eine eingebundene Textdatei wird auf dieselbe Weise verfolgt

### Die erste praktische Abnahme

`examples/vorgaenge/` ist eine kleine Website: die Seite `vorgaenge.rs` und das Modul `records.rs` mit
drei Datensätzen und einer Filterfunktion. Der Test liefert sie aus, fragt `/vorgaenge?status=offen` ab
und erwartet genau A-101 und A-103, Zeichen für Zeichen das, was die nativ kompilierte Seite
zurückgibt. Dann ändert er A-103 in `records.rs` auf erledigt, während der Server läuft, und die
nächste Anfrage zeigt nur noch A-101. Dann schreibt er einen Typfehler in das Modul, erwartet die
Diagnose des Compilers mit dem Namen der Moduldatei, repariert ihn und erwartet wieder 200, alles gegen
einen einzigen Serverprozess.

### Ein Logo

Rusterpret hat ein Logo: ein roter Zahnkranz um den Buchstaben R, in dem ein Terminal-Prompt steht.
Die Datei ist `docs/logo.png`, 512 × 512 Pixel mit transparentem Hintergrund, und sie steht in allen
sechs Sprachen am Anfang der README. GitHub zeigt das Logo aus dem Repository. crates.io kennt kein
eigenes Logo für ein Crate: Es zeigt die README einer veröffentlichten Version und lädt das Bild aus
dem Repository. Die Seite von 0.0.2 ist unveränderlich, das Logo erscheint auf crates.io also mit
0.0.3.

### Was die Tests vor der Veröffentlichung gefunden haben

Der erste vollständige Stand von 0.0.3 bestand seine 32 Tests. Vor der Veröffentlichung wurde jede
Operation, die der Interpreter selbst bereitstellt, mit nativem Rust verglichen, nicht nur die, die
ein Testprogramm zufällig verwendete, und Anfragen wurden mit gewöhnlichen Seiten gemessen, nicht nur
mit der kleinsten. Das fand fünf Fehler und einen langsamen Pfad. Drei der Fehler lieferten falsche
Antworten mit Status 200.

- **`f64::powf` war falsch.** `2.0_f64.powf(10.0)` antwortete `2.000000473111868` statt `1024`. Die
  Operation des Compilers heißt für jede Breite `powf`. Der Interpreter las das `f` am Ende dieses
  Namens als Kennzeichen von `f32` und rechnete mit den unteren vier Bytes beider Zahlen.
- **Mathematische Funktionen auf `f32` waren falsch.** `2.0_f32.sqrt()` antwortete `0`,
  `(-2.0_f32).abs()` antwortete `-2` und `2.0_f32.sin()` antwortete `2`. Die Namen `sqrt`, `fabs`,
  `sin` und die anderen tragen keine Breite, und der Interpreter nahm für sie acht Bytes.
- **`round_ties_even`, `mul_add`, `powi`, `acosh`, `asinh` und `abs_sub` beendeten die Anfrage mit
  501.** Die Bibliothek erreicht dafür die C-Funktionen `roundeven`, `fma`, `__powidf2`, `acosh`,
  `asinh` und `fdim`, und der Interpreter stellte diese nicht bereit.
- **`checked_ilog2` und `checked_ilog10` auf `u128` beendeten die Anfrage mit einem internen Fehler.**
  Sie verwenden eine `Option` einer 128-Bit-Zahl, die nicht null sein kann. Ihr leerer Fall ist in der
  Zahl selbst gespeichert, und der Interpreter las dieses Kennzeichen mit höchstens acht Bytes.
- **`f16` und `f128` wurden als `f64` berechnet.** Beide Typen sind instabil und als nicht unterstützt
  aufgeführt, aber eine Seite kann sie mit `#![feature(f16, f128)]` einschalten. Eine mathematische
  Funktion, eine Negation oder eine Umwandlung einer solchen Zahl antwortete dann mit einer falschen
  Zahl und Status 200, wo das README verspricht, dass gemeldet wird, was nicht ausgeführt werden kann.

**Korrektur.** Die Breite einer mathematischen Operation kommt vom Typ ihres Arguments, nie von ihrem
Namen. Die sechs fehlenden Funktionen werden bereitgestellt. Das Kennzeichen eines leeren Falls wird
in seiner vollen Breite gelesen. Diese letzte Korrektur wurde zuerst als neue Instruktion des
Interpreters geschrieben, und der Benchmark zeigte damit jedes Programm 10 Prozent langsamer. Sie ist
jetzt aus Instruktionen gebaut, die es schon gab. Mathematische Funktionen, Negationen und
Umwandlungen von `f16` und `f128` beenden die Anfrage mit 501, wie es ihre Arithmetik schon tat.

**Tests.** Fünf Testprogramme und sechs Tests sind neu, und jedes der ersten vier Programme läuft für
128 feste Eingaben und 100 Zufallseingaben mit Seed:

- `tests/programs/math.rs` ruft jede mathematische Funktion für `f64` und für `f32` auf und vergleicht
  die Bits von 96 Ergebnissen pro Breite, und mit ihnen Arithmetik, Vergleiche, Umwandlungen, Ausgabe
  und Parsen von Gleitkommazahlen.
- `tests/programs/integers.rs` führt 58 Operationen auf jedem der zwölf Ganzzahltypen aus, 12 weitere
  auf den vorzeichenbehafteten, 8 weitere auf den vorzeichenlosen und 23 auf 128-Bit-Zahlen, bei denen
  beide Hälften belegt sind. Die Funktionen werden mit `macro_rules!` innerhalb der Seite erzeugt.
- `tests/programs/details.rs` deckt Teile der Sprache ab, die das README nennt und die kein
  Testprogramm verwendet hatte: Muster mit `@`, Slice-Muster, `while let`, als `FnOnce` übergebene
  Closures, `where`-Klauseln, `isize`, `const fn`, `VecDeque` und Textfunktionen.
- `tests/programs/clock.rs` verwendet `Instant` und `SystemTime`. Ein Test liest außerdem die Sekunden
  aus einer Seite und erwartet sie zwischen zwei Ablesungen seiner eigenen Uhr.
- `tests/programs/exotic.rs` führt 17 Operationen auf `f16` und `f128` für jeweils sieben Eingaben aus.
  Jede Antwort muss Status 501 sein oder die Zahl, die natives Rust berechnet.
- Ein Test liefert verschachtelte Modulordner in beiden Formen und eine Seite in einem Unterordner mit
  einem eigenen Modul aus und ändert jedes Modul.

### Anfragen behalten ihren Speicher

Der Speicher einer Anfrage ist ein Block, und 0.0.3 behält fertige Blöcke für die nächste Anfrage,
statt das System jedes Mal um einen neuen Block zu bitten. Die Messung, die das rechtfertigte,
verwendete die Seite mit 7 Zeilen, die nie allokiert. Eine Tabelle gewöhnlicher Seiten, die vor der
Veröffentlichung in den Benchmark aufgenommen wurde, zeigte, dass diese Seiten nicht profitierten:
Eine Seite, die Text aufbaut, vergrößert ihren Block, ein gewachsener Block galt als zu groß zum
Behalten, und er wurde an das System zurückgegeben. Jede solche Anfrage zahlte etwa 0.3 ms für einen
neuen Block. Ein Block hat jetzt von Anfang an Platz für 1 MiB Heap, und ein Block, der weiter
gewachsen ist, wird gekürzt statt abgegeben. Die Seite des Abnahmebeispiels ging von 0.58 ms auf 0.28
bis 0.30 ms. Die Zahlen davor und danach stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

### Gemessen

Alle Zahlen wurden auf der Linux-Testmaschine gemessen, während sie ruhig war, in Serien von drei
Läufen, und sie stehen mit ihrer Methode in [`BENCHMARKS.md`](BENCHMARKS.md). Die Maschine wurde am Tag der
Messung mit einem neuen Kernel neu gestartet, und dasselbe 0.0.2 brauchte danach 19 bis 29 Prozent
länger für eine Vorbereitung als zuvor. Deshalb wurde 0.0.2 erneut gemessen, und der Vergleich ist
einer zwischen zwei Builds nach demselben Start der Maschine.

- **Das Interpretieren wurde schneller.** `fib(27)` braucht 34.1 bis 35.9 ms statt 80.5 bis 80.9 ms,
  178 bis 187 Millionen Schritte pro Sekunde statt 95.
- **Das Vorbereiten wurde langsamer.** Die erste Anfrage nach einer Änderung braucht 18.0 bis 18.3 ms
  für eine Seite mit 7 Zeilen statt 5.8 bis 6.1 ms, 32.4 bis 32.7 ms für das Abnahmebeispiel mit seinem
  Modul und 54.9 bis 55.4 ms für ein Programm mit 196 Zeilen. Jede Vorbereitung übersetzt jetzt auch
  die Bibliotheksfunktionen, die die Seite erreicht, und sie werden jedes Mal neu übersetzt. Das erste
  Ziel der Roadmap, ein 95. Perzentil von 15 ms, wird verfehlt. Übersetzte Bibliotheksfunktionen zu
  behalten, ist die nächste Arbeit.
- **Eine vorbereitete Seite antwortet in 0.13 bis 0.15 ms**, wenn sie die Seite mit 7 Zeilen ist, wie
  zuvor, und in 0.2 bis 1.0 ms, wenn sie eine der gewöhnlichen Seiten der Testprogramme ist.
- **Gegenüber nativem Rust** ist `fib(27)` 57- bis 66-mal langsamer und die gewöhnlichen Seiten etwa
  100- bis 250-mal. Ein früherer Stand dieses Textes und der Benchmarks nannte für `fib(27)` 29- bis
  30-mal. Diese Zahl stammte aus einer nativen Messung auf einem Prozessor, der seinen Takt gesenkt
  hatte, und sie war falsch.
- **Der erste Start bereitet die Standardbibliothek in 14.4 bis 14.6 s vor,** einmal pro Installation.

### Überprüfung von 0.0.3

- 38 Tests in `tests/acceptance.rs`, alle unter Linux. Davon laufen 37 gegen den echten Server über
  echtes HTTP, einer hält die sechs Sprachen und den Installer synchron. Zehn Testprogramme werden
  nativ in den Test kompiliert und interpretiert (`numbers.rs`, `shapes.rs`, `collections.rs`,
  `abstractions.rs`, `system.rs`, `waiting.rs`, `details.rs`, `integers.rs`, `math.rs`, `clock.rs`).
  Jedes wird für 128 feste Eingaben und 100 Zufallseingaben mit Seed verglichen, einschließlich der
  Eingaben, bei denen natives Rust mit einer Panic abbricht: Dort muss die Meldung dieselbe sein. Ein
  elftes Programm, `exotic.rs`, prüft die Operationen auf `f16` und `f128`.
- Neue Tests gegenüber 0.0.2: die Abnahme oben, ein gemeinsam genutztes Modul mit einer fehlenden
  Moduldatei und einer eingebundenen Datei, verschachtelte Modulordner, Parameter nach Namen mit ihren
  sieben Arten der Ablehnung, der Text von `println!` im Log, die Uhr, Gleitkommazahlen ungewöhnlicher
  Breite und die Vergleiche der zehn Programme.
- Die Tests von 0.0.2 für den Cache und für einen ausfallenden Compilerprozess bestehen unverändert.
- `uv run --no-project testctl.py full` lief auf dem endgültigen Code durch. Ausgeführt: Formatierung,
  Lint, die 38 Tests, der vertiefte Zufallslauf mit neuem Seed (je 20,000 Runden für die Vergleiche mit
  nativem Rust und für Zufallsanfragen, in diesem Budget nichts gefunden) und `cargo package`. Aus
  einem früheren Lauf übernommen: nichts. Übersprungen: Miri (das Programm hat kein `unsafe` und
  braucht die Compiler-Bibliothek, Sockets und Kindprozesse), Fuzzing (`cargo-fuzz` ist nicht
  installiert) und Loom (keine von Hand geschriebene Synchronisation). Unvollständig: nichts.
- Der Benchmark lief dreimal, während die Maschine ruhig war, und drei weitere Male auf der
  veröffentlichten Binärdatei nach der letzten Änderung. Jede Zahl, die die Dokumente für 0.0.3 nennen,
  stammt aus diesen sechs Läufen, und 0.0.2 wurde am selben Abend erneut gemessen.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf dem endgültigen Code
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war. Eine Zeile wurde
  nicht wiederholt: das Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen
  Adressen öffnen.
- Nicht ausgeführt: alles unter macOS, alles unter Windows, kein Fall aus der Testsuite des Compilers
  selbst, kein Fuzzing dieser Version (`cargo-fuzz` ist nicht installiert, und der Fuzzer gehört zur
  nächsten Version) und keine Messung der Analyseprozesse über viele Vorbereitungen.

### Veröffentlichung von 0.0.3

Veröffentlicht am 2026-11-28: der Commit `1b63aea` mit dem Tag `v0.0.3` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.0.3 auf crates.io. Es ist die erste Version, die ohne gesonderte Freigabe durch den Inhaber veröffentlicht wurde, der diesen Schritt am selben Tag aufgehoben hat. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein neuer Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.0.3 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 4.5 Sekunden, der Build 3.7 Sekunden. Der erste Start des installierten Befehls bereitete die Standardbibliothek in 14.6 Sekunden vor. Danach lieferte er für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/vorgaenge/`: A-101 und A-103 für `/vorgaenge?status=offen`. Der installierte Befehl hat 758,008 Bytes, etwas mehr als der Build im Checkout, weil die hineinkompilierten Pfade länger sind.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain mit den Quellen der Standardbibliothek (1.5 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.0.3. 27 Sekunden insgesamt, 3.9 Sekunden für den Build. Der Installer von rustup meldete, dass das Home-Verzeichnis nicht das des Nutzers war, und genau das tut die Nachstellung, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys bestand `cargo test` mit 38 Tests.

Auf dem Rechner wurde nichts ersetzt. Dieselbe Prüfung auf einem Mac ist derzeit nicht möglich: Für dieses Projekt gibt es keinen Mac.

### In 0.0.3 noch nicht unterstützt

- Unwinding. Eine Panic beendet die Anfrage, `catch_unwind` kann nichts abfangen, Destruktoren laufen
  nach einer Panic nicht.
- Dateien, Verzeichnisse, die Umgebung, Prozesse und Sockets. Wird eines davon erreicht, lautet die
  Antwort 501.
- Threads. Atomics, `Mutex`, `OnceLock` und `Arc` funktionieren auf dem einen Thread, den eine Anfrage
  hat.
- `async`-Closures und eine Runtime aus einem Crate. `async fn`, `.await` und von Hand geschriebene
  Futures funktionieren mit einem in der Seite geschriebenen Executor, wie `waiting.rs` zeigt.
- Zustand zwischen Anfragen. Jede Anfrage beginnt mit frischem Speicher, ein `static` hat also wieder
  seinen Anfangswert. Ein nativer Server würde ihn behalten.
- Andere Crates als die Standardbibliothek. Damit auch Build-Skripte und prozedurale Makros.
- Fremde Funktionen außer denen in der Tabelle oben, Inline-Assembler, SIMD, `f16`, `f128`.
- Erkennung von undefiniertem Verhalten. Die bibliothekseigenen Prüfungen unsicherer Vorbedingungen
  sind abgeschaltet.
- Text, der mit `print!` ohne Zeilenende am Ende einer Anfrage geschrieben wird, geht verloren.
- Eine Uhr, die nie zurückgeht. `Instant` wird aus der Systemzeit beantwortet.
- macOS. Nichts von 0.0.3 ist auf einem Mac gelaufen.

### Bekannte Fehler in 0.0.3

Zwei Fehler in der Weiterleitung einer Ordneradresse wurden gefunden, nachdem der Code von 0.0.3
gemessen worden war, bei der Arbeit an der nächsten Version, die den HTTP-Parser fuzzt. Der Fuzzer ist
nicht Teil von 0.0.3. Beide Fehler bestehen seit 0.0.1, beide wurden mit 0.0.3 reproduziert, und die
nächste Version korrigiert sie. Der Server lauscht nur auf `127.0.0.1`.

- **Ein Zeilenvorschub in der Adresse erreicht den Header `Location`.** Eine Anfrage nach einem Ordner
  ohne den abschließenden `/` wird mit einer Weiterleitung beantwortet, die die Adresse wiederholt.
  Enthält die Adresse einen rohen Zeilenvorschub, wird ihr Rest zu einer eigenen Header-Zeile: Die
  Anfragezeile `GET /blog?a<LF>Injected:1 HTTP/1.1` wird mit `Location: /blog/?a` und einer folgenden
  Zeile `Injected:1` beantwortet. Ein Browser kann diese Adresse nicht senden, weil er für einen
  Zeilenvorschub `%0A` schreibt. Ein Programm, das die Anfrage selbst schreibt, kann es.
- **`//blog` wird auf `//blog/` weitergeleitet,** wenn `blog` ein Ordner der Website ist, und ein
  Browser liest `//blog/` als Namen eines Hosts.

### Fehler in 0.0.3 und was sie gelehrt haben

- **Ein Name, erinnert statt gelesen.** `String` wurde als Diagnostic Item nachgeschlagen, wie es der
  Trait `ToString` ist. Es ist ein Language Item. Jede Seite antwortete, die Standardbibliothek habe
  kein `String::as_str`. Die Regel gab es schon: Compiler-Schnittstellen werden gelesen, nicht
  erinnert. Sie gilt auch für die Attribute innerhalb der Bibliothek.
- **Derselbe falsche Befehl ein zweites Mal.** Ein übrig gebliebener Server wurde erneut über einen
  Teil seiner Kommandozeile beendet, eine Stunde nachdem die Regel dagegen aufgeschrieben worden war.
  Regel, schärfer: Die Skripte, die für eine Prüfung einen Server starten, behalten seine
  Prozessnummer und beenden genau diesen Prozess.
- **Eine Variable, die nur für einen Befehl gesetzt war.** Eine Prüfung startete den Server ohne den
  Cache-Ordner der Tests, und der Server begann, die Standardbibliothek im Home-Ordner vorzubereiten.
  Regel: Was eine Prüfung in ihrer Umgebung braucht, wird in dem Skript gesetzt, das den Server
  startet, nicht in der Zeile davor.
- **Eine Konstante, die geteilt werden sollte.** Eine `const` vom Typ `OnceLock` wird bei jeder
  Verwendung kopiert, es wurde also nie etwas geteilt. Der Compiler warnte. Die Uhr braucht jetzt
  überhaupt keinen geteilten Zustand mehr.
- **Eine Breite, aus einem Namen gelesen.** Die falschen Ergebnisse von `powf` und der Funktionen auf
  `f32` kamen aus einer einzigen Zeile, die die Größe einer Zahl dem Namen der Operation entnahm. Die
  Regel war für Layouts aufgeschrieben und wurde hier nicht angewendet. Regel: Eine Größe kommt vom
  Typ, und ein Name wird nie für etwas gelesen, das der Typ angibt.
- **Als nicht verglichen aufgeführt und so belassen.** In diesem Changelog stand, dass die
  mathematischen Funktionen außer `floor` und `sqrt` noch nicht mit nativem Rust verglichen seien. Der
  Satz stimmte, und die Version wartete mit ihm auf die Veröffentlichung. Der Vergleich dauerte eine
  Stunde und fand drei Fehler. Regel: Was der Interpreter selbst bereitstellt, wird mit nativem Rust
  verglichen, bevor eine Version veröffentlicht wird. Ein Satz, der sagt, dass etwas nicht verglichen
  ist, ist eine Aufgabe, keine Beschreibung.
- **Ein Versprechen ohne Test.** Das README sagt, dass alles, was Rusterpret nicht ausführen kann,
  gemeldet und nie falsch ausgeführt wird. Für `f16` und `f128` prüfte kein Test diesen Satz, und drei
  Arten von Operationen berechneten falsche Zahlen. Regel: Ein Satz des README, der ein Verhalten
  verspricht, hat einen Test.
- **Eine Optimierung, nur an dem Fall gemessen, für den sie gemacht war.** Die Wiederverwendung des
  Anfragespeichers wurde mit der kleinsten Seite geprüft, und sie wirkte nur bei dieser Art von Seite.
  Regel: Eine Messung, die eine Optimierung rechtfertigt, verwendet gewöhnliche Seiten.
- **Ein Vergleich mit einer Zahl, die bei langsamem Takt gemessen wurde.** Der Benchmark maß das native
  `fib(27)` dreißigmal direkt nach dem Warten auf den Server. Der Prozessor hatte seinen Takt gesenkt,
  der native Lauf dauerte 1.1 ms statt 0.6 ms, und der Faktor gegenüber nativem Rust ergab sich als 29
  bis 30. Er beträgt 57 bis 66. Regel: Nativer Code wird gemessen, nachdem er eine Weile gelaufen ist,
  und eine abgeleitete Zahl, die gut aussieht, wird gegen die beiden Zahlen geprüft, aus denen sie
  stammt.
- **Zwei Versionen über einen Neustart hinweg verglichen.** Die Maschine wurde um 17:40 mit einem
  neuen Kernel neu gestartet. Dasselbe 0.0.2 brauchte danach 19 bis 29 Prozent länger für eine
  Vorbereitung als vor dem Neustart. Regel: Zwei Versionen werden nur verglichen, wenn beide nach demselben
  Start der Maschine gemessen wurden, und die ältere wird erneut gemessen.
- **Messungen, gestört von der eigenen zweiten Sitzung des Projekts.** Drei Benchmark-Läufe fanden
  statt, während eine andere Sitzung des Projekts alle 32 Prozessoren für eine eigene Messung
  auslastete. Sie wurden verworfen. Regel: Ein Skript startet einen Lauf nur, wenn die Last niedrig
  ist, und hält die Last davor und danach fest, und die Sitzungen kündigen einander schwere Läufe an.
- **Ein Prüfskript, das seinen Server zurückließ.** Ein Skript für die Befehle des README startete den
  Server und endete, ohne ihn zu beenden, wenn ein Schritt dazwischen fehlschlug. Die nächste Prüfung
  hätte mit dem alten Server gesprochen. Regel: Ein solches Skript beendet seinen Server auf jedem Weg
  hinaus.

## 0.0.2 (2026-11-28)

0.0.2 macht den Weg von 0.0.1 korrekt und verlässlich. Es behebt eine falsche Antwort, lässt Seiten
unabhängig voneinander vorbereiten und verlegt den Compiler in einen eigenen Prozess, damit ein
ausfallender Compiler den Server nicht mehr beendet. Der unterstützte Sprachumfang ist derselbe wie in
0.0.1. Die Arbeit an der Sprache selbst ist die nächste Version.

0.0.2 wurde unter Linux entwickelt und getestet (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). 0.0.1 war
nur auf einem einzigen Mac gelaufen, und 0.0.2 ist noch nicht auf einem Mac gelaufen.

### Ein Paar aus Zahl und Flag hat eine Darstellung

Eine Durchsicht von 0.0.1 nannte einen konkreten Verdacht: Der Interpreter könnte ein gewöhnliches Tupel
vom Typ `(i32, bool)` mit dem internen Ergebnis einer geprüften Rechnung verwechseln. Der Verdacht war
richtig. Dieses Programm ist gültiges Rust und liefert für `x = 21` den Wert `21`, wenn es nativ
kompiliert wird:

```rust
fn wert(paar: (i32, bool)) -> i32 {
    paar.0
}

pub fn run(x: i32) -> i32 {
    wert((x, true))
}
```

Rusterpret 0.0.1 beantwortete `/?x=21` mit HTTP 500:

```console
$ curl 'http://127.0.0.1:8787/?x=21'
rusterpret: runtime error in `wert`: internal interpreter error: result read from a non-checked local
```

**Ursache.** In der MIR hat ein geprüftes `+`, `-` oder `*` den Typ `(i32, bool)`: das Ergebnis und das
Überlauf-Flag. Der Interpreter hielt einen solchen Wert in einer eigenen kompakten Form und jedes andere
Tupel als Gruppe auf seinem Heap. Die Übersetzung entschied allein anhand des Typs, wie ein Feld gelesen
wird, also erwartete `paar.0` auf einem `(i32, bool)` immer die kompakte Form, während `(x, true)` eine
Gruppe gebaut hatte. Ein Typ hatte zwei Darstellungen, und der Leser kannte nur eine davon.

**Korrektur.** Der Typ entscheidet über die Darstellung und sonst nichts. Jedes `(i32, bool)` ist das
kompakte Paar, egal ob eine Rechnung oder ein gewöhnlicher Tupelausdruck es erzeugt hat. Die Namen im
Code folgen dem: Der Wert ist ein `Pair`, seine Felder werden als `Number` und `Flag` gelesen.

**Test.** Das Programm oben ist `tests/programs/pair.rs`, unverändert, nativ kompiliert und
interpretiert. Drei weitere Programme decken das zweite Feld mit `true`, `false` und einem berechneten
Flag über eine Funktionsgrenze hinweg ab, ein echtes geprüftes `x + 1` neben einem gewöhnlichen Paar (es
läuft bei `i32::MAX` nativ und in Rusterpret über) sowie Paare als lokale Variable, als Kopie, als
Rückgabewert, hinter einer Referenz und verschachtelt in einem anderen Tupel. Der Test scheiterte vor
der Korrektur und besteht danach. Kein Test von 0.0.1 enthielt ein Tupel vom Typ `(i32, bool)`.

### Seiten warten nicht mehr aufeinander

In 0.0.1 schützte eine einzige Sperre den ganzen Cache, und sie wurde gehalten, während der Compiler
eine Datei analysierte. Während `a.rs` analysiert wurde, musste eine Anfrage nach dem schon
vorbereiteten `b.rs` warten.

- **Jede Seite hat ihren eigenen Platz.** Die Sperre des ganzen Caches wird nur gehalten, um den Platz
  zu finden. Die Sperre eines Platzes wird nur gehalten, um die Datei zu lesen und zu vergleichen.
  Während der Analyse wird keine Sperre gehalten.
- **Anfragen nach demselben neuen Inhalt teilen sich eine Vorbereitung.** Eine Anfrage, deren Inhalt
  bereits vorbereitet wird, wartet auf diese Vorbereitung und bekommt deren Ergebnis. Eine solche Antwort
  trägt `X-Rusterpret-Prepared: shared`, und das Log nennt die Version, auf die die Anfrage wartet.
- **Ein älteres Ergebnis ersetzt nie ein neueres.** Jede Vorbereitung bekommt ihre Nummer in dem Moment,
  in dem die Datei gelesen wird, unter der Sperre ihrer Seite. Eine abgeschlossene Vorbereitung wird nur
  behalten, wenn ihre Nummer höher ist als die Nummer der behaltenen. Eine ältere Vorbereitung, die spät
  fertig wird, beantwortet noch die Anfragen, die auf sie warten, und ändert sonst nichts.

**So wird es getestet.** Eine feste Wartezeit würde nichts beweisen, deshalb halten die Tests die
Analyse an einer genauen Stelle an. Enthält die Umgebungsvariable `RUSTERPRET_GATE` eine Adresse,
verbindet sich jede Analyse nach der Typprüfung damit, sagt, welche Seite sie analysiert, und wartet auf
die Antwort. Der Test ist das andere Ende: Er weiß, dass `a.rs` im Compiler steckt, sendet echte
Anfragen an `b.rs`, eine statische Datei, eine fehlende Seite und eine dritte Seite, die ihre eigene
Analyse braucht, und lässt `a.rs` erst dann weiterlaufen. Der Reihenfolgetest hält eine ältere
Vorbereitung fest, lässt eine neuere fertig werden und gibt die ältere zuletzt frei. Ohne den Vergleich
der Nummern scheitert dieser Test, das wurde einmal ausprobiert. Das Gate gibt es für die Tests, und es
tut nichts, wenn die Variable nicht gesetzt ist.

### Der Compiler läuft in einem eigenen Prozess

0.0.1 ließ den Compiler im Serverprozess laufen und fing dessen Panics mit `catch_unwind` ab. Das fängt
nur Panics, die den Stack abwickeln. Ein Abort, ein Stacküberlauf, eine fehlgeschlagene Allokation oder
ein Signal hätten den ganzen Server beendet.

Die Analyse läuft jetzt in einem eigenen, langlebigen Prozess: dasselbe Programm, vom Server mit
`--worker` gestartet. Der Server sendet Namen und Inhalt einer Datei und erhält entweder das übersetzte
Programm oder einen Bericht. Ein Analyseprozess wird zusammen mit dem Server gestartet, weitere werden
gestartet, wenn mehrere Seiten gleichzeitig analysiert werden, höchstens vier. Der Interpreter bleibt im
Serverprozess, eine Anfrage nach einer vorbereiteten Seite berührt den Analyseprozess also nie.

Was durch Tests belegt ist, jeweils mit echten Anfragen:

| Was während der Analyse passiert | Antwort auf die wartende Anfrage | Danach |
| --- | --- | --- |
| Der Compiler meldet einen Fehler in der Datei | 500 mit der Diagnose, `X-Rusterpret-Error: diagnostic` | die Antwort wird behalten, bis sich die Datei ändert |
| Die Datei ist gültiges Rust außerhalb des unterstützten Teils | 501 mit Position und Konstrukt, `X-Rusterpret-Error: unsupported` | die Antwort wird behalten, bis sich die Datei ändert |
| Der Compiler bricht mit einer Panic ab und wickelt den Stack ab | 503, `X-Rusterpret-Error: compiler` | dieser Prozess wird ausgemustert, die nächste Anfrage startet einen neuen und wird beantwortet |
| Der Analyseprozess bricht im Compiler hart ab (`abort`, Signal 6) | 503 mit dem Exit-Status, `X-Rusterpret-Error: compiler` | die nächste Anfrage startet einen neuen Prozess und wird beantwortet |
| Der Analyseprozess wird von außen beendet (Signal 9) | 503 mit dem Exit-Status, `X-Rusterpret-Error: compiler` | die nächste Anfrage startet einen neuen Prozess und wird beantwortet |
| Der Analyseprozess stirbt, während er untätig ist | höchstens eine Anfrage bekommt die 503 | die nächste Anfrage wird beantwortet |
| Das Programm scheitert, während es läuft (Überlauf, ein Limit) | 500 mit Funktion und Ursache, `X-Rusterpret-Error: runtime` | nichts zu reparieren, das vorbereitete Programm bleibt erhalten |

Vorbereitete Seiten antworten während all dem weiter. Ein Ausfall des Compilerprozesses wird nicht
behalten: Derselbe Inhalt wird von der nächsten Anfrage erneut analysiert, weil der Ausfall
möglicherweise nichts mit der Datei zu tun hatte.

**Nicht garantiert.** Eine Analyse, die nie endet, wird nicht gestoppt. Die Anfrage, die sie gestartet
hat, wartet, und ebenso Anfragen nach demselben Inhalt. Andere Seiten werden beantwortet. Ein Fehler im
Interpreter selbst würde den Thread dieser einen Anfrage ohne Antwort beenden. Die Limits für Schritte,
Aufruftiefe und Speicher gibt es, damit ein Programm das nicht auslösen kann.

**Die Kosten, gemessen.** Auf der Linux-Testmaschine brauchte die erste Anfrage nach einer Änderung des
Programms mit 7 Zeilen 6.1 bis 6.3 ms (Median aus 300, drei Läufe) mit dem Compiler im Server und 4.7 bis
4.9 ms mit dem eigenen Prozess. Die Datei zu senden und das Programm zu empfangen kostet weniger, als
dadurch gespart wird, dass auf einem Thread analysiert wird, der bleibt, statt auf einem neuen Thread
für jede Verbindung. Die allererste Anfrage nach dem Start des Servers wurde langsamer, 13.2 bis 14.0 ms
statt 8.4 bis 8.6 ms, weil der Analyseprozess in diesem Moment noch die Compiler-Bibliothek lädt. Alle
Zahlen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

### Der Installer unter Linux

0.0.1 wurde nur auf einem Mac installiert, und der Installer wusste eine Sache über das System: Unter
macOS hört er vor jedem Download auf, wenn die Command Line Tools von Xcode fehlen, weil sich ohne sie
nichts linken lässt. Unter Linux hat dasselbe Problem einen anderen Namen. Rust linkt mit dem
C-Compiler `cc`, und ein frisches System hat nicht immer einen. Der Build würde dann nach dem Download
der Toolchain scheitern. Der Installer prüft unter Linux jetzt zuerst, ob `cc` da ist, und nennt das
Paket, das zu installieren ist. Die Toolchain braucht unter Linux 1.4 GB und unter macOS 1.0 GB, und
der Installer und das README sagen das.

### Überprüfung von 0.0.2

- 29 Tests in `tests/acceptance.rs`, alle unter Linux. Davon laufen 28 gegen den echten Server über
  echtes HTTP, einer hält die sechs Sprachen und den Installer synchron. Sechs Tests sind neu: Paare im
  Vergleich mit nativem Rust, eine vorbereitete Seite, die antwortet, während eine andere Seite im
  Compiler steckt, eine gemeinsame Vorbereitung für mehrere Anfragen, eine ältere Vorbereitung, die
  nach einer neueren fertig wird, die drei Arten, auf die ein Analyseprozess ausfallen kann, und ein
  Analyseprozess, der beendet wird, während er untätig ist.
- Die drei Arten von Fehlschlägen, die behalten oder sofort beantwortet werden (`diagnostic`,
  `unsupported`, `runtime`), werden anhand ihres Headers in den Tests geprüft, die es für sie schon
  gab.
- `uv run --no-project testctl.py full` lief auf dem endgültigen Code durch: Formatierung, Lint, die
  Tests, der vertiefte Zufallslauf mit neuem Seed (je 20,000 Runden für den Vergleich mit nativem Rust
  und für Zufallsanfragen, in diesem Budget nichts gefunden) und `cargo package`.
- Der Benchmark lief dreimal auf dem endgültigen Code. Jede Zahl, die die Dokumente für 0.0.2 nennen,
  stammt aus diesen Läufen.
- Jeder Befehl der Tabelle „Was tatsächlich ausgeführt wurde“ im README wurde auf der Linux-Maschine
  ausgeführt, mit dem paketierten Crate, das außerhalb des Checkouts installiert war. Eine Zeile wurde
  nicht wiederholt: das Öffnen einer Seite im Browser. Der Browser dieser Maschine darf keine lokalen
  Adressen öffnen.
- Nicht ausgeführt: alles unter macOS und alles unter Windows.

### Veröffentlichung von 0.0.2

Veröffentlicht am 2026-11-28 nach Freigabe durch den Inhaber: der Commit `c424a05` mit dem Tag `v0.0.2` im Repository https://github.com/LEVOGNE/rusterpret, das Release zu diesem Tag und das Crate `rusterpret` 0.0.2 auf crates.io. Alles wurde vom Linux-Rechner aus gepusht und veröffentlicht.

Danach wurde die Installation so ausgeführt, wie ein neuer Nutzer sie ausführt, außerhalb des Checkouts, unter Linux:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.0.2 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 2.9 Sekunden, der Build 2.4 Sekunden. Der installierte Befehl lieferte für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/site/`: die Startseite mit `21 doubled is 42.` und `42` für `/double?x=21`.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain (1.4 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.0.2. 21 Sekunden insgesamt, 2.5 Sekunden für den Build. Der Installer von rustup meldete, dass das Home-Verzeichnis nicht das des Nutzers war, und genau das tut die Nachstellung, und machte weiter. Eine neue bash in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Vor dem Release wurde der Installer außerdem ohne C-Compiler in seinem Pfad ausgeführt. Er hörte vor jedem Download auf und nannte das Paket, das zu installieren ist.
- Ein frischer Klon des Repositorys bestand `cargo test` mit 29 Tests.

Auf dem Rechner wurde nichts ersetzt. Dieselbe Prüfung auf einem Mac steht noch aus.

### Bekannte Grenzen von 0.0.2

- Die Sprache ist die von 0.0.1. Alles unter „Bekannte Grenzen“ von 0.0.1 weiter unten gilt weiterhin.
- Eine Analyse, die nie endet, wird nicht gestoppt.
- Jeder Analyseprozess hält den Compiler im Speicher. Eine einzelne Ablesung zeigte 198 MiB für einen
  Prozess, und bis zu vier kann es geben. Ob ein Prozess über viele Vorbereitungen wächst, ist nicht
  gemessen.
- Eine Seite, deren `run` `x` erwartet, nennt das Beispiel `/?x=7`, wenn `x` fehlt, auch dann, wenn die
  Seite eine andere Adresse hat, etwa `/double`.

### Fehler in 0.0.2 und was sie gelehrt haben

- **Ein Typ, zwei Darstellungen.** Der Paar-Fehler oben kam aus einer Optimierung: ein kompakter Wert
  für das Ergebnis geprüfter Arithmetik, neben dem allgemeinen Tupel. Regel: Die Darstellung eines Werts
  folgt allein aus seinem Typ. Wo zwei Darstellungen eines Typs nützlich erscheinen, muss für jede
  Stelle, die den Wert liest, durch einen Test gezeigt sein, dass sie beide annimmt.
- **Ein Test wartete auf eine Analyse, die nie startete.** Die erste Fassung des
  Tests für einen ausfallenden Compilerprozess stellte zwischen ihren Runden denselben Dateiinhalt
  wieder her. Der Server verwendete zu Recht das behaltene Ergebnis wieder, keine Analyse startete, und
  der Test wartete auf eine. Regel: Ein Test, der eine frische Vorbereitung braucht, muss den Inhalt
  ändern, weil der Cache nach Inhalt arbeitet.
- **Ein Befehl, der Prozesse anhand ihrer Kommandozeile beendet, beendete die Shell, die ihn
  ausführte.** Während das Release geprüft wurde, sollte ein übrig gebliebener Server mit `pkill -f`
  und einem Teil seines Pfads beendet werden. Die Shell, die den Befehl ausführte, trug denselben Text
  in ihrer eigenen Kommandozeile und wurde ebenfalls beendet. Regel: Einen Prozess über seine Nummer
  beenden, die ab dem Moment seines Starts bekannt ist.
- **Ein Hintergrundbefehl verdeckte den Prozess, den er startete.** Die Prüfung für `hello.rs` startete
  den Server am Ende einer mit `&&` verbundenen Kette von Befehlen und schickte die ganze Kette in den
  Hintergrund. Die Nummer, die die Shell zurückgab, gehörte zur Kette, nicht zum Server. Der Server
  blieb auf seinem Port am Leben, die nächste Prüfung konnte den Port nicht öffnen, und ihre Anfragen
  beantwortete der alte Server mit der alten Datei. Die Antworten sahen plausibel aus und waren falsch.
  Regel: Den Server allein in den Hintergrund schicken, und jede Prüfung liest die erste Zeile des
  Serverlogs, um zu sehen, welche Datei er ausliefert.

## 0.0.1 (2026-11-28)

Der erste vollständige Weg: Eine echte `.rs`-Datei durchläuft das Frontend des Rust-Compilers, wird zu
MIR, wird in Rusterprets eigene Instruktionen übersetzt, vom eigenen Interpreter ausgeführt und antwortet
über HTTP. Die Datei lässt sich bearbeiten, während der Server läuft. Ein Ordner mit solchen Dateien ist
eine kleine Website: in Rust geschriebene Seiten, die mit HTML antworten, neben gewöhnlichen Dateien.

Der Name verbindet Rust und interpretieren. Vor der Wahl wurden crates.io und GitHub geprüft: `rusti`,
`irust` und `rustint` sind vergeben, `rusterpret` war auf beiden frei.

### Seiten und Websites

- `rusterpret serve <folder>` stellt einen Ordner als Website bereit. Jede `.rs`-Datei ist eine Seite:
  `/` ist `index.rs`, `/about` ist `about.rs`, `/blog/` ist `blog/index.rs`. Wo es keine `.rs`-Datei
  gibt, antwortet die gleichnamige `.html`-Datei. Jede andere Datei wird so ausgeliefert, wie sie ist,
  mit einem Content-Type, der ihrer Endung folgt. Ohne Ziel wird der aktuelle Ordner ausgeliefert, und
  das Wort `serve` darf wegfallen.
- `run` darf `String` oder `&str` zurückgeben. Der Text wird als `text/html; charset=utf-8` gesendet,
  eine in Rust geschriebene Seite antwortet also mit HTML. Ein `i32` wird weiterhin als reiner Text
  gesendet.
- Der unterstützte Sprachumfang wuchs um Text und das, was Seiten brauchen: `&str` und `String`,
  `String::new`, `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` auf `i32`,
  `bool` und Text, `+ &str`, `==` und `!=` auf Text, `format!` mit `{}`, benannten (`{x}`) und
  nummerierten (`{0}`) Argumenten und `{{ }}`, Tupel, Referenzen auf lokale Variablen und `*`.
- Jede Seite wird für sich vorbereitet und zwischengespeichert. Eine Änderung an einer Seite lässt die
  anderen unberührt.
- `examples/site/` ist eine kleine Website: eine mit `format!` gebaute Startseite in Rust, eine Seite,
  die eine Zahl zurückgibt, eine statische HTML-Seite, ein Icon und ein Web-Manifest.

**Die Adresse nennt die Seite, nicht die Datei.** `/about`, nicht `/about.rs`. Eine `.rs`-Datei wird nie
als Datei ausgeliefert, in keiner Schreibweise (`.RS`, `.r%73`), der Quelltext einer Seite lässt sich
über den Server also nicht lesen. Die 404 für `/about.rs` nennt die richtige Adresse.

**Ein Programm gewinnt gegen eine gleichnamige HTML-Datei.** Beide existieren eine Weile, wenn aus einer
statischen Seite eine Rust-Seite wird. Die Antwort trägt dann `X-Rusterpret-Hidden` mit der verdeckten
Datei, und das Log sagt, welche Datei Vorrang hat, damit die Verdeckung sichtbar ist.

**Ausgeliefert wird nur, was sichtbar im Ordner liegt.** Jeder Pfad wird dekodiert, mit `canonicalize`
aufgelöst und muss danach noch im Ordner liegen. Namen, die mit einem Punkt beginnen (`.env`, `.git`),
werden auf jeder Ebene abgelehnt, ebenso Backslashes und NUL-Bytes. Einem symbolischen Link, der aus dem
Ordner hinaus oder auf eine `.rs`-Datei führt, wird nicht gefolgt.

**Eine Ordneradresse ohne Schrägstrich wird weitergeleitet.** `/blog` antwortet mit 301 auf `/blog/`,
mit erhaltener Query, damit relative Links in `blog/index.html` im Ordner bleiben.

**Dateien werden gestreamt.** Eine Datei wird mit ihrer Länge direkt aus ihrem offenen Handle gesendet
und nicht zuerst in den Speicher gelesen. Ein Test sendet eine Datei von 24 MiB.

**HTML bekommt eine eigene Content Security Policy.** Text einer Seite und `.html`-Dateien werden mit
`default-src 'self'; frame-ancestors 'none'` gesendet: Eine Seite darf Styles, Skripte und Bilder vom
selben Server laden und sonst nichts, und keine andere Website kann sie einrahmen. Jede andere Antwort
behält `default-src 'none'`.

**`format!` wird aus der eigenen Vorlage des Compilers gelesen.** Am festgelegten Commit wird `format!`
zu einem Aufruf von `Arguments::new` mit einer byte-kodierten Vorlage: Stücke wörtlichen Texts mit ihrer
Länge (ein Byte bis 127, darüber zwei Bytes), Marker für das nächste Argument und für ein Argument nach
Nummer sowie ein Endbyte. Rusterpret dekodiert diese Vorlage einmal, während die Datei vorbereitet wird,
und füllt sie zur Laufzeit aus. Alles andere (`{:?}`, `{:x}`, Breite, Genauigkeit, Ausrichtung) wird mit
seiner Position gemeldet.

**Text hat ein Speicherlimit.** Text und Tupel einer Anfrage zählen gegen 64 MiB, dazu feste Kosten pro
Stück. Eine Seite, die einen Text in einer Endlosschleife verdoppelt, endet mit
`memory limit of 64 MiB for text and tuples exceeded`, und der Server bleibt erreichbar.

### Installation mit einem Befehl

Das README verlangte zwei Befehle: den Installer von Rust, dann den von Rusterpret. Der Eigentümer wollte eine einzige Zeile. `install.sh` erledigt jetzt beides:

- Fehlt `rustup`, führt das Skript den offiziellen Installer von rustup.rs ohne Rückfragen aus: `sh -s -- -y --default-toolchain none`. Ohne Standard-Toolchain wird nur die festgelegte Nightly heruntergeladen, keine zusätzliche stabile. rustup trägt `~/.cargo/bin` wie immer in den PATH neuer Terminals ein. Das Standardprofil von rustup bleibt unberührt.
- Unter macOS prüft das Skript zuerst `xcode-select -p`. Jedes Rust-Programm braucht den Linker des Systems aus den Command Line Tools. Ohne sie würde `cargo install` erst nach dem Download von 1 GB scheitern. Jetzt hört das Skript sofort auf und nennt `xcode-select --install`.
- Ist rustup nach seinem Installer immer noch nicht zu finden (zum Beispiel ohne Netz), hört das Skript mit einer klaren Meldung auf, statt später an `rustup: not found` zu scheitern.
- Das README beginnt mit einem Befehl. Die beiden Befehle zum Selbsteintippen bleiben, und der Linker des Systems steht bei den Voraussetzungen.

Vor der Veröffentlichung geprüft:

- Ohne Command Line Tools (nachgestellt mit einem `xcode-select`, das fehlschlägt): Das Skript hörte mit Exit-Code 1 auf, bevor es etwas herunterlud, und legte keine Datei an.
- Ohne Rust, in einem leeren Home-Ordner: rustup installierte sich selbst, dann die festgelegte Toolchain (1.0 GB), und machte diese Toolchain zum Standard, wie rustup es tut, wenn kein Standard gesetzt ist. Das README sagt das, zusammen mit `rustup default stable`, um es zu ändern. Ein Satz darüber, was ein Installer hinterlässt, wird erst geschrieben, nachdem der Installer in einem leeren Home-Ordner gelaufen ist.

Der Lauf der veröffentlichten Version von crates.io steht unter „Veröffentlichung“.

### Was 0.0.1 leistet

- `rusterpret serve <folder>` stellt einen Ordner als Website bereit, `rusterpret serve <file.rs>` eine
  einzelne Rust-Quelldatei, beide auf `127.0.0.1`, standardmäßig auf Port `8787`. Mit `--port 0` wählt
  das System einen freien Port.
- Bei einer einzelnen Datei ruft `GET /` die Funktion `pub fn run()` dieser Datei auf. Bei einem Ordner
  wählt die Adresse die Seite. Ein zurückgegebenes `i32` wird als reiner Text gesendet, zurückgegebener
  Text als HTML.
- Ist der Einstiegspunkt `pub fn run(x: i32)`, kommt der Wert aus der Adresse: `GET /?x=7`. Bei einer
  einzelnen Datei ist `/run` ein zweiter Name für `/`.
- Parsen, Typprüfung und Borrow-Prüfung übernimmt das echte Compiler-Frontend, im selben Prozess, über
  `rustc_driver`. Die Diagnosen des Compilers werden unverändert zurückgegeben.
- Unterstützter Sprachumfang: Funktionen (auch verschachtelt und rekursiv), `i32`, `bool`, Literale,
  `const`-Items, lokale Variablen mit `mut` und Shadowing, `+`, `-`, `*`, die sechs Vergleiche, `&&`, `||`,
  `if`/`else`, vorzeitiges `return`, direkte Aufrufe nicht generischer Funktionen derselben Datei und
  für Seiten Text, Tupel, Referenzen und `format!` (siehe „Seiten und Websites“).
- Funktioniert ebenfalls und ist getestet, weil daraus dieselben MIR-Operationen entstehen: `while`,
  `loop` mit `break`, `match` auf `i32` und `bool`, Funktionen ohne Rückgabewert.
- Ein `i32`-Überlauf ist ein Laufzeitfehler, der die Funktion, die Operation und beide Operanden nennt.
- Gültiges Rust außerhalb dieses Teils wird mit Zeile, Spalte und Konstrukt gemeldet (HTTP 501), statt
  falsch ausgeführt zu werden.
- Der Inhalt einer Seitendatei wird bei jeder Anfrage verglichen. Nur neuer Inhalt wird vorbereitet.
  Vorbereitete Instruktionen werden für alle folgenden Anfragen wiederverwendet. Fehlschläge merkt sich
  Rusterpret auf dieselbe Weise.
- Jede Anfrage ist auf 10,000,000 Interpreterschritte, 1,000 verschachtelte Aufrufe und 64 MiB an Text
  und Tupeln begrenzt.
- Die Antwort-Header `X-Rusterpret-Version`, `X-Rusterpret-Prepared` (`fresh` oder `reused`),
  `X-Rusterpret-Steps` und `X-Rusterpret-Hidden` zeigen, was passiert ist.
- `install.sh` installiert die festgelegte Toolchain und den Befehl `rusterpret` mit einer Zeile.
- README, Changelog und Benchmarks gibt es in sechs Sprachen: Englisch, Deutsch, Spanisch, Französisch,
  Türkisch und Arabisch.
- Lizenziert unter `MIT OR Apache-2.0`.

### Abnahme

Alle Punkte wurden mit echten HTTP-Aufrufen gegen den Release-Build gezeigt, gestartet mit
`cargo run --release -- serve ./examples/calculator.rs`. Der Serverprozess war vom ersten bis zum letzten
Aufruf derselbe. Damals nahm das Beispiel seinen Wert aus der Adresse (`run(x: i32)`, `x * 2`) und wurde
als `/run?x=` aufgerufen. Dieses Programm bleibt als `tests/programs/doubled.rs` erhalten.

| Schritt | Anfrage | Antwort |
| --- | --- | --- |
| Ursprüngliche Datei, `x * 2` | `/run?x=7` | `14` |
| | `/run?x=-1` | `0` |
| Datei bei laufendem Server auf `x * 3` geändert | `/run?x=7` | `21`, Version 2, `fresh` |
| | `/run?x=8` | `24`, Version 2, `reused` |
| Datei auf `x * true` geändert | `/run?x=7` | HTTP 500 mit `error[E0277]: cannot multiply i32 by bool`, Version 3 |
| Datei auf `x * 2` korrigiert | `/run?x=7` | `14`, Version 4, kein Neustart |
| Ungültiges `x` | `/run?x=abc`, `/run?x=2147483648`, `/run?` | jeweils HTTP 400 |

Das Serverlog dieser Sitzung zeigt eine Vorbereitung pro Dateiinhalt: Version 1 in 6 ms,
Version 2 in 3 ms, Version 3 (abgelehnt) in 8 ms, Version 4 in 3 ms.

### Der erste Einsatz im Browser und was er verändert hat

Die erste Person, die Rusterpret im Browser benutzte, änderte das Beispiel auf `x * 4` und bekam `32` für
`x=8`. Aus dieser Sitzung folgten zwei Dinge.

**Die Adresse wurde zu `/`, und der Wert wanderte in die Datei.** `/run?x=...` einzutippen ist nicht der
Rhythmus, den Rusterpret sucht. Das Beispiel lautet jetzt `pub fn run() -> i32` mit `let x = 8;` darin,
und die Adresse ist das bloße `http://127.0.0.1:8787/`. Gezeigt mit echten Aufrufen:

| Schritt | Anfrage | Antwort |
| --- | --- | --- |
| Beispiel wie mitgeliefert (`let x = 8;`, `x * 4`) | `/` | `32` |
| `let x = 8;` in `let x = 9;` geändert | `/` | `36` |
| Einstiegspunkt auf `run(x: i32)` geändert | `/?x=7`, `/?x=-1` | `28`, `0` |
| | `/` | HTTP 400, `Parameter x is missing: run takes x: i32` |
| | `/?x=2000000000` | HTTP 500, `i32 overflow: 2000000000 * 4 does not fit in i32` |
| | `/run?x=7` | `28` |

**Ungenutzte Browserverbindungen wurden als kaputte Anfragen behandelt.** Siehe „Fehler“ weiter unten.

Das Beispiel wurde danach auf `x * 2` zurückgesetzt. Das mitgelieferte `examples/calculator.rs` antwortet
also mit `16`, und mit `let x = 9;` mit `18`.

### Entscheidungen vor der Veröffentlichung

**Die Installation muss so einfach sein wie bei den Skriptsprachen.** Rusterpret braucht eine exakte
Nightly-Toolchain mit zwei zusätzlichen Komponenten, und niemand soll das wissen müssen. `install.sh`
erledigt es in einer Zeile: Es installiert diese Toolchain neben dem Rust, das schon da ist, und baut
den Befehl. Das README beginnt mit der Installation und einer ersten Seite, nicht mit den Interna. Übrig
bleibt eine ehrliche Voraussetzung, Rusts eigener Installer `rustup`, und etwa 1 GB für die Toolchain.
Eine Version, die gar kein Rust auf der Maschine braucht, müsste die Compiler-Bibliotheken selbst
mitliefern. Das gehört nicht zu 0.0.1.

**Der Installer nennt seine Version und seine Toolchain.** `install.sh` installiert `rusterpret@0.0.1` mit
`nightly-2026-11-14`, nicht „die neueste“. Eine neuere Version des Crates kann eine neuere Toolchain
brauchen, und beide dürfen nie auseinanderlaufen. Ein Test vergleicht beide Werte mit `Cargo.toml` und
`rust-toolchain.toml`.

**Sechs Sprachen, von einem Test synchron gehalten.** Die öffentlichen Dokumente werden auf Englisch
geschrieben und unter `docs/<language>/` auf Deutsch, Spanisch, Französisch, Türkisch und Arabisch
gepflegt. Übersetzungen veralten unbemerkt, deshalb vergleicht ein Test jede Übersetzung mit dem
englischen Original: dieselben Codeblöcke Byte für Byte, dieselben Überschriften nach Ebene und Anzahl,
dieselbe Anzahl an Tabellenzeilen. Eine Änderung in einer Sprache lässt den Test scheitern, bis die
anderen nachziehen. Die Meldungen des Programms selbst bleiben in 0.0.1 englisch, ebenso die Diagnosen
des Compilers.

**Ein englisches Dokument für alle, die testen oder mitarbeiten wollen.** Aus den Arbeitsnotizen des
ersten Tages (Projektnotizen, Testplan, Aufgabenliste, Lehren) wurde `CONTRIBUTING.md`. Die Fehler und
ihre Regeln bleiben in diesem Changelog. Nichts liegt nur auf der Maschine des Autors: Repository und
Arbeitsordner sind dasselbe.

**Doppellizenz `MIT OR Apache-2.0`.** Das ist die Lizenz von Rust selbst und des größten Teils seines
Ökosystems. Die Nutzer wählen: MIT ist kurz und mit fast allem kompatibel, Apache-2.0 ergänzt eine
ausdrückliche Patentlizenz.

**Englische Namen im Beispiel.** Der Beispielordner, seine Datei und seine Funktion hießen am ersten Tag `beispiele/rechner.rs` und `doppelt` und wurden vor der Veröffentlichung in `examples/calculator.rs` und `double` umbenannt. Die Befehle und Ausgaben in diesem Changelog zeigen die neuen Namen. Cargo würde Dateien in `examples/` als eigene Programme behandeln, deshalb ist `autoexamples = false` gesetzt.

### Architekturentscheidungen

**Das Compiler-Frontend wird gelinkt, nicht aufgerufen.** Rusterpret ist ein `rustc_private`-Programm. Es
ruft `rustc_driver::compiler_entrypoint` mit eigenen `Callbacks` auf, lässt den Compiler laufen, bis die
Analyse abgeschlossen ist, und hält ihn dann an (`Compilation::Stop`). Keine Codeerzeugung, kein Linker,
keine Ausgabedateien. Deshalb kostet eine Vorbereitung 2 bis 4 ms statt der Sekunden, die ein Build
braucht.

**MIR nach der Borrow-Prüfung, ohne Optimierungen.** Rusterpret liest `optimized_mir` mit
`-Zmir-opt-level=0`. Diese MIR hat Typprüfung und Borrow-Prüfung durchlaufen und ist noch ein direktes
Abbild des Quelltexts. Der Interpreter führt deshalb jede Operation selbst aus, und der Compiler faltet
nichts weg. `-Coverflow-checks=on` ist fest eingestellt, damit die Arithmetik die Semantik eines
Debug-Builds hat, egal wie Rusterpret selbst gebaut wurde.

**Eine eigene kleine Darstellung.** Die MIR wird einmal in `Program`, `Function`, `Block`, `Assign`,
`Rvalue`, `Terminator` und `Operand` übersetzt. Diese Darstellung hat keine Lifetimes und keine Referenz
in den Compiler, überlebt also die Compiler-Sitzung und wird von den Anfragen gemeinsam genutzt. Sie
kennt genau das, was 0.0.1 unterstützt: `Use`, geprüfte Arithmetik, Vergleich, Tupel, Borrows lokaler
Variablen, `Goto`, `Switch`, `Call`, `Assert`, `Return`, `Unreachable`. Ein Aufruf geht entweder an eine
Funktion derselben Datei oder an eine aus einer festen Menge von Bibliotheksfunktionen für Text und
Formatierung. Wörtliche Texte und `format!`-Vorlagen liegen in Tabellen des Programms, zur Laufzeit
erzeugter Text lebt in der Maschine der Anfrage.

**Geprüfte Arithmetik folgt der MIR genau.** Der Compiler macht aus `x * 2` eine Multiplikation, die ein
Paar aus Ergebnis und Überlauf-Flag liefert, gefolgt von einer Assertion auf das Flag. Rusterpret behält
diese Form bei: `Value::Checked(i32, bool)`, Operanden, die das Ergebnis oder das Flag lesen, und ein
`Assert`-Terminator, der die Operation und beide Operanden für die Fehlermeldung mitführt. Der
Laufzeitfehler entsteht deshalb an derselben Stelle, an der natives Rust mit einer Panic abbrechen
würde.

**Der Interpreter hat einen expliziten Call-Stack.** Ein `Frame` pro Aufruf mit Funktion, aktuellem
Block, Basis seiner lokalen Variablen und der Stelle, an der der Aufrufer das Ergebnis haben will. Alle
lokalen Variablen aller Frames liegen in einem einzigen Vektor. Ein Aufruf verlängert ihn, eine Rückkehr
kürzt ihn. Ein Aufruf alloziert also nur, wenn der Vektor wachsen muss. Der Interpreter nutzt nie
Rekursion auf dem Host-Stack, tiefe Rekursion im Nutzercode kann den Stack des Servers also nicht zum
Überlauf bringen.

**Limits werden pro Basisblock gezählt.** Ein Schritt ist eine Zuweisung oder ein Terminator. Der Zähler
wird einmal pro Block um die Zahl seiner Zuweisungen plus eins erhöht und einmal verglichen. Das
Tiefenlimit wird geprüft, wenn ein Frame auf den Stack gelegt wird.

**Die Änderungserkennung vergleicht Inhalte, nicht Zeitstempel.** Jede Anfrage liest die Datei und
vergleicht den Text mit dem vorbereiteten Text. Zeitstempel können bei verschiedenen Inhalten gleich und
bei gleichen Inhalten verschieden sein. Die Datei ist klein, und sie zu lesen ist weit billiger als eine
Anfrage.

**Der Compiler bekommt genau den Text, der verglichen wurde.** Ein eigener `FileLoader` übergibt dem
Compiler den Snapshot, der für den Vergleich gelesen wurde. Sonst könnte sich die Datei zwischen
Vergleichen und Kompilieren ändern, und der Cache enthielte Instruktionen, die nicht zum gemerkten Text
passen.

**Genau eine Quelldatei pro Seite wird erzwungen, nicht angenommen.** Derselbe Loader lehnt jede andere
Datei ab. `mod other;` und `include!` scheitern deshalb mit der Meldung
`rusterpret 0.0.1 reads exactly one source file`. Ohne das könnte sich eine zweite Datei ändern, ohne dass
der Server es bemerkt.

**Ein Cache-Platz pro Seitendatei, und auch Fehlschläge werden gecacht.** `Workshop` hält den neuesten
vorbereiteten Inhalt jeder Seitendatei hinter einem Mutex. Eine Datei, die nicht kompiliert oder nicht
unterstützt wird, wird wie ein Programm abgelegt, damit eine fehlerhafte Datei nicht bei jedem Neuladen
erneut analysiert wird. Der Mutex wird während der Vorbereitung gehalten, parallele Anfragen nach neuem
Inhalt bereiten ihn also nur einmal vor. Interpretiert wird außerhalb der Sperre.

**Nicht unterstütztes Rust wird bei der Übersetzung gefunden.** Jede MIR-Anweisung, jeder Wert, Operand,
Terminator und Typ einer lokalen Variable, den Rusterpret nicht kennt, erzeugt einen Befund mit
Quelltextposition. Jeder Befund hat ein Gewicht. Eine Division erzeugt Hilfsprüfungen an derselben
Position, die sonst als eigene, verwirrende Befunde erscheinen würden. Der schwerere Befund („Division“)
verdeckt die leichteren an derselben Position. Alles, was aus einem Makro oder einem Desugaring stammt,
wird einmal als dieses Makro oder Konstrukt gemeldet, an der Stelle, an der der Nutzer es geschrieben
hat.

**Auch die Arten von Items werden geprüft.** Structs, Enums, Traits, Impls, Module, Statics, Makros und
Closures werden gemeldet, auch wenn `run` sie nie benutzt. So sind die Grenzen der Version sofort
sichtbar.

**Der Einstiegspunkt entscheidet, ob die Adresse einen Wert trägt.** `run()` braucht nichts,
`run(x: i32)` braucht `?x=`. Ein vorhandenes `x` muss immer ein gültiges `i32` sein. Das wird geprüft,
bevor die Datei angesehen wird, ein fehlerhaftes `x` ergibt also auch dann 400, wenn die Datei kaputt
ist. Ob ein fehlendes `x` ein Fehler ist, steht erst fest, nachdem die Datei vorbereitet wurde. Ein `x`
für ein `run()` ohne Parameter wird ignoriert.

**HTTP ist von Hand auf `std::net` geschrieben.** Rusterpret behandelt HTTP selbst, wie es das Ziel
verlangt, und hat keine Abhängigkeit von crates.io. Ein Thread pro Verbindung, Lese- und Schreib-Timeouts
von 5 Sekunden, ein Anfragekopf von höchstens 8 KiB, `Connection: close`. Nach der Antwort schließt der
Server seine Senderichtung und liest aus, was der Client noch sendet, damit eine frühe Fehlerantwort
(zum Beispiel 431) nicht durch einen Connection-Reset verloren geht.

**Statuscodes trennen Ursachen.** 301 für eine Ordneradresse ohne Schrägstrich, 400 für ein fehlerhaftes
`x`, 404 für eine Adresse ohne Seite oder Datei, 500 für eine Datei, die nicht kompiliert, und für
Laufzeitfehler, 501 für gültiges Rust, das diese Version nicht ausführen kann.

**Eine Datei pro Sache.** Das ganze Programm ist `src/main.rs`, die ganze Testsuite ist
`tests/acceptance.rs`. Die Struktur kommt aus Typen: `Machine`, `Lowering`, `Frontend`, `Workshop`,
`Site`, `MediaType`, `Request`, `Response`, `Server`, `Cli`. Der Code hat keine Kommentare. Die Namen
tragen die Bedeutung.

**Der Benchmark liegt bei den Tests.** Er braucht dasselbe Server-Testgerüst. Ein eigenes
Benchmark-Target hätte es dupliziert. Er ist ein ignorierter Test und läuft nur auf Anforderung.

### Toolchain

- In `rust-toolchain.toml` festgelegt auf `nightly-2026-11-14` (rustc 1.102.0-nightly, Commit
  `5f4effd57`, 2026-11-13), Profil `minimal`, Komponenten `rustc-dev`, `llvm-tools`, `rustfmt`, `clippy`.
- `rustc-dev` liefert die Compiler-Crates. Dass `llvm-tools` nötig ist, wurde getestet: Ohne die
  Komponente scheitert der Build beim Linken mit `ld: library 'LLVM' not found`.
- `build.rs` fragt den Compiler nach seinem Sysroot und trägt dessen `lib`-Verzeichnis als rpath ein. So
  findet das Programm `librustc_driver` ohne Umgebungsvariablen, auch wenn es ohne cargo gestartet wird
  und wenn es installiert ist.
- Die Compiler-Schnittstellen wurden aus den Compiler-Quellen genau des festgelegten Commits gelesen,
  nicht aus dem Gedächtnis. Das war wichtig: An diesem Commit heißt der Einstiegspunkt des Drivers
  `compiler_entrypoint` (nicht `run_compiler`), `Rvalue::Use` hat ein zweites Feld,
  `TerminatorKind::Goto` trägt Schleifenhinweise, der Diagnose-Emitter ist `AnnotateSnippetEmitter` und
  schreibt in einen `AutoStream`, und `DefKind` hat kein `InlineConst`.
- Den Compiler viele Male in einem Prozess aufzurufen funktioniert. 2,000 Vorbereitungen hintereinander
  zeigten kein nennenswertes Speicherwachstum (siehe `BENCHMARKS.md`).

### Sicherheit

- Der Server bindet nur an `127.0.0.1`.
- Alle Antworten tragen `X-Content-Type-Options: nosniff`, `Cache-Control: no-store` und
  `Referrer-Policy: no-referrer`, gesetzt an einer einzigen Stelle. Zahlen, Compiler-Diagnosen,
  Fehlermeldungen und wiedergegebene Eingaben sind `text/plain` mit
  `Content-Security-Policy: default-src 'none'; frame-ancestors 'none'`, ein Browser kann sie also nicht
  als Markup interpretieren. Nur Text, den eine Seite zurückgibt, und `.html`-Dateien sind HTML, mit
  `default-src 'self'; frame-ancestors 'none'`.
- Anfrageköpfe sind in Größe und Zeit begrenzt. Aus Anfragezeilen werden Steuerzeichen entfernt, bevor
  sie ins Log geschrieben werden.
- Nutzercode kann den Server nicht blockieren: Schrittlimit, Tiefenlimit, keine Rekursion auf dem Host.
- Nutzercode kann den Server nicht dazu bringen, andere Dateien zu lesen: Loader für genau eine Datei
  pro Seite.
- Der Server liefert nur Dateien aus, die im ausgelieferten Ordner liegen, nie `.rs`-Quellen, nie Namen,
  die mit einem Punkt beginnen, und nie das Ziel eines Links aus dem Ordner hinaus (siehe „Seiten und
  Websites“).
- Ein Absturz im Compiler wird abgefangen und als Fehler beantwortet, der Server läuft also weiter.
  Dieser Pfad ist implementiert, aber nicht durch einen Test abgedeckt, weil es keinen verlässlichen Weg
  gibt, den Compiler absichtlich abstürzen zu lassen.
- Rusterpret enthält keinen `unsafe`-Code.

### Überprüfung

- 23 Tests in `tests/acceptance.rs`. Davon laufen 22 gegen den echten Server über echtes HTTP, einer
  hält die sechs Sprachen und den Installer synchron.
- Ergebnisse werden mit nativ ausgeführtem Rust verglichen. Das Beispiel und sechs Testprogramme werden
  in das Testprogramm kompiliert (`#[path]`-Module) und von Rusterpret aus demselben Text interpretiert.
  Beide müssen für -150 bis 150, für Randwerte um `i32::MIN`, `i32::MAX` und die Überlaufgrenze sowie
  für Zufallseingaben mit Seed übereinstimmen. Wo natives Rust bei einem Überlauf mit einer Panic
  abbricht, muss Rusterpret mit einem Überlauffehler antworten.
- Seiten, die Text zurückgeben, werden Zeichen für Zeichen mit nativem Rust verglichen:
  `tests/programs/page.rs` für -20 bis 20, Randwerte und Zufallseingaben mit Seed, eine mit `format!`
  gebaute Tabelle mit 20,000 Zeilen, eine Seite, die `&'static str` zurückgibt, und das Speicherlimit.
- Ordner: Adressen von Seiten, HTML-Dateien und anderen Dateien mit ihren Content-Types und Policies,
  Weiterleitungen, eine Datei von 24 MiB, 18 Adressen, die mit 404 antworten müssen (Quellen in jeder
  Schreibweise, versteckte Dateien, Links aus dem Ordner hinaus, auf mehrere Arten kodiertes `..`, NUL,
  Backslash), getrennt gecachte Seiten, eine entfernte und wiederhergestellte Seite, eine bearbeitete
  HTML-Datei und eine kaputte Seite, deren Diagnose den Ort des Ordners auf der Festplatte nicht verrät.
- Weitere Tests: die Wurzeladresse mit und ohne Parameter, Änderung im laufenden Betrieb und
  Wiederverwendung, Typfehler und Erholung, Borrow-Fehler, 18 ungültige Formen von `x`, 22 Arten von
  nicht unterstütztem Rust mit ihren genauen Meldungen, zweite Quelldateien, beide Limits,
  HTTP-Randfälle, ein langsamer Client, ein stummer Client, zufällige und fehlerhafte Anfragen,
  parallele Anfragen vor und nach einer Änderung, eine nicht lesbare Datei, die Kommandozeile.
- Jeder Test prüft zuerst, dass das zu testende Programm nicht älter ist als `src/main.rs`.
- `cargo fmt --check` und `cargo clippy --all-targets -- -D warnings` laufen sauber durch.
- `testctl.py` hält fest, welche Prüfungen auf welchem Stand der Eingaben gelaufen sind. Siehe
  `CONTRIBUTING.md`.

### Veröffentlichung

Veröffentlicht am 2026-11-28 nach Freigabe durch den Inhaber: das Repository https://github.com/LEVOGNE/rusterpret mit dem Tag `v0.0.1` und das Crate `rusterpret` 0.0.1 auf crates.io.

Danach wurde die Installation so ausgeführt, wie ein neuer Nutzer sie ausführt, außerhalb des Checkouts:

- Der Einzeiler aus der README, von GitHub geladen, installierte `rusterpret` 0.0.1 von crates.io in ein leeres Verzeichnis (`--root`). Die Toolchain war schon auf dem Rechner. Der ganze Lauf dauerte 7 Sekunden, der Build 5.4 Sekunden. Der installierte Befehl lieferte für ein neues `hello.rs` `42` und nach der Änderung von `6 * 7` zu `6 * 8` `48`. Er lieferte auch `examples/site/`: die Startseite mit `21 doubled is 42.` und `42` für `/double?x=21`.
- Auf einem Rechner ohne Rust, nachgestellt mit einem leeren Home-Verzeichnis und einer minimalen Umgebung: Dieselbe Zeile installierte rustup 1.29.3, dann die Toolchain (1.0 GB), die rustup zur Standard-Toolchain machte, dann `rusterpret` 0.0.1. 113 Sekunden insgesamt, das meiste davon der Download, 6.1 Sekunden für den Build. Eine neue zsh in diesem Home-Verzeichnis fand `rusterpret`, und `hello.rs` antwortete `42`, danach `48`.
- Ein frischer Klon des Repositorys, dessen Verlauf mit dieser Version beginnt, bestand `cargo test` mit 23 Tests.

Auf dem Rechner wurde nichts ersetzt.

### Fehler und was sie gelehrt haben

- **Tests liefen gegen ein veraltetes Programm, und cargo sagte nichts.** `cargo package` prüft das
  Crate, indem es eine Kopie unter `target/package/` baut. Mit dem cargo der festgelegten Nightly teilt
  sich dieser Build seinen Platz im Target-Verzeichnis mit dem normalen Build des Programms. Danach
  beobachtete cargo die unberührte Kopie statt `src/main.rs` und meldete das Programm nach jeder
  Änderung als `Fresh`. Der nächste Testlauf startete das alte Programm, und fast jeder Test scheiterte
  mit Antworten der alten Version. Wäre die Änderung kleiner gewesen, hätten Tests gegen Code bestehen
  können, den es nicht mehr gab. Der Fehler wurde gezielt reproduziert: `cargo package`,
  `touch src/main.rs`, `cargo build -v` gibt `Fresh` aus. Mit
  `cargo package --target-dir target/verify` gibt es `Dirty` aus und baut neu. Regeln: Die Paketprüfung
  bekommt immer ein eigenes Target-Verzeichnis, auch bei `cargo publish`. Und jeder Test weigert sich,
  ein Programm zu starten, das älter ist als sein Quelltext.
- **Ungenutzte Browserverbindungen wurden als kaputte Anfragen behandelt.** Browser öffnen vorab eine
  zweite Verbindung und benutzen sie oft nie. Nach 5 Sekunden beantwortete Rusterpret sie mit 408 und
  schrieb `unreadable request -> 408 Request Timeout` ins Log, einmal pro Seitenaufruf. Kein Test hatte
  eine Verbindung abgedeckt, die nichts sendet, weil `curl` das nie tut. Der Fehler wurde im Log der
  ersten Browsersitzung gefunden, durch einen Test reproduziert und behoben: Eine Verbindung, die nie
  ein Byte sendet, wird kommentarlos geschlossen. Eine Anfrage, die begonnen und nicht beendet wurde,
  bekommt weiterhin 408. Regel: Teste, was Browser tun, nicht nur, was `curl` tut.
- **Die Korrektur für stumme Verbindungen brach eine Erwartung des Zufallstests, und der vertiefte Lauf
  fand es.** Mit einem frischen Seed erzeugte der Zufallstest in Runde 261 eine völlig leere Anfrage.
  Seit der Korrektur oben wird eine solche Verbindung ohne Antwort geschlossen, der Test erwartete aber
  noch eine. Mit dem festen Seed des normalen Testlaufs kommt diese Anfrage nie vor, nur der vertiefte
  Lauf mit frischen Seeds konnte sie also finden. Die Erwartung wurde korrigiert und der Lauf mit
  demselben Seed wiederholt.
- **Eine Ursache wurde nach einer einzigen Messung aufgeschrieben.** Ein Benchmark-Lauf zeigte die halbe
  Zeit für eine Anfrage auf eine wiederverwendete Version, direkt nachdem der Testclient korrigiert
  worden war, und der Unterschied wurde dem Client zugeschrieben. Fünf weitere Läufe widerlegten das.
  Regel: Eine Ursache wird erst aufgeschrieben, nachdem sie reproduziert wurde, und eine
  Benchmark-Aussage braucht mehrere Läufe. Siehe den letzten Abschnitt von `BENCHMARKS.md`.
- **Der Testclient schloss die Verbindung zuerst.** Er schloss seine Senderichtung direkt nach der
  Anfrage. Jede Verbindung ließ dann einen Client-Port 30 Sekunden lang in `TIME_WAIT` zurück. Der erste
  vertiefte Lauf von `testctl.py` (80,000 Anfragen) verbrauchte alle 16,384 ephemeren Ports und
  scheiterte mit `Can't assign requested address`. Der Server war nicht schuld. Regel: Ein Testclient
  verhält sich wie ein Browser und lässt den Server zuerst schließen. Seine Senderichtung schließt er
  nur bei Anfragen, die absichtlich unvollständig sind.
- **Der Test mit Zufallsanfragen hätte an einer korrekten Antwort scheitern können.** Er akzeptierte nur
  die Antworten 200, 400, 404, 405 und 431. Eine zufällige Query kann eine gültige große Zahl sein, und
  dann ist ein Überlauffehler (500) die richtige Antwort. In den bisherigen Läufen kam das nicht vor,
  und der Test akzeptiert es jetzt.
- **Von Hand berechnete Erwartungswerte waren falsch.** Die ersten Ankerwerte für das Scope-Testprogramm
  wurden im Kopf gerechnet, und drei von vier waren falsch, während Rusterpret richtig lag. Regel:
  Erwartungswerte in Tests kommen aus nativem Rust, und auch feste Ankerwerte werden gegen natives Rust
  geprüft.
- **`curl --retry` wiederholt bei HTTP 500.** Ein Laufzeitfehler erschien sechsmal in einer Mitschrift.
  Das sah nach einem Fehler im Server aus und war der Client, der es erneut versuchte. Regel: kein
  `--retry`, wenn die erwartete Antwort ein Fehler ist.
- **Ein Befund zeigte auf Zeile 1, Spalte 1.** Die String-Konstante in `assert!` hat keine brauchbare
  eigene Position. Regel: Befunde verwenden die Position der umgebenden Anweisung, nie die in einer
  Konstante gespeicherte Position.
- **Tests liefen gegen Testprogramme, die in einem anderen Ordner gebaut waren.** Nach dem Verschieben
  des Projektordners hat `cargo test` Testprogramme wiederverwendet, die im alten Ordner gebaut waren.
  Sie tragen `CARGO_MANIFEST_DIR` und `CARGO_TARGET_TMPDIR` des alten Pfads, fanden `README.md` nicht und
  legten den alten Ordner für ihre temporären Dateien neu an. Regel: Nach dem Verschieben eines Checkouts
  vor den Tests `cargo clean` ausführen.
- **Compiler-Schnittstellen verschieben sich zwischen Nightlies.** Mehrere Namen wichen von dem ab, was
  frühere Versionen des Compilers hatten. Regel: die Quellen des festgelegten Commits lesen, bevor
  dagegen programmiert wird, und das genaue Datum festlegen.
- **Ein fertiges Feature fehlte in allen Dokumenten.** Seiten und Websites waren im Arbeitsstand fertig und getestet, aber weder die README noch der Changelog erwähnten sie, und die README sagte noch, Strings würden nicht unterstützt. Bemerkt wurde das erst bei der Vorbereitung der Veröffentlichung. Regel: Ein Feature ist fertig, wenn Changelog und README es beschreiben, in allen sechs Sprachen, nicht wenn seine Tests grün sind.
- **Die Dokumente nannten Zahlen eines älteren Interpreters.** README und bekannte Grenzen nannten noch 25 bis 28 ms bis zur Schrittgrenze und 65- bis 75-mal langsamer als nativ, gemessen, bevor Text und Tupel die Werte größer machten. Die neuen Läufe zeigten 28 ms und 75- bis 76-mal. Regel: Ändert sich der Interpreter, läuft der Benchmark vor einer Veröffentlichung erneut, und jede Zahl in den Dokumenten wird damit abgeglichen.

### Bekannte Grenzen

- Ein Einstiegspunkt pro Seite mit höchstens einem Parameter, `x: i32`. Eine Seite antwortet nur mit
  dem Wert, den `run` zurückgibt: keine eigenen Statuscodes, Header oder Cookies und keine Formulare,
  weil nur `GET` angenommen wird.
- Kein Watcher im Hintergrund. Eine Datei wird geprüft, wenn eine Anfrage eintrifft.
- Nur der neueste Inhalt jeder Seite wird gecacht.
- Ein Thread pro Verbindung, kein Keep-Alive, kein TLS. Ein Entwicklungsserver für eine einzelne Maschine.
- Nur unter macOS 27 auf Apple Silicon getestet.
- Die Installation braucht die exakte Nightly-Toolchain mit `rustc-dev` und `llvm-tools`, etwa 1.0 GB.
- Der Interpreter ist nicht optimiert. `fib(27)` ist 75- bis 76-mal langsamer als optimiertes natives
  Rust.
- Alle Messungen entstanden auf einer Maschine, die in Benutzung war. Ein Lauf auf einer ruhigen
  Maschine steht noch aus.
