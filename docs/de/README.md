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
- Es holt genau die Rust-Toolchain, auf der Rusterpret aufbaut (1.0 bis 1.5 GB Speicherplatz, einmalig). Ein
  schon vorhandenes Rust bleibt, wie es ist. Auf einem Rechner ohne Rust wird diese Toolchain außerdem
  zum Standard, `rustup default stable` ändert das jederzeit.
- Es baut den Befehl `rusterpret`, was ein paar Sekunden dauert.

Beim ersten Start bereitet `rusterpret` die Standardbibliothek für das Interpretieren vor. Das dauert
etwa 15 Sekunden, einmalig, und braucht kein Netz.

Auf dem Mac prüft das Skript zuerst, ob die Command Line Tools von Xcode da sind, die jedes
Rust-Programm zum Linken braucht. Fehlen sie, hört es auf, bevor es etwas herunterlädt, und nennt den
Befehl, der sie installiert. Unter Linux prüft es auf dieselbe Weise, ob ein C-Compiler (`cc`) da ist,
weil Rust ihn als Linker verwendet. Musste das Skript Rust installieren, öffne danach ein neues
Terminal, damit der Befehl `rusterpret` gefunden wird.

Wenn du es lieber selbst eintippst, sind das die beiden Befehle, die das Skript ausführt, sobald Rust
da ist:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.1
```

Rusterpret 0.1.1 ist unter Linux auf x86_64 getestet. 0.0.1 wurde unter macOS auf Apple Silicon
getestet, und keine Version seither ist auf einem Mac gelaufen. Windows wird noch nicht unterstützt.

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
rusterpret 0.1.1 serving hello.rs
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

Parameter werden über ihre Namen gefunden. `run` darf mehrere annehmen, von jedem Ganzzahltyp bis
64 Bit, von `bool` und von `&str`:

```rust
pub fn run(name: &str, times: u8, loud: bool) -> String {
    let text = name.repeat(usize::from(times));
    if loud { text.to_uppercase() } else { text }
}
```

```console
$ curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'
HOHOHO
```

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

Eine Seite lässt sich auf mehrere Dateien aufteilen. `examples/vorgaenge/` hat eine Seite
`vorgaenge.rs`, die `mod records;` deklariert, und ein Modul `records.rs` mit drei Datensätzen und
einer Funktion, die sie filtert:

```console
$ rusterpret serve ./examples/vorgaenge
$ curl 'http://127.0.0.1:8787/vorgaenge?status=offen'
<h1>Vorgänge: offen</h1>
<ul>
  <li><strong>A-101</strong> Angebot prüfen (offen)</li>
  <li><strong>A-103</strong> Termin bestätigen (offen)</li>
</ul>
<p>2 of 3</p>
```

Ändere den Status von A-103 in `records.rs`, speichere, und die nächste Anfrage listet nur noch A-101
auf.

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

- Gibt es `about.rs` und `about.html` zugleich, antwortet unter `/about` das Programm. Die Antwort
  nennt die verdeckte Datei in `X-Rusterpret-Hidden`, und das Serverlog sagt, welche Datei Vorrang
  hat. Die Datei selbst wird weiterhin unter `/about.html` ausgeliefert.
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

Das ist Version 0.1.1. 0.0.1 war der erste vollständige Weg von einer echten `.rs`-Datei zu einer
Antwort im Browser, für einen bewusst winzigen Teil der Sprache. 0.0.2 machte diesen Weg korrekt und
verlässlich. 0.0.3 führte zum ersten Mal gewöhnliches Rust aus: deine eigenen Datentypen, Module und
die Standardbibliothek. 0.1.0 war die erste Version mit einem belegten Meilenstein: Ihre Arithmetik
wurde mit nativem Rust verglichen, auf 25,456 Randfällen, bei denen nichts abwich, und auf den 70
eigenen Testdateien des Compilers für Arithmetik, von denen 66 wie die nativen Programme enden und
vier als nicht unterstützt gemeldet werden. Seit 0.1.0 wickelt eine Panic den Stack ab wie in
nativem Rust: `catch_unwind` fängt sie ab, und Destruktoren laufen. 0.1.1 härtet diese Version und
führt dasselbe Rust aus. Es ist weiterhin ein Entwicklungswerkzeug für eine einzelne Maschine, und
die Liste dessen, was es noch nicht ausführen kann, steht weiter unten.

## Was 0.1.1 ausführen kann

Rusterpret 0.1.1 interpretiert gewöhnliches Rust. Eine Seite ist eine `.rs`-Datei mit den Modulen, die
sie deklariert.

| Bereich | In 0.1.1 unterstützt |
| --- | --- |
| Typen | alle Ganzzahltypen, `f32`, `f64`, `bool`, `char`, Tupel, Arrays, Slices, `&str`, Referenzen, rohe Zeiger, Funktionszeiger |
| Eigene Typen | Structs, Enums mit Daten, Unions, `impl`-Blöcke, Traits mit Standardmethoden, assoziierte Typen und Konstanten, Generics, Trait-Objekte (`dyn`), Operatorüberladung, `Drop` |
| Ausdrücke | jeder Operator, `as`-Casts, `match` mit Bereichen, Guards und Bindungen, `if let`, `let else`, Closures aller drei Arten, `?` |
| Kontrollfluss | `if`, `loop`, `while`, `for` über jeden Iterator, `break` und `continue` mit Labels, vorzeitiges `return`, `async fn` und `.await` mit einem in der Seite geschriebenen Executor |
| Panics | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` und `take_hook`, Destruktoren während des Unwindings, `std::thread::panicking()` |
| Standardbibliothek | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, Iteratoren und ihre Adapter, Sortieren, Suchen, Parsen von Zahlen, die mathematischen Funktionen von `f64` und `f32`, `format!` mit jeder Option, `println!` (ins Log des Servers), `Instant` und `SystemTime`, Statics, Atomics, `Mutex` und `OnceLock` auf einem Thread |
| Unsafe-Code | rohe Zeiger, `transmute`, Unions, `Box::into_raw`. Undefiniertes Verhalten wird nicht erkannt |
| Mehrere Dateien | `mod name;` neben der Seite, verschachtelte Modulordner (`outer.rs` mit `outer/inner.rs` oder `tree/mod.rs`), `include_str!` |
| Einstiegspunkt | `pub fn run`, mit Parametern von Ganzzahltypen, `bool` oder `&str`, mit Rückgabe einer Ganzzahl, `String` oder `&'static str` |
| Ergebnisse | eine Ganzzahl als reiner Text, Text als HTML |

Ergebnisse, Text und Panic-Meldungen werden in den Tests mit denselben, nativ kompilierten Dateien
verglichen. Jede Zeile dieser Tabelle ist durch einen solchen Test abgedeckt.

Was ein Programm erreicht und Rusterpret nicht ausführen kann, wird **ausdrücklich gemeldet**, statt
falsch ausgeführt zu werden. Die Antwort ist HTTP 501 und nennt es:

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::linux_like::open64`, which is not supported yet
```

Noch nicht unterstützt: Dateien, Verzeichnisse, die Umgebung, Prozesse und Sockets, Threads,
`async`-Closures, andere Crates als die Standardbibliothek, fremde Funktionen, Inline-Assembler, SIMD,
`f16`, `f128` und die Fast-Math-Intrinsics.

## So funktioniert es

1. Rusterpret liest die Datei der angefragten Seite und behält einen Snapshot ihres Inhalts.
2. Das Frontend des Rust-Compilers läuft in einem eigenen Analyseprozess, den Rusterpret startet und
   behält: Parsen, Typprüfung, Borrow-Prüfung. Rusterpret linkt den Compiler als Bibliothek
   (`rustc_driver`). Objektcode wird nicht erzeugt.
3. Ausgehend von `run` fragt der Analyseprozess den Compiler nach der MIR jeder Funktion, die die
   Seite erreichen kann, mit eingesetzten generischen Argumenten. Dazu gehören die Funktionen der
   Standardbibliothek, die Rusterpret bei seinem ersten Start mit ihrer MIR vorbereitet hat.
4. Die MIR wird in Rusterpret-eigene Instruktionen übersetzt. Sie arbeiten auf Bytes: Größen,
   Feld-Offsets und das Layout von Enums sind die des Compilers. Der Analyseprozess behält die
   übersetzten Funktionen der Standardbibliothek für die nächste Vorbereitung derselben Seite und
   schickt die Instruktionen und die Konstanten an den Server zurück.
5. Der eigene Interpreter von Rusterpret führt sie im Server aus, in einem Speicherblock pro Anfrage
   mit Konstanten, einem Stack und einem Heap.
6. Das Ergebnis wird als HTTP-Antwort gesendet: eine Ganzzahl als reiner Text, Text als HTML.

Für Nutzercode führt der Server nie `cargo run` aus, startet nie ein erzeugtes natives Programm und
verwendet nie Miri. Die Standardbibliothek wird wie Nutzercode interpretiert. Was der Interpreter
selbst bereitstellt (Allokation, die Meldung einer Panic und das Unwinding danach, Intrinsics,
mathematische Funktionen, Zufallsbytes, Standardausgabe, die Uhr), ist im Changelog aufgeführt.

### Live-Reload

Bei jeder Anfrage liest Rusterpret die Datei der Seite und vergleicht ihren Inhalt mit dem Inhalt, den
es zuletzt für diese Datei vorbereitet hat. Nur neuer Inhalt wird erneut vorbereitet. Die vorbereiteten
Instruktionen werden für jede folgende Anfrage wiederverwendet. Eine fehlerhafte oder nicht unterstützte
Datei merkt sich Rusterpret auf dieselbe Weise, damit sie nicht bei jeder Anfrage neu analysiert wird.

Jede Seite wird für sich vorbereitet. Während eine Seite analysiert wird, antworten die vorbereiteten
Seiten weiter, und Anfragen nach demselben neuen Inhalt warten auf eine gemeinsame Vorbereitung.

Eine Seite kennt die Dateien, aus denen sie gebaut wurde: ihre Module, die Dateien, die sie einbindet,
und die Moduldateien, die der Compiler gesucht und nicht gefunden hat. Ändert sich eine davon oder
taucht eine auf, wird die Seite erneut vorbereitet, und ebenso jede andere Seite, die sie verwendet.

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
| Keine Seite und keine Datei für die Adresse, eine `.rs`-Quelle, eine Datei oder ein Ordner mit einem Punkt am Anfang des Namens | 404 | welche Dateien gesucht wurden |
| Andere Methode als `GET` | 405 | `Allow: GET` |
| Anfragekopf begonnen, aber nach 5 Sekunden nicht vollständig | 408 | kurzer Hinweis |
| Anfragekopf größer als 8 KiB | 431 | kurzer Hinweis |
| Datei kompiliert nicht | 500 | die Diagnose des Compilers, unverändert |
| Eine nicht abgefangene Panic (Überlauf, Index, `unwrap`, `panic!`) oder ein erreichtes Limit | 500 | Funktion, Position und die Meldung, die natives Rust ausgeben würde |
| Das Programm hat etwas erreicht, das Rusterpret noch nicht ausführen kann | 501 | was erreicht wurde |
| Datei nicht lesbar | 500 | der Grund |
| Gültiges Rust außerhalb des unterstützten Teils | 501 | Position und Konstrukt |
| Der Analyseprozess ist ausgefallen (Compiler-Panic, Abbruch, von außen beendet) | 503 | was passiert ist. Die nächste Anfrage startet einen neuen Analyseprozess |
| Die Analyse hat länger gedauert als ihre Frist | 503 | die Frist und wie man sie ändert. Die nächste Anfrage startet einen neuen Analyseprozess |

Eine Verbindung, die nie etwas sendet, wird ohne Antwort geschlossen. Browser öffnen solche Verbindungen
vorab.

Nach einer Korrektur funktioniert dieselbe Adresse wieder, ohne Neustart. Ein Ausfall des
Analyseprozesses beendet nie den Server: Vorbereitete Seiten antworten weiter, und der fehlgeschlagene
Inhalt wird von der nächsten Anfrage erneut analysiert.

Eine Analyse darf 30 Sekunden dauern. Hat der Analyseprozess bis dahin nicht geantwortet, beendet
Rusterpret ihn. Die wartende Anfrage und jede Anfrage, die mit ihr gewartet hat, bekommen dieselbe 503,
andere Seiten antworten weiter, und die nächste Anfrage startet eine neue Analyse. `--analysis-limit`
setzt eine andere Frist. Die Messungen hinter den 30 Sekunden stehen in
[`BENCHMARKS.md`](BENCHMARKS.md).

### Laufzeitfehler und Limits

Arithmetik wird genauso geprüft wie in einem Debug-Build von Rust, weil die Prüfungen derselbe Code
sind. Eine nicht abgefangene Panic beendet die Anfrage, nicht den Server, nachdem die Destruktoren auf
ihrem Weg gelaufen sind:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Jede Anfrage darf höchstens 100,000,000 Schritte ausführen, höchstens 1,000 Aufrufe verschachteln sowie
einen Stack von 4 MiB und einen Heap von 64 MiB nutzen. Ein außer Kontrolle geratenes Programm wird mit
einer klaren Meldung gestoppt, und der Server bleibt erreichbar. Auf der Linux-Testmaschine ist das
Schrittlimit nach etwa 0.5 Sekunden erreicht.

Dieses Budget gehört zur laufenden Seite und wird in Schritten gezählt. Die Frist einer Analyse gehört
zur Vorbereitung der Seite und wird in Zeit gemessen.

## Kommandozeile

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>]
```

Ohne Ordner oder Datei wird der aktuelle Ordner ausgeliefert.

Der Server lauscht nur auf `127.0.0.1`. Der Standardport ist `8787`. Mit `--port 0` wählt das System
einen freien Port, und Rusterpret gibt ihn aus.

`--analysis-limit` ist die Zeit, die eine einzelne Analyse dauern darf, in ganzen Sekunden von 1
bis 3600. Der Standardwert ist 30.

## Voraussetzungen im Detail

Rusterpret nutzt Interna des Compilers und braucht deshalb genau eine bestimmte Nightly-Toolchain mit drei
zusätzlichen Komponenten. Der Installer kümmert sich darum. Die Einzelheiten:

| Voraussetzung | Wert |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, Commit `5f4effd57`) |
| Komponenten | `rustc-dev` (der Compiler als Bibliothek), `llvm-tools` (ohne diese Komponente scheitert das Linken mit `ld: library 'LLVM' not found`), `rust-src` (die Quellen der Standardbibliothek, beim ersten Start vorbereitet) |
| Speicherplatz | 1.0 GB für die Toolchain unter macOS, 1.5 GB unter Linux, und 100 MB für die vorbereitete Standardbibliothek |
| Cache-Ordner | `~/.cache/rusterpret` unter Linux, `~/Library/Caches/rusterpret` unter macOS oder der in `RUSTERPRET_CACHE` genannte Ordner |
| Linker | der Linker des Systems: unter macOS aus den Command Line Tools von Xcode (`xcode-select --install`), unter Linux ein C-Compiler `cc` (unter Debian und Ubuntu aus `build-essential`) |
| Getestete Plattform | 0.0.2 bis 0.1.1: Ubuntu 26.04 auf x86_64 (`x86_64-unknown-linux-gnu`). 0.0.1: macOS 27 auf Apple Silicon (`aarch64-apple-darwin`) |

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

Jeder Befehl in dieser Tabelle wurde auf der Linux-Testmaschine mit dem endgültigen Code von 0.1.1
ausgeführt, bevor die Version veröffentlicht wurde. Diese Maschine hält den Port 8787 für andere
Arbeit frei, deshalb lief jedes `serve` dort mit `--port` und einem anderen Port, und jedes `curl`
fragte diesen Port ab:

| Befehl | Ergebnis |
| --- | --- |
| `rustup toolchain install` im Checkout | installiert `nightly-2026-11-14` mit den Komponenten aus `rust-toolchain.toml` |
| `cargo build --release` | 3.9 s bei leerem Target-Verzeichnis, Binärdatei von 934,160 Bytes |
| `cargo run --release -- serve ./examples/calculator.rs` | Server läuft auf `127.0.0.1` und antwortet `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | dasselbe, ohne cargo |
| `cargo install --path . --root <directory>`, danach `rusterpret serve ./examples/calculator.rs` | der installierte Befehl läuft als Server auf `127.0.0.1` und antwortet `16` |
| `cargo package`, danach außerhalb des Checkouts `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | das Crate lässt sich so, wie es veröffentlicht wird, installieren und läuft als Server |
| dieselbe Installation mit der Stable-Toolchain | scheitert wie oben beschrieben |
| der erste Start des installierten Befehls mit leerem Cache-Ordner | bereitet die Standardbibliothek in 14.15 bis 14.71 s in 100 MB vor und läuft dann als Server |
| `rusterpret serve hello.rs`, danach `curl http://127.0.0.1:8787/` | `42`, und `48` nach der Änderung von `6 * 7` in `6 * 8` |
| `curl http://127.0.0.1:8787/` mit `examples/calculator.rs` | `16`, und `18` nach der Änderung von `let x = 8;` in `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, ohne `x` und mit `?x=2000000000`, mit `run(x: i32)` | `14`, `0`, der Satz über den fehlenden Parameter mit Status 400 und die Überlaufmeldung mit Status 500 |
| `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` mit der Seite, die drei Parameter annimmt | `HOHOHO` |
| `rusterpret serve ./examples/site`, danach `curl` auf `/`, `/about`, `/double?x=21` und `/index.rs` | die Startseite mit `21 doubled is 42.`, die statische Seite als HTML, `42` und Status 404 für die Quelle |
| `let x = 21;` in `index.rs` in `let x = 50;` geändert | `50 doubled is 100.` bei der nächsten Anfrage |
| `rusterpret serve ./examples/vorgaenge`, danach `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 und A-103, und A-101 allein nach der Änderung des Status von A-103 in `records.rs` |
| eine Seite, die eine Datei liest, eine, die die Umgebung liest, und eine, die einen Thread startet | Status 501 mit dem Namen der Funktion, die erreicht wurde |
| Adresse im Browser öffnen, Datei bearbeiten, neu laden | seit 0.0.1 nicht wiederholt, weil der Browser der Testmaschine keine lokalen Adressen öffnen darf. Zuletzt mit 0.0.1 auf einem Mac ausgeführt |
| `cargo test` | 46 Tests bestanden |
| `uv run --no-project measure.py <results> <program of 0.1.0> <port> benchmarks pause starts written endurance`, was `cargo test --release --test acceptance benchmark -- --ignored --nocapture` neunmal und die Messung `endurance` dreimal ausführt | die Messwerte in `BENCHMARKS.md` |
| `uv run --no-project testctl.py full` | Formatierung, Lint, das Fuzz-Paket, Tests, vertiefter Zufallslauf, drei Minuten Fuzzing und Paket bestanden |

Der einzeilige Installer und die Installation von crates.io lassen sich erst ausführen, wenn eine
Version öffentlich ist. Diese Prüfung ist der letzte Schritt jedes Releases, und ihr Ergebnis wird im
Changelog festgehalten. Der Weg für einen Rechner ohne Rust läuft mit einem leeren Home-Ordner, damit
auf der Testmaschine nichts verändert wird.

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

## Bekannte Grenzen von 0.1.1

- Ein Einstiegspunkt pro Seite. Eine Seite antwortet nur mit dem Wert, den `run` zurückgibt: keine
  eigenen Statuscodes, Header oder Cookies und keine Formulare, weil nur `GET` angenommen wird.
- Eine Panic hat keinen Backtrace. Der Text des Standard-Hooks für Panics geht ins Log des Servers,
  ohne dessen zwei Hinweise zu Backtraces.
- Dateien, die Umgebung, Threads, andere Crates und fremde Funktionen werden noch nicht unterstützt.
- Ein `static` beginnt in jeder Anfrage mit seinem Anfangswert. Nichts, was eine Seite speichert,
  überlebt die Anfrage.
- Undefiniertes Verhalten in `unsafe`-Code wird nicht erkannt.
- Jede `.rs`-Datei eines Ordners ist eine Seite, auch eine Moduldatei. Direkt angefragt, antwortet ein
  Modul, dass sein Einstiegspunkt fehlt.
- Eine Datei wird geprüft, wenn eine Anfrage eintrifft. Es gibt keinen Watcher im Hintergrund.
- Eine Analyse, die an ihrer Frist gestoppt wird, wird nicht erklärt. Die Antwort sagt nicht, was der
  Compiler gerade getan hat.
- Nur der neueste Inhalt jeder Seite wird behalten. Kehrst du zu einem früheren Inhalt zurück, wird er
  neu vorbereitet.
- Ein Thread pro Verbindung, kein Keep-Alive. Das ist ein Entwicklungsserver für eine einzelne Maschine.
- `Instant` wird aus der Systemzeit beantwortet und geht zurück, wenn die Uhr der Maschine
  zurückgestellt wird.
- Die erste Anfrage nach einer Änderung dauert auf der Linux-Testmaschine je nach Seite 10 bis 41 ms.
  Eine Anfrage, die in dem Moment eintrifft, in dem der Server gestartet ist, dauert etwa 34 ms, und
  eine, die 0.2 Sekunden später eintrifft, 26 ms. Die Zahlen stehen in
  [`BENCHMARKS.md`](BENCHMARKS.md).
- Die Installation braucht den Toolchain-Manager von Rust, 1.0 bis 1.5 GB für die festgelegte Toolchain
  und 15 Sekunden beim ersten Start.
- Jede Version bereitet eine eigene Standardbibliothek vor. Nach einem Update bleibt der Ordner der
  älteren Version im Cache-Ordner, bis du ihn löschst.
- Der Server hält etwa 3 MiB Speicher für jede vorbereitete Seite. Jeder seiner Analyseprozesse, von
  denen es höchstens vier gibt, belegt vor seiner ersten Vorbereitung 30 MiB und danach 98 bis
  154 MiB.

## Lizenz

Rusterpret ist lizenziert unter einer der beiden Lizenzen

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

nach deiner Wahl.

Sofern du nicht ausdrücklich etwas anderes erklärst, wird jeder Beitrag im Sinne der Apache-2.0-Lizenz,
den du absichtlich zur Aufnahme in Rusterpret einreichst, wie oben angegeben doppelt lizenziert, ohne
zusätzliche Bedingungen oder Auflagen.
