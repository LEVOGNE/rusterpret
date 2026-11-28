<p align="center">
  <img src="../logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

[English](../../README.md) · **Deutsch** · [Español](../es/README.md) · [Français](../fr/README.md) · [Türkçe](../tr/README.md) · [العربية](../ar/README.md)

**Speichern. Neu laden. Sehen.** Ganz normales Rust, das im Browser antwortet, sobald die Datei
gespeichert ist.

Rusterpret ist ein Rust-Interpreter mit eigenem HTTP-Server. Du schreibst eine gewöhnliche `.rs`-Datei,
speicherst sie und rufst eine Adresse auf. Rusterpret lässt die Datei vom echten Frontend des
Rust-Compilers parsen und durch Typprüfung und Borrow-Prüfung laufen, führt das Ergebnis dann selbst aus
und schickt die Antwort zurück. Ändere die Datei, lade neu, und der neue Code antwortet. Der
Serverprozess startet nie neu, und dazwischen wird nichts gebaut. Ein Ordner mit solchen Dateien ist
eine Website: in Rust geschriebene Seiten, die mit HTML antworten, neben gewöhnlichen Dateien.

## Installation

Ein Befehl:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

Das ist alles. Das Skript richtet alles ein, was Rusterpret braucht:

- Ist Rust noch nicht installiert, installiert es Rust zuerst mit dem offiziellen Installer von
  [rustup.rs](https://rustup.rs). Dieser Installer trägt `~/.cargo/bin` in den PATH neuer Terminals
  ein.
- Es holt genau die Rust-Toolchain, auf der Rusterpret aufbaut (1.0 bis 1.4 GB Speicherplatz, einmalig). Ein
  schon vorhandenes Rust bleibt, wie es ist. Auf einem Rechner ohne Rust wird diese Toolchain außerdem
  zum Standard, `rustup default stable` ändert das jederzeit.
- Es baut den Befehl `rusterpret`, was ein paar Sekunden dauert.

Auf dem Mac prüft das Skript zuerst, ob die Command Line Tools von Xcode da sind, die jedes
Rust-Programm zum Linken braucht. Fehlen sie, hört es auf, bevor es etwas herunterlädt, und nennt den
Befehl, der sie installiert. Unter Linux prüft es auf dieselbe Weise, ob ein C-Compiler (`cc`) da ist,
weil Rust ihn als Linker verwendet. Musste das Skript Rust installieren, öffne danach ein neues
Terminal, damit der Befehl `rusterpret` gefunden wird.

Wenn du es lieber selbst eintippst, sind das die beiden Befehle, die das Skript ausführt, sobald Rust
da ist:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.0.2
```

Rusterpret 0.0.2 ist unter Linux auf x86_64 getestet. 0.0.1 wurde unter macOS auf Apple Silicon
getestet, und 0.0.2 ist noch nicht auf einem Mac gelaufen. Windows wird noch nicht unterstützt.

## Deine erste Seite

Lege eine Datei `hello.rs` an:

```rust
pub fn run() -> i32 {
    6 * 7
}
```

Starte Rusterpret damit:

```console
$ rusterpret serve hello.rs
rusterpret 0.0.2 serving hello.rs
http://127.0.0.1:8787/
```

Öffne http://127.0.0.1:8787/ im Browser. Er zeigt `42`.

Ändere jetzt `6 * 7` in `6 * 8`, speichere die Datei und lade die Seite neu. Sie zeigt `48`. Du hast
nichts neu gestartet und nichts gebaut.

## Ein etwas größeres Beispiel

Im Repository liegt `examples/calculator.rs`:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

pub fn run() -> i32 {
    let x = 8;
    if x < 0 { 0 } else { double(x) }
}
```

```console
$ rusterpret serve ./examples/calculator.rs
$ curl http://127.0.0.1:8787/
16
```

Ändere `let x = 8;` in `let x = 9;`, speichere, und die nächste Anfrage liefert `18`.

### Ein Wert aus der Adresse

Hat `run` einen Parameter, kommt der Wert aus der Adresse:

```rust
pub fn run(x: i32) -> i32 {
    if x < 0 { 0 } else { double(x) }
}
```

```console
$ curl 'http://127.0.0.1:8787/?x=7'
14
$ curl 'http://127.0.0.1:8787/?x=-1'
0
$ curl http://127.0.0.1:8787/
Parameter x is missing: `run` takes `x: i32`. Example: /?x=7
```

`/run` ist ein zweiter Name für `/`, also funktioniert auch `/run?x=7`.

## Eine Website aus einem Ordner

Gib Rusterpret statt einer Datei einen Ordner, und jede `.rs`-Datei darin wird zu einer Seite. Eine
Seite, deren `run` Text zurückgibt, antwortet mit HTML. Alle anderen Dateien werden so ausgeliefert, wie
sie sind.

Im Repository liegt `examples/site/`:

| Datei | Adresse | Was es ist |
| --- | --- | --- |
| `index.rs` | `/` | die Startseite, in Rust geschrieben |
| `double.rs` | `/double?x=21` | eine Seite, die eine Zahl zurückgibt |
| `about.html` | `/about` | eine statische HTML-Seite |
| `favicon.svg`, `manifest.webmanifest` | `/favicon.svg`, `/manifest.webmanifest` | so ausgeliefert, wie sie sind |

Die Startseite baut ihr HTML mit `format!`. `page` ist eine Funktion derselben Datei, die den Body in
ein vollständiges HTML-Dokument einbettet:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

pub fn run() -> String {
    let x = 21;
    let body = format!(
        "  <h1>Hello from Rust</h1>
  <p>{x} doubled is {}.</p>
  <p><a href=\"/about\">About</a> · <a href=\"/double?x={x}\">The number alone</a></p>",
        double(x)
    );
    page("Rusterpret", &body)
}
```

```console
$ rusterpret serve ./examples/site
$ curl 'http://127.0.0.1:8787/double?x=21'
42
```

Öffne http://127.0.0.1:8787/ im Browser. Er zeigt „21 doubled is 42.“ Ändere `let x = 21;`, speichere
und lade neu.

### Wie eine Adresse ihre Datei findet

| Adresse | Beantwortet von |
| --- | --- |
| `/` | `index.rs`, sonst `index.html` |
| `/about` | `about.rs`, sonst `about.html` |
| `/blog/` | `blog/index.rs`, sonst `blog/index.html` |
| `/blog`, wenn `blog` ein Ordner ist | Weiterleitung (301) auf `/blog/` |
| `/favicon.svg` | die Datei `favicon.svg`, so wie sie ist |

- Gibt es `about.rs` und `about.html` zugleich, antwortet das Programm. Die Antwort nennt die verdeckte
  Datei in `X-Rusterpret-Hidden`, und das Serverlog sagt, welche Datei Vorrang hat.
- Jede Seite wird für sich vorbereitet und zwischengespeichert. `?x=` funktioniert auf jeder Seite,
  deren `run` `x` erwartet.
- `.rs`-Dateien werden nie als Dateien ausgeliefert, auch nicht als `/index.rs`. Dateien und Ordner,
  deren Name mit einem Punkt beginnt, werden nicht ausgeliefert, und ebenso nichts, worauf ein
  symbolischer Link außerhalb des Ordners zeigt.
- Der Content-Type folgt der Endung: HTML, CSS, JavaScript, JSON, Web-Manifest, SVG, PNG, JPEG, GIF,
  WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, sonst `application/octet-stream`. Dateien
  werden gestreamt, nicht in den Speicher geladen.
- HTML wird mit `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` gesendet: Eine
  Seite darf Styles, Skripte und Bilder vom selben Server laden und sonst nichts. Alle anderen Antworten
  bekommen `default-src 'none'`.

## Die Idee

Manche Sprachen haben sich ihren Platz im Web durch Unmittelbarkeit verdient. Du legst eine Datei auf
einen Server, rufst sie auf, und sie läuft. Du änderst eine Zeile, lädst neu, und die Änderung ist da.
Andere haben ihn sich verdient, weil sie vom Besucher nichts verlangen als einen Browser. Rust hat sich
nie so angefühlt: Zwischen Speichern und Sehen lag immer ein Build.

Rusterpret ist der Versuch, Rust diesen Rhythmus zu geben und das Beste aus beiden Welten zu behalten. Du
schreibst weiter gewöhnliches Rust. Jede Anfrage führt Code aus, der den echten Parser, die echte
Typprüfung und den echten Borrow-Checker durchlaufen hat. Und der Weg von einer Idee zum sichtbaren
Ergebnis schrumpft auf einmal Speichern und einmal Neuladen. Ein Besucher braucht nichts als einen
Browser.

Das ist Version 0.0.2. 0.0.1 war der erste vollständige Weg von einer echten `.rs`-Datei zu einer
Antwort im Browser, für einen bewusst winzigen Teil der Sprache. 0.0.2 macht diesen Weg korrekt und
verlässlich und fügt der Sprache nichts hinzu. Sie ist ein Fundament, auf dem öffentlich weitergebaut
wird, aber noch kein Werkzeug, auf das du bauen kannst.

## Was 0.0.2 ausführen kann

Rusterpret 0.0.2 interpretiert **eine Quelldatei pro Seite**.

| Bereich | In 0.0.2 unterstützt |
| --- | --- |
| Typen | `i32`, `bool`, Text (`&str`, `String`), Tupel daraus, Referenzen auf lokale Variablen |
| Items | Funktionen (auch verschachtelt), `const`-Items |
| Ausdrücke | Literale, Konstanten, lokale Variablen (auch `mut` und Shadowing), `+`, `-`, `*`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&&`, `\|\|` |
| Text | `String::new`, `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` auf `i32`, `bool` und Text, `+ &str`, `==` und `!=` auf Text, `format!` mit `{}`, `{x}`, `{0}` und `{{ }}` |
| Kontrollfluss | `if` / `else`, vorzeitiges `return` |
| Aufrufe | direkte Aufrufe nicht generischer Funktionen derselben Datei, auch rekursiv |
| Einstiegspunkt | `pub fn run()` oder `pub fn run(x: i32)`, mit Rückgabe `i32`, `String` oder `&'static str` |
| Ergebnisse | ein `i32` als reiner Text, Text als HTML |

Folgendes funktioniert ebenfalls, weil es zu denselben Operationen kompiliert wird, und ist durch Tests
abgedeckt: `while`, `loop` mit `break`, `match` auf `i32` und `bool` (Literale, Bereiche, `_`),
Funktionen ohne Rückgabewert.

Alles andere wird **ausdrücklich gemeldet**, statt falsch ausgeführt zu werden. Die Antwort ist HTTP 501
mit Position und Konstrukt, zum Beispiel:

```console
$ curl http://127.0.0.1:8787/
rusterpret: hello.rs is valid Rust, but it goes beyond what this version can run.

Not supported yet:
  line 3, column 5: division (`/`)

Version 0.0.2 interprets one source file per page with functions, i32, bool, text (`&str` and `String`), tuples, references to local variables, constants, local variables, `+`, `-`, `*`, comparisons, if/else, loops, direct calls, return values and `format!` with `{}`. A page returns `i32` (sent as plain text) or text (sent as HTML).
```

Noch nicht unterstützt sind unter anderem: `/`, `%`, unäres `-` und `!`, Bit- und Shift-Operatoren,
`as`, alle anderen Typen (andere Ganzzahlen, Gleitkommazahlen, `char`, Arrays, Slices), Structs, Enums,
Traits, Impls, Module, Statics, Generics, Closures, `for`-Schleifen, Makros wie `println!` und
`assert!`, andere Formatierungen als `{}` (zum Beispiel `{:?}` oder `{:x}`) sowie Aufrufe in die
Standardbibliothek außer den Textfunktionen oben. Eine zweite Quelldatei pro Seite (`mod other;`,
`include!`) wird abgelehnt.

## So funktioniert es

1. Rusterpret liest die Datei der angefragten Seite und behält einen Snapshot ihres Inhalts.
2. Das Frontend des Rust-Compilers läuft in einem eigenen Analyseprozess, den Rusterpret startet und
   behält: Parsen, Typprüfung, Borrow-Prüfung. Rusterpret linkt den Compiler als Bibliothek
   (`rustc_driver`). Objektcode wird nicht erzeugt.
3. Der Analyseprozess fragt den Compiler nach der typisierten MIR jeder Funktion.
4. Die MIR wird in eine kleine, Rusterpret-eigene Darstellung übersetzt: Zuweisungen, geprüfte
   Arithmetik, Vergleiche, Tupel, Referenzen, Sprünge, Verzweigungen, Aufrufe, Textoperationen und
   Rücksprünge. Der Analyseprozess schickt sie an den Server zurück.
5. Der eigene Interpreter von Rusterpret führt diese Darstellung im Server aus: ein Stackframe pro
   Aufruf, Basisblöcke, lokale Variablen.
6. Das Ergebnis wird als HTTP-Antwort gesendet: eine Zahl als reiner Text, Text als HTML.

Für Nutzercode führt der Server nie `cargo run` aus, startet nie ein erzeugtes natives Programm und
verwendet nie Miri. Benannte Konstanten wertet das Compiler-Frontend aus, während die Datei vorbereitet
wird.

### Live-Reload

Bei jeder Anfrage liest Rusterpret die Datei der Seite und vergleicht ihren Inhalt mit dem Inhalt, den
es zuletzt für diese Datei vorbereitet hat. Nur neuer Inhalt wird erneut vorbereitet. Die vorbereiteten
Instruktionen werden für jede folgende Anfrage wiederverwendet. Eine fehlerhafte oder nicht unterstützte
Datei merkt sich Rusterpret auf dieselbe Weise, damit sie nicht bei jeder Anfrage neu analysiert wird.

Jede Seite wird für sich vorbereitet. Während eine Seite analysiert wird, antworten die vorbereiteten
Seiten weiter, und Anfragen nach demselben neuen Inhalt warten auf eine gemeinsame Vorbereitung.

Fünf Antwort-Header machen das sichtbar:

| Header | Bedeutung |
| --- | --- |
| `X-Rusterpret-Version` | Zähler der vorbereiteten Dateiinhalte seit dem Start des Servers |
| `X-Rusterpret-Prepared` | `fresh`, wenn diese Anfrage den Inhalt vorbereitet hat, `shared`, wenn sie auf die Vorbereitung einer anderen Anfrage gewartet hat, sonst `reused` |
| `X-Rusterpret-Error` | die Art des Fehlschlags: `diagnostic`, `unsupported`, `runtime` oder `compiler`. Fehlt bei Erfolg |
| `X-Rusterpret-Steps` | ausgeführte Interpreterschritte dieser Anfrage |
| `X-Rusterpret-Hidden` | die `.html`-Datei, die eine gleichnamige `.rs`-Datei verdeckt |

### Antworten

| Situation | Status | Body |
| --- | --- | --- |
| Zahl | 200 | die Zahl als reiner Text, zum Beispiel `16` |
| Text | 200 | der Text als HTML |
| Andere Datei eines Ordners | 200 | die Datei, mit dem Typ ihrer Endung |
| Ordner ohne abschließenden `/` | 301 | `Location` mit dem `/` |
| `x` mehrfach angegeben oder kein `i32`, oder es fehlt, obwohl `run` es erwartet | 400 | was an `x` falsch ist |
| Keine Seite und keine Datei für die Adresse, eine `.rs`-Quelle, eine versteckte Datei | 404 | welche Dateien gesucht wurden |
| Andere Methode als `GET` | 405 | `Allow: GET` |
| Anfragekopf begonnen, aber nach 5 Sekunden nicht vollständig | 408 | kurzer Hinweis |
| Anfragekopf größer als 8 KiB | 431 | kurzer Hinweis |
| Datei kompiliert nicht | 500 | die Diagnose des Compilers, unverändert |
| Laufzeitfehler (`i32`-Überlauf, Limit erreicht) | 500 | Funktion und Ursache |
| Datei nicht lesbar | 500 | der Grund |
| Gültiges Rust außerhalb des unterstützten Teils | 501 | Position und Konstrukt |
| Der Analyseprozess ist ausgefallen (Compiler-Panic, Abbruch, von außen beendet) | 503 | was passiert ist. Die nächste Anfrage startet einen neuen Analyseprozess |

Eine Verbindung, die nie etwas sendet, wird ohne Antwort geschlossen. Browser öffnen solche Verbindungen
vorab.

Nach einer Korrektur funktioniert dieselbe Adresse wieder, ohne Neustart. Ein Ausfall des
Analyseprozesses beendet nie den Server: Vorbereitete Seiten antworten weiter, und der fehlgeschlagene
Inhalt wird von der nächsten Anfrage erneut analysiert.

### Laufzeitfehler und Limits

Arithmetik wird genauso geprüft wie in einem Debug-Build von Rust. Ein Überlauf beendet die Anfrage,
nicht den Server:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: i32 overflow: 2000000000 * 2 does not fit in i32
```

Jede Anfrage darf höchstens 10,000,000 Schritte ausführen, höchstens 1,000 Aufrufe verschachteln und
höchstens 64 MiB an Text und Tupeln halten. Ein außer Kontrolle geratenes Programm wird mit einer klaren
Meldung gestoppt, und der Server bleibt erreichbar. Das Schrittlimit ist auf der Linux-Testmaschine von
0.0.2 nach 100 bis 110 ms erreicht und auf dem Mac von 0.0.1 nach etwa 28 ms.

## Kommandozeile

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>]
```

Ohne Ordner oder Datei wird der aktuelle Ordner ausgeliefert.

Der Server lauscht nur auf `127.0.0.1`. Der Standardport ist `8787`. Mit `--port 0` wählt das System
einen freien Port, und Rusterpret gibt ihn aus.

## Voraussetzungen im Detail

Rusterpret nutzt Interna des Compilers und braucht deshalb genau eine bestimmte Nightly-Toolchain mit zwei
zusätzlichen Komponenten. Der Installer kümmert sich darum. Die Einzelheiten:

| Voraussetzung | Wert |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, Commit `5f4effd57`) |
| Komponenten | `rustc-dev` (der Compiler als Bibliothek), `llvm-tools` (ohne diese Komponente scheitert das Linken mit `ld: library 'LLVM' not found`) |
| Speicherplatz | 1.0 GB für die Toolchain unter macOS, 1.4 GB unter Linux |
| Linker | der Linker des Systems: unter macOS aus den Command Line Tools von Xcode (`xcode-select --install`), unter Linux ein C-Compiler `cc` (unter Debian und Ubuntu aus `build-essential`) |
| Getestete Plattform | 0.0.2: Ubuntu 26.04 auf x86_64 (`x86_64-unknown-linux-gnu`). 0.0.1: macOS 27 auf Apple Silicon (`aarch64-apple-darwin`) |

Das gebaute Programm findet die Compiler-Bibliotheken dieser Toolchain über einen rpath, den `build.rs`
setzt. Die Toolchain muss deshalb installiert bleiben. Deine normale Rust-Toolchain wird nicht
verändert. Eine Stable-Toolchain kann Rusterpret nicht bauen und bricht mit
`error[E0463]: can't find crate for rustc_driver` ab.

## Aus dem Quellcode

```console
$ git clone https://github.com/LEVOGNE/rusterpret
$ cd rusterpret
$ rustup toolchain install
$ cargo run --release -- serve ./examples/calculator.rs
```

Im Checkout liest `rustup toolchain install` die Datei `rust-toolchain.toml` und installiert genau das,
was gebraucht wird. `cargo install --path .` installiert den Befehl `rusterpret` aus dem Checkout.

## Was tatsächlich ausgeführt wurde

Jeder Befehl in dieser Tabelle wurde auf der Linux-Testmaschine ausgeführt, bevor 0.0.2 veröffentlicht
wurde. Diese Maschine hält den Port 8787 für andere Arbeit frei, deshalb lief jedes `serve` dort mit
`--port` und einem anderen Port, und jedes `curl` fragte diesen Port ab:

| Befehl | Ergebnis |
| --- | --- |
| `rustup toolchain install` im Checkout | installiert `nightly-2026-11-14` mit den Komponenten aus `rust-toolchain.toml` |
| `cargo build --release` | 1.9 s bei leerem Target-Verzeichnis, Binärdatei von etwa 403 KB |
| `cargo run --release -- serve ./examples/calculator.rs` | Server läuft auf `127.0.0.1` und antwortet `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | dasselbe, ohne cargo |
| `cargo install --path . --root <directory>`, danach `rusterpret serve ./examples/calculator.rs` | der installierte Befehl läuft als Server auf `127.0.0.1` und antwortet `16` |
| `cargo package`, danach außerhalb des Checkouts `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | das Crate lässt sich so, wie es veröffentlicht wird, installieren und läuft als Server |
| dieselbe Installation mit der Stable-Toolchain | scheitert wie oben beschrieben |
| `rusterpret serve hello.rs`, danach `curl http://127.0.0.1:8787/` | `42`, und `48` nach der Änderung von `6 * 7` in `6 * 8` |
| `curl http://127.0.0.1:8787/` mit `examples/calculator.rs` | `16`, und `18` nach der Änderung von `let x = 8;` in `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'` und `?x=-1` mit `run(x: i32)` | `14` und `0` |
| `rusterpret serve ./examples/site`, danach `curl` auf `/`, `/about` und `/double?x=21` | die Startseite mit `21 doubled is 42.`, die statische Seite als HTML, `42` |
| `let x = 21;` in `index.rs` in `let x = 50;` geändert | `50 doubled is 100.` bei der nächsten Anfrage |
| Adresse im Browser öffnen, Datei bearbeiten, neu laden | für 0.0.2 nicht wiederholt, weil der Browser der Testmaschine keine lokalen Adressen öffnen darf. Zuletzt mit 0.0.1 auf dem Mac ausgeführt |
| `cargo test` | 29 Tests bestanden |
| `cargo test --release --test acceptance benchmark -- --ignored --nocapture` | die Messwerte in `BENCHMARKS.md` |
| `uv run --no-project testctl.py full` | Formatierung, Lint, Tests, vertiefter Zufallslauf und Paket bestanden |

Der einzeilige Installer und die Installation von crates.io lassen sich erst ausführen, wenn eine
Version öffentlich ist. Diese Prüfung ist der letzte Schritt jedes Releases, und ihr Ergebnis wird im
Changelog festgehalten. Der Weg für einen Rechner ohne Rust lief mit einem leeren Home-Ordner, damit
auf der Testmaschine nichts verändert wurde. Auch sein Ergebnis steht im Changelog.

## Tests und Mitarbeit

```console
$ cargo test
```

Die Tests starten den echten Server, senden echte HTTP-Anfragen und vergleichen die Antworten mit
**nativ kompiliertem Rust**: Dieselben `.rs`-Dateien, die Rusterpret interpretiert, werden auch in das
Testprogramm kompiliert, und beide müssen für feste Eingaben, Randwerte und Zufallseingaben mit Seed
übereinstimmen. Wo natives Rust bei einem Überlauf mit einer Panic abbricht, muss Rusterpret mit einem
Überlauffehler antworten. Seiten, die Text zurückgeben, müssen Zeichen für Zeichen übereinstimmen.

[`CONTRIBUTING.md`](../../CONTRIBUTING.md) erklärt, wie du einen Checkout einrichtest, wie die Tests
aufgebaut sind, welchen Regeln der Code folgt und wie ein Release entsteht.

## Dokumente

- [`CHANGELOG.md`](CHANGELOG.md): was jede Version enthält, die Entscheidungen dahinter und was daraus gelernt wurde
- [`BENCHMARKS.md`](BENCHMARKS.md): alle Messungen, mit Methode und Maschine
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md): Entwicklung, Tests, Regeln, Releases (nur auf Englisch)

Dieses README, das Changelog und die Benchmarks werden in sechs Sprachen gepflegt: Englisch, Deutsch,
Spanisch, Französisch, Türkisch und Arabisch. Die Meldungen des Programms selbst und die Diagnosen des
Compilers sind englisch.

## Bekannte Grenzen von 0.0.2

- Ein Einstiegspunkt pro Seite mit höchstens einem Parameter, `x: i32`. Eine Seite antwortet nur mit
  dem Wert, den `run` zurückgibt: keine eigenen Statuscodes, Header oder Cookies und keine Formulare,
  weil nur `GET` angenommen wird.
- Eine Datei wird geprüft, wenn eine Anfrage eintrifft. Es gibt keinen Watcher im Hintergrund.
- Nur der neueste Inhalt jeder Seite wird behalten. Kehrst du zu einem früheren Inhalt zurück, wird er
  neu vorbereitet.
- Ein Thread pro Verbindung, kein Keep-Alive. Das ist ein Entwicklungsserver für eine einzelne Maschine.
- Eine Analyse, die nie endet, wird nicht gestoppt. Die Anfrage, die sie gestartet hat, wartet, andere
  Seiten antworten.
- Die Installation braucht den Toolchain-Manager von Rust und 1.0 bis 1.4 GB für die festgelegte
  Toolchain.

## Lizenz

Rusterpret ist lizenziert unter einer der beiden Lizenzen

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

nach deiner Wahl.

Sofern du nicht ausdrücklich etwas anderes erklärst, wird jeder Beitrag im Sinne der Apache-2.0-Lizenz,
den du absichtlich zur Aufnahme in Rusterpret einreichst, wie oben angegeben doppelt lizenziert, ohne
zusätzliche Bedingungen oder Auflagen.
