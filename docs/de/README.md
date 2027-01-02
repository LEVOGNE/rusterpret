<p align="center">
  <img src="../logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

[English](../../README.md) · **Deutsch** · [Español](../es/README.md) · [Français](../fr/README.md) · [Türkçe](../tr/README.md) · [العربية](../ar/README.md)

<p align="center">
  <img src="../demo.gif" alt="Rusterpret-Playground: Der Compiler meldet in der Vorschau einen Typfehler, Zeile 2 wird korrigiert, und die Seite zeigt Total: 42" width="900">
</p>

## Mit Codex oder Claude Code verwenden

Ein Assistent kann mit Rusterpret eine Rust-Seite schreiben, lesen, was der Compiler zu ihr sagt,
sie korrigieren und ausführen, während du das Ergebnis in deinem Browser siehst.
[Installiere Rusterpret](#installation) zuerst. Öffne dann ein Terminal in einem leeren Ordner und
starte einen der beiden Clients mit Rusterpret als seinem MCP-Server für diesen Ordner:

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
```

```console
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

Beide Befehle geben dem Client den Server nur für diese Sitzung; `codex mcp add` und
`claude mcp add` würden ihn in die Konfiguration des Clients schreiben. Der Server lebt so lange
wie die Sitzung, und er liefert den Ordner auch an deinen Browser aus, auf einem freien Port von
`127.0.0.1`, den das System wählt. Der Assistent bekommt die Adresse von Rusterpret und nennt sie
dir. Gib ihm diesen Prompt:

```text
Use the Rusterpret tools to create index.rs with this page:

pub fn run() -> String {
    let total: i32 = "42";
    format!("<h1>Rusterpret</h1><p>Total: {total}</p>")
}

Request / and show me what the compiler says. Then change line 2 to
let total: i32 = 6 * 7;
request / again, and tell me the address where I can see the page in my browser.
```

Das lief am 2026-12-04 auf einem MacBook mit Apple M5 Max und macOS 27.0.1, mit dem Code dieser
Version, in der interaktiven Oberfläche von Codex CLI 0.174.0 und von Claude Code 2.1.336. Jeder
Client schrieb `index.rs`, bekam Status 500 mit `error[E0308]: mismatched types` bei
`index.rs:2:22`, änderte Zeile 2, bekam Status 200 und nannte die Adresse. Ein Browser zeigte dort
die Diagnose und danach „Total: 42“. Der Mitschneider des Laufs setzte den Port auf 29480, weil der
Rechner diesem Lauf nur einen festen Bereich von Ports erlaubte.

Codex fragte vor jedem Aufruf eines Werkzeugs, das Dateien ändert oder eine Seite ausführt, hier
`write` und `get` („Allow the rusterpret MCP server to run tool "write"?“), und nicht vor
`about`, das nur liest. Während der Server startete, durchsuchte es den Ordner mit seiner eigenen
Shell, ohne zu fragen. Claude Code fragt nach dem Berechtigungsmodus, den du einstellst: In seinem
Standardmodus fragte es „Do you want to proceed?“ vor jedem Aufruf eines Werkzeugs von Rusterpret,
auch vor `about`, und in seinem automatischen Modus fragte es nichts.

Der erste Start bereitet die Standardbibliothek vor, einmal. Mit leerem Cache-Ordner erreichten die
Werkzeuge Codex 14.9 s und Claude Code 12.1 s nach dem Start des Clients auf diesem MacBook, und
beide Clients warteten auf sie. Codex 0.174.0 startete den Server ein zweites Mal, während es
wartete, und der zweite Prozess fand die Bibliothek vor, die der erste vorbereitet hatte. Unter
Linux dauert die Vorbereitung etwa 15 s, und dort lief noch kein Client. Wie die Clients ausgeführt
wurden, steht in
[`research/2026-12-04-clients/`](../../research/2026-12-04-clients/mac-acceptance.txt).

**Speichern. Neu laden. Sehen.** Ganz normales Rust, das im Browser antwortet, sobald die Datei
gespeichert ist.

Rusterpret ist ein Rust-Interpreter mit eigenem HTTP-Server. Du schreibst eine gewöhnliche `.rs`-Datei,
speicherst sie und rufst eine Adresse auf. Rusterpret lässt die Datei vom echten Frontend des
Rust-Compilers parsen und durch Typprüfung und Borrow-Prüfung laufen, führt das Ergebnis dann selbst aus
und schickt die Antwort zurück. Ändere die Datei, lade neu, und der neue Code antwortet. Der
Serverprozess startet nie neu, und dazwischen wird nichts gebaut. Ein Ordner mit solchen Dateien ist
eine Website: in Rust geschriebene Seiten, die mit HTML antworten, neben gewöhnlichen Dateien.

Was du von Hand tust, kann auch ein Programm tun: Rusterpret hat einen MCP-Server für Assistenten und
eine HTTP-API für Skripte, siehe [MCP und API](#mcp-und-api). Und `rusterpret playground` stellt einen
Editor und eine Vorschau einer Seite im Browser nebeneinander, siehe
[Ein Playground im Browser](#ein-playground-im-browser).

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

Beim ersten Start bereitet `rusterpret` die Standardbibliothek für das Interpretieren vor. Das
dauert etwa 15 Sekunden, einmalig, und braucht kein Netz. Seit 0.1.29 gibt es zwei vorbereitete
Bibliotheken von je etwa 101 MB: eine für `rusterpret serve` ohne die Schnittstelle und eine, deren
Dateien die Toolchain beim Platzhalter `<toolchain>` nennen, für die Schnittstelle für Programme
(`--api`, `rusterpret mcp`, den Playground). Eine Maschine, die beide Wege nutzt, behält beide, und
der erste Start auf dem zweiten Weg bereitet die zweite vor, wieder etwa 15 Sekunden. Die 15
Sekunden sind die der Linux-Maschine der Messungen; auf einem Mac mit Apple Silicon dauerten drei
erste Starts nacheinander mit 0.1.42 7.4, 8.1 und 8.5 Sekunden.

Auf dem Mac prüft das Skript zuerst, ob die Command Line Tools von Xcode da sind, die jedes
Rust-Programm zum Linken braucht. Fehlen sie, hört es auf, bevor es etwas herunterlädt, und nennt den
Befehl, der sie installiert. Unter Linux prüft es auf dieselbe Weise, ob ein C-Compiler (`cc`) da ist,
weil Rust ihn als Linker verwendet. Musste das Skript Rust installieren, öffne danach ein neues
Terminal, damit der Befehl `rusterpret` gefunden wird.

Wenn du es lieber selbst eintippst, sind das die beiden Befehle, die das Skript ausführt, sobald Rust
da ist:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.49
```

`rusterpret --version` oder `-V` gibt die installierte Version aus, etwa `rusterpret 0.1.49`; bis
0.1.17 gab es stattdessen die Aufrufhilfe aus.

Rusterpret 0.1.49 ist unter Linux auf x86_64 getestet. Seine Tests laufen auch mit der
Standardbibliothek von macOS auf Apple Silicon, unter Linux interpretiert. Auf einem MacBook mit
Apple M5 Max und macOS 27.0.1 hat der Agent „Rusterpret Debugger“ 0.1.7 mit dem Installer dieses
README installiert, genommen vom Tag `v0.1.7`, die erste Seite und ihre Änderung ausgeliefert und
die Tests ausgeführt: Zwei davon schlugen fehl. 0.1.8 ändert für beide den Server und den Test, und
auf demselben MacBook hat sich das veröffentlichte 0.1.8 mit demselben Installer installiert, die
erste Seite und ihre Änderung ausgeliefert und alle 80 Tests bestanden. Der Code und die Tests von
0.1.9 haben auf demselben MacBook alle 84 Tests bestanden, nachdem 0.1.9 veröffentlicht war, und das
veröffentlichte 0.1.10 hat dort seine Installation, seine erste Seite und ihre Änderung, alle 88
Tests und das Beispiel zum Speichern bestanden. Das veröffentlichte 0.1.11 hat dort seine
Installation, seine erste Seite und ihre Änderung, 86 seiner 90 Tests und das Beispiel zum Speichern
bestanden; der Agent ließ die vier Tests aus, die einen Ordner tauschen, während ein Aufruf läuft,
deshalb sind sie nicht auf einem Mac gelaufen. Bevor 0.1.12 veröffentlicht wurde, hat sein Code dort
als der Kandidat `714fb6c` 86 seiner 93 Tests bestanden, wobei die sieben Tests, die einen Ordner
tauschen, während ein Aufruf oder ein Lesen läuft, ebenso ausgelassen wurden. Bevor 0.1.13
veröffentlicht wurde, hat sein Code dort als der Kandidat `aa1e014` 94 seiner 106 Tests bestanden:
Der Agent ließ dieselben sieben Tests aus und drei, die außerhalb des ausgelieferten Ordners oder in
der Sitzung eines anderen Besuchers zu lesen versuchen, und die zwei Tests einer Sitzung hinter
einer virtuellen Maschine laufen nur unter Linux. Die Seite des Playgrounds wurde dort in Chromium
158 geprüft. Bevor 0.1.14 veröffentlicht wurde, hat der Abschnitt für Assistenten dort als der
Kandidat `45d925e`, vor seiner Zusammenführung mit dem Playground von 0.1.13, seine Läufe und 87
seiner 98 Tests bestanden: Der Agent ließ dieselben sieben Tests aus, zwei, in denen eine Seite die
Grenze des ausgelieferten Ordners zu umgehen versucht, und zwei, die den Server auf einem vom System
gewählten Port starten, was dieser Rechner nicht erlaubte. Der zusammengeführte Code von 0.1.14 und
der Code von 0.1.15 und 0.1.16 liefen vor ihrer Veröffentlichung nur unter Linux, weil der
Prüfrechner nicht verfügbar war. Nach seiner Veröffentlichung ließ sich 0.1.17 auf demselben MacBook
von crates.io mit `--locked` installieren, seine erste Änderung gab 1 und dann 3 wie `cargo run`,
und 217 seiner 226 Tests bestanden dort: vier scheiterten, weil sie die native Seite von Linux
erwarteten, die 0.1.18 je Plattform fasst, und 5 wurden übersprungen. Nach ihrer Veröffentlichung
wurde 0.1.18 auf einem Mac mit macOS 27.3 auf arm64 von crates.io mit `--locked` installiert: 225
ihrer Tests bestanden dort, 3 scheiterten, weil sie die native Seite von Linux erwarten, und
bestehen, wenn der Mac als Ziel genannt ist, 5 wurden übersprungen und 7 ausgelassen. Nach ihrer
Veröffentlichung wurde 0.1.19 auf einem Mac mit macOS 27.3 auf arm64 von crates.io mit `--locked`
installiert: Ihre erste Änderung lieferte derselbe Prozess aus, ein fehlendes Lockfile wurde Byte
für Byte so geschrieben, wie `cargo run --offline` es schreibt, und ein Workspace über dem
Cache-Ordner ließ in drei Formen dieselbe Standardbibliothek. Von ihren 259 Tests, dort ohne
genanntes Ziel ausgeführt, bestanden 223, 3 scheiterten, weil sie die native Seite von Linux nahmen,
und bestehen, wenn der Mac als Ziel genannt ist, 4 wurden übersprungen und 29 ausgelassen: die, die
eine Named Pipe oder eine umgeleitete Quelle von cargo brauchen, die einen Ordner tauschen, während
ein Aufruf läuft, oder die den Speicher des Servers aus `/proc` lesen. Nach seiner Veröffentlichung
wurde 0.1.20 auf einem Mac mit macOS 27.3 auf arm64 mit `--locked` von crates.io installiert: Seine
erste Änderung lieferte derselbe Prozess aus, und ohne die Schnittstelle antworteten ein Flag, eine
Lint-Stufe und `env!("CARGO_PKG_NAME")` in einer Seite und in einer Bibliothek so, wie `cargo run`
es dort tat. Von seinen 270 Tests, dort ohne benanntes Ziel gelaufen, bestanden 231, keiner
scheiterte, 3 wurden ignoriert und 36 nach den Regeln der Prüfmaschine ausgelassen, keiner davon
wegen einer Eigenschaft von macOS. Vor seiner Veröffentlichung lief der Code von 0.1.21 auf dem
Commit `0b3970f` auf demselben Mac: Ein Projekt mit einer für Windows genannten Bibliothek und eines
mit einer für Linux genannten antworteten wie `cargo run`, jeweils mit fehlendem, veraltetem und
aktuellem Lockfile, und das Lockfile war Byte für Byte das von cargo. Von den 312 Tests dieses
Commits, dort ohne benanntes Ziel gelaufen, bestanden 259, keiner scheiterte, 3 wurden ignoriert und
50 nach den Regeln der Prüfmaschine ausgelassen. Nach der Veröffentlichung lief dort auch 0.1.21,
wie von crates.io installiert: Eine Seite wurde unter einem Serverprozess geändert und antwortete
davor und danach mit 200, von den 315 Tests des Tags bestanden 262, keiner scheiterte, 3 wurden
ignoriert und 50 ausgelassen, und eine nur für Windows genannte Bibliothek antwortete wie `cargo
run`, mit dessen Lockfile Byte für Byte. Nach der Veröffentlichung lief dort auch 0.1.22, wie von
crates.io mit `--locked` installiert: Eine Seite wurde unter einem Serverprozess geändert und
antwortete davor und danach mit 200, von den 362 Tests des Tags bestanden 299, keiner scheiterte, 13
wurden ignoriert und 50 nach den Regeln der Prüfmaschine ausgelassen, und ein Workspace mit
`members = ["crates/*"]` antwortete ohne die Schnittstelle wie `cargo run`. Vor der Veröffentlichung lief der
Code von 0.1.23 dort zweimal: Ein Überlauf und ein Panic in der Standardbibliothek gaben über die
HTTP-API und MCP die Meldung und den Ort von nativem Rust, und die Prozesse, die ein Server
hinterlässt, wurden ohne `/proc` gefunden. `cargo test` ohne von Hand geführte Liste lief dort für
0.1.23 nicht: Der prüfende Agent lässt nach den Regeln seiner Maschine Tests aus, 52 von 368 im
ersten Lauf, und 8 weitere liefen nicht, weil er `mkfifo` abgeschaltet hatte. Nach der
Veröffentlichung lief dort auch 0.1.23, wie von crates.io mit `--locked` installiert: Eine Seite
wurde unter einem Serverprozess geändert und antwortete davor und danach mit 200, und ein mit
`panic_any` geworfener Wert, ein Überlauf von `pow` und ein Abbruch nach einem abgefangenen Panic
gaben über MCP die Art, die Meldung und den Ort von nativem Rust, der Abbruch mit dem Ort seines
Aufrufs, den natives Rust nicht ausgibt. Von den 372 Tests des Tags, dort ohne genanntes Ziel
ausgeführt, bestanden 290 vollständig, 2 bestanden ohne den Teil, der `/proc` oder die
Speicherspitze liest, 8 meldeten ok, ohne gelaufen zu sein, weil `mkfifo` ersetzt war, keiner
scheiterte, 25 wurden ignoriert und 47 nach den Regeln der Prüfmaschine ausgelassen. Vor seiner
Veröffentlichung lief dort der Code von 0.1.24: Hinter der Schnittstelle wurde ein Crate von einem
Compiler mit geleerter Umgebung kompiliert und antwortete wie nativ, und ein Panic innerhalb eines
Crates nannte `<cargo-home>/vendor/…` in der Antwort, in den Daten und im Log, mit dem Cargo-Home
in zwei Schreibweisen. Von seinen 381 Tests bestanden 290 vollständig, 1 bestand ohne die
Speicherspitze, 8 meldeten ok, ohne gelaufen zu sein, weil `mkfifo` ersetzt war, keiner scheiterte,
25 wurden ignoriert und 57 nach den Regeln der Prüfmaschine ausgelassen, darunter acht der zehn
neuen Tests der Orte. Nach seiner Veröffentlichung lief dort auch 0.1.24, so wie es mit `--locked`
von crates.io installiert wurde: Hinter der Schnittstelle antwortete ein lokales Crate aus einem
leeren Cache mit `42` und nach einer Änderung mit `43`, wie nativ, und ein Panic darin nannte
`<cargo-home>` in jeder Antwort und im Log. Vor seiner Veröffentlichung lief dort der Code von
0.1.25: Seiten, Module und eine lokale Bibliothek antworteten mit und ohne Schnittstelle wie cargo,
und ein Modul, das benutzt und nicht deklariert wird, bekam hinter der Schnittstelle keinen Hinweis.
Eine Datei außerhalb des ausgelieferten Ordners in ihren Zuständen wurde dort nicht ausprobiert.
Nach seiner Veröffentlichung lief dort auch 0.1.25, so wie es mit `--locked` von crates.io
installiert wurde: 16 Vergleiche einer Seite, eines Moduls und einer lokalen Bibliothek mit
`cargo run`, mit und ohne Schnittstelle, stimmten überein. Nach seiner Veröffentlichung lief dort
auch 0.1.26, so wie es von crates.io installiert wurde: Ein Crate einer Verzeichnisquelle, das eine
Datei über den Pfad seines Manifests einbindet, antwortete hinter der Schnittstelle wie cargo, und
ein über einen absoluten Pfad benanntes Modul wurde dort abgelehnt. Was ein Crate oder eine Seite
außerhalb ihres Ordners liest, wurde auf einem Mac nicht ausprobiert. Vor seiner Veröffentlichung lief der Code von 0.1.27 dort: 40 Antworten von
Seiten, Modulen, einer lokalen Bibliothek und einem Crate stimmten mit und ohne Schnittstelle mit
cargo überein, und die Tests liefen ohne Fehlschlag. Nach seiner Veröffentlichung lief auch 0.1.27, von crates.io mit
`--locked` installiert, dort: 36 Antworten stimmten mit und ohne Schnittstelle mit cargo überein,
und die Tests des Tags liefen ohne Fehlschlag. Vor seiner Veröffentlichung lief der Code von 0.1.28 dort:
Ein neu kompiliertes Crate antwortete mit und ohne Schnittstelle wie cargo, und ein Socket an der
Stelle eines Moduls wurde mit 501 abgewiesen. Nach seiner Veröffentlichung lief auch 0.1.28, von
crates.io mit `--locked` installiert, dort: Eine Seite, ihre Änderung und die Änderung eines lokalen
Crates antworteten mit und ohne Schnittstelle wie cargo, und die Tests des Tags liefen ohne
Fehlschlag, zum ersten Mal ohne eine von Hand geführte Liste ausgelassener Tests. Vor seiner
Veröffentlichung lief der Code von 0.1.29 dort: Ohne Schnittstelle waren zehn Antworten dieselben
Bytes wie die von 0.1.28, wie installiert, dahinter wurde die Bibliothek `<toolchain>` genannt, auch
über `/tmp` gegenüber `/private/tmp` und über einen zweiten Namen der Toolchain, und die Tests
liefen ohne Fehlschlag und ohne einen von Hand ausgelassenen Test. Nach seiner Veröffentlichung lief
auch 0.1.29, von crates.io mit `--locked` installiert, dort: eine Seite und ihre Änderung im selben
Prozess, die zweite vorbereitete Bibliothek neben der ersten nach einem Start mit der Schnittstelle,
und die Tests des Tags ohne Fehlschlag und ohne einen von Hand ausgelassenen Test.
0.1.30 bis 0.1.35 liefen dort vor ihrer Veröffentlichung und, von crates.io mit `--locked`
installiert, danach, und die Tests jedes Tags liefen ohne Fehlschlag und ohne einen von Hand
ausgelassenen Test. Für 0.1.33 antwortete eine Seite, die ein Ziel ihres Pakets ist, mit dem Namen,
den `cargo run` diesem Ziel gibt, in vier Fällen mit und ohne Schnittstelle, und eine einzelne Datei
behielt `rusterpret_source`.
0.0.1 wurde unter macOS auf Apple
Silicon getestet. Windows wird noch nicht unterstützt.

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
rusterpret 0.1.49 serving hello.rs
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
128 Bit, von `bool`, von `&str` und von `Option<&str>`, das `None` ist, wenn der Wert fehlt:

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
- Eine Datei ohne Endung nimmt einem Programm gleichen Namens die Adresse nicht: Gibt es `about.rs`
  und eine Datei `about` zugleich, antwortet unter `/about` das Programm, und die Antwort und das Log
  nennen `about` auf dieselbe Weise. Diese Datei hat keine andere Adresse, ein Browser bekommt sie
  also nicht, solange das Programm da ist. Die Schnittstelle für Programme liest sie weiterhin.
- Jede Seite wird für sich vorbereitet und zwischengespeichert. `?x=` funktioniert auf jeder Seite,
  deren `run` `x` erwartet.
- `.rs`-Dateien werden nie als Dateien ausgeliefert, auch nicht als `/index.rs`. Dateien und Ordner,
  deren Name mit einem Punkt beginnt, werden nicht ausgeliefert, und ebenso nichts, worauf ein
  symbolischer Link außerhalb des Ordners zeigt.
- Eine Adresse findet eine Datei nur in der Schreibweise ihres Namens im Ordner: `/About` findet
  `about.rs` nicht. Das ist für ein Dateisystem gebaut, das Groß- und Kleinschreibung nicht
  unterscheidet, wie das eines Mac, und unter Linux und mit 0.1.8 und 0.1.9 auf einem Mac
  geprüft.
- Der Content-Type folgt der Endung: HTML, CSS, JavaScript, JSON, Web-Manifest, SVG, PNG, JPEG, GIF,
  WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, sonst `application/octet-stream`. Dateien
  werden gestreamt, nicht in den Speicher geladen.
- HTML wird mit `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` gesendet: Eine
  Seite darf Styles, Skripte und Bilder vom selben Server laden und sonst nichts. Alle anderen Antworten
  bekommen `default-src 'none'`.

## Formulare

Eine Seite kann ein Formular beantworten. Neben `run` deklariert sie `pub fn post`, die der Server
für eine `POST`-Anfrage an die Adresse der Seite aufruft. Ihre Parameter werden über ihren Namen aus
dem Formular gelesen, so wie die von `run` aus der Adresse. Eine Funktion, die ihren Status und eine
`Location` selbst wählen will, gibt ein Struct mit den Feldern `status: u16`,
`location: Option<String>` und `body: String` zurück. Den Namen des Structs wählst du. Ein Parameter
vom Typ `Option<&str>` ist `None`, wenn der Wert fehlt.

`examples/formular/vorgang.rs` zeigt einen Vorgang mit einem Button „Erledigt“. Der Button schickt
die Nummer des Vorgangs an dieselbe Adresse, die Seite antwortet mit `303 See Other`, und der
Browser folgt zu einer Bestätigung:

```rust
pub struct Antwort {
    pub status: u16,
    pub location: Option<String>,
    pub body: String,
}

pub fn post(id: &str) -> Antwort {
    if id != VORGANG.id {
        return Antwort::seite(
            400,
            "<h1>Ungültige Vorgangs-ID</h1>\n<p>Das Formular nennt keinen bekannten Vorgang. Erwartet wird zum Beispiel A-101.</p>\n",
        );
    }
    Antwort {
        status: 303,
        location: Some(format!("/vorgang?erledigt={id}")),
        body: String::new(),
    }
}
```

`run(erledigt: Option<&str>)` zeigt den Vorgang mit seinem Formular, wenn `erledigt` fehlt, und die
Bestätigung für `/vorgang?erledigt=A-101`. `Antwort::seite` bettet einen Text mit dem angegebenen
Status in ein HTML-Dokument ein.

```console
$ rusterpret serve ./examples/formular
```

Öffne http://127.0.0.1:8787/vorgang im Browser und drücke „Erledigt“. Der Browser zeigt die
Bestätigung unter `/vorgang?erledigt=A-101`. Lädst du sie neu, fragt er diese Adresse noch einmal ab
und schickt das Formular kein zweites Mal. Ändere einen Text in `vorgang.rs`, speichere und lade neu:
Der Server, der die ganze Zeit läuft, zeigt den neuen Text.

Dasselbe mit `curl`, das den Status und die `Location` anzeigt:

```console
$ curl -i -d id=A-101 http://127.0.0.1:8787/vorgang
HTTP/1.1 303 See Other
Content-Type: text/html; charset=utf-8
Content-Security-Policy: default-src 'self'; frame-ancestors 'none'
Cache-Control: no-store
X-Content-Type-Options: nosniff
Referrer-Policy: no-referrer
Connection: close
Content-Length: 0
Location: /vorgang?erledigt=A-101
X-Rusterpret-Steps: 960
X-Rusterpret-Version: 1
X-Rusterpret-Prepared: reused

$ curl -i -X POST http://127.0.0.1:8787/vorgang
HTTP/1.1 400 Bad Request
...
Form field id is missing: `post` takes `id: &str`.
```

Die Bestätigung sagt, dass das Formular verarbeitet wurde. Diese Seite speichert nichts, beim nächsten
Besuch ist der Vorgang also wieder offen. Wie eine Seite behält, was ihr geschickt wird, zeigt der
nächste Abschnitt, [Daten speichern](#daten-speichern).

Ein Programm schickt dasselbe Formular über die Schnittstelle, mit `run` und den Feldern in `form`.
Mit `--api` und dem Token `my-secret` gestartet, antwortet der Server:

```console
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' -d '{"page":"/vorgang","form":{"id":"A-101"}}' http://127.0.0.1:8787/.rusterpret/api/run
{"status":303,"content_type":"text/html; charset=utf-8","headers":{"Location":"/vorgang?erledigt=A-101","X-Rusterpret-Steps":"960","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"fresh"},"body":"","encoding":"utf-8","bytes":0,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
```

Das Tool `run` des MCP-Servers nimmt dasselbe `form` an. Die Schnittstelle folgt der `Location`
nicht: Das Programm liest sie und fragt sie mit `get` ab.

Was der Server mit einem Formular tut:

- Er nimmt ein Formular nur von seiner eigenen Adresse an. `Host` muss `127.0.0.1:<port>` oder
  `localhost:<port>` sein, ein `Origin` muss, falls der Browser einen sendet, diese Adresse nennen,
  und `Sec-Fetch-Site: cross-site` oder `same-site` wird abgelehnt. Sonst ist die Antwort 403. Eine
  andere Website, die im selben Browser geöffnet ist, kann einer Seite also kein Formular schicken.
- Er liest `application/x-www-form-urlencoded`, mit `+` als Leerzeichen und `%XX` als einem Byte von
  UTF-8. Andere Kodierungen wie `multipart/form-data` werden mit 415 beantwortet.
- Er liest höchstens 64 KiB. Eine größere `Content-Length` wird mit 413 beantwortet, bevor der Body
  gelesen wird. Ein Body, der vor seiner `Content-Length` endet, wird mit 400 beantwortet, einer, von
  dem 5 Sekunden lang nichts mehr ankommt, mit 408, und `Transfer-Encoding` mit 400.
- Ein fehlendes Feld wird mit 400 und seinem Namen beantwortet, außer der Parameter ist ein
  `Option<&str>`, das dann `None` ist. Ein doppelt angegebenes Feld oder eines, das kein gültiges
  prozentkodiertes UTF-8 ist, wird mit 400 und seinem Namen beantwortet, auch bei einem
  `Option<&str>`.
- Eine Seite ohne `pub fn post` und eine Datei des Ordners beantworten ein Formular mit 405 und
  `Allow: GET`. Eine private `fn post` ist eine gewöhnliche Funktion der Seite, kein Einstiegspunkt.
- Der Status einer Seitenantwort ist einer von 200, 201, 202, 301, 302, 303, 307, 308, 400, 403, 404,
  409, 410, 422, 429, 500 und 503. Der Header `Location` nennt einen Pfad auf diesem Server: Er beginnt
  mit einem einzelnen `/` und enthält nur sichtbare ASCII-Zeichen. Ein Status von 300 bis 399 braucht
  ihn. Eine Seite, die anders antwortet, bekommt 500 mit dem Grund.
- Der Body einer Seitenantwort wird als HTML gesendet.

## Daten speichern

Eine Seite hält Daten in Dateien, mit `std::fs` wie in jedem Rust-Programm. Was sie schreibt, ist bei
der nächsten Anfrage und nach einem Neustart des Servers da. `examples/ablage/` markiert Vorgänge als
erledigt und hält sie in `.daten/erledigt.txt` fest:

```console
$ cd examples/ablage
$ rusterpret serve
```

Öffne http://127.0.0.1:8787/vorgaenge, drücke „Erledigt“ neben A-101, stoppe den Server mit Strg+C,
starte ihn erneut und lade neu: A-101 ist weiterhin erledigt. `vorgaenge.rs` zeigt die Liste und
nimmt das Formular an, `speicher.rs` speichert einen Vorgang. Speichern ist gewöhnliches Rust:

```rust
pub fn erledigen(&self, id: &str) -> io::Result<bool> {
    fs::create_dir_all(&self.ordner)?;
    let sperre = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(self.ordner.join(Self::SPERRE))?;
    sperre.lock()?;
    let mut ids = self.erledigte()?;
    if ids.iter().any(|vorhanden| vorhanden == id) {
        return Ok(false);
    }
    ids.push(id.to_owned());
    let entwurf = self.ordner.join(Self::ENTWURF);
    let mut datei = File::create(&entwurf)?;
    for vorhanden in &ids {
        writeln!(datei, "{vorhanden}")?;
    }
    datei.sync_all()?;
    fs::rename(&entwurf, self.ordner.join(Self::LISTE))?;
    File::open(&self.ordner)?.sync_all()?;
    Ok(true)
}
```

Die Sperre verhindert, dass zwei Anfragen, die gleichzeitig speichern, beide die alte Liste lesen:
Der Server führt jede Anfrage auf einem eigenen Thread aus. Die ganze Liste wird in eine neue Datei
geschrieben und über die alte umbenannt, ein Leser sieht also die alte Liste oder die neue, und ein
Schreiben, das fehlschlägt, lässt die alte Liste, wie sie war. `post` antwortet erst mit
`303 See Other`, wenn das zurückgekehrt ist, und der Server sendet eine Antwort erst, wenn die
Funktion zurückgekehrt ist, der Browser bekommt die Bestätigung also, nachdem der Vorgang gespeichert
ist. Ein zweimal gesendetes Formular speichert seinen Vorgang einmal.

Dasselbe mit `curl`, gestartet in einer Kopie von `examples/ablage`:

```console
$ curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge
HTTP/1.1 303 See Other
...
Location: /vorgaenge?erledigt=A-101

$ cat .daten/erledigt.txt
A-101
$ chmod 555 .daten
$ curl -i -d id=A-102 http://127.0.0.1:8787/vorgaenge
HTTP/1.1 500 Internal Server Error
...
<h1>Nicht gespeichert</h1>
<p>Vorgang A-102 wurde nicht gespeichert: Permission denied (os error 13). Der bisherige Stand ist unverändert.</p>
<p><a href="/vorgaenge">Zur Liste</a></p>
</html>
```

Die 500 kommt von der Seite, die sagt, warum; sie hat kein `X-Rusterpret-Error`, das die Fehler von
Rusterpret selbst kennzeichnet.

Was eine Seite mit Dateien tun kann:

- Lesen und Schreiben: `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`,
  `File::create_new`, `OpenOptions`, `Read`, `Write` und `Seek`, `BufReader`, `BufWriter`,
  `set_len`, `try_clone`, `fs::copy`
- Ordner und Namen: `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`,
  `fs::remove_dir_all`, `fs::rename`, `fs::metadata`, `fs::read_dir` mit dem Namen, dem Pfad, der
  Art und den Metadaten jedes Eintrags, `fs::canonicalize`, `std::env::current_dir`,
  `std::env::set_current_dir`, `std::path::absolute`
- Links, Rechte und Zeiten: `std::os::unix::fs::symlink`, `fs::read_link`,
  `fs::symlink_metadata`, `fs::hard_link`, `fs::set_permissions`, `File::set_permissions`,
  `File::set_times`, `File::set_modified`
- Dauerhaftigkeit und Sperren: `sync_all`, `sync_data`, `File::lock`, `lock_shared`, `try_lock`,
  `try_lock_shared`, `unlock`

Ein Fehler hat den Code und den Text, den das System liefert, wie in einem nativen Programm, und ein
Test vergleicht 35 Fälle mit derselben, von `rustc` gebauten Datei, unter Linux und auf einem Mac.
Die Reihenfolge der Einträge eines Ordners ist die, die das System liefert, und auch natives Rust
verspricht keine, deshalb vergleicht der Test die Namen sortiert. Ein Pfad, der mit einem
Schrägstrich endet, folgt den Regeln des jeweiligen Systems: macOS folgt einem Link vor dem
Schrägstrich, Linux nicht. Alle Dateien und Ordner, die eine Anfrage öffnet, werden geschlossen,
wenn die Anfrage endet.

Der Arbeitsordner einer Seite ist der ausgelieferte Ordner, oder der Ordner der Datei, wenn der
Server eine einzelne Datei ausliefert: `std::env::current_dir` nennt ihn, und `fs::canonicalize` und
`std::path::absolute` liefern Pfade unterhalb davon, wie in einem nativen Programm, das in diesem
Ordner gestartet wurde. `std::env::set_current_dir` wechselt ihn für den Rest der Anfrage in einen
anderen Ordner unterhalb des ausgelieferten Ordners. Die nächste Anfrage beginnt wieder im
ausgelieferten Ordner.

Eine Anfrage, die auf eine Sperre wartet, die eine andere Anfrage oder ein anderes Programm hält,
wartet höchstens 30 Sekunden. Dann endet sie mit 500, `X-Rusterpret-Error: runtime` und einer
Meldung, die die Datei nennt, und das Log des Servers sagt, dass sie aufgegeben hat. `--lock-limit`
setzt ein anderes Limit, siehe [Kommandozeile](#kommandozeile). Eine Seite, die eine Datei sperrt,
die sie über ein anderes `File` schon hält, was in einem nativen Programm ewig warten würde, wird
sofort mit 501 beantwortet.

**Eine Seite erreicht nur die Dateien unterhalb des ausgelieferten Ordners.** Ein relativer Pfad
beginnt bei dem Ordner, den der Server ausliefert, auch für eine Seite in einem Unterordner, oder
beim Ordner der Datei, wenn der Server eine einzelne Datei ausliefert. Ein Pfad, der hinausführt,
mit `..`, als absoluter Pfad oder über einen symbolischen Link, beendet die Anfrage mit 501 und
nennt den Pfad. Er wird nicht mit einem Fehler beantwortet, den ein Programm für die Antwort des
Systems halten könnte. Das gilt für jeden Aufruf oben: Ein Link, den eine Seite anlegt, muss beim
Anlegen ebenfalls in den Ordner führen, eine Kopie, ein harter Link und eine Änderung der Rechte
nehmen nur Pfade darin, und das Lesen eines Links, der hinausführt, mit `fs::read_link` oder
`fs::symlink_metadata`, endet mit 501. Auch das Ziel eines Links, den eine Seite anlegt, darf kein
`..` enthalten, auch wenn es hineinführt: Ein solcher Link führte anderswohin, sobald eine Seite
oder die Schnittstelle ihn oder einen Ordner über ihm verschiebt, deshalb endet die Anfrage mit 501,
und ebenso bei einem harten Link, den eine Seite von einem solchen Link anlegt.
Ein relatives Ziel ohne `..` führt vom Ordner des Links abwärts, ein absolutes nennt einen Ort, und
keines führt nach einem Verschieben hinaus. Ein Link, den du selbst anlegst, darf `..` enthalten,
und ein Link einer Seite darf durch ihn hindurchführen. Führt ein solcher Link nach einem
Verschieben hinaus, wird jeder Zugriff über ihn abgelehnt wie jeder andere Pfad, der hinausführt,
von einer Seite, von der Schnittstelle und vom Compiler. Ein Programm außerhalb von Rusterpret, das
im Ordner arbeitet, folgt dem Link so, wie das System es tut. `fs::read_dir` listet die Namen eines Ordners so
auf, wie das System sie liefert, darunter auch einen Link, der hinausführt. Die Grenze hält auch,
während sich die Ordner auf einem Pfad ändern: Jeder Pfad wird von einem offenen Deskriptor des
ausgelieferten Ordners aus durchlaufen, Ordner für Ordner, und relativ zu dem offenen Ordner
verwendet, der seinen letzten Namen enthält, sodass ein Ordner, der während eines Aufrufs gegen
einen Link anderswohin getauscht wird, den Aufruf nicht hinausführen kann. Der Server liest eine
Datei, die er ausliefert, und die Quelle einer Seite auf dieselbe Weise, sodass auch ein Link, den
eine Seite anlegt, nachdem der Server eine Adresse geprüft hat, die Antwort nicht hinausführen kann.
Der Server liefert keine Datei aus, deren Pfad einen Teil hat, der mit einem Punkt beginnt, Daten in
einem Ordner wie `.daten` kann ein Browser also nicht abrufen.

Solange die Schnittstelle für Programme eingeschaltet ist, erreicht eine Seite nur die Dateien, die
die Schnittstelle erreicht: nur die ausgelieferte Datei, wenn der Server eine einzelne Datei
ausliefert, und sonst keinen Pfad mit einem Teil, der mit einem Punkt beginnt. Andere Pfade werden
dann mit 501 beantwortet, ebenso das Auflisten eines Ordners, der einen solchen Namen enthält, wenn
`fs::read_dir` ihn erreicht, und ein Link zu einem solchen Namen (siehe
[Was eine Seite lesen kann, solange die Schnittstelle eingeschaltet ist](#was-eine-seite-lesen-kann-solange-die-schnittstelle-eingeschaltet-ist)).
`examples/ablage` speichert mit `rusterpret serve`. Eine Seite, die auch über die Schnittstelle
speichern soll, hält ihre Daten in einem Ordner ohne Punkt, den der Server auch an einen Browser
ausliefert.

## Eine Bibliothek von crates.io

Ein Ordner mit einer `Cargo.toml` und einer `Cargo.lock` ist ein Projekt, und seine Seiten dürfen
die Bibliotheken aufrufen, von denen das Projekt abhängt. `research/2026-12-04-first-crate/project/`
ist ein solches Projekt, das die Tests der ersten externen Crate verwenden, in einem Checkout dieses
Repositorys: Seine Seite `index.rs` ruft `strsim` 0.11.1 von crates.io auf.

```rust
pub fn run() -> i32 {
    match strsim::hamming("café", "cafe") {
        Ok(distance) => distance as i32,
        Err(_) => -1,
    }
}
```

```console
$ cd research/2026-12-04-first-crate/project
$ rusterpret serve
rusterpret: preparing the dependencies of /home/you/rusterpret/research/2026-12-04-first-crate/project with cargo ...
prepared the dependencies of /home/you/rusterpret/research/2026-12-04-first-crate/project in 336 ms (ready: strsim 0.11.1)
rusterpret 0.1.49 serving /home/you/rusterpret/research/2026-12-04-first-crate/project
http://127.0.0.1:8787/
$ curl http://127.0.0.1:8787/
1
```

Ändere `"cafe"` zu `"Kanu"`, speichere und lade neu: `3`. `cargo run` desselben Projekts gibt
ebenfalls `1` und `3` aus.

**Wenn der Server auf einem Projekt startet, bereitet er die Abhängigkeiten vor, bevor er seine
Adresse ausgibt.** Er führt `cargo metadata` und `cargo check` der Toolchain von Rusterpret aus,
gegen die Standardbibliothek, die er vorbereitet hat, damit der Compiler die MIR jeder Funktion
einer Abhängigkeit behält. Nichts wird gelinkt, und kein Code einer Abhängigkeit läuft: Der
Interpreter führt ihre MIR aus, wie er die der Seite ausführt. Cargo läuft offline (`--frozen`) mit
deinem Cargo-Home: Es verwendet, was dein eigenes `cargo build` oder `cargo fetch` heruntergeladen
hat, und **Rusterpret lädt nichts herunter**. Fehlt eine Quelle, antwortet die Seite mit 500, der
Meldung von cargo und dem Rat, `cargo fetch` einmal im Projekt auszuführen. Seit 0.1.20 braucht
diese Vorbereitung etwa ein Drittel der Zeit von 0.1.19, 115 bis 118 ms statt 310 bis 315 ms bei
einem späteren Start auf einem Projekt mit einer Crate, weil cargo behält, was der Compiler ihm
gesagt hat; die Tabellen stehen in [`BENCHMARKS.md`](BENCHMARKS.md). Seit 0.1.19 schreibt Rusterpret
`Cargo.lock` dort, wo `cargo run` es schriebe: wenn die Datei fehlt oder nicht zu `Cargo.toml`
passt, und nur, wenn das kein Netz braucht. Das Protokoll sagt es, und `describe` nennt die Datei
unter `dependencies.written`. Seit 0.1.21 gilt das auch für ein Lockfile, das ein Paket nennt, das
niemand mehr braucht: Es verliert dieses Paket, wie `cargo run` es herausnimmt, und ein Lockfile,
das cargo ließe, wie es ist, wird nicht angefasst. Sonst wird im Projekt nichts geschrieben, und was
cargo prüft, bleibt im Cache-Ordner, nicht im Ordner `target` des Projekts.

**Eine Änderung einer Seite bereitet nur die Seite vor.** Eine Änderung von `Cargo.toml`,
`Cargo.lock` oder einer Konfigurationsdatei von cargo bereitet die Abhängigkeiten erneut vor, und
die nächste Anfrage wartet darauf, bis zur Grenze einer Analyse (`--analysis-limit`). An der Grenze
wird sie mit 503 beantwortet, und die Vorbereitung läuft für eine spätere Anfrage weiter. Scheitert
cargo, antwortet die Seite mit 500 und der Meldung von cargo, und der Server liefert weiter aus; die
Abhängigkeiten werden erneut vorbereitet, wenn sich eine dieser Dateien ändert oder der Server
startet. Eine Seite in einem Projekt wird mit der Edition ihres Pakets und den Features kompiliert,
die ihr Paket einschaltet. Die Operation `describe` der Schnittstelle nennt den Zustand der
Abhängigkeiten und ihre Pakete.

**Was Rusterpret ablehnt, bevor `cargo check` läuft.** Was ein Projekt verlangt, entscheidet cargo
selbst: Rusterpret liest den Graphen von `cargo metadata` und den Plan von
`cargo check --unit-graph`, der jede Einheit nennt, die `cargo check` bauen würde, ohne eine zu
bauen, und nie den Text von `Cargo.toml` für sich allein. Es lehnt mit 501 ab:

- ein Build-Skript und ein prozedurales Makro und alles andere, was für deinen Rechner gebaut würde,
  um dort zu laufen, weil `cargo check` es nativ ausführen würde;
- eine andere Quelle als crates.io und deine eigenen Bibliotheken: eine Abhängigkeit aus git oder
  aus einer anderen Registry, eine Pfad-Abhängigkeit außerhalb des ausgelieferten Ordners und ein
  Paket, das `[patch]` oder `[replace]` aus einem Ordner nimmt, siehe
  [Eigene Bibliotheken](#eigene-bibliotheken);
- ein Projekt innerhalb des Workspace eines darüberliegenden Ordners und einen Workspace ohne Paket an seiner Wurzel.

Jede instabile Funktion, die `cargo-features` in einem Manifest verlangt, lehnt cargo selbst ab, in
jeder Schreibweise, weil Rusterpret es mit `-Zallow-features=` startet: Über ein solches Feature
könnte ein Profil den Compiler eine Bibliothek mit nativem Code laden lassen, auch während er nur
prüft. Eine Funktion, die cargo stabilisiert hat, wie `edition2024`, nimmt es an, wie nativ, und eine leere Liste ebenso. Seit
0.1.44 wird ein Projekt, das cargo so ablehnt, mit 501 beantwortet und nicht mit der 500 einer Diagnose,
und die Antwort nennt die Datei. Zwei Dinge müssen dafür gelten: Rusterpret findet die Stelle selbst, indem
es die Manifeste, die cargo für das Projekt liest (sein eigenes, die seiner lokalen Bibliotheken, das, auf das
`package.workspace` zeigt, oder die der Ordner darüber bis zum ersten Workspace), nach `cargo-features`
und die Konfigurationsdateien nach einer Tabelle `unstable` liest; und cargo sagt, dass die Funktion nicht
in der Liste der erlaubten Funktionen steht. Ein Projekt mit einer solchen Zeile, dessen cargo aus einem
anderen Grund scheitert, behält seine 500 und seine Meldung. Seit 0.1.45 wird auch ein Crate einer
Registry, dessen eigenes Manifest eine instabile Funktion von cargo verlangt, darauf gelesen und in
der Antwort genannt, „the manifest of the crate `…`“, auch wo es unter `registry/src` des Cargo-Home
liegt (bis 0.1.44 eine 500 mit der Meldung von cargo). Und seit 0.1.45 wird `rustflags` in einem
Profil, neben `[unstable] profile-rustflags = true` in einer Konfiguration von cargo, was nativ
baut, mit 501 beantwortet, die die Datei nennt; ohne die Freischaltung bleibt es die 500, die auch
`cargo run` gibt. `codegen-backend` und `panic = "immediate-abort"` in einem Profil bleiben eine 500,
wenn eine Konfiguration sie freischaltet: Nativ braucht das erste ein echtes Backend des Compilers,
und `cargo run` lehnt das zweite ohne eine dafür gebaute Standardbibliothek ab.
Unstabile Einstellungen von
cargo, die dasselbe könnten oder den Linker ändern, aus einer Konfiguration oder aus der Umgebung,
sind bei jedem Aufruf abgeschaltet. Cargo liest eine private Kopie genau der `Cargo.toml` und
`Cargo.lock`, die Rusterpret gelesen hat, sodass eine Datei, die geschrieben wird, während cargo
arbeitet, nicht das ist, was cargo prüft. Als letzte Schicht ist der Linker für Build-Skripte und
prozedurale Makros ein Programm, das es nicht gibt, und ein Wrapper von rustc aus einer
Konfiguration wird nicht verwendet.

**Wem das vertraut.** Ohne die Schnittstelle für Programme bereitet Rusterpret die Abhängigkeiten
mit demselben Vertrauen vor wie dein eigenes `cargo build`: mit deiner Umgebung und deiner
Konfiguration von cargo, die weiterhin `[patch]`, `[source]`, `paths` und `include` für
die Vorbereitung setzen kann. Ohne die Schnittstelle erreicht ein Name aus `[env]` eine Seite oder
eine Bibliothek, die mit `env!` oder `option_env!` danach fragt, wie nativ. Ein Name, der mit `RUSTERPRET_` beginnt, ist
für Rusterpret reserviert: Seit 0.1.27 bekommt eine Konfiguration, die einen solchen unter `[env]`
setzt, mit oder ohne `force`, eine 501 mit diesem Namen, mit und ohne Schnittstelle. Seit 0.1.41 gilt dasselbe für eine Variable, über die der
Lader von Programmen, die C-Bibliothek oder eine Shell Code in ein Programm lädt (`LD_*`, `DYLD_*`,
`GCONV_PATH`, `GETCONF_DIR`, `BASH_ENV`, `ENV`, `BASH_FUNC_*`, `SHELLOPTS`, `BASHOPTS`, `PS4`, `IFS`): Das Projekt bekommt eine 501, mit der
Schnittstelle und ohne. Von 0.1.16 bis 0.1.40 lud `LD_PRELOAD` unter `[env]` die Bibliothek, die es
nennt, in den Compiler und in die Prozesse von Rusterpret. Solange die
Schnittstelle eingeschaltet ist, bekommt ein Projekt eine 501, sobald eine Konfiguration von cargo,
die für es gilt, `[env]` setzt, gleich wonach die Seite fragt, und die Antwort nennt keinen Namen,
keinen Wert und keine Datei. Solange die Schnittstelle eingeschaltet ist, schützt es gegen das, was
ein Programm, das sie steuert, oder eine Seite schreiben kann, also die Dateien ohne Punkt im
ausgelieferten Ordner: Sie können `Cargo.toml` schreiben, aber keinen Ordner `.cargo`, cargo bekommt
keine Umgebung außer `PATH`, `HOME` und `TMPDIR`, und eine Einstellung von `[unstable]`, die nicht
wahr oder falsch ist, wird abgelehnt. Die Meldung von cargo erreicht dann weder die Antwort noch das
Protokoll der Schnittstelle, weil cargo die Dateien zitiert, die es liest, auch eine `Cargo.toml`
außerhalb des ausgelieferten Ordners, die eine Pfad-Abhängigkeit nennt; die Antwort nennt die Art
des Fehlers und die Datei im Cache-Ordner, in der du die Meldung findest. Mit `--api` oder
`rusterpret mcp` startet der Server nicht, wenn der ausgelieferte Ordner in seinem Cache-Ordner
liegt oder sein Cache-Ordner im ausgelieferten Ordner unter einem ersten Namen ohne Punkt; unter
einem ersten Namen mit Punkt, wie `.cache`, wenn du deinen Home-Ordner auslieferst, bleibt der Cache
außer Reichweite der Schnittstelle und einer Seite. Er startet auch nicht, wenn der Pfad seines
Cache-Ordners durch einen Ordner oder einen Link im sichtbaren Teil des ausgelieferten Ordners
führt, weil ein Programm dann bestimmen könnte, wohin der nächste Start den Cache legt. Setze dann
`RUSTERPRET_CACHE`. Eine Sitzung des Playgrounds bereitet keine Abhängigkeiten vor und beantwortet
eine `Cargo.toml` als dort nicht unterstützt. Ein Server, der eine einzelne Datei ausliefert, liest
keine `Cargo.toml`. Der Cache-Ordner gehört dem Nutzer, der den Server startet, und gehört nicht
unter den ausgelieferten Ordner: Er enthält die vorbereitete Standardbibliothek und das, was cargo
für ein Projekt behält, darunter die Auskünfte des Compilers, und wer dort schreiben kann, bestimmt,
was eine Seite antwortet. Ohne die Schnittstelle schreibt eine Seite dort mit deinen Rechten, wenn
der Ordner unter dem ausgelieferten liegt.

## Eigene Bibliotheken

Eine Anwendung aus mehreren Rust-Paketen nennt ihre eigenen Bibliotheken mit einem `path`. Ein
Projekt darf das für Bibliotheken unterhalb seines Ordners tun.
`research/2026-12-05-local-library/project/` ist ein solches Projekt: Seine `Cargo.toml` nennt
`mylib = { path = "mylib" }`, und seine Seite ruft eine Funktion daraus auf.

```rust
// mylib/src/lib.rs
pub struct Counter {
    pub start: i32,
}

impl Counter {
    pub fn next(&self) -> i32 {
        self.start + 1
    }
}

pub fn value() -> i32 {
    Counter { start: 0 }.next()
}
```

```rust
// index.rs
pub fn run() -> i32 {
    mylib::value()
}
```

```console
$ cd research/2026-12-05-local-library/project
$ rusterpret serve
$ curl http://127.0.0.1:8787/
1
```

Ändere in `mylib/src/lib.rs` `self.start + 1` zu `self.start + 2`, lass die Seite, wie sie ist,
speichere und lade neu: `2`. `cargo run` desselben Projekts gibt ebenfalls `1` und `2` aus. Dasselbe
gilt über die HTTP API, MCP über HTTP und MCP über die Standardeingabe, wenn ein Programm die Datei
der Bibliothek mit `write` schreibt und `run` aufruft.
`describe` nennt jede lokale Bibliothek unter `libraries` von `dependencies`, mit ihrem Namen, ihrem
Pfad, den Argumenten, mit denen sie übersetzt wird, und den Bibliotheken, die sie benutzt, und die
Einstellungen der Seite unter `page`.

**Eine Änderung einer Bibliothek bereitet die Bibliothek und die Seite vor, ohne cargo.** Cargo
plant die lokalen Bibliotheken, wenn der Server startet und wenn sich `Cargo.toml`, `Cargo.lock`
oder eine Konfigurationsdatei von cargo ändert: Der Plan von `cargo check --unit-graph` gibt jeder
Bibliothek ihre Edition, ihre Features, ihr Profil und ihre Abhängigkeiten. Der Analyseprozess
kompiliert die Bibliothek dann selbst, mit den Argumenten, die `cargo check -v` für dieselbe Einheit
an `rustc` übergibt, was ein Test vergleicht. Jedes Kompilieren gibt der Bibliothek einen neuen
Namen für den Compiler, sodass keine Übersetzung einer früheren Fassung läuft, auch wenn sich nur der
Rumpf einer Funktion unter demselben Namen und derselben Signatur geändert hat. Cargo selbst würde
die beiden nicht unterscheiden: Es benennt ein Pfad-Paket nach seinem Ort, nicht nach seinem Inhalt.
Ob die Bibliothek erneut kompiliert wird, entscheidet der Inhalt der Dateien, die sie liest, sodass
auch eine Datei erkannt wird, deren Zeit zurückgeht. Die Dateien, die eine Bibliothek liest, werden wie die Dateien einer
Seite beobachtet, sodass eine Änderung eines ihrer Module, oder eine Moduldatei, die fehlte und
geschrieben wird, sie bei der nächsten Anfrage erneut vorbereitet.

Was läuft:

- Bibliotheken unterhalb des Ordners des Projekts, die ein relativer Pfad in seiner `Cargo.toml`
  nennt;
- eine Bibliothek, die eine andere lokale Bibliothek verwendet und die ein relativer Pfad in der
  `Cargo.toml` jener Bibliothek nennt;
- ihre Abhängigkeiten von crates.io, ihre Features, wie das Projekt sie einschaltet, ihre Editionen
  2021 und 2024 und das Profil des Projekts mit seinen Überlaufprüfungen.

Ein Test führt ein Projekt mit zwei Bibliotheken, eine der Edition 2021 mit einem Feature und
`strsim` von crates.io, eine der Edition 2024, über den Server und über `cargo run` aus, mit dem
Feature an und aus, einem Überlauf und einem Panic, und vergleicht jede Antwort. In jeder Bibliothek
wird der temporäre Wert eines `if let` so verworfen, wie ihre Edition es bestimmt.

Seit 0.1.18 darf ein absoluter Pfad unterhalb des ausgelieferten Ordners eine Bibliothek auch
nennen, solange die Schnittstelle für Programme ausgeschaltet ist. Eine Bibliothek, die das Projekt
nur unter `[dev-dependencies]` nennt, oder nur unter `[build-dependencies]`, während das Projekt
kein Build-Skript hat, wirkt nicht auf die Seite und bleibt unberührt, wie `cargo run` sie unberührt
lässt. Seit 0.1.21 bleibt eine Bibliothek, die nur für ein anderes Ziel genannt ist, etwa unter
`[target.'cfg(windows)'.dependencies]`, auf dieselbe Weise unberührt, wo 0.1.19 und 0.1.20 für das
Projekt mit 500 antworteten. Eine Bibliothek, die in einem Manifest mit absolutem und in einem
anderen mit relativem Pfad genannt ist, ist seit 0.1.36 ein Paket, wie cargo sie nimmt; vorher antwortete sie mit 501.

Seit 0.1.22 darf die `Cargo.toml` der Seite neben ihrem Paket Mitglieder eines Workspace nennen:
`members`, auch über ein Muster wie `crates/*`, `exclude`, und was `[workspace.package]`,
`[workspace.dependencies]` und `[workspace.lints]` den Mitgliedern geben. Ein Mitglied ist eine
lokale Bibliothek wie jede andere, das Lockfile enthält jedes Mitglied, wie `cargo run` es schreibt,
und einem Mitglied, das unter einem Muster ankommt oder geht, wird bei der nächsten Anfrage gefolgt.
Ein Mitglied, das niemand nutzt, wird nicht gebaut, und sein Build-Skript läuft nicht. Solange die
Schnittstelle für Programme eingeschaltet ist, wird ein Muster mit einem Teil, der mit `*`, `?` oder
einer Menge beginnt, die den Punkt enthält, mit 501 abgelehnt: Die Muster von cargo treffen Namen,
die mit einem Punkt beginnen, die die Schnittstelle nicht erreicht, und keine Antwort darf einem
Programm verraten, ob ein solcher Name da ist. Das übliche `members = ["crates/*"]` antwortet also
mit 501, solange die Schnittstelle eingeschaltet ist; schreiben Sie `members = ["crates/[a-z]*"]`,
das mit und ohne sie läuft, oder nennen Sie die Mitglieder einzeln.

Was mit 501 antwortet, noch nicht unterstützt: ein Workspace ohne Paket an seiner Wurzel oder mit `default-members`, die die Seite auslassen, `default-members` neben der Seite, von denen eines ein Binärziel hat, zwischen denen auch `cargo run` nicht wählen kann (seit 0.1.36 werden andere Mitglieder neben der Seite so gebaut, wie `cargo run` sie baut, und vereinen ihre Features mit denen der Seite), eine `Cargo.toml` einer lokalen Bibliothek von mehr als 16 MiB, eine Bibliothek, die
über einen Link innerhalb des ausgelieferten Ordners erreicht wird, eine Bibliothek, die ein
absoluter Pfad nennt, solange die Schnittstelle für Programme eingeschaltet ist, und wie bisher eine
Bibliothek mit einem Build-Skript oder eine, die ein prozedurales Makro ist, weil cargo oder der
Compiler ihren Code nativ ausführen würden. Ein Pfad, der aus dem ausgelieferten Ordner hinausführt,
direkt oder über einen Link, wird abgelehnt, bevor cargo dort etwas öffnet. Solange die
Schnittstelle für Programme eingeschaltet ist, wird auch eine Bibliothek unter einem Namen mit Punkt
abgelehnt, und eine Ablehnung nennt kein Paket einer lokalen Bibliothek. Eine Seite oder eine
Bibliothek, die mit `env!` oder `option_env!` nach einer Variablen fragt, die cargo für ein Paket
setzt, wie `CARGO_PKG_NAME`, bekommt den Wert, den `cargo run` ihr gibt, und ohne Schnittstelle auch
einen Namen aus `[env]` der Konfiguration von cargo; eine Variable, die cargo und die Toolchain für
den Bau selbst setzen, wie `LD_LIBRARY_PATH`, bekommt eine 501, die sie nennt (die
Namen von macOS sind `DYLD_LIBRARY_PATH` und `DYLD_FALLBACK_LIBRARY_PATH`; der zweite wurde auf
einem Mac mit 0.1.42 ausgeführt, der erste nicht). Eine Frage nach einer Variablen, die Rusterpret
für sich selbst setzt oder liest, `RUSTC_ICE` oder einem der Namen `RUSTERPRET_…`, die das Programm
liest, wird mit 501 beantwortet, die sie nennt, wenn der Analyseprozess sie hat, und mit `None`,
wenn er sie nicht hat (seit 0.1.45; bis 0.1.44 bekam eine Seite `Some("0")` für `RUSTC_ICE`). Seit
0.1.47 gilt dasselbe unter Linux für `MALLOC_ARENA_MAX`, wenn Rusterpret sie für den Analyseprozess
gesetzt hat: Die Frage ist 501, während ein Wert, den du für den Server setzt, ohne die Schnittstelle
wie nativ gelesen wird. Seit 0.1.45 liest ein Crate, das cargo für das Projekt kompiliert,
`RUSTC_WRAPPER`, `RUSTC`,
`CARGO_TARGET_DIR`, `CARGO_ENCODED_RUSTFLAGS`, den Linker des Ziels und ihre Verwandten so, wie
`cargo run` sie in der Umgebung des Servers gibt, und nicht die Werte, die Rusterpret cargo gibt.
Für `PATH` und `RUST_RECURSION_COUNT` ist der Maßstab `cargo run` mit dem cargo der festgelegten
Toolchain, über seinen Pfad gestartet, wie Rusterpret es startet, und nicht über den Proxy von
rustup, der `$CARGO_HOME/bin` vor `PATH` setzt und den zweiten Wert um eins hochzählt;
für ein Crate aus einer Registry ist `RUST_TARGET_PATH` ein leerer Ordner von Rusterpret, und eine
lokale Bibliothek liest es unter Linux wie nativ (siehe Bekannte Grenzen).
Seit 0.1.20 werden
zehn Flags für den Compiler so übernommen, wie `cargo run` sie übernimmt, aus `build.rustflags` oder
`target.<…>.rustflags` in einer Konfiguration von cargo und aus `RUSTFLAGS` und seinen Verwandten in
der Umgebung des Servers: `--cfg`, `--check-cfg`, die Lint-Stufen `-A`, `-W`, `-D`, `-F` und
`--force-warn`, `--cap-lints`, `-C overflow-checks` und `-C debug-assertions`. Jedes andere Flag
bekommt eine 501, die die Einstellung und das Flag nennt, ebenso ein `build.target` für eine andere
Maschine und, solange die Schnittstelle eingeschaltet ist, jedes Flag in der Umgebung des Servers.
Die Stufen von `[lints]` in der `Cargo.toml` des Projekts oder einer Bibliothek, die es kompiliert,
gelten so, wie `cargo run` sie anwendet. `[patch]` und `[replace]` in einer `Cargo.toml` oder einer
Konfiguration von cargo werden abgelehnt, bevor cargo den Ort öffnet, den sie nennen.

Eine früher übersetzte und übernommene Bibliothek bringt ihre Warnungen bei jeder Vorbereitung mit,
in `diagnostics` und im Protokoll des Servers, wie `cargo run` sie jedes Mal zeigt, und die Grenzen
der Diagnosen gelten für die Seite und ihre Bibliotheken zusammen. Seit 0.1.18 kann eine lokale
Bibliothek ein instabiles Merkmal mit `#![feature]` einschalten, wie eine Seite es kann und wie
nativ mit der festgelegten nightly. Bei einer Crate von crates.io antwortet der Compiler `E0725`, und seit 0.1.44
antwortet die Seite mit 501 und nennt die Crate, welches Merkmal es auch ist und was diese Crate sonst
meldet, und sagt nichts darüber, ob sie nativ baut; ein Fehler einer anderen Crate daneben behält die 500.
Vorher war es die 500 einer Diagnose.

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

Das ist Version 0.1.49. 0.0.1 war der erste vollständige Weg von einer echten `.rs`-Datei zu einer
Antwort im Browser, für einen bewusst winzigen Teil der Sprache. 0.0.2 machte diesen Weg korrekt und
verlässlich. 0.0.3 führte zum ersten Mal gewöhnliches Rust aus: deine eigenen Datentypen, Module und
die Standardbibliothek. 0.1.0 war die erste Version mit einem belegten Meilenstein: Ihre Arithmetik
wurde mit nativem Rust verglichen, auf 25,456 Randfällen, bei denen nichts abwich, und auf den 70
eigenen Testdateien des Compilers für Arithmetik, von denen 66 wie die nativen Programme enden und
vier als nicht unterstützt gemeldet werden. Seit 0.1.0 wickelt eine Panic den Stack ab wie in
nativem Rust: `catch_unwind` fängt sie ab, und Destruktoren laufen. 0.1.1 härtete diese Version.
0.1.2 brachte eine Schnittstelle für Programme: einen MCP-Server und eine HTTP-API. 0.1.3 korrigiert
den Interpreter dort, wo er Funktionen aufruft, unter anderem Fehler, die falsche Ergebnisse
lieferten, die schlimmsten davon bei einer Closure, die als Funktionszeiger verwendet wird, und bei
einem Trait-Objekt, das in seinen zweiten Supertrait umgewandelt wird. Es lässt eine Anfrage
beginnen und enden wie einen Prozess, und es führt gewöhnliche Bibliotheksaufrufe aus, die 0.1.2
abgelehnt hat, etwa `collect` in ein `Result` und die Suche in einem langen Text. 0.1.4 schickt die
übersetzten Bibliotheksfunktionen einer Seite einmal an den Server statt bei jeder Vorbereitung,
vergleicht 22,400 Aufrufe mit nativem Rust und beantwortet `std::process::exit`, die Prozessnummer
und die Texte von Systemfehlern. 0.1.5 lässt eine Seite ein Formular mit eigenem Status und einer
Weiterleitung beantworten. 0.1.6 lässt eine Seite Daten in Dateien unterhalb ihres Ordners behalten,
sodass das, was ein Formular schickt, nach einem Neustart des Servers noch da ist. 0.1.7 bereitet
eine zweite Plattform vor: Es beantwortet, was die Standardbibliothek von macOS vom System verlangt,
unter anderem ihre Aufrufe für Dateien, und es misst eine frische Installation Schritt für Schritt.
0.1.8 ändert die Stellen, die eine Prüfung auf einem Mac gefunden hat: Eine Adresse findet eine
Datei nur in der Schreibweise, die in ihrem Ordner steht. 0.1.9 lässt eine Seite einen Ordner
auflisten, eine Datei kopieren, nach ihrem Arbeitsordner und nach kanonischen Pfaden fragen, Rechte
setzen und Links anlegen und lesen, alles unterhalb des ausgelieferten Ordners, und es beendet das
Warten auf eine Dateisperre nach einem Limit. 0.1.10 liest jeden Zweig, den die Standardbibliothek
nimmt, weil Rusterpret sie in der Form vorbereitet, die sie für Miri hat, und korrigiert den einen,
den eine Seite ohne einen Fehler sah: die Zeile, die eine Panic in einigen Funktionen der Bibliothek
nennt. Es behält außerdem jede Zeile, die eine Seite ausgibt, wo seit 0.1.0 eine Zeile verloren
ging, die wie ein Hinweis des Panic-Hooks begann, und unter macOS gibt es `remove_dir_all` das
native Ergebnis, wenn ein Ordner getauscht wird. 0.1.11 verwendet jeden Pfad einer Seite dort, wo er
geprüft wurde, über offene Ordner, sodass ein Ordner, der während eines Aufrufs gegen einen Link
getauscht wird, den Aufruf nicht aus dem ausgelieferten Ordner hinausführen kann, was mit 0.1.10 bei
20 von 22 Aufrufen gelang. Es lässt eine Seite ihren Arbeitsordner wechseln und die Zeiten einer
Datei setzen. 0.1.12 tut dasselbe für die Operationen der Schnittstelle für Programme, für die
Dateien, die der Server ausliefert, für die Quelle einer Seite und für die Dateien, aus denen eine
Seite kompiliert wird, solange die Schnittstelle eingeschaltet ist, sodass eine Seite wieder Links
anlegen und verschieben darf, solange die Schnittstelle eingeschaltet ist. 0.1.13 bringt einen
Playground: einen Editor und eine Vorschau einer Seite im Browser, mit einer eigenen Sitzung für
jeden Tab, auf dem Rechner, der ihn ausführt. Mit 0.1.14 können Codex und Claude Code es über MCP
steuern: Wie, zeigt ein Abschnitt am Anfang dieser README, und das Repository enthält einen Eintrag
für die MCP Registry und ein Plugin für Claude Code. 0.1.15 führt Seiten aus, die eine Bibliothek
von crates.io aufrufen: Ein Ordner mit einer `Cargo.toml` und einer `Cargo.lock` ist ein Projekt,
cargo bereitet seine Abhängigkeiten vor, ohne ihren Code auszuführen, und der Interpreter führt sie
aus. 0.1.16 gibt einem Assistenten die Warnungen und Diagnosen des Compilers als Daten und die Regel
der Parameter einer Seite vor seiner ersten Seite. 0.1.17 führt Seiten aus, deren Projekt eigene
Bibliotheken mit einem Pfad nennt: Die Änderung einer Funktion einer solchen Bibliothek gibt bei der
nächsten Anfrage das neue Ergebnis. Außerdem lehnt es ab, was ein natives Programm außerhalb der
Funktionen ausführt, die es aufruft, etwa eine Funktion in `.init_array`, Assembler, einen festen
Symbolnamen oder eine native Bibliothek, die die Toolchain nicht nennt. Es ist weiterhin ein
Entwicklungswerkzeug für eine einzelne Maschine, und die Liste dessen, was es noch nicht ausführen
kann, steht weiter unten.

## Was 0.1.49 ausführen kann

Rusterpret 0.1.49 interpretiert gewöhnliches Rust. Eine Seite ist eine `.rs`-Datei mit den Modulen,
die sie deklariert.

| Bereich | In 0.1.49 unterstützt |
| --- | --- |
| Typen | alle Ganzzahltypen, `f32`, `f64`, `bool`, `char`, Tupel, Arrays, Slices, `&str`, Referenzen, rohe Zeiger, Funktionszeiger aus Funktionen und aus Closures |
| Eigene Typen | Structs, Enums mit Daten, Unions, `impl`-Blöcke, Traits mit Standardmethoden, assoziierte Typen und Konstanten, Generics, Trait-Objekte (`dyn`), Operatorüberladung, `Drop` |
| Ausdrücke | jeder Operator, `as`-Casts, `match` mit Bereichen, Guards und Bindungen, `if let`, `let else`, Closures aller drei Arten, `?` |
| Kontrollfluss | `if`, `loop`, `while`, `for` über jeden Iterator, `break` und `continue` mit Labels, vorzeitiges `return`, `async fn` und `.await` mit einem in der Seite geschriebenen Executor |
| Panics | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` und `take_hook`, Destruktoren während des Unwindings, `std::thread::panicking()`, `#[track_caller]` und `Location::caller()` |
| Standardbibliothek | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, auch für Trait-Objekte und Slices, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, Iteratoren und ihre Adapter, `collect` in `Result` und `Option`, Sortieren, Suchen, auch in langen Texten, Parsen von Zahlen, die mathematischen Funktionen von `f64` und `f32`, `format!` mit jeder Option, `print!` und `println!` (ins Log des Servers), `Instant` mit einer eigenen Uhr, die nie zurückgeht, `SystemTime`, Statics, `thread_local!` mit und ohne Destruktoren, `std::thread::current()`, `std::alloc::System`, ein `#[global_allocator]` der Seite, einer lokalen Bibliothek oder einer Crate von crates.io, Atomics, `Mutex` und `OnceLock` auf einem Thread, `std::process::exit` (beantwortet mit 500 und dem Exit-Code), `std::process::id()`, `is_terminal()`, `io::Error` mit dem Text eines Systemfehlers |
| Threads | unter Linux, ab 0.1.47: `std::thread::spawn`, `Builder` mit einem Namen und einer Stackgröße, `scope`, `join`, `park` und `unpark`, `yield_now`, `Mutex` und `RwLock` zwischen Threads mit Vergiftung, `Condvar`, `Barrier`, `Once` und `OnceLock`, die Kanäle von `std::sync::mpsc`, Atomics und `thread_local!`-Werte jedes Threads. Die Threads einer Anfrage wechseln sich in dem einen Interpreter ab, siehe [Threads](#threads). Ab 0.1.48 auch, was auf eine Zeit wartet, mit oder ohne Threads: `thread::sleep`, `park_timeout`, `recv_timeout`, `Condvar::wait_timeout` und `wait_timeout_while`, bis zu 10 Sekunden Warten in einer Anfrage, und `available_parallelism`, das 1 antwortet. Nicht unter macOS |
| Dateien | unterhalb des ausgelieferten Ordners: Lesen, Schreiben, Anhängen, Positionieren, Kopieren, Anlegen und Entfernen von Dateien und Ordnern, Auflisten von Ordnern, Umbenennen, Metadaten, kanonische Pfade, der Arbeitsordner und sein Wechsel, Rechte, die Zeiten einer Datei, symbolische und harte Links (ein Link, den die Seite anlegt, auch als harter Link eines Links, enthält kein `..` in seinem Ziel), `sync_all`, `File::lock` mit einem Limit für das Warten, mit den Fehlern des Systems, siehe [Daten speichern](#daten-speichern). Unter macOS wurden sie auf einem Mac mit dem Beispiel zum Speichern und den Tests von 0.1.8 bis 0.1.10 geprüft und mit 86 der 90 Tests von 0.1.11, vor und nach seiner Veröffentlichung |
| Unsafe-Code | rohe Zeiger, `transmute`, Unions, `Box::into_raw`, 22 Funktionen aus `std::arch::x86_64` für SSE2. Undefiniertes Verhalten wird nicht erkannt |
| Mehrere Dateien | `mod name;` neben der Seite, verschachtelte Modulordner (`outer.rs` mit `outer/inner.rs` oder `tree/mod.rs`), `include_str!` |
| Bibliotheken | die Abhängigkeiten, die eine `Cargo.toml` und eine `Cargo.lock` im ausgelieferten Ordner nennen, von crates.io und schon im Cargo-Home, ohne Build-Skripte und prozedurale Makros, siehe [Eine Bibliothek von crates.io](#eine-bibliothek-von-cratesio), und deine eigenen Bibliotheken unterhalb dieses Ordners, siehe [Eigene Bibliotheken](#eigene-bibliotheken). Ausgeführt mit `strsim` 0.11.1 und mit lokalen Bibliotheken der Editionen 2021 und 2024. Mit 501 abgelehnt: eine lokale Bibliothek, die über einen Link erreicht wird, ein Workspace mit Mitgliedern, `panic = "abort"` im Profil; `[lints]` in einer `Cargo.toml`, Flags für den Compiler, `[patch]` und `[replace]`; `#![feature]` in einer Crate von crates.io gibt `E0725`; die Crate `libc` und mit ihr jede Crate, die sie nutzt, wird wegen ihres Build-Skripts abgelehnt |
| Einstiegspunkt | `pub fn run`, mit Parametern von Ganzzahltypen bis 128 Bit, `bool`, `&str` oder `Option<&str>`, mit Rückgabe einer Ganzzahl, `String`, `&'static str` oder einer Seitenantwort, also eines Structs mit `status`, `location` und `body`. `pub fn post` für ein Formular, mit denselben Regeln |
| Ergebnisse | eine Ganzzahl als reiner Text, Text als HTML, eine Seitenantwort mit eigenem Status und `Location` |

Ergebnisse, Text und Panic-Meldungen werden in den Tests mit denselben, nativ kompilierten Dateien
verglichen. Jede Zeile dieser Tabelle ist durch einen solchen Test abgedeckt, in den Formen, die die
Testprogramme verwenden. Das ist nicht jede Form, die die Sprache kennt: Vor 0.1.3 wurden
Funktionszeiger mit Funktionen getestet und nie mit Closures, und eine als Funktionszeiger verwendete
Closure lieferte falsche Ergebnisse, ebenso ein Trait-Objekt, das in seinen zweiten Supertrait
umgewandelt wurde (siehe das [Changelog](CHANGELOG.md)). Seit 0.1.4 werden die Aufrufe als Katalog
verglichen: 20 Arten von Aufrufen mit 10 Argumentlisten und 28 Typen.

Was ein Programm erreicht und Rusterpret nicht ausführen kann, wird **ausdrücklich gemeldet**, statt
falsch ausgeführt zu werden. Die Antwort ist HTTP 501 und nennt es:

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::chown`, which is not supported yet
```

Noch nicht unterstützt: Dateien außerhalb des ausgelieferten
Ordners, der Eigentümer einer Datei, die Umgebung, Prozesse und Sockets, drei Dinge unter macOS (Threads,
alles, was auf eine Zeit wartet, also `sleep`, `park_timeout`, `recv_timeout` und
`wait_timeout`, und `available_parallelism`), `async`-Closures,
Crates mit einem Build-Skript oder einem prozeduralen Makro, Workspaces ohne Paket an ihrer Wurzel, Crates aus
git oder aus einer anderen Registry als crates.io, fremde Funktionen, Inline-Assembler,
Vektoroperationen über die hinaus, die die Bibliothek für Text verwendet, `f16`, `f128` und die
Fast-Math-Intrinsics. Schon bei der Vorbereitung der Seite abgelehnt, in der Seite, einer lokalen
Bibliothek oder einer Crate von crates.io gleichermaßen: eine Funktion, die der Lader des Systems
vor oder nach `main` ausführt, weil ein Static sie in `.preinit_array`, `.init_array` oder
`.fini_array` legt (auf macOS `__mod_init_func` und `__mod_term_func`, auf einem Mac mit 0.1.42
für eine Seite und eine lokale Bibliothek ausgeführt, nicht für eine Crate von crates.io), oder
seit 0.1.30 in `.ctors` oder `.dtors`, die nur manche Linker ausführen, Assembler mit
`global_asm!`, eine nackte Funktion und ein `asm!` irgendwo im Code, weil sein Text nicht gelesen
wird, und eine Funktion oder ein Static, die unter einem festen Symbolnamen mit `#[no_mangle]` oder
`#[export_name]` exportiert werden und nativ an die Stelle einer Funktion der C-Bibliothek treten
können, und eine native Bibliothek, die mit `#[link(name = …)]` genannt wird und die keine Crate der
Toolchain nennt, oder eine einer anderen Art oder mit einem Modifikator als bei der Toolchain, deren
Initialisierer der Lader ausführen würde, und ein Item, das von Hand mit
`#[rustc_std_internal_symbol]` gekennzeichnet ist, außerhalb von `#[global_allocator]`. Unter macOS
werden `pthread` und `dl` wie unter Linux übernommen, und `util` wird mit 501 abgelehnt, obwohl
cargo es dort nativ linkt (auf einem Mac mit 0.1.42 ausgeführt).

## So funktioniert es

1. Rusterpret liest die Datei der angefragten Seite und behält einen Snapshot ihres Inhalts.
2. Das Frontend des Rust-Compilers läuft in einem eigenen Analyseprozess, den Rusterpret startet und
   behält: Parsen, Typprüfung, Borrow-Prüfung. Rusterpret linkt den Compiler als Bibliothek
   (`rustc_driver`). Objektcode wird nicht erzeugt.
3. Ausgehend von `run`, und bei einer Seite, die ein Formular annimmt, auch von `post`, fragt der
   Analyseprozess den Compiler nach der MIR jeder Funktion, die die Seite erreichen kann, mit
   eingesetzten generischen Argumenten. Dazu gehören die Funktionen der
   Standardbibliothek, die Rusterpret bei seinem ersten Start mit ihrer MIR vorbereitet hat.
4. Die MIR wird in Rusterpret-eigene Instruktionen übersetzt. Sie arbeiten auf Bytes: Größen,
   Feld-Offsets und das Layout von Enums sind die des Compilers. Der Analyseprozess behält die
   übersetzten Funktionen der Standardbibliothek für die nächste Vorbereitung derselben Seite und
   schickt die Instruktionen und die Konstanten an den Server zurück. Behaltene
   Bibliotheksfunktionen werden nur einmal geschickt: Nach der ersten Vorbereitung einer Seite
   folgen nur noch die, die hinzugekommen sind.
5. Der eigene Interpreter von Rusterpret führt sie im Server aus, in einem Speicherblock pro Anfrage
   mit Konstanten, einem Stack und einem Heap.
6. Das Ergebnis wird als HTTP-Antwort gesendet: eine Ganzzahl als reiner Text, Text als HTML, eine
   Seitenantwort mit ihrem Status, ihrem Header `Location` und ihrem Body als HTML.

Für Nutzercode führt der Server nie `cargo run` aus, startet nie ein erzeugtes natives Programm und
verwendet nie Miri. Die Standardbibliothek wird wie Nutzercode interpretiert. Was der Interpreter
selbst bereitstellt (Allokation, auch für den Allokator der C-Bibliothek, die Meldung einer Panic und
das Unwinding danach, Intrinsics, mathematische Funktionen, Zufallsbytes, Standardausgabe, die Uhr, die
Dateien unterhalb des ausgelieferten Ordners und das, was die Laufzeitumgebung der Bibliothek vor und
nach `main` tut), ist im Changelog aufgeführt.

### Live-Reload

Bei jeder Anfrage liest Rusterpret die Datei der Seite und vergleicht ihren Inhalt mit dem Inhalt, den
es zuletzt für diese Datei vorbereitet hat. Nur neuer Inhalt wird erneut vorbereitet. Die vorbereiteten
Instruktionen werden für jede folgende Anfrage wiederverwendet. Eine fehlerhafte oder nicht unterstützte
Datei merkt sich Rusterpret auf dieselbe Weise, damit sie nicht bei jeder Anfrage neu analysiert wird.

Jede Seite wird für sich vorbereitet. Während eine Seite analysiert wird, antworten die vorbereiteten
Seiten weiter, und Anfragen nach demselben neuen Inhalt warten auf eine gemeinsame Vorbereitung.

Eine Seite kennt die Dateien, aus denen sie gebaut wurde: ihre Module, die Dateien, die sie
einbindet, und die Moduldateien, die der Compiler gesucht und nicht gefunden hat. Ändert sich eine
davon oder taucht eine auf, wird die Seite erneut vorbereitet, und ebenso jede andere Seite, die sie
verwendet. Ändert sich eine davon, während die Seite vorbereitet wird, bekommt die Anfrage, die die
Vorbereitung gestartet hat, deren Ergebnis, und die Anfragen, die darauf gewartet haben, teilen sich
eine neue Vorbereitung.

Sechs Antwort-Header machen das sichtbar:

| Header | Bedeutung |
| --- | --- |
| `X-Rusterpret-Version` | Zähler der vorbereiteten Dateiinhalte seit dem Start des Servers |
| `X-Rusterpret-Prepared` | `fresh`, wenn diese Anfrage den Inhalt vorbereitet hat, `shared`, wenn sie auf die Vorbereitung einer anderen Anfrage gewartet hat, sonst `reused` |
| `X-Rusterpret-Error` | die Art des Fehlschlags: `diagnostic`, `unsupported`, `runtime` oder `compiler`. Fehlt bei Erfolg |
| `X-Rusterpret-Error-Kind` | was geschehen ist, bei einem Fehlschlag: `panic`, `overflow`, `index` und die anderen Arten des Glieds `error`, siehe [Die Operationen](#die-operationen). Seit 0.1.23 |
| `X-Rusterpret-Steps` | ausgeführte Interpreterschritte dieser Anfrage |
| `X-Rusterpret-Hidden` | die `.html`-Datei, die eine gleichnamige `.rs`-Datei verdeckt |

### Antworten

| Situation | Status | Body |
| --- | --- | --- |
| Zahl | 200 | die Zahl als reiner Text, zum Beispiel `16` |
| Text | 200 | der Text als HTML |
| Seitenantwort | ihr Status | ihr Body als HTML, mit `Location`, falls sie eine hat |
| Andere Datei eines Ordners | 200 | die Datei, mit dem Typ ihrer Endung |
| Ordner ohne abschließenden `/` | 301 | `Location` mit dem `/` |
| `x` mehrfach angegeben oder kein `i32`, oder es fehlt, obwohl `run` es erwartet | 400 | was an `x` falsch ist |
| Keine Seite und keine Datei für die Adresse, eine `.rs`-Quelle, eine Datei oder ein Ordner mit einem Punkt am Anfang des Namens | 404 | welche Dateien gesucht wurden |
| Andere Methode als `GET` und `POST` | 405 | `Allow: GET, POST` |
| Ein Formular für eine Seite ohne `pub fn post` oder für eine Datei | 405 | `Allow: GET` |
| Ein Formular von einem anderen Host oder Origin | 403 | kurzer Hinweis |
| Ein Formular, das nicht `application/x-www-form-urlencoded` ist | 415 | kurzer Hinweis |
| Ein Formular größer als 64 KiB | 413 | kurzer Hinweis |
| Ein Formularfeld fehlt, ist mehrfach angegeben oder passt nicht zu seinem Typ | 400 | was an dem Feld falsch ist |
| Anfragekopf begonnen, aber nach 5 Sekunden nicht vollständig | 408 | kurzer Hinweis |
| Anfragekopf größer als 8 KiB | 431 | kurzer Hinweis |
| Datei kompiliert nicht | 500 | die Diagnose des Compilers, unverändert bis 128 KiB, wie JSON sie zählt |
| Eine nicht abgefangene Panic (Überlauf, Index, `unwrap`, `panic!`) oder ein erreichtes Limit | 500 | Funktion, Position und die Meldung, die natives Rust ausgeben würde |
| Das Programm hat etwas erreicht, das Rusterpret noch nicht ausführen kann | 501 | was erreicht wurde |
| Datei nicht lesbar | 500 | der Grund |
| Eine Crate von crates.io schaltet `#![feature]` ein, oder ein Manifest oder eine Konfiguration, mit der das Projekt gebaut wird, verlangt eine instabile Funktion von cargo, und cargo scheitert (seit 0.1.44; vorher eine 500) | 501 | die Crate oder die Datei, die sie verlangt |
| Eine Seite, ein Modul oder eine Bibliothek bindet eine benannte Pipe, einen Socket oder ein Gerät ein (seit 0.1.28) | 501 | die Datei. Der Compiler würde an ihr warten oder sie ohne Ende lesen |
| Gültiges Rust außerhalb des unterstützten Teils | 501 | Position und Konstrukt |
| Der Analyseprozess ist ausgefallen (Compiler-Panic, Abbruch, von außen beendet) | 503 | was passiert ist. Die nächste Anfrage startet einen neuen Analyseprozess |
| Eine Datei von cargo, die cargo selbst nicht lesen kann: ein Ordner an der Stelle einer Konfiguration oder von `Cargo.lock`, ein Syntaxfehler, eine Datei ohne Leserecht | 500 | der Pfad und cargos Grund, so wie `cargo run` scheitert |
| Eine Datei von cargo, die Rusterpret bewusst nicht annimmt: eine benannte Pipe oder eine andere Sonderdatei, eine Datei über 16 MiB, `paths` in einer Konfiguration, eine Datei, die eine Konfiguration mit `include` einbindet und die eine Pipe oder größer als 16 MiB ist, mehr als 64 solcher Dateien, hinter der Schnittstelle eine eingebundene Datei außerhalb des ausgelieferten Ordners aus einer Konfiguration darin und eine eingebundene Datei darin, die über einen Link erreicht wird oder einen zweiten Namen hat, ein Wert einer Konfiguration, der einen Zeilenumbruch enthält, `resolver.lockfile-path` und `build.build-dir`, eine Verzeichnisquelle mit etwas, das keine Datei ist | 501 | die Datei oder die Einstellung und der Grund |
| Eine Konfiguration von cargo über dem Cache-Ordner verhindert die Vorbereitung der Standardbibliothek | 501 | die Datei oder der Schlüssel und der Ausweg, siehe [Bekannte Grenzen](#bekannte-grenzen-von-0149). Die nächste Anfrage bereitet sie erneut vor |
| Etwas im Ordner eines Projekts im Cache-Ordner ist ein Link oder von anderer Art als das, was Rusterpret dort anlegt, oder ein Link oder eine Datei steht, wo der Ordner eines Laufs hingehört (seit 0.1.49) | 503 | der Pfad und dass du es entfernst. Nichts wird geschrieben, siehe [Bekannte Grenzen](#bekannte-grenzen-von-0149) |
| Ein Aufruf von cargo lief länger als `--cargo-limit` | 503 | die Frist. Die nächste Anfrage bereitet erneut vor |
| Ein anderer Prozess hält die Vorbereitung der Standardbibliothek länger als `--cargo-limit` (seit 0.1.32) | 503 | die Frist. Die nächste Anfrage versucht es erneut und nimmt die Bibliothek, die der andere Prozess vorbereitet hat |
| Die Standardbibliothek wird nach einem Start ohne sie noch vorbereitet, und die Anfrage hat `--analysis-limit` gewartet (seit 0.1.32) | 503 | die Frist. Die Vorbereitung läuft weiter, und die Anfragen teilen sie |
| Die Vorbereitung hat länger gedauert als ihre Frist | 503 | die Frist, wie lange die Anfrage auf einen freien Analyseprozess gewartet hat und wie lange die Analyse lief, oder dass kein Analyseprozess frei wurde, und wie man die Frist ändert. Ein beendeter Analyseprozess wird für die nächste Anfrage ersetzt |

Eine Verbindung, die nie etwas sendet, wird ohne Antwort geschlossen. Browser öffnen solche Verbindungen
vorab.

Nach einer Korrektur funktioniert dieselbe Adresse wieder, ohne Neustart. Ein Ausfall des
Analyseprozesses beendet nie den Server: Vorbereitete Seiten antworten weiter, und der fehlgeschlagene
Inhalt wird von der nächsten Anfrage erneut analysiert.

Eine Vorbereitung darf 30 Sekunden dauern: das Warten auf einen freien Analyseprozess, von denen
höchstens vier gleichzeitig laufen, und die Analyse zusammen. Hat der Analyseprozess bis dahin nicht
geantwortet, beendet Rusterpret ihn. Die wartende Anfrage und jede Anfrage, die mit ihr gewartet
hat, bekommen dieselbe 503, die sagt, wie lange die Anfrage gewartet hat und wie lange die Analyse
lief. Andere Seiten antworten weiter, und die nächste Anfrage startet eine neue Analyse.
`--analysis-limit` setzt eine andere Frist. Die Messungen hinter den 30 Sekunden stehen in
[`BENCHMARKS.md`](BENCHMARKS.md).

Seit 0.1.27 antwortet ein Analyseprozess, bevor der Compiler seine Sitzung abgebaut hat. Die
nächste Anfrage, die diesen Prozess nimmt, wartet zuerst auf den Abbau, höchstens eine Sekunde;
ein Prozess, der bis dahin nicht fertig ist, wird beendet, die Ausgabe des Servers nennt den
Abbau, und die Anfrage geht an einen neuen Analyseprozess. Mit `--analysis-limit` von 1 Sekunde
kann dieses Warten die Anfrage in das 503 der Grenze bringen.

Seit 0.1.28 wird ein Crate, das cargo neu kompiliert, neu übersetzt: Ein Analyseprozess merkt sich
den Hash, den der Compiler jedem Crate gibt, und verwirft, was er für eine Seite behalten hat, wenn
ein Crate einen anderen hat. Von 0.1.15 bis 0.1.27 antwortete eine solche Seite mit dem alten Code
des Crates, bis der Server neu startete. Ohne die Schnittstelle wartet ein Crate, das eine benannte
Pipe einbindet, in cargo, wie nativ, bis `--cargo-limit` und bekommt seine 503.

### Laufzeitfehler und Limits

Arithmetik wird genauso geprüft wie in einem Debug-Build von Rust, weil die Prüfungen derselbe Code
sind. Eine nicht abgefangene Panic beendet die Anfrage, nicht den Server, nachdem die Destruktoren auf
ihrem Weg gelaufen sind:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Über die Schnittstelle kommt derselbe Fehler als Daten, mit seiner Art, seinem Ort und der
Aufrufkette: das Glied `error`, siehe [Die Operationen](#die-operationen).

Jede Anfrage darf höchstens 100,000,000 Schritte ausführen, höchstens 1,000 Aufrufe verschachteln sowie
einen Stack von 4 MiB und einen Heap von 64 MiB nutzen. Ein außer Kontrolle geratenes Programm wird mit
einer klaren Meldung gestoppt, und der Server bleibt erreichbar. Auf der Linux-Testmaschine ist das
Schrittlimit nach etwa 0.5 Sekunden erreicht.

Dieses Budget gehört zur laufenden Seite und wird in Schritten gezählt. Das Warten auf eine
Dateisperre zählt keine Schritte, weil die Seite während des Wartens keine Arbeit tut, und hat ein
eigenes Limit in Zeit: 30 Sekunden, oder `--lock-limit`. Auch das Warten auf eine Zeit zählt keine
Schritte und hat ein festes Limit, 10 Sekunden in einer Anfrage, siehe [Threads](#threads). Die
Frist einer Analyse gehört zur Vorbereitung der Seite und wird in Zeit gemessen.

### Threads

Ab 0.1.47 darf eine Seite unter Linux Threads starten. Es sind Threads des Interpreters, nicht des
Systems: Alle Threads einer Anfrage laufen in der einen Maschine dieser Anfrage, einer nach dem
anderen. Ein Thread läuft, bis er wartet (auf eine Sperre, eine `Condvar`, einen Kanal, ein `join`,
`park`), bis er abgibt (`yield_now`, `spin_loop`) oder bis er endet, und dann geht der nächste
weiter, der laufen kann. An keiner anderen Stelle wird ein Thread unterbrochen. Zwei Anfragen an
dieselbe Seite mit derselben Eingabe nehmen also denselben Weg, mit derselben Zahl von Schritten,
und was eine Seite berechnet, hängt nicht von einem Wettlauf ab.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

pub fn run(x: u64) -> u64 {
    let sum = Arc::new(Mutex::new(0));
    let workers: Vec<_> = (1..=4)
        .map(|part| {
            let sum = Arc::clone(&sum);
            thread::spawn(move || *sum.lock().unwrap() += part * x)
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    *sum.lock().unwrap()
}
```

Die Schritte aller Threads zählen gegen das eine Limit der Anfrage, und ihr Speicher ebenso: Der
Stack eines gestarteten Threads hat 2 MiB, oder was `Builder::stack_size` verlangt, und wird von den
64 MiB des Heaps genommen. Mit dem Standard-Stack hält eine Anfrage also 31 Threads zugleich, und
nur eine Seite, die kleinere Stacks verlangt, erreicht das andere Limit, 256 Threads, die nicht
geendet haben. Wo der Speicher oder diese Zahl aufgebraucht ist, scheitert `spawn` so wie auf einem
System an seiner Grenze, mit `Os { code: 11, kind: WouldBlock, .. }`. Ein Programm, das diesen
Fehler behandelt, macht mit weniger Threads weiter, und eines, das `thread::spawn` verwendet, gerät
in Panik: Eine Seite, die 400 Threads startet, die alle warten, zählt nativ 400 und hier 31
gestartete. Ergebnisse werden mit nativem Rust verglichen, wo das Programm sie festlegt: was ein
Thread an `join` zurückgibt, was eine Sperre, ein Kanal oder ein Atomic am Ende hält.

Fünf Dinge weichen von einem nativen Programm ab, und jedes ist eine Grenze dieser Version:

1. **Ein Thread, der wartet, ohne es zu sagen, bekommt nie seine Antwort.** Eine Schleife wie
   `while !flag.load(Ordering::SeqCst) {}` wartet auf einen anderen Thread ohne Systemaufruf, ohne
   `yield_now` und ohne `spin_loop`. Nativ setzt der andere Thread das Flag inzwischen. Hier läuft
   er nie, und die Anfrage endet am Schrittlimit mit 500. Sie scheitert; sie berechnet nie einen
   falschen Wert. Mit `std::hint::spin_loop()` oder `thread::yield_now()` in der Schleife läuft sie
   wie nativ.
2. **Ein Stack-Limit kann früher kommen als nativ.** Der Stack eines Threads hat die Größe, die er
   nativ hat, aber ein Frame des Interpreters ist nicht der Frame der kompilierten Funktion. Eine
   tiefe Rekursion in einem Thread kann mit `stack limit of 2 MiB exceeded` enden, wo der native
   Thread noch Platz hat, nie umgekehrt.
3. **Wenn der erste Thread endet, werden die anderen fallen gelassen.** Nachdem `run`
   zurückgekehrt ist, laufen gestartete Threads nur weiter, solange das Ende der Anfrage auf einen
   von ihnen wartet. Ein Thread, auf dessen Ende niemand gewartet hat, hält an, wo er stand, und was
   er später getan hätte, geschieht nicht, wo er nativ vielleicht weitergelaufen wäre. Nach `exit`
   in einem beliebigen Thread und nach einem Fehler im ersten Thread werden die anderen sofort
   fallen gelassen, und die Antwort ist dieser Exit oder dieser Fehler. Der Thread, der `exit`
   aufgerufen hat, wird wie nativ geschlossen: Seine thread-lokalen Werte werden fallen gelassen,
   und was im Puffer der Standardausgabe stand, wird geschrieben. Wo das Ende einer Anfrage eine
   Sperre braucht, die ein fallen gelassener Thread hält, hängt das native Programm, weil dieser
   Thread sie nie freigibt. Hier endet eine Anfrage, die zurückgekehrt ist, als Deadlock, und eine,
   die mit einem Panic oder mit `exit` geendet hat, behält diese Antwort.
4. **Die Reihenfolge der Ausgabe, die mehrere Threads zugleich schreiben, wird nicht verglichen.**
   Sie folgt der Reihenfolge oben und ist bei jedem Lauf dieselbe, aber sie ist eine der
   Reihenfolgen, die ein natives Programm zeigen kann, nicht die, die es zeigt.
5. **Ein gestarteter Thread läuft nicht, bevor der, der ihn gestartet hat, wartet oder abgibt.**
   Eine Schleife, die 40 Threads startet und ihre Handles fallen lässt, hält 40 Stacks zugleich und
   scheitert am 32. mit `WouldBlock`, wo nativ jeder Thread endet, bevor der nächste startet:

   ```rust
   for round in 0..40 {
       drop(thread::spawn(move || round));
   }
   ```

   Mit einem `join` oder einem `thread::yield_now()` nach jedem Start laufen alle 40.

Eine Seite, deren Threads alle warten, ohne dass einer übrig ist, der einen anderen wecken könnte,
hinge nativ. Hier endet sie sofort mit 500, `X-Rusterpret-Error: runtime` und
`X-Rusterpret-Error-Kind: deadlock`: `every thread of the page waits and none can wake another`.
Das ist mit Absicht nicht, was das native Programm tut, das für immer wartet; `lock` bleibt die Art
eines Wartens auf eine Dateisperre, das sein Limit in Zeit erreicht hat.

Ab 0.1.48 wartet eine Seite unter Linux auf eine Zeit, mit Threads oder ohne: `thread::sleep`,
`park_timeout`, `recv_timeout`, `Condvar::wait_timeout` und `wait_timeout_while`. Die Zeit wird
wirklich gewartet, auf der Uhr der Maschine. Ein Warten, das rechtzeitig geweckt wird, antwortet wie
nativ, und eines, das nicht geweckt wird, antwortet wie nativ, wenn seine Zeit gekommen ist.
Threads, die zugleich schlafen, warten gemeinsam: Zwei Threads, die je 6 Sekunden schlafen, kosten
die Anfrage 6 Sekunden, nicht 12, und die Maschine schläft nur, solange kein Thread laufen kann. Ein
Thread, der mehr als 128-mal in Folge abgibt (`yield_now`, `spin_loop`), während kein anderer laufen
kann und mindestens einer schläft, lässt die Maschine ebenfalls warten, bis zum frühesten Zeitpunkt
und höchstens 1 ms, sodass `while !handle.is_finished() { thread::yield_now() }` neben schlafenden
Threads wie nativ antwortet. Dieses Warten zählt gegen das Limit unten, und nach ihren ersten 128
Runden macht eine solche Schleife etwa 1,000 Runden in der Sekunde; ohne schlafenden Thread hat sich
nichts geändert. Der Takt braucht einen Thread, der allein abgibt: Wo zwei oder mehr Threads neben
einem Schläfer abgeben, kann immer einer von ihnen laufen, und sie kreisen ohne Pause, bis eine Zeit
gekommen ist oder das Schrittlimit die Anfrage beendet, wie zwei solche Threads nativ kreisen. Mit
nativem Rust verglichen wird, dass eine Seite mindestens so lange schläft, wie sie verlangt hat, in
welcher Reihenfolge schlafende Threads aufwachen und was ein Warten mit einer Zeitgrenze zurückgibt.
Wie viel länger als verlangt ein Warten dauert, wird nicht verglichen, und ebenso wenig die
Reihenfolge, wo ein Zeitpunkt und ein Wecken im selben Moment kommen.

Zwei Dinge sind hier mit Absicht nicht, was das native Programm tut:

- **Eine Anfrage wartet höchstens 10 Sekunden auf eine Zeit,** gezählt über die ganze Anfrage auf
  der Uhr der Maschine. Das Limit ist fest, wie das Schrittlimit, und keine Option ändert es. Die
  Maschine schläft nie darüber hinaus: Ein Warten, das es überschreiten würde, beendet die Anfrage
  sofort, vor diesem Warten, mit 500, `X-Rusterpret-Error: runtime` und
  `X-Rusterpret-Error-Kind: wait`. So kehrt `thread::sleep(Duration::from_millis(10_000))` nach 10
  Sekunden zurück, und mit `10_001` endet die Anfrage innerhalb von Millisekunden, wo das native
  Programm schläft und weitermacht. Das gilt, wo kein Thread laufen kann. Wo ein Thread neben einem
  Thread abgibt, der über das Limit hinaus schläft, laufen die Takte bis zum Limit, und `wait` kommt
  nach 10 Sekunden: Der abgebende Thread muss nicht auf den Schläfer warten, und eine Seite, die
  zurückkehrt, während ein Thread, den sie zurückgelassen hat, noch schläft, antwortet sofort, wie
  nativ. Ein Warten ohne Zeit, auf eine Sperre oder einen Kanal, zählt nicht; wo niemand es beenden
  kann, ist es wie bisher ein `deadlock`.
- **`std::thread::available_parallelism()` antwortet 1,** gleich, was die Maschine hat, weil sich
  die Threads einer Anfrage in einem Interpreter abwechseln. Es wird mit einem nativen Programm
  verglichen, das an einen Prozessor gebunden ist (`taskset -c 0`).

Der Server beantwortet andere Anfragen, während eine Seite schläft. Ein Client, der die Verbindung
schließt, beendet seine Anfrage nicht: Die Seite schläft weiter bis zu ihrem Ende oder bis zum
Limit. Im Playground gelten dieselben 10 Sekunden. Die Aufrufe einer Sitzung laufen nacheinander,
also warten drei Aufrufe, die je schlafen, aufeinander, während andere Sitzungen und der Playground
selbst antworten; `--call-limit` wird wie bisher von außen überwacht und beendet eine Sitzung, deren
Aufruf länger dauert, was unter 10 Sekunden vor dem Limit der Seite kommt.

Eine Seite, die den Systemaufruf `clock_nanosleep` von Hand aufruft, bekommt für jede Uhr außer
`CLOCK_MONOTONIC` und für andere Flags 501, und `futex` mit `FUTEX_CLOCK_REALTIME` ist 501. Unter
macOS werden `available_parallelism` und jedes Warten auf eine Zeit mit 501 beantwortet:
`thread::sleep`, `Condvar::wait_timeout` sowie `park_timeout` und `recv_timeout`, wo sie warten
müssten. Ein Warten ohne Zeit und eines, das nicht warten muss, weil der Thread geweckt wurde oder
eine Nachricht da ist, antworten wie nativ. Bis 0.1.47 kehrte `park_timeout` dort sofort zurück,
und `recv_timeout` hielt einen Prozessor beschäftigt bis zu seiner Zeit oder bis zum Schrittlimit.
Die Ablehnung dieser beiden lief auf einem Mac mit 20 ms, 3 s und 15 s.
Eine Seite, die den Systemaufruf `futex` von Hand aufruft, bekommt für jede Operation ohne
`FUTEX_PRIVATE_FLAG` 501, weil hier kein Futex zwischen Prozessen geteilt wird. Unter macOS wird
der Start eines Threads mit 501 `the start of a thread` beantwortet, wie vor 0.1.47.

Ab 0.1.48 laufen Threads und das Warten auf eine Zeit auch in einem Crate von crates.io und unter
`--analysis-memory`. Noch nicht geprüft: Linux auf aarch64, macOS und `thread::sleep_until`, das
instabil ist.

## MCP und API

Alles, was du mit Rusterpret von Hand tust, kann auch ein Programm tun: die Seiten auflisten, die
Quellen lesen und schreiben, eine Seite mit Werten ausführen, die Warnungen und Diagnosen des
Compilers als Daten lesen und lesen, was der Server ins Log geschrieben hat. Es gibt zwei Zugänge, und beide bieten dieselben elf
Operationen:

- einen MCP-Server für Assistenten, die das Model Context Protocol sprechen,
- eine HTTP-API mit JSON für Skripte und Editoren.

### Die Operationen

| Operation | Was sie tut | Ändert Dateien |
| --- | --- | --- |
| `about` | Version, Toolchain, was ausgeliefert wird, wo ein Browser die Website erreicht, die Limits einer Anfrage, wie viele Seiten vorbereitet gehalten werden | nein |
| `pages` | jede Datei des Ordners mit der Adresse, die für sie antwortet, sofern es eine gibt | nein |
| `describe` | bereitet eine Seite so vor, wie eine Anfrage es täte: die Parameter von `run` mit ihren Rust-Typen, was die Funktion zurückgibt, die Parameter von `post` bei einer Seite, die ein Formular annimmt, die Dateien, aus denen die Seite gebaut wurde, und die Warnungen des Compilers oder seine Diagnose | nein |
| `run` | führt eine Seite mit benannten Werten aus, genau wie eine `GET`-Anfrage mit diesen Parametern, oder schickt mit `form` diese Felder als Formular mit `POST`, das `pub fn post` der Seite beantwortet | über die Seite, die sie ausführt |
| `get` | beantwortet jede Adresse so, wie ein Browser die Antwort bekommt, Seiten ebenso wie Dateien | über die Seite, die sie ausführt |
| `evaluate` | analysiert einen Quelltext mit `pub fn run` und führt ihn aus, ohne eine Datei zu schreiben, oder führt mit `form` seine `pub fn post` aus | über die Seite, die sie ausführt |
| `read` | der Inhalt einer Datei, auch von Rust-Quellen | nein |
| `write` | legt eine Datei an oder ersetzt sie, aus Text oder aus base64, samt den Ordnern auf dem Weg dorthin | ja |
| `move` | verschiebt eine Datei oder einen Ordner oder benennt sie um. Nichts wird ersetzt: Der neue Pfad muss frei sein | ja |
| `remove` | löscht eine einzelne Datei oder einen einzelnen leeren Ordner | ja |
| `log` | Zeilen des Serverlogs: Vorbereitungen, Anfragen und was Seiten ausgegeben haben, und bei einer gescheiterten Anfrage ihr `error` | nein |

`run`, `get` und `evaluate` geben zurück, was ein Browser bekommt: `status`, `content_type`, `headers`
und `body`, dazu in `printed`, was die Seite auf Standardausgabe und Standardfehlerausgabe geschrieben
hat. Eine Seite, die nicht kompiliert, ist keine fehlgeschlagene Operation. Sie ist eine Antwort mit
Status 500 und der Diagnose in `body`, wie im Browser.

Eine Antwort, die von einer Seite kommt, trägt außerdem `diagnostics`: was der Compiler über die
Quelle gemeldet hat, die lief, die Warnungen einer Seite, die er angenommen hat, und die Fehler und
Warnungen einer, die er nicht angenommen hat. Jeder Eintrag hat `level`, `code` (den Lint, etwa
`unused_variables`, oder den Code des Fehlers, etwa `E0308`), `message`, `file`, `line`, `column`,
`end_line`, `end_column` und die `notes` des Compilers als Text. `version` nennt den vorbereiteten
Stand, zu dem sie gehören, den Zähler, den `X-Rusterpret-Version` und `describe` tragen, damit eine
Warnung über inzwischen ersetzten Quelltext nie für aktuell gehalten wird. Eine Anfrage, die die
Seite vorbereitet vorfindet, bekommt dieselben Einträge ohne zweite Analyse. `describe` trägt
dasselbe, und `evaluate` trägt die Einträge ohne Version. Es kommen höchstens 1,000 Einträge, mit
zusammen höchstens 128 KiB, so wie sie in JSON geschrieben werden, Escapes eingeschlossen, und eine
Meldung oder ein Hinweis, der länger als 4,096 Bytes JSON ist, wird gekürzt und endet mit der Zahl
der weggelassenen Bytes; `truncated` sagt, wenn Einträge
weggelassen wurden, und `omitted`, wie viele. Die Einträge kommen in der Reihenfolge, in der der
Compiler sie gemeldet hat; zwischen verschiedenen Funktionen kann sich diese Reihenfolge von einer
Vorbereitung zur nächsten ändern, wie bei `rustc` selbst, verlass dich also nicht darauf. Eine
Datei im ausgelieferten Ordner wird mit ihrem Pfad dort genannt, eine Datei außerhalb mit einem
Platzhalter, `<toolchain>` für die Standardbibliothek, und kein Feld enthält eine Zeile Quelltext.
Für einen Fehler in einem Makro eines anderen Crates nennen die Einträge die Stelle im Makro, wie
`rustc --error-format=json` es tut, und der Text nennt die Stelle, an der das Makro aufgerufen wird.
Der Text in `body` und im Browser ist der Text des Compilers, unverändert, bis 128 KiB, wie JSON sie
zählt: Ein längerer Text wird gekürzt, und seine letzte Zeile sagt, wie viele Bytes weggelassen
wurden. So bleibt eine Antwort mit beidem unter 1 MiB, auch über MCP, das das Ergebnis zweimal
schreibt. Die Grenze von 1,048,576 Bytes eines Bodys zählt die Bytes, wie sie sind, wie seit 0.1.2.

Seit 0.1.23 trägt eine Antwort, die keine Antwort der Seite selbst ist, außerdem `error`: den Grund,
als Daten. `class` ist der Wert von `X-Rusterpret-Error`. `kind` sagt, was geschehen ist: `panic`,
`overflow`, `division`, `index`, `unwrap_none`, `expect_none` und `unwrap_err` für einen Panic;
`stack`, `steps`, `memory` und `lock` für eine Grenze einer Anfrage; ab 0.1.47 `deadlock` für eine
Seite, deren Threads alle warten; ab 0.1.48 `wait` für eine Anfrage, die länger als 10 Sekunden auf
eine Zeit gewartet hätte; `abort`, `exit` und `access` für ein Ende; `unsupported`, `outside` und
`hidden` für das, was eine Seite hier nicht kann;
`response` für einen Status oder ein Ziel, das eine Antwort nicht tragen kann; und `diagnostic`,
`unsupported` und `compiler` für eine Seite, die nicht ausgeführt wurde. Die Art eines Panics wird
aus der Funktion der Standardbibliothek gelesen, die ihn ausgelöst hat, nicht aus dem Text seiner
Meldung; ein Weg, den diese Version nicht kennt, ist `panic`, und ein Client, der eine unbekannte
Art sieht, darf sie wie `panic` behandeln. `message` ist die Meldung ohne ihren Ort, `location` hat
`file`, `line` und `column`, bei einem Panic den Ort, den natives Rust nennt, und `function` ist die
Funktion, die der Body beschuldigt. `trace` ist die Aufrufkette, die innerste Funktion zuerst: eine
Funktion der Seite oder einer lokalen Bibliothek mit dem Ort, an dem sie stand, eine Funktion der
Standardbibliothek oder einer Abhängigkeit nur mit ihrem Namen. `version` ist der vorbereitete
Stand, wie in `diagnostics`. Für die Seite aus [Ein Wert aus der Adresse](#ein-wert-aus-der-adresse)
und `x=2000000000`:

```json
{"version":1,"class":"runtime","kind":"overflow","status":500,"message":"attempt to multiply with overflow","function":"double","location":{"file":"hello.rs","line":2,"column":5},"trace":[{"function":"double","file":"hello.rs","line":2,"column":5},{"function":"run","file":"hello.rs","line":6,"column":27}],"truncated":false,"omitted":0}
```

`describe` trägt dasselbe Glied für eine abgelehnte Seite, `evaluate` trägt es ohne Version, und
`log` trägt es an der Zeile der Anfrage, sodass ein Programm, das das Log liest, den Fehler einer
Anfrage bekommt, die ein Browser gestellt hat. Eine Meldung hat höchstens 4,096 Bytes JSON und wird
wie in `diagnostics` gekürzt, der Name einer Funktion höchstens 256 Bytes und `trace` höchstens 32
Aufrufe: von einer längeren Kette die 24 innersten und die 8 äußersten, mit `truncated` und mit
`omitted` für die dazwischen ausgelassenen Aufrufe. Eine Datei außerhalb des bedienten Ordners wird
mit einem Platzhalter genannt, wie in `diagnostics`. Bei einer abgelehnten Seite ist `message` der
Text des Bodys und nichts darüber hinaus. Der Body und die anderen Header sind, was sie in 0.1.22
waren. Ein Fehler des Interpreters selbst trägt kein `error`; sein Status, sein Header und sein Body
sagen es. Die Art folgt dem Weg, den die Standardbibliothek genommen hat, nicht der Absicht im
Quelltext: `map[key]` mit einem fehlenden Schlüssel ist `expect_none`, weil die Bibliothek dort
`expect` aufruft. Solange die Schnittstelle eingeschaltet ist, nennen der Body eines
Laufzeitfehlers, `printed` und das Log eine Datei außerhalb des bedienten Ordners mit denselben
Platzhaltern, seit 0.1.23; davor nannten sie den ganzen Pfad eines Crates im Cargo-Home. Seit
0.1.24 hält das Programm selbst den Platzhalter: Der Ort eines Panics, den eine Seite gefangen hat,
`file!()` eines Crates und der Ordner seines Manifests sind schon als Werte `<cargo-home>/…`,
`<toolchain>/…` oder `<outside>/…`, in welcher Form eine Seite sie auch ausgibt, und der Text einer
Diagnose des Compilers nennt sie ebenso; siehe
[Was eine Seite lesen kann, solange die Schnittstelle eingeschaltet ist](#was-eine-seite-lesen-kann-solange-die-schnittstelle-eingeschaltet-ist).
Eine Operation, die selbst abgelehnt wird, etwa `read` für einen Pfad außerhalb des Ordners,
antwortet wie bisher mit einem eigenen HTTP-Status und einem Objekt `error` aus `kind` und
`message`: Das ist die Antwort der Operation und kein Glied eines Ergebnisses.

Die Anweisungen des MCP-Servers, der Prompt `new-page` und die Beschreibungen von `describe` und
`run` sagen, welche Typen die Parameter von `pub fn run` und `pub fn post` haben dürfen, mit den
Worten der Antwort 501, die einen anderen Typ ablehnt, sodass ein Assistent die Regel vor seiner
ersten Seite kennt.

Eine Seite ist gewöhnliches Rust und kann im ausgelieferten Ordner Dateien schreiben, verschieben und
löschen. Deshalb können auch `run`, `get` und `evaluate`, die Seiten ausführen, Dateien ändern. MCP
kennzeichnet sie wie `write`, `move` und `remove` als Werkzeuge, die etwas ändern können
(`readOnlyHint` false, `destructiveHint` true), und `GET /.rusterpret/api` führt sie mit
`runs_pages`. Eine Seite erreicht keinen anderen Rechner: Ein Socket und das Auflösen eines Namens
beenden die Anfrage mit 501, weil der Interpreter diese Aufrufe nicht ausführt. Deshalb sagt jedes
Werkzeug `openWorldHint` false.

Eine Datei wird über ihren Pfad im ausgelieferten Ordner benannt, zum Beispiel `blog/post.rs`.
Abgelehnt werden ein Pfad, der den Ordner verlässt, ein Name, der mit einem Punkt beginnt, und ein
Link, der nach außen oder zu einem solchen Namen führt. Liefert Rusterpret statt eines Ordners eine
einzelne Datei aus, kann nur diese Datei gelesen und geschrieben werden. `pages` und `describe` nennen
Dateien so, wie `read` sie annimmt. `pages` betritt keinen Ordner, der ein Link ist. Von einem Link
löscht `remove` den Link selbst und nie das, wohin er führt, und `move` verschiebt keine Links. Jede
Operation durchläuft ihren Pfad von einem offenen Deskriptor des ausgelieferten Ordners aus und
verwendet den letzten Namen relativ zu dem offenen Ordner, der ihn enthält, wie die Aufrufe einer
Seite, sodass ein Ordner, der zwischen der Prüfung eines Pfads und seiner Verwendung gegen einen Link
getauscht wird, keine Operation hinausführen kann.

Eine Antwort enthält höchstens 1,048,576 Bytes eines Bodys, einer Datei und dessen, was eine Seite
ausgegeben hat. Ein längerer Body wird abgeschnitten, und `truncated` sagt das, eine längere Datei
lehnt `read` ab, und `printed_bytes` sagt, wie viel eine Seite insgesamt ausgegeben hat. `write` nimmt
so viel an, wie `read` zurückgibt. Text kommt als Text. Inhalt, der kein UTF-8 ist oder andere
Steuerzeichen als Tabulator, Zeilenvorschub und Wagenrücklauf enthält, kommt in base64, und `encoding`
sagt, welches von beiden es ist. `write` nimmt beides auf dieselbe Weise an, ein Bild lässt sich also
an einer Stelle lesen und an einer anderen schreiben.

`pages` listet höchstens 5,000 Dateien auf und sagt in `truncated`, wenn es mehr gibt. `log` gibt von
den letzten 2,000 Zeilen, die der Server behält, die neuesten 200 zurück oder mit `after` die Zeilen,
die auf eine Zeilennummer folgen. Die behaltenen Zeilen fassen höchstens 512 KiB Text, bei langen
Zeilen sind es also weniger. Eine Zeile von mehr als 1,024 Bytes wird dort abgeschnitten und
endet mit der Angabe ihrer ganzen Länge.

### MCP für einen Assistenten

```console
$ rusterpret mcp ./site
```

Damit spricht Rusterpret MCP über Standardeingabe und Standardausgabe. Auf diese Weise startet ein
MCP-Client einen lokalen Server, die Zeile oben ist also der Befehl, den du deinem Client gibst. Die
meisten Clients nehmen ihn in dieser Form an:

```json
{
  "mcpServers": {
    "rusterpret": {
      "command": "rusterpret",
      "args": ["mcp", "/path/to/site"]
    }
  }
}
```

Für Claude Code ist dasselbe ein einziger Befehl. Er folgt der eigenen Hilfe dieses Clients und wurde
für diese Version nicht ausgeführt:

```console
$ claude mcp add rusterpret -- rusterpret mcp /path/to/site
```

Das Repository ist auch ein Marktplatz für Claude Code. Sein Plugin startet `rusterpret mcp` über
dem Ordner, in dem Claude Code arbeitet, mit einem Port, den das System wählt:

```console
$ claude plugin marketplace add LEVOGNE/rusterpret
$ claude plugin install rusterpret@rusterpret
```

Das Plugin enthält kein Programm, deshalb muss `rusterpret` im `PATH` liegen. Am 2026-12-04
installierte Claude Code 2.1.336 es auf dem MacBook mit diesen beiden Befehlen, mit einem Checkout
dieser Version an Stelle von `LEVOGNE/rusterpret`. Mit `--scope local` für einen Ordner installiert,
listete es seine 11 Werkzeuge in `/mcp` auf und erstellte darüber eine Seite. Von GitHub installiert
wurde es noch nicht. Die Seite antwortete zuerst mit 501, weil ihr Parameter ein `Option<String>`
war, und der Assistent korrigierte ihn anhand der Meldung zu `Option<&str>`.

In diesem Modus lauscht nichts auf einem Port, und es gibt kein Token: Nur das Programm, das
Rusterpret gestartet hat, kann mit ihm sprechen. Das Log geht auf die Standardfehlerausgabe.

Mit einem Port sehen der Assistent und du dieselbe Website. Der Assistent arbeitet über MCP, und du
öffnest die Seiten im Browser. `about` nennt dem Assistenten die Adresse:

```console
$ rusterpret mcp ./site --port 8787
```

Was der MCP-Server bietet:

| Teil von MCP | Was Rusterpret bietet |
| --- | --- |
| Tools | die elf Operationen. Jede hat ein Eingabeschema und ein Ausgabeschema. Ein Ergebnis kommt als `structuredContent` und als dasselbe JSON in einem Textblock |
| Ressourcen | jede Datei des ausgelieferten Ordners unter ihrer `file://`-Adresse und eine Vorlage für eine Datei über ihren Pfad |
| Prompts | `new-page`, `fix-page` und `explain-page`: drei Anleitungen, die einen Assistenten durch die Tools führen |
| Protokollrevisionen | `2026-07-28` ohne Handshake sowie `2025-11-25`, `2025-06-18`, `2025-03-26` und `2024-11-05` mit `initialize`. Bis zu 16 Nachrichten in einem JSON-Array, wie es die Revision `2025-03-26` erlaubt, werden in einem Array beantwortet |
| Transporte | Standardeingabe und Standardausgabe sowie mit `--api` und dem Token HTTP unter `/.rusterpret/mcp`: eine JSON-Antwort je Anfrage und Status 202 ohne Body für eine Nachricht, die keine verlangt |

Eine Operation, die abgelehnt wird, zum Beispiel wegen eines Pfads außerhalb des Ordners, ist ein
Tool-Ergebnis mit `isError` und dem Grund. Ein unbekanntes Tool und eine fehlerhafte Anfrage sind
Protokollfehler.

Rusterpret sendet keine Benachrichtigungen. Von einer geänderten Datei erfährt ein Client, wenn er
erneut fragt. Sampling, Elicitation, Completion und Tasks gibt es nicht.

Die offizielle MCP Registry verbindet einen Eintrag mit einer Crate über eine Zeile in der README
dieser Crate. Für Rusterpret ist es diese Zeile:

`mcp-name: io.github.LEVOGNE/rusterpret`

Rusterpret steht auch im [MCP-Verzeichnis von Glama](https://glama.ai/mcp/servers/LEVOGNE/rusterpret). Dort lassen sich seine Werkzeuge ansehen und seine Qualitätsbewertung prüfen, und vor der Installation lässt es sich mit dem [MCP Inspector](https://glama.ai/mcp/inspector) ausprobieren.

### Die HTTP-API

Die API ist aus, bis du sie einschaltest:

```console
$ RUSTERPRET_TOKEN=my-secret rusterpret serve ./site --api
rusterpret 0.1.49 serving /home/you/site
http://127.0.0.1:8787/
api http://127.0.0.1:8787/.rusterpret/api and mcp http://127.0.0.1:8787/.rusterpret/mcp, token from RUSTERPRET_TOKEN
```

Ohne `RUSTERPRET_TOKEN` erzeugt Rusterpret bei jedem Start ein neues Token, 16 Bytes aus der
Zufallsquelle des Systems, und gibt es in dieser Zeile aus.

Eine Operation, die selbst keine Datei schreibt, verschiebt oder löscht, nimmt `GET` mit einer Query
oder `POST` mit einem JSON-Objekt an, auch `run`, `get` und `evaluate`. Eine Operation, die selbst
Dateien ändert, nimmt nur `POST` an:

```console
$ curl -H 'Authorization: Bearer my-secret' 'http://127.0.0.1:8787/.rusterpret/api/describe?page=/double'
{"page":"/double","kind":"program","file":"double.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"state":"ready","parameters":[{"name":"x","type":"i32","example":"7"}],"returns":"integer","content_type":"text/plain; charset=utf-8","library_functions":{"kept":975,"translated":1},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' \
       -d '{"page":"/double","arguments":{"x":21}}' http://127.0.0.1:8787/.rusterpret/api/run
{"status":200,"content_type":"text/plain; charset=utf-8","headers":{"X-Rusterpret-Steps":"443","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"reused"},"body":"42","encoding":"utf-8","bytes":2,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' \
       -d '{"file":"triple.rs","content":"pub fn run(x: i32) -> i32 {\n    x * 3\n}\n"}' \
       http://127.0.0.1:8787/.rusterpret/api/write
{"file":"triple.rs","bytes":40,"created":true}
$ curl 'http://127.0.0.1:8787/triple?x=14'
42
```

`GET /.rusterpret/api` listet die Operationen mit ihren Schemas auf.

| Situation | Status | Body |
| --- | --- | --- |
| Die Operation wurde ausgeführt | 200 | ihr Ergebnis als JSON |
| Ein Argument fehlt oder ist falsch, oder die Operation braucht `POST` | 400 | `{"error":{"kind":"invalid","message":…}}` |
| Kein Token oder ein falsches | 401 | Art `unauthorized` |
| Ein Pfad, den der Server nicht anfassen darf, oder eine Anfrage von einem anderen Origin | 403 | Art `denied` |
| Die Datei oder die Operation gibt es nicht | 404 | Art `missing` |
| Andere Methode als `GET` und `POST` | 405 | Art `invalid` |
| Ein Body von mehr als 4 MiB in einer Anfrage, die das Token trägt | 413 | kurzer Hinweis |
| Ein `POST`-Body, der nicht als `application/json` deklariert ist | 415 | Art `invalid` |
| Das Dateisystem hat die Operation abgelehnt | 500 | Art `failed` |

### Wer sie erreichen kann

Der Server lauscht nur auf `127.0.0.1`, mit und ohne `--api`. Die Schnittstelle beantwortet eine
Anfrage nur, wenn sie das Token trägt, an `127.0.0.1` oder `localhost` mit dem Port des Servers
gerichtet ist und keinen anderen Origin nennt. Eine Webseite, die in deinem Browser geöffnet ist,
kann sie deshalb nicht aufrufen, obwohl sie auf demselben Rechner läuft.

Solange die Schnittstelle an ist, mit `--api` oder mit `rusterpret mcp --port`, beantwortet der
Server auch eine Seite und eine Datei nur, wenn die Anfrage an `127.0.0.1` oder `localhost` mit dem
Port des Servers gerichtet ist. Eine Anfrage, die in ihrer Kopfzeile `Host` einen anderen Namen
nennt, bekommt 403 und den Namen, nach dem sie gefragt hat. Das zielt auf eine Webseite, deren
eigener Name dazu gebracht wurde, auf `127.0.0.1` zu führen: Ihre Anfragen tragen weiter diesen
Namen. Gegen einen Browser wurde das nicht geprüft. `--host <name>` fügt einen Namen hinzu, genau so
geschrieben, wie die Anfrage die Kopfzeile `Host` schreibt, zum Beispiel `--host dev.example:8787`.
Die Schnittstelle selbst antwortet weiter nur `127.0.0.1` und `localhost`. Ohne Schnittstelle
beantwortet `rusterpret serve` wie bisher jeden Namen, damit ein Tunnel oder ein Proxy vor deiner
eigenen Website weiter funktioniert.

Wer das Token hat, kann Dateien im ausgelieferten Ordner schreiben und löschen, und nichts außerhalb
davon. Ein Token, das Rusterpret selbst erzeugt hat, gibt es in sein Log aus. Behalte dieses Log also
für dich, oder setze `RUSTERPRET_TOKEN`.

### Was eine Seite lesen kann, solange die Schnittstelle eingeschaltet ist

Eine Seite ist Rust-Quelltext, und Rust-Quelltext kann beim Kompilieren andere Dateien und die
Umgebung einbinden: `include_str!("../notes.txt")`, `#[path = "/somewhere/else.rs"]`,
`option_env!("HOME")`. Für Seiten, die du selbst schreibst, ist das gewöhnliches Rust. Ein Programm,
das Seiten für dich schreibt, könnte damit lesen, was du ihm nie gezeigt hast. Solange die
Schnittstelle eingeschaltet ist, mit `--api` oder mit `rusterpret mcp`, gilt deshalb:

- Eine Seite wird nur aus Dateien kompiliert, die die Schnittstelle selbst lesen kann: Dateien im
  ausgelieferten Ordner, deren Name nicht mit einem Punkt beginnt, und wenn eine einzelne Datei
  ausgeliefert wird, nur diese Datei. Liefere also den Ordner aus, wenn eine Seite Module hat. Für
  jede andere Datei meldet der Compiler, dass er sie nicht lesen konnte, auch wenn ein Link im Ordner
  dorthin führt, und die Diagnose endet mit den Dateien, die nicht gelesen wurden, so wie die Seite
  sie geschrieben hat. Die Quellen der Standardbibliothek bleiben lesbar, weil Diagnosen sie
  zitieren.
- Seit 0.1.25 liest der Compiler keine Datei selbst, die ihm verweigert wurde. Für `include!` und
  `#[path]` bekommt er stattdessen einen Quelltext mit `compile_error!`, denselben, ob die Datei
  existiert, fehlt, ein Ordner ist oder kein Text ist; die Diagnose nennt diese Datei in Zeile 1.
  Bis 0.1.24 las der Parser des Compilers eine verweigerte Datei selbst noch einmal und zitierte
  eine Zeile daraus, wenn sie kein UTF-8 war, und er löste einen relativen Pfad vom Ordner aus auf,
  in dem der Server gestartet wurde, wobei er in einem Hinweis Dateien dieses Ordners nannte. Die
  Analyse arbeitet jetzt in einem leeren Ordner des Caches, deshalb erscheint der Hinweis „use
  `mod x`“ für ein Modul, das benutzt und nicht deklariert wird, nicht mehr, solange die
  Schnittstelle eingeschaltet ist, und der Ort einer Diagnose wird aus ihrem Namen gebildet, nie
  durch das Verfolgen eines Links.
- Die Analyse einer einzelnen Datei läuft mit einer leeren Umgebung, `option_env!` findet also
  nichts, und `env!` kompiliert nicht. In einem Projekt läuft sie mit den Variablen, die cargo dem
  Paket gibt, wie `CARGO_PKG_NAME`, und sonst nichts aus der Umgebung: Eine Konfiguration von cargo,
  die `[env]` setzt, lehnt das Projekt mit 501 ab.
- Solange die Schnittstelle eingeschaltet ist, wird ein Projekt in einer leeren Umgebung übersetzt
  und ausgeführt, und der Maßstab ist `cargo run` in einer leeren Umgebung, nicht in der des
  Servers. Eine Variable, die cargo selbst der Einheit setzt, wird wie nativ übergeben oder, wo
  nicht, mit 501 und ihrem Namen abgelehnt. Eine Einstellung von cargo in der Umgebung des Servers
  lehnt das Projekt mit 501 ohne Namen ab, gleich wonach die Seite fragt. Jede andere Variable des
  Servers, etwa `HOME`, fehlt, und die Antwort ist dieselbe, ob der Server sie hat oder nicht,
  sodass keine Seite erfährt, welche Namen du gesetzt hast.
- Eine laufende Seite erreicht mit `std::fs` nur dieselben Dateien: nur die ausgelieferte Datei, wenn
  eine einzelne Datei ausgeliefert wird, und sonst keinen Pfad mit einem Teil, der mit einem Punkt
  beginnt. Ein anderer Pfad beendet die Anfrage mit 501, wie ein Pfad außerhalb des Ordners, und
  ebenso ein Auflisten, das einen solchen Namen erreicht, und ein Link zu einem solchen Namen. Eine
  Seite verschiebt Links wie nativ, weil jeder Pfad, den der Server, die Schnittstelle und der
  Compiler prüfen, dort verwendet wird, wo er geprüft wurde, und sie legt sie wie nativ an, nur
  dass ein Ziel mit `..` die Anfrage mit 501 beendet.
- In einem Projekt mit einer `Cargo.toml` liest cargo die Manifeste, die das Projekt nennt, und eine
  Pfad-Abhängigkeit oder `package.workspace` kann einen Ordner außerhalb des ausgelieferten Ordners
  nennen. Keine Antwort und keine Zeile des Protokolls zeigt eine Zeile einer solchen Datei oder den
  Namen ihres Pakets. Die Art des Fehlers verrät einem Programm aber weiterhin, ob ein Pfad, den es
  gewählt hat, eine `Cargo.toml` enthält, die cargo lesen kann, eine, die es nicht lesen kann, oder
  keine; das bleibt so, siehe [Eine Bibliothek von crates.io](#eine-bibliothek-von-cratesio).
- In einem Workspace antwortet `members = ["crates/*"]` mit 501, solange die Schnittstelle
  eingeschaltet ist, und ebenso jedes Muster mit einem Teil, der mit `*`, `?` oder einer Menge
  beginnt, die den Punkt enthält. Ein solches Muster trifft Namen, die mit einem Punkt beginnen, wie
  in cargo, und seine Antwort verriete einem Programm, ob eine Datei wie `.env` da ist. Schreib
  `members = ["crates/[a-z]*"]`, das mit und ohne die Schnittstelle läuft, oder nenne die Mitglieder
  einzeln; siehe [Eigene Bibliotheken](#eigene-bibliotheken).
- Seit 0.1.24 erfährt ein Programm aus seinen eigenen Werten keinen Ort außerhalb des
  ausgelieferten Ordners. Der Ort eines Panics innerhalb der Standardbibliothek ist
  `<toolchain>/lib/rustlib/src/rust/library/…`, und ein Crate wird so kompiliert, dass `file!()`,
  jeder Ort eines Panics darin und `env!("CARGO_MANIFEST_DIR")` mit `<cargo-home>/` beginnen, für
  ein Crate unterhalb des Cargo-Home, und für ein Crate einer Quelle anderswo `<outside>/` und der
  Name seines Ordners sind. Die Antwort sind dieselben Bytes, wo auch immer das Cargo-Home liegt.
  Der Text einer Diagnose nennt diese Orte mit denselben Platzhaltern, mit den Zeilen Quelltext, die
  er schon zitierte; in 0.1.16 bis 0.1.23 enthielt dieser Text den Pfad der Toolchain und des
  Cargo-Home, während die Daten daneben die Platzhalter enthielten.
- Seit 0.1.24 finden `option_env!` und `env!` im Code eines Crates keine der Variablen des Servers:
  Von der Umgebung bekommt der Compiler eines Crates `CARGO_PKG_…`, `CARGO_CRATE_NAME`,
  `CARGO_PRIMARY_PACKAGE` und die beiden Pfade seines Manifests als Platzhalter. Bis 0.1.23 las ein
  Crate `PATH`, `HOME`, `TMPDIR` und die Pfade, die cargo und Rusterpret setzen, mit `option_env!`.
  Ein Crate, das eine Datei über `concat!(env!("CARGO_MANIFEST_DIR"), "/…")` einbindet, kompilierte
  in 0.1.24 und 0.1.25 hinter der Schnittstelle nicht; seit 0.1.26 kompiliert es, weil der Compiler
  die Datei hinter dem Platzhalter findet.
- Seit 0.1.26 wird ein Crate, solange die Schnittstelle eingeschaltet ist, innerhalb von Rusterpret
  kompiliert, allein aus den Dateien seines eigenen Ordners: dem Ordner seines Manifests, durch
  einen Durchgang, der keinem Link aus ihm hinaus folgt, und den Quellen der Standardbibliothek. Ein
  Crate, das eine andere Datei einbindet, über einen absoluten Pfad oder mit `..`, kompiliert nicht,
  die Seite antwortet mit 500, und kein Byte dieser Datei erreicht eine Antwort oder das Log. Bis
  0.1.25 kompilierte der echte Compiler ein Crate mit deinen Rechten, und ein dafür geschriebenes
  Crate konnte jede Datei einbinden, die du lesen kannst, über `/proc` auch die Umgebung des
  Servers. Ein Crate, das in gutem Glauben eine Datei außerhalb seines Ordners einbindet, kompiliert
  hinter der Schnittstelle nicht mehr; ohne die Schnittstelle kompiliert es wie mit cargo.
- Seit 0.1.26 binden eine Seite und eine lokale Bibliothek keine Datei über einen absoluten Pfad
  ein, solange die Schnittstelle eingeschaltet ist. Nenne eine Datei des ausgelieferten Ordners über
  einen relativen Pfad und eine Datei eines Crates über ihren Platzhalter, `<cargo-home>/…` oder
  `<outside>/…`; die Ablehnung sagt das. Nur `include_str!` und `include_bytes!` einer Datei des
  ausgelieferten Ordners nehmen weiterhin ihren absoluten Pfad. Bis 0.1.25 ließ ein Modul, das über
  einen absoluten Pfad genannt wurde, den Compiler daneben, durch einen Link, den du angelegt hast,
  nach Dateien außerhalb des ausgelieferten Ordners suchen, und ein echter Pfad in ein Crate
  unterschied eine richtige Vermutung von einer falschen.
- Seit 0.1.26 kommen das, was eine Seite ausgibt, und der Text eines Laufzeitfehlers so zurück, wie
  das Programm sie geschrieben hat. In 0.1.23 bis 0.1.25 wurde ein Pfad des Cargo-Home, der
  Toolchain oder des Cache-Ordners in diesem Text durch seinen Platzhalter ersetzt, was eine
  Vermutung bestätigte.
- **Der Pfad des ausgelieferten Ordners ist nicht verborgen.** Ein Programm hinter der Schnittstelle
  weiß, wo der Ordner liegt: `env!("CARGO_MANIFEST_DIR")` der Seite, `std::env::current_dir()`,
  `std::fs::canonicalize` und `std::path::absolute` geben seinen absoluten Pfad, und ebenso eine
  Meldung über das Projekt.
- Seit 0.1.31 **wird hinter der Schnittstelle kein Text ersetzt.** Ein Pfad des Cargo-Home, des
  Cache-Ordners oder der Toolchain, den ein Programm selbst geschrieben hat, in ein
  `compile_error!`, auf eine Zeile, die der Compiler zitiert, in ein Flag für den Compiler oder als
  Namen einer Datei, kommt so zurück, wie er geschrieben wurde, ob richtig oder falsch, und eine
  Datei außerhalb des ausgelieferten Ordners, die eine Seite selbst genannt hat, ist in den Daten
  `<outside>`. Die Platzhalter `<cargo-home>/…`, `<cache>/…`, `<copy>/…` und `<toolchain>/…` stehen
  nur dort, wo der Compiler oder Rusterpret einen eigenen Pfad nennt: Ein Crate wird so kompiliert,
  dass der Compiler selbst `<cargo-home>/…` ausgibt, und eine Meldung von Rusterpret nennt einen
  Pfad dort, wo sie ihn schreibt. Bis 0.1.30 wurde der Text einer Diagnose für das Cargo-Home und
  den Cache-Ordner ersetzt, was eine richtige Vermutung bestätigte; bis 0.1.28 auch für die
  Toolchain. Seit 0.1.29 ist die Standardbibliothek hinter der Schnittstelle so vorbereitet, dass
  ihre Dateien `<toolchain>/…` heißen, und der Compiler gibt das selbst aus. Eine
  Seite erreicht die Quellen der Standardbibliothek über diesen Platzhalter, wie es der Compiler
  tut, und `include!`, `#[path]`, `include_str!` und `include_bytes!` mit dem echten Pfad der
  Toolchain werden abgelehnt, wie jeder absolute Pfad, sodass eine richtige Vermutung wie eine
  falsche beantwortet wird. Bis 0.1.28 kompilierte `include!` oder `#[path]` mit einem geratenen
  Pfad in diese Quellen nur, wenn die Vermutung stimmte.
- **Die Nummer des Serverprozesses ist einem Programm bekannt,** wie nativ: `std::process::id()`
  gibt sie, und der Text eines Panics, den niemand fängt, nennt den Thread.

Ohne die Schnittstelle ändert sich nichts: `rusterpret serve` kompiliert, was du geschrieben hast, mit
den Dateien und der Umgebung, die du ihm gegeben hast, und eine laufende Seite erreicht jede Datei
unterhalb des Ordners, auch eine, deren Name mit einem Punkt beginnt. Die Umgebung erreicht eine
laufende Seite in keinem Modus, weil der Interpreter diesen Aufruf noch nicht ausführt.

## Ein Playground im Browser

`rusterpret playground` liefert einen Editor und eine Vorschau aus: links `index.rs`, rechts, was
die Seite antwortet. **Save** schreibt die Datei und lädt die Vorschau neu, und eine Seite, die
nicht kompiliert, zeigt die Diagnose des Compilers anstelle der Vorschau. Der Browser zeigt das nur
an. Das Compiler-Frontend und der Interpreter arbeiten auf dem Rechner, auf dem der Befehl läuft,
wie bei `serve`.

```console
$ rusterpret playground
rusterpret 0.1.49 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

Jeder Tab, der die Adresse öffnet, bekommt eine eigene Sitzung: einen Ordner mit einer frischen
`index.rs` und ein Rusterpret, das diesen Ordner ausliefert und sonst nichts. Die Seite, mit der
eine Sitzung beginnt, ist eine Liste von drei Vorgängen mit je einem Knopf:

- Drücke „Erledigt“ neben einem Vorgang. Die Seite speichert das in einer Datei ihrer Sitzung.
- Ändere `const KNOPF: &str = "Erledigt";` in eine andere Beschriftung und speichere. Die Knöpfe
  tragen die neue Beschriftung, und der Vorgang, den du abgeschlossen hast, bleibt abgeschlossen.
  Die Sitzung lief weiter, nur ihre Seite ist neu.
- Öffne die Adresse in einem zweiten Tab. Er beginnt mit der unveränderten Seite und sieht nichts
  vom ersten.
- **Reset** beendet die Sitzung und startet eine frische.

Eine Sitzung endet von selbst nach 600 Sekunden ohne Nutzung, spätestens nach 3,600 Sekunden und
wenn ein Aufruf an sie länger als 120 Sekunden dauert, und ihr Ordner wird mit ihr gelöscht. Der
Playground hält 8 Sitzungen gleichzeitig und bittet einen neunten Besucher, später
wiederzukommen. Eine Sitzung braucht nach ihrer ersten Vorschau etwa 128 MiB Speicher in ihren
beiden Prozessen, 8 Sitzungen also etwa 1 GiB; die Zahlen stehen in [`BENCHMARKS.md`](BENCHMARKS.md).

Die Vorschauen kommen von einem zweiten Port, für den Browser hat die Seite, die du bearbeitest,
also einen anderen Ursprung als der Editor um sie herum, und jede Antwort einer Vorschau trägt eine
`Content-Security-Policy` mit `sandbox`. Eine Seite liegt dort unterhalb von
`/.rusterpret/preview/<key>/` und nicht bei `/`, sie verlinkt ihre eigenen Adressen deshalb
relativ, wie das Beispiel mit `<form method="post">`. Ein `Location`, mit dem eine Seite
antwortet, wird mit diesem Präfix weitergegeben.

Ein Programm erreicht eine Sitzung, wie es einen Server mit `--api` erreicht: dieselben elf
Operationen unterhalb von `/.rusterpret/api/` und MCP unter `/.rusterpret/mcp`, mit der Sitzung
als Token:

```console
$ curl -X POST http://127.0.0.1:8787/.rusterpret/playground/session
{"session":"6aff…","preview":"http://127.0.0.1:41873/.rusterpret/preview/838c…/","file":"index.rs","idle_seconds":600,"isolation":"none"}
$ curl -H 'Authorization: Bearer 6aff…' 'http://127.0.0.1:8787/.rusterpret/api/describe?page=/'
{"page":"/","kind":"program","file":"index.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"form":{"parameters":[{"name":"id","type":"&str","example":"text"}],"returns":"response"},"state":"ready","parameters":[],"returns":"response","content_type":"text/html; charset=utf-8","library_functions":{"kept":975,"translated":250},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -s -o /dev/null -w '%{http_code} %{redirect_url}\n' -d id=A-102 http://127.0.0.1:41873/.rusterpret/preview/838c…/
303 http://127.0.0.1:41873/.rusterpret/preview/838c…/
$ curl -s http://127.0.0.1:41873/.rusterpret/preview/838c…/ | grep A-102
  <li><strong>A-102</strong> Rechnung senden: erledigt</li>
```

Die Sitzung und der Schlüssel einer Vorschau sind je 32 Hexadezimalziffern und hier gekürzt.

### Was eine Sitzung abgrenzt und was nicht

Lies das, bevor du einen Playground jemand anderem zeigst.

In 0.1.49 **grenzt das Betriebssystem nichts ab**. Jede Sitzung ist ein Prozess des Benutzers, der
den Playground gestartet hat, mit dessen Rechten. Was eine Seite in ihrer Sitzung hält, ist
Rusterpret selbst, mit den Prüfungen
[der Schnittstelle](#was-eine-seite-lesen-kann-solange-die-schnittstelle-eingeschaltet-ist): Eine
Seite wird nur aus den Dateien ihres Ordners und mit einer leeren Umgebung kompiliert, und eine
laufende Seite erreicht die Dateien unterhalb ihres Ordners und weder die Umgebung noch einen
Socket noch einen anderen Prozess. Ein Test schreibt elf solche Versuche in die Seite eines
Besuchers, darunter eine Datei außerhalb zur Kompilierzeit und zur Laufzeit, die Quelle der
benachbarten Sitzung, einen Link, der hinausführt, eine ausgehende Verbindung, eine Schleife und
eine Speicheranforderung ohne Ende, und prüft, dass keiner davon etwas von außerhalb bekommt und
dass der Nachbar und die Datei außerhalb unberührt bleiben.

Diese Prüfungen wurden für ein Programm gemacht, das Seiten für dich schreibt. Sie sind keine
Grenze gegen einen Fremden. Ein Fehler im Interpreter oder im Compiler wäre ein Fehler mit den
Rechten deines Benutzers, und während der Lauf einer Seite in Schritten und Speicher begrenzt ist,
ist ihre Analyse nur in der Zeit begrenzt. Deshalb lauscht der Playground nur auf `127.0.0.1`,
beantwortet nur Anfragen, die an `127.0.0.1` oder `localhost` mit seinem Port oder an einen mit
`--host` gegebenen Namen gerichtet sind, und **es gibt keinen öffentlichen Playground und keinen
Link zu einem**.

Eine zweite Grenze ist geschrieben und ist nie gelaufen. Mit `--machine`, `--kernel` und
`--image` ist jede Sitzung eine eigene virtuelle Maschine, von Firecracker gestartet, ohne
Netzwerkgerät, mit einem schreibgeschützten Abbild der Laufzeit und mit ihrem Ordner im Speicher.
Die Linux-Testmaschine kann keine virtuellen Maschinen starten, geprüft wurde deshalb nur der
Start, gegen einen Stellvertreter für Firecracker. Ob die Maschine bootet, was sie kostet und ob
sie hält, ist offen, siehe [Bekannte Grenzen](#bekannte-grenzen-von-0149).

## Kommandozeile

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>] [--api [--host <name>]]
rusterpret mcp [<folder> | <file.rs>] [--port <port> [--api] [--host <name>]] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>]
rusterpret playground [--port <port>] [--preview-port <port> | --one-address] [--sessions <number>] [--idle <seconds>] [--lifetime <seconds>] [--call-limit <seconds>] [--host <name>] [--machine <program> --kernel <file> --image <file> [--memory <MiB>] [--processors <number>]]
rusterpret cache [prune [--all] [--dry-run]]
```

Ohne Ordner oder Datei wird der aktuelle Ordner ausgeliefert. Seit 0.1.35 darf der Ordner oder die
Datei vor, zwischen oder nach den Optionen stehen: `rusterpret serve --api ./site --port 0` liefert
`./site` aus.

Eine Option und ihr Wert dürfen auch ein Argument mit `=` dazwischen sein: `--port=8787` bedeutet
`--port 8787`. Eine Option ohne Wert nimmt auch so keinen an, `--api=true` endet also mit der
Aufrufhilfe und dem Exit-Code 2.

`serve` antwortet Browsern. Der Server lauscht nur auf `127.0.0.1`. Der Standardport ist `8787`. Mit
`--port 0` wählt das System einen freien Port, und Rusterpret gibt ihn aus.

`mcp` antwortet einem MCP-Client über Standardeingabe und Standardausgabe und lauscht auf keinem Port.
Mit `--port` liefert es die Website zusätzlich an einen Browser aus.

`--api` schaltet die HTTP-API und MCP über HTTP unterhalb von `/.rusterpret/` ein, siehe
[MCP und API](#mcp-und-api).

`--host` fügt einen Namen hinzu, unter dem der Server antwortet, solange die Schnittstelle an ist,
siehe [Wer sie erreichen kann](#wer-sie-erreichen-kann).

`--analysis-limit` ist die Zeit, die eine Vorbereitung dauern darf, das Warten auf einen freien
Analyseprozess eingeschlossen, in ganzen Sekunden von 1 bis 3600. Der Standardwert ist 30. Seit
0.1.32 ist das auch die längste Zeit, die eine Anfrage auf die Standardbibliothek wartet, wenn ein
Server, der ohne sie gestartet ist, sie vorbereitet.

`--analysis-memory` (seit 0.1.41) ist der größte Adressraum, den ein Analyseprozess einer Seite
bekommt, in MiB von 1024 bis 1048576. Ohne die Option gibt es wie bisher keine solche Grenze: Quelltext,
der den Compiler etwas Riesiges bauen lässt, nimmt sich, was das System hergibt, bis zur Grenze der
Zeit. Mit ihr wird der Analyseprozess über `/bin/sh` mit `ulimit -v` gestartet; die Zahl wird als
Zahl geprüft und als Argument übergeben, nie als Text der Shell. Quelltext, den die Grenze stoppt,
bekommt die Antwort, die der Compiler gibt, mit seiner Diagnose, wo er eine hat („tried to allocate
more memory than available to compiler“), und sonst eine 503 mit dem Satz, dass der Analyseprozess
geendet hat und seine Grenze erreicht haben kann; die nächste Anfrage bedient ein neuer Prozess.
Lehnt das System die Grenze ab, startet der Server nicht (Exit-Code 2). `about` der Schnittstelle
zeigt sie als `analysis_memory_mib`. Drei Dinge tut sie nicht: Sie begrenzt den Adressraum, der
mehr ist als der genutzte Speicher, sodass eine Grenze unter etwa 2048 eine gewöhnliche Analyse
stoppen kann; sie schützt vor einer Analyse, die riesig wächst, und nicht vor dem Speicher, den ein
Analyseprozess über viele Vorbereitungen behält, der unter Linux für eine Seite von 196 Zeilen
zwischen 37 und 113 MiB lag und von den Arenen des Speicherallokators abhängt (siehe
[`BENCHMARKS.md`](BENCHMARKS.md), 0.1.44). Seit 0.1.47 startet der Server seinen Analyseprozess
unter Linux mit `MALLOC_ARENA_MAX=2`, wenn diese Variable in seiner eigenen Umgebung nicht gesetzt
ist, und ein Analyseprozess hielt dann über 100,000 Vorbereitungen höchstens 56.9 MiB anonymen
Speicher, wo er ohne bis zu 124.0 MiB hielt (gemessen mit 0.1.46 und der von Hand gesetzten
Variablen, siehe [`BENCHMARKS.md`](BENCHMARKS.md), 0.1.47); ein Wert, den du selbst für den Server
setzt, erreicht den Analyseprozess unverändert, und Rusterpret setzt dann nichts; und unter macOS,
das keine Grenze des Adressraums
hat, die sich setzen ließe, wird die Option angenommen und begrenzt
nichts, was der Start in einer Zeile sagt und `about` der Schnittstelle als
`analysis_memory_enforced` (für 0.1.42 auf einem Mac ausgeführt, siehe den Changelog). In 0.1.41
war das versprochen
und nicht so: Unter macOS endete der Server bei seinem Start mit Exit-Code 2, wenn die Option
angegeben war (korrigiert in 0.1.42).

Seit 0.1.46 begrenzt dieselbe Grenze cargo und jeden Compiler, den cargo startet, für die
Abhängigkeiten eines Projekts und für die Vorbereitung der Standardbibliothek; vorher hatten diese
eine Grenze der Zeit und keine des Speichers. Der Wert erreicht auch die Shell, die cargo startet,
als Argument. Jeder Aufruf von cargo, der unter der Option scheitert, beendet seine Antwort mit dem
Satz „It may have reached its limit of N MiB of address space (`--analysis-memory`).“, nach der
Meldung von cargo, und die Schnittstelle trägt die Zahl als `memory_limit_mib` in `error`. Der Satz
sagt „may“, weil nichts einen Compiler, der an die Grenze stieß, von einem unterscheidet, der aus
einem anderen Grund scheiterte: Er steht nach jedem Scheitern von cargo unter der Option, auch nach
einem gewöhnlichen Fehler in einem Crate. Die Art der Antwort ändert sich dadurch nicht, sodass ein
Projekt, das nativ baut, unter der Option 500 mit einer Diagnose des Compilers bekommen kann, wo 503
genauer wäre. Ohne die Option ändert sich keine Antwort. Auf der Testmaschine mit 32 Prozessoren
wurde die Standardbibliothek mit 2304 MiB vorbereitet und nicht mit 2176, wo der Compiler seine
Threads nicht starten konnte; ein Crate wurde mit 512 MiB geprüft und nicht mit 448. Unter 2304 sagt
der Start in einer Zeile, dass die Vorbereitung der Standardbibliothek scheitern kann, sofern sie
nicht schon vorbereitet ist, und der Server startet trotzdem. Die Zahl wurde auf dieser einen
Maschine gemessen und hängt von der Zahl der Prozessoren ab. Das ändert ein Update von 0.1.45, wo
die Option cargo nicht begrenzte: Ein Server, der mit einem Wert unter 2304 und einem leeren
Cache-Ordner gestartet wurde, bereitete dort die Standardbibliothek vor und antwortete mit 200, und
0.1.46 antwortet mit 503, bis die Bibliothek einmal mit einer höheren Grenze oder ohne eine
vorbereitet wurde. Nach der Veröffentlichung mit 1024 ausgeführt, endete der Compiler mit „memory
allocation of 22020112 bytes failed“, und derselbe Cache-Ordner antwortete nach einem Start mit
4096 mit 200. Eine Vorbereitung, die die Grenze
stoppte, hinterlässt nichts, was ein späterer Start für vorbereitet hält: Der nächste Start mit
einer höheren Grenze oder ohne eine bereitet die Standardbibliothek vor und antwortet. Build-Skripte
und prozedurale Makros werden abgelehnt, bevor cargo läuft, sodass die Grenze sie nicht trifft; sie
träfe sie, sobald sie liefen.

`--cargo-limit` ist die Zeit, die ein Aufruf von cargo dauern darf, für die Abhängigkeiten eines
Projekts und für die Standardbibliothek, in ganzen Sekunden von 1 bis 3600. Der Standardwert
ist 600. Danach wird der Aufruf beendet, die wartenden Anfragen erhalten 503, und die nächste
Anfrage bereitet erneut vor. Seit 0.1.32 ist das auch die längste Zeit, die ein Start oder eine
Anfrage auf einen anderen Prozess wartet, der die Standardbibliothek im selben Cache-Ordner
vorbereitet.

`--lock-limit` ist die Zeit, die eine Anfrage auf eine Dateisperre wartet, in ganzen Sekunden von 1
bis 3600. Der Standardwert ist 30.

`playground` liefert den Editor aus [Ein Playground im Browser](#ein-playground-im-browser) an
`--port` aus und nimmt keinen Ordner: Jede Sitzung bekommt einen eigenen unterhalb des temporären
Ordners des Systems, und die Ordner eines früheren Playgrounds am selben Port werden beim Start
gelöscht.

`--preview-port` ist der Port, von dem die Vorschauen kommen. Ohne ihn wählt das System einen
freien, und Rusterpret gibt ihn aus. `--one-address` liefert die Vorschauen stattdessen am Port
des Editors aus, für einen Ort, der nur einen Port bietet. Dann hält nur die Sandbox des Browsers
eine Vorschau vom Editor getrennt, und das Log sagt das.

`--sessions` ist die Zahl der Sitzungen gleichzeitig, von 1 bis 1000. Der Standardwert ist 8.
`--idle` ist die Zeit, nach der eine Sitzung endet, die nicht benutzt wurde, `--lifetime` die
Zeit, nach der sie in jedem Fall endet, und `--call-limit` die Zeit, die ein Aufruf an eine
Sitzung dauern darf, bevor die Sitzung beendet wird, jeweils in ganzen Sekunden von 1 bis 86400.
Die Standardwerte sind 600, 3600 und 120.

`--host` nennt eine weitere Adresse, auf die der Playground antwortet, zum Beispiel
`play.example:8080` hinter einem Proxy, der den Namen weitergibt. Die Option kann mehrmals
angegeben werden. Der Playground lauscht trotzdem nur auf `127.0.0.1`.

`--machine`, `--kernel` und `--image` starten jede Sitzung in einer virtuellen Maschine: das
Programm Firecracker, der Kernel des Gastes und das Abbild mit der Laufzeit, auf Linux mit KVM.
`--memory` ist der Speicher einer Maschine in MiB von 128 bis 65536, standardmäßig 1024, und
`--processors` ihre Zahl an Prozessoren von 1 bis 32, standardmäßig 1. Diese Optionen haben nie
eine echte Maschine gestartet, siehe
[Was eine Sitzung abgrenzt und was nicht](#was-eine-sitzung-abgrenzt-und-was-nicht).

`cache` listet die vorbereiteten Standardbibliotheken im Cache-Ordner auf, jede etwa 100 MB groß wie
oben, mit der Version, die sie angelegt hat, und ob sie in Gebrauch ist. Jede Version bereitet ihre
eigene vor und lässt die anderen liegen; seit 0.1.35 nennt der Start eines Servers, wie viele es
sind und wie viel Platz ihre Bibliotheken belegen, ohne das, was ein solcher Ordner sonst enthält;
das zählt `cache` zusammen. `cache prune` entfernt die Ordner anderer Versionen, die kein Server
nutzt und kein Start vorbereitet:

```console
$ rusterpret cache prune --dry-run
would remove 0.1.33-2-nightly-2026-11-14-x86_64-unknown-linux-gnu (106 MB)
kept 0.1.34-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: another process holds its file in-use: a server of that version, or another prune
kept 0.1.49-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: this version
would free 106 MB
```

Es zählt Größen in Millionen Bytes, deshalb erscheint eine Bibliothek dort mit 106 MB. Seit 0.1.48
wird ein Ordner, der behalten wird, ohne seine Größe genannt: `cache prune` zählt nur zusammen, was
es entfernt oder entfernen würde, und `cache` zählt alles zusammen. `cache prune` berührt
nur Ordner des Cache-Ordners, deren Name und Dateien die sind, die Rusterpret anlegt, folgt keinem
Link und lässt die Bibliothek der Version stehen, die es ausführt. Seit 0.1.35 hält jeder Server und
jeder Analyseprozess eine gemeinsame Sperre auf die Datei `in-use` der Bibliothek, die er nutzt, und
ein Start, der eine vorbereitet, hält `lock`; `prune` entfernt einen Ordner nur, wenn es beide
zugleich für sich allein bekommt, und behält ihn, wenn das Dateisystem nicht sperrt. Ein Server
einer Version vor 0.1.35 hält keine solche Sperre, deshalb wird sein Ordner behalten und mit diesem
Grund aufgeführt. `--all` entfernt ihn ebenfalls; ein Server dieser Version, der noch läuft,
übernimmt dann keine Änderung einer Seite mehr, bis er neu gestartet wird. `--dry-run` zeigt, was
entfernt würde, und entfernt nichts. Ein Ordner, den es entfernt, wird zuerst in einen versteckten
Namen umbenannt und dann entfernt, sodass ein zweites `prune` zur selben Zeit ihn nicht mehr
vorfindet; einen solchen versteckten Ordner, den ein `prune` zurückließ, als es hart endete, führt
`cache` auf, und das nächste `prune` entfernt ihn. Seit 0.1.48 nennt eine Zeile `removing` einen
Ordner, bevor er zusammengezählt und entfernt wird, weil beides auf einer Platte, die den Ordner in
letzter Zeit nicht gelesen hat, lange dauern kann; die Größe steht in der Zeile `removed`. Ein
`prune`, das dort unterbrochen wird, lässt einen solchen versteckten Ordner zurück. Seit 0.1.37
hält ein `prune`, während es arbeitet, eine eigene Sperre, und einen versteckten Ordner, den ein
anderes `prune` in diesem Augenblick entfernt, überlässt es diesem; 0.1.35 und 0.1.36 konnten ihn nehmen und doppelt zählen.
`RUSTERPRET_CACHE` nennt den Ordner, in dem es arbeitet: Ein Ordner dort, dessen Name und Dateien dem Schema folgen, wird für einen von Rusterpret
gehalten; nenne deshalb keinen Ordner, der etwas anderes enthält. Die Schnittstelle für Programme
hat keine solche Operation: Ein Programm entfernt nichts im Cache-Ordner des Benutzers, der den
Server ausführt.

Ein Server ab 0.1.35, dessen Bibliothek entfernt wird, während er läuft, bereitet sie bei der
nächsten Änderung einer Seite erneut vor, die dann einmal etwa 15 Sekunden dauert; eine Seite, die
sich nicht geändert hat, antwortet wie zuvor.

## Voraussetzungen im Detail

Rusterpret nutzt Interna des Compilers und braucht deshalb genau eine bestimmte Nightly-Toolchain mit drei
zusätzlichen Komponenten. Der Installer kümmert sich darum. Die Einzelheiten:

| Voraussetzung | Wert |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, Commit `5f4effd57`) |
| Komponenten | `rustc-dev` (der Compiler als Bibliothek), `llvm-tools` (ohne diese Komponente scheitert das Linken mit `ld: library 'LLVM' not found`), `rust-src` (die Quellen der Standardbibliothek, beim ersten Start vorbereitet) |
| Speicherplatz | 1.0 GB für die Toolchain unter macOS, 1.5 GB unter Linux, und 100 MB für die vorbereitete Standardbibliothek, 200 MB, wenn sowohl der Server ohne die Schnittstelle als auch die Schnittstelle für Programme genutzt werden (seit 0.1.29) |
| Cache-Ordner | `~/.cache/rusterpret` unter Linux, `~/Library/Caches/rusterpret` unter macOS oder der in `RUSTERPRET_CACHE` genannte Ordner |
| Linker | der Linker des Systems: unter macOS aus den Command Line Tools von Xcode (`xcode-select --install`), unter Linux ein C-Compiler `cc` (unter Debian und Ubuntu aus `build-essential`) |
| Getestete Plattform | 0.0.2 bis 0.1.49: Ubuntu 26.04 auf x86_64 (`x86_64-unknown-linux-gnu`). Seit 0.1.7 laufen die Tests dort auch mit der Standardbibliothek von `aarch64-apple-darwin`, unter Linux interpretiert. 0.1.7 bis 0.1.11, der Code von 0.1.12 und von 0.1.13 vor ihrer Veröffentlichung und der Abschnitt für Assistenten von 0.1.14 vor seiner Zusammenführung mit dem Playground: von Hand geprüft unter macOS 27.0.1 auf Apple M5 Max (`aarch64-apple-darwin`). 0.0.1: macOS 27 auf Apple Silicon |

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

Die Befehle dieser Tabelle liefen auf der Linux-Testmaschine für 0.1.34 auf dem Code von `b995b12`,
bevor die Version veröffentlicht wurde (`research/2026-12-22-0.1.34/readme-table/`); die Zeilen des
Builds, der Installation, des Pakets und des ersten Starts liefen auf `9980ad0`, dessen Programm
dasselbe ist, und die letzten vier Zeilen mit `testctl.py full` auf `7a8e228` und mit der Messung
der Version. Für 0.1.35 liefen die Zeilen des Builds, der Installation, des Pakets und des ersten
Starts erneut auf dem Code seines Tags und `testctl.py full` auf `169a037`; die übrigen Zeilen
liefen dafür nicht erneut, und die Befehle von `rusterpret cache` stehen unter
[Kommandozeile](#kommandozeile). Für 0.1.40, dessen Release-Build eine Einheit ist, liefen die
Zeilen des Builds, der Installation, des Pakets und des ersten Starts erneut auf `c674ffa8`, der
erste Start in 14.9 s. Für 0.1.46 liefen die Zeilen des Builds, der Installation, des Pakets, des
ersten Starts, von `hello.rs`, `examples/calculator.rs`, der Seite mit `run(x: i32)`,
`examples/site`, `examples/vorgaenge` und des ersten Formulars von `examples/ablage` erneut auf
`eef2dcd1`, der erste Start in 14.6 s. Für 0.1.47 liefen dieselben Zeilen erneut auf `c394852e`, der
erste Start in 16.9 s auf einer Maschine unter der Last eines anderen Nutzers, und mit ihnen eine
Seite, die einen Thread startet und auf ihn wartet und `42` antwortet. Für 0.1.48 liefen dieselben
Zeilen erneut auf `22dcf2f1`, der erste Start in 17.3 s unter derselben Last, und mit ihnen eine
Seite, die 50 ms schläft und nach 78 ms antwortete. Für 0.1.49 liefen dieselben Zeilen erneut auf
`189364d7`, der erste Start in 15.3 s, während eine Prüfung der Maschine die Platte belastete, und
mit ihnen ein Link, der bei `calls` im Ordner eines Projekts im Cache gelegt war und mit 503
abgelehnt wurde. Bis 0.1.33 nannte dieser Satz jede neue Version,
während der Changelog den letzten Lauf dieser Befehle für 0.1.22 festhält. Diese Maschine hält den
Port 8787 für andere Arbeit frei, deshalb liefen jedes `serve` und jedes `mcp` mit einem Port dort
mit einem anderen Port, und jedes `curl` fragte diesen Port ab:

| Befehl | Ergebnis |
| --- | --- |
| `rustup toolchain install` im Checkout | installiert `nightly-2026-11-14` mit den Komponenten aus `rust-toolchain.toml` |
| `cargo build --release` | 23.5 s bei leerem Target-Verzeichnis, gemessen für 0.1.40, dessen Release-Build eine Einheit ist; 16.9 s für 0.1.39, in 16 Einheiten geteilt; Binärdatei von 2,705,688 Bytes |
| `cargo run --release -- serve ./examples/calculator.rs` | Server läuft auf `127.0.0.1` und antwortet `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | dasselbe, ohne cargo |
| `cargo install --path . --root <directory>`, danach `rusterpret serve ./examples/calculator.rs` | der installierte Befehl läuft als Server auf `127.0.0.1` und antwortet `16` |
| `cargo package`, danach außerhalb des Checkouts `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | das Crate lässt sich so, wie es veröffentlicht wird, installieren und läuft als Server |
| dieselbe Installation mit der Stable-Toolchain | scheitert wie oben beschrieben |
| der erste Start des installierten Befehls mit leerem Cache-Ordner | bereitet die Standardbibliothek in 101 MB vor und läuft dann als Server: in 14.8 bis 19.2 s in der Messung von 0.1.24 und für 0.1.35 einmal in 31.8 s, während das System seine Dateien prüfte, und dann in 14.7 und 15.2 s, neben 14.8 und 15.1 s mit 0.1.34 im Wechsel |
| `rusterpret serve hello.rs`, danach `curl http://127.0.0.1:8787/` | `42`, und `48` nach der Änderung von `6 * 7` in `6 * 8` |
| `curl http://127.0.0.1:8787/` mit `examples/calculator.rs` | `16`, und `18` nach der Änderung von `let x = 8;` in `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, ohne `x` und mit `?x=2000000000`, mit `run(x: i32)` | `14`, `0`, der Satz über den fehlenden Parameter mit Status 400 und die Überlaufmeldung mit Status 500 |
| `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` mit der Seite, die drei Parameter annimmt | `HOHOHO` |
| `rusterpret serve ./examples/site`, danach `curl` auf `/`, `/about`, `/double?x=21` und `/index.rs` | die Startseite mit `21 doubled is 42.`, die statische Seite als HTML, `42` und Status 404 für die Quelle |
| `let x = 21;` in `index.rs` in `let x = 50;` geändert | `50 doubled is 100.` bei der nächsten Anfrage |
| `rusterpret serve ./examples/vorgaenge`, danach `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 und A-103, und A-101 allein nach der Änderung des Status von A-103 in `records.rs` |
| `rusterpret serve ./examples/formular`, danach `curl -i http://127.0.0.1:8787/vorgang` | 200 und das Formular mit dem Button „Erledigt“ |
| `curl -i -d id=A-101 http://127.0.0.1:8787/vorgang`, danach zweimal `curl -i` auf die `Location` | `303 See Other` mit `Location: /vorgang?erledigt=A-101`, danach zweimal die Bestätigung, und das Log zeigt einen einzigen `POST` |
| `curl -i -d id=B-7`, `curl -i -X POST` und `curl -i -H 'Origin: http://example.com' -d id=A-101` auf dieselbe Adresse | 400 mit der Meldung der Seite, 400 mit `Form field id is missing` und 403 |
| ein Text in `vorgang.rs` geändert, während der Server läuft | die nächste Anfrage zeigt den neuen Text |
| `rusterpret serve ./examples/formular --api` mit `RUSTERPRET_TOKEN=my-secret`, danach die `curl`-Zeile des Abschnitts „Formulare“, die das Formular über die HTTP-API schickt | die dort gezeigte Antwort, mit Status 303 und der `Location` |
| `rusterpret serve` in einer Kopie von `examples/ablage`, danach `curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge`, danach `GET /vorgaenge` | `303 See Other` mit `Location: /vorgaenge?erledigt=A-101`, `.daten/erledigt.txt` enthält `A-101`, und die Liste zeigt A-101 als erledigt |
| derselbe Server, mit Strg+C gestoppt und erneut gestartet, danach `GET /vorgaenge` | A-101 ist weiterhin erledigt |
| `chmod 555 .daten`, danach `curl -i -d id=A-102` auf dieselbe Adresse, danach `GET /vorgaenge` | 500 mit `Nicht gespeichert` und `Permission denied (os error 13)`, danach die Liste wie zuvor |
| eine Seite, die den Eigentümer einer Datei ändert, und eine, die die Umgebung liest | Status 501 mit dem Namen der Funktion, die erreicht wurde |
| eine Seite, die eine Datei kopiert, ihren Ordner auflistet und nach ihrem Arbeitsordner fragt | die Zahl der kopierten Bytes, die sortierten Namen des Ordners und der ausgelieferte Ordner als Arbeitsordner |
| eine Seite, die ihren Arbeitsordner wechselt, dort eine Datei liest und deren Änderungszeit setzt | `true`, der Inhalt der Datei und die Zeit, die sie gesetzt hat |
| eine Seite, die `../outside.txt` liest | Status 501 und `which lies outside the served folder` |
| ein Ordner mit `about.rs` und einer Datei `about`, danach `curl -i http://127.0.0.1:8787/about` | das Programm antwortet, mit `X-Rusterpret-Hidden: about` |
| `rusterpret serve` in `research/2026-12-04-first-crate/project`, mit `strsim` im Cargo-Home, danach `curl http://127.0.0.1:8787/` | bereitet die Abhängigkeiten mit cargo in 235 bis 653 ms in vier Starts bei einer Last von 0.5 bis 1.4 vor, bevor er seine Adresse ausgibt, dann `1`, und `3`, nachdem `index-two.rs` über `index.rs` kopiert wurde, ohne Neustart; `cargo run` im selben Projekt gibt `1` und `3` aus |
| dasselbe Projekt mit `--api`, mit `RUSTERPRET_CACHE` auf seinen Ordner `cache/rusterpret` gesetzt, dann auf `.cache/rusterpret` | der erste endet mit Exit-Code 2 und nennt den Cache-Ordner im ausgelieferten Ordner; der zweite liefert `1`, und `read` einer Datei unter `.cache` antwortet mit 403 |
| `rusterpret serve` in einer Kopie von `research/2026-12-05-local-library/project`, danach `curl http://127.0.0.1:8787/`, danach `self.start + 1` in `mylib/src/lib.rs` zu `self.start + 2` geändert | `1`, und `2` bei der nächsten Anfrage, mit unberührter Seite und ohne Neustart; `cargo run` im selben Projekt gibt `1` und `2` aus |
| `RUSTERPRET_TOKEN=my-secret rusterpret serve <copy of examples/site> --api`, danach die vier `curl`-Zeilen des Abschnitts „Die HTTP-API“ | die dort gezeigten Antworten: die Beschreibung von `/double`, `42` für `x=21`, die neue Datei `triple.rs` und `42` von `/triple?x=14` |
| die erste dieser `curl`-Zeilen, einmal ohne das Token und einmal mit dem Token und `Origin: http://example.com` | Status 401 und Status 403 |
| mit `--api` eine Seite, die einen symbolischen Link auf eine Datei des Ordners anlegt und ihn verschiebt | `Ok(())` für beides, und die Datei, gelesen über den verschobenen Link |
| mit `--api` eine Seite, die einen Link mit dem Ziel `x/../about.html` anlegt | 501 mit dem Satz über `..` im Ziel eines Links, und es entstand kein Link |
| mit `--api` `describe` und `run` über die HTTP-API und `GET` einer Seite mit einer ungenutzten Variablen | beide tragen in `diagnostics` die Warnung `unused_variables` in Zeile 2, Spalte 9, aus der Vorbereitung mit Version 1, und `run` den Rumpf `42`; `GET` antwortet nur `42` |
| `rusterpret mcp <copy of examples/site>`, befragt vom offiziellen TypeScript-Client für MCP | elf Tools, drei Prompts, die Dateien des Ordners als Ressourcen und `42` vom Tool `run` für `/double` mit `x=21` |
| `rusterpret mcp <copy of examples/site> --port 8787`, danach `curl 'http://127.0.0.1:8787/double?x=21'`, während der Client verbunden ist | `42`, und das Tool `about` nennt diese Adresse |
| `rusterpret mcp <copy of examples/site> --port 0`, über Standardeingabe gefragt | das Tool `about` nennt einen Port, den das System gewählt hat; `/double?x=21` antwortet `42` mit `Host` `127.0.0.1:<port>` und `localhost:<port>`, und 403 mit `Host: rebound.example`; `tools/list` gibt `run`, `get` und `evaluate` `readOnlyHint` false |
| dasselbe mit `--port <port> --host rebound.example` | `42` mit `Host: rebound.example`, 403 mit `Host: other.example` |
| `rusterpret serve <copy of examples/site> --api`, danach `GET /about.html` mit `Host: rebound.example` | 403, und 200 mit der Adresse des Servers; ohne `--api` 200 unter jedem Namen; `--host` ohne `--api` endet mit der Aufrufhilfe und dem Exit-Code 2 |
| `claude plugin validate ./claude-plugin` und `claude plugin validate .` mit Claude Code 2.1.332 | `✔ Validation passed` für beide, und „These checks found nothing to report“ für das Plugin |
| `mcp-publisher validate server.json` der MCP Registry, Version 1.8.33 | `server.json is valid` |
| die Befehlszeile des Eintrags für die MCP Registry, über die Standardeingabe befragt: `rusterpret mcp <copy of examples/site> --port 0`, und `rusterpret mcp . --port=0` in diesem Ordner | beide Male nennt `about` den Ordner und eine Adresse mit einem Port, den das System gewählt hat, und `/double?x=21` antwortet `42`; `rusterpret serve <copy of examples/site> --api=true` endet mit der Aufrufhilfe und dem Exit-Code 2 |
| die beiden Befehle des Abschnitts „Mit Codex oder Claude Code verwenden“ | nicht auf der Linux-Testmaschine, wo keiner der beiden Clients angemeldet ist. Sie liefen auf einem MacBook, wie dieser Abschnitt sagt |
| Adresse im Browser öffnen, Datei bearbeiten, neu laden | seit 0.0.1 nicht wiederholt, weil der Browser der Testmaschine keine lokalen Adressen öffnen darf. Zuletzt mit 0.0.1 auf einem Mac ausgeführt |
| `rusterpret playground`, danach die vier `curl`-Zeilen des Abschnitts „Ein Playground im Browser“ | die dort gezeigten Antworten: eine Sitzung mit ihrer Vorschau, die Beschreibung ihrer Seite, `303` mit der Adresse der Vorschau, und A-102 als erledigt |
| in dieser Sitzung `read` und `write` über die API, mit `"Erledigt"` geändert zu `"Abhaken"`, danach `GET` der Vorschau | zwei Knöpfe „Abhaken“, keiner „Erledigt“, und A-102 weiterhin erledigt |
| ein zweites `POST` an `/.rusterpret/playground/session`, danach `GET` seiner Vorschau | drei Knöpfe „Erledigt“ und kein Vorgang erledigt |
| `POST /.rusterpret/playground/reset` mit der ersten Sitzung | die alte Vorschau antwortet 404 und die alte Sitzung 401, und die neue Vorschau zeigt drei Knöpfe „Erledigt“ und keinen erledigten Vorgang |
| eine Seite mit einem Typfehler, in eine Sitzung geschrieben, danach `GET` der Vorschau | 500 mit `X-Rusterpret-Error: diagnostic` und `error[E0308]: mismatched types` |
| `GET /` und `GET /about` am Port der Vorschauen, und eine Vorschau, am Port des Editors angefragt | je 404 |
| `POST` an `/.rusterpret/playground/session` mit `Origin: http://example.com` und mit `Host: example.com` | je 403 |
| `rusterpret playground --sessions 1`, danach zwei Sitzungen | die zweite antwortet 503 mit der Art `busy` |
| `rusterpret playground --idle 2`, eine Sitzung, und ihre Vorschau sofort und nach 3.5 Sekunden | 200, danach 404 |
| `rusterpret playground --one-address`, eine Sitzung und ihre Vorschau | die Vorschau ist die relative Adresse `.rusterpret/preview/<key>/`, und ihre Antwort trägt `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'` |
| `node tests/playground/page.mjs`, das das Skript der Seite gegen zwei echte Playgrounds und einen Stellvertreter für das Dokument laufen lässt | 40 Prüfungen bestanden |
| die Seite des Playgrounds in einem Browser | nicht auf der Linux-Testmaschine, die dafür keinen Browser hat. Der prüfende Agent öffnete sie in Chromium 158 auf macOS 27.0.1 mit dem Code von 0.1.13, Commit `aa1e014`: 19 Prüfungen eines Besuchers und 2 des Verlaufs des Browsers bestanden. Die Dateien der Seite haben sich nach 0.1.13 nicht geändert |
| eine Sitzung in einer virtuellen Maschine (`--machine`, `--kernel`, `--image`) | nicht ausgeführt. Die Linux-Testmaschine hat keinen Zugriff auf `/dev/kvm`. Ein Test startet den Playground mit einem Stellvertreter für Firecracker und prüft den Plan der Maschine und den Weg zu ihrem Socket |
| `cargo test` | 435 Tests bestanden, 8 ignoriert: der Benchmark, der Dauerlauf, die fünf Tests des Kaltstarts und ein Helfer, den die Tests als eigenen Prozess starten |
| `RUSTERPRET_TARGET=aarch64-apple-darwin cargo test`, was jeden Test mit der Standardbibliothek von macOS auf Apple Silicon ausführt, unter Linux interpretiert | jeder Test bestanden, außer zweien, die absichtlich ausgelassen werden: Einer vergleicht Vektorcode von x86_64, und einer vergleicht die Argumente einer lokalen Bibliothek mit `cargo check -v` für dieses Ziel, für das die Toolchain des Hosts keine Standardbibliothek hat |
| `uv run --no-project measure.py <results> <program of 0.1.33> <port> benchmarks crates`, was `cargo test --release --test acceptance benchmark -- --ignored --nocapture` sechsmal ausführt; jede seiner Phasen lief zuletzt für 0.1.30 | die Messwerte in `BENCHMARKS.md` |
| `RUSTERPRET_REFERENCE=<folder with the TypeScript SDK for MCP> uv run --no-project testctl.py full` | Formatierung, Lint, das Fuzz-Paket, Tests, die Prüfung mit dem Referenzclient, vertiefter Zufallslauf, drei Minuten Fuzzing für jedes der vier Ziele, der Kaltstart und Paket bestanden |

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

Die Schnittstelle für Programme wird auf dieselbe Weise getestet. Dieselben Aufrufe gehen durch die
HTTP-API, durch MCP über HTTP und durch MCP über die Standardeingabe und müssen dasselbe zurückgeben,
und jedes Ergebnis wird gegen das Schema geprüft, das sein Tool ankündigt.

[`CONTRIBUTING.md`](../../CONTRIBUTING.md) erklärt, wie du einen Checkout einrichtest, wie die Tests
aufgebaut sind, welchen Regeln der Code folgt und wie ein Release entsteht.

## Dokumente

- [`CHANGELOG.md`](CHANGELOG.md): was jede Version enthält, die Entscheidungen dahinter und was daraus gelernt wurde
- [`BENCHMARKS.md`](BENCHMARKS.md): alle Messungen, mit Methode und Maschine
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md): Entwicklung, Tests, Regeln, Releases (nur auf Englisch)

Dieses README, das Changelog und die Benchmarks werden in sechs Sprachen gepflegt: Englisch, Deutsch,
Spanisch, Französisch, Türkisch und Arabisch. Die Meldungen des Programms selbst und die Diagnosen des
Compilers sind englisch.

## Bekannte Grenzen von 0.1.49

- **Ab 0.1.49: Ein Link im Ordner eines Projekts im Cache-Ordner wird abgelehnt, und drei Dinge
  bleiben offen.** Vor ihrem ersten Zugriff prüft eine Vorbereitung, dass `crates/<project>` im
  Cache-Ordner und `calls`, `manifests`, `shared` und `no-target-specifications` darin Ordner sind
  und `message-of-cargo.txt` eine Datei, wo sie existieren, und dass kein Eintrag direkt in
  `crates/<project>` oder direkt in dessen `shared` ein Link ist. Der Ordner jedes Laufs,
  `calls/<number>-<run>` und die Kopien in `manifests`, wird neu angelegt und nie durch das, was
  unter seinem Namen steht: Ein dort zurückgelassener Ordner wird zuerst entfernt, und ein Link oder
  eine Datei beendet die Anfrage. Alles davon beendet die Anfrage mit 503 und dem Pfad, und nichts
  wird geschrieben. Bis 0.1.48 folgte Rusterpret einem solchen Link: Es schrieb und entfernte seine
  eigenen Dateien dahinter, und durch einen Link unter dem Namen eines Laufs schrieb es den
  Schnappschuss der Konfiguration von cargo, der ein Token enthalten kann. Nur wer in deinen
  Cache-Ordner schreiben kann, kann einen legen. Was offen bleibt: das Fenster zwischen der Prüfung
  und der Verwendung, sodass ein Link, der nach der Prüfung gelegt wird, während cargo läuft, nicht
  bemerkt wird; Ordner, die cargo tiefer im Build-Ordner anlegt, werden nicht geprüft; und ein Link
  oberhalb von `crates/<project>` bleibt erlaubt, weil ein Cache-Ordner, der über einen Link
  erreicht wird, ein gewöhnlicher Fall ist.
- **Ab 0.1.48: Anfragen, die auf eine Zeit warten, begrenzt nur das System.** Der Server hat keine
  Zahl von Anfragen, die zugleich warten dürfen: 300 Anfragen, die je 5 Sekunden schliefen, brachten
  ihn auf 301 Threads und 80 MiB, von denen 74 MiB danach blieben (ein Lauf unter Linux unter
  fremder Last). Eine Anfrage, deren Client die Verbindung geschlossen hat, wird nicht beendet; sie
  wartet weiter bis zu ihrer Zeit oder bis zum Limit von 10 Sekunden. Zusammen kann ein Client mit
  kurzen Verbindungen viele wartende Anfragen zurücklassen. Das ist nicht schlimmer als eine
  Anfrage, die bis zum Schrittlimit rechnet, aber billiger herbeizuführen. Liefere Seiten, die
  schlafen, nicht an Clients aus, denen du nicht vertraust.
- **Unter macOS macht seit 0.1.43 das System selbst `fs::copy`, über einen eigenen Ordner,** damit
  die erweiterten Attribute, die Flags und der Resource Fork einer Datei wie nativ mitkommen. Was
  aus der Bauweise folgt: Eine Seite unter macOS kann keinen Namen verwenden, der mit
  `.rusterpret-copy-` beginnt, in beliebiger Groß- und Kleinschreibung seiner Buchstaben (501). Wird
  der Server mitten in einer Kopie hart beendet, bleibt ein Ordner dieses Namens im Ordner des
  Ziels; eine Seite sieht ihn in einer Auflistung und kann ihn weder benennen noch entfernen,
  `fs::remove_dir_all` des Ordners darüber endet mit 501, und du entfernst ihn von Hand, weil
  Rusterpret das nie tut. Lass unter macOS nicht zwei Server verschiedener Versionen denselben
  Ordner ausliefern: Ein Server von 0.1.42 oder älter hält seine Seiten nicht von diesem Ordner
  fern. Der Interpreter vergleicht nicht den Besitzer des Ordners, den er angelegt hat; er prüft,
  dass der Ordner der ist, den er geöffnet hat, und dass er leer ist. Wo das Dateisystem keine Datei
  nach ihrer Identität benennt oder keinen harten Link annimmt, wird eine Kopie mit 501 beantwortet.
  Dass keine Seite den Ordner einer Kopie unter irgendeinem Namen erreicht, wurde unter Linux mit
  der interpretierten Standardbibliothek von macOS ausgeführt und nicht unter macOS; eine Kopie von
  einem Volume auf ein anderes wurde nach der Veröffentlichung auf einem Mac ausgeführt und ergibt,
  was die native Kopie ergibt. Ein Pfad über mehr als 32 symbolische Links oder von 1,024 Bytes und
  mehr endet unter macOS seit 0.1.43 wie nativ (auf einem Mac ausgeführt).
- Solange die Schnittstelle eingeschaltet ist, wird ein Crate allein aus den Dateien seines eigenen
  Ordners kompiliert, ein Crate, das eine Datei außerhalb davon einbindet, kompiliert dort also
  nicht, und eine Seite oder eine lokale Bibliothek bindet eine Datei über einen relativen Pfad oder
  über den Platzhalter eines Crates ein, nicht über einen absoluten Pfad. Ein Cargo-Home, das im
  ausgelieferten Ordner liegt, wird als Ordner des Projekts abgelehnt; eine Toolchain darin wurde
  mit der Schnittstelle nicht ausprobiert. Ein Programm hinter der Schnittstelle kennt den Pfad des
  ausgelieferten Ordners und die Nummer des Serverprozesses; und der Hinweis „use `mod x`“ des
  Compilers erscheint dort nicht, siehe
  [Was eine Seite lesen kann, solange die Schnittstelle eingeschaltet ist](#was-eine-seite-lesen-kann-solange-die-schnittstelle-eingeschaltet-ist).
- Ein Argument, das kein gültiges UTF-8 ist, etwa ein Ordner, der in anderen Bytes benannt ist, wird
  beim Start mit Exit-Code 2 abgelehnt (seit 0.1.34; vorher wurde es ausgelassen und der Ordner des
  Starts ausgeliefert). Ein Server, der in einem solchen Ordner gestartet wird, ohne ihn zu nennen,
  liefert ihn aus.
- Zwei Einstiegspunkte pro Seite, `run` für `GET` und `post` für ein Formular. Eine Seite wählt ihren
  Status und eine `Location`, aber keine anderen Header und keine Cookies. Ein Formular wird als
  `application/x-www-form-urlencoded` von höchstens 64 KiB gelesen, ohne Dateien.
- Eine Panic hat keinen Backtrace. Der Text des Standard-Hooks für Panics geht ins Log des Servers,
  ohne dessen Hinweis zu Backtraces.
- Ein Link, den eine Seite anlegt, darf kein `..` in seinem Ziel enthalten, auch wenn das Ziel im
  Ordner liegt, und ebenso wenig ein harter Link, den eine Seite von einem Link anlegt: Die Anfrage
  endet mit 501, wo natives Rust den Link anlegt. Ein relatives Ziel ohne
  `..` und ein absolutes bleiben nach jedem Verschieben drinnen. Ein Link, den du selbst anlegst,
  darf `..` enthalten, und jeder Zugriff über ihn wird geprüft.
- In einer Diagnose nennt Rusterpret Typen mit ihrem ganzen Pfad, `std::string::String`, wo `rustc`
  `String` schreibt, und einen langen Typ ganz, wo `rustc` ihn in eine Datei schreibt. Der Text der
  Diagnosen einer Vorbereitung endet nach 128 KiB, wie JSON sie zählt, mit einer Zeile, die sagt, wie
  viel weggelassen wurde.
- Ein Parameter von `run` oder `post` vom Typ `&mut str` beendet die Anfrage mit 501. Ganzzahlen
  von 128 Bit sind seit 0.1.35 als Parameter möglich.
- Der Cache-Ordner behält die Bibliotheken früherer Versionen, bis `rusterpret cache prune` sie
  entfernt; nichts entfernt sie von selbst.
- Die Seite eines Projekts und ihre lokalen Bibliotheken übersetzt Rusterpret, nicht cargo, mit den
  Einstellungen, die cargo ihnen in seinen eigenen Aufrufen des Compilers gibt. Von den Flags für
  den Compiler werden zehn übernommen, siehe [Eigene Bibliotheken](#eigene-bibliotheken); ein
  Projekt, das ein anderes setzt, bekommt eine 501, die es nennt, und ebenso jedes Flag in der
  Umgebung des Servers, solange die Schnittstelle eingeschaltet ist.
- Eine Seite erreicht nur die Dateien unterhalb des ausgelieferten Ordners, und solange die
  Schnittstelle für Programme eingeschaltet ist, nur die, die die Schnittstelle erreicht. Jeder Pfad
  wird über offene Ordner verwendet, von den Aufrufen einer Seite, von den Operationen der
  Schnittstelle, von der Auslieferung einer Datei und vom Compiler, solange die Schnittstelle
  eingeschaltet ist, sodass ein Ordner, der zwischen der Prüfung eines Pfads und seiner Verwendung
  gegen einen Link getauscht wird, ihn nicht hinausführen kann. Eine Datei, deren Pfad sich in diesem
  Moment geändert hat, wird nicht ausgeliefert (404). Auf einem Dateisystem, das eine Datei nicht
  relativ zu einem offenen Ordner benennen kann (kein `/proc/self/fd` und kein `/.vol`), enden eine
  Änderung der Rechte, das Anlegen eines Ordners mit einem Modus, Links und ein Pfad über einen Link
  mit 501, und die Schnittstelle liest und schreibt dort nicht über einen Link. Ein Ordner, den ein
  anderes Programm aus dem ausgelieferten Ordner verschiebt, während eine Seite darin arbeitet, bleibt
  für diese Anfrage über Namen unterhalb davon nutzbar, wie nativ, aber eine Seite kann nicht aus ihm
  hinaufgehen. Der Eigentümer einer Datei lässt sich noch nicht ändern. Dateizugriffe unter macOS
  wurden auf einem Mac mit dem Beispiel zum Speichern und den Tests von 0.1.8 bis 0.1.11 geprüft; die
  Tests, die einen Ordner tauschen, während ein Aufruf läuft, sind nicht auf einem Mac gelaufen.
- Eine Anfrage, die auf eine Dateisperre wartet, versucht es alle 1 bis 16 ms erneut. Sie kann
  eine freigegebene Sperre also bis zu 16 ms später bekommen als ein natives Programm, und ihr Warten
  erscheint nicht in `/proc/locks`. Nach 30 Sekunden, oder `--lock-limit`, endet sie mit einem
  Fehler.
- Die Umgebung und fremde Funktionen werden noch nicht unterstützt, die Standardeingabe ebenfalls
  nicht. Ab 0.1.47 laufen Threads unter Linux, einer nach dem anderen und mit den fünf Grenzen, die
  unter [Threads](#threads) stehen; unter macOS wird der Start eines Threads mit 501 beantwortet.
  Das Changelog von 0.1.3
  führt auf, was dessen Review sonst noch als nicht unterstützt gefunden hat, und das von 0.1.4,
  was davon jetzt funktioniert.
- An wenigen Stellen zeigt eine Seite etwas anderes als dieselbe Datei, als natives Programm gebaut:
  `std::any::type_name` und `module_path!` nennen das Crate einer Seite `rusterpret_source`, außer
  wenn die Seite die Datei eines Ziels ihres Pakets ist (seit 0.1.33): `src/lib.rs`, `src/main.rs`,
  eine Datei unter `src/bin` oder eine Datei, die ein `[[bin]]` oder `[lib]` nennt, hat den Namen,
  den cargo diesem Ziel gibt. Rusterpret kompiliert jede Seite als Wurzel eines eigenen Crates,
  daher ist eine Seite, die nativ ein Modul der Bibliothek ist, etwa `src/foo.rs` hinter `mod foo;`,
  weiterhin `rusterpret_source`, wo das native Programm `my_pack::foo` sagt, und ebenso eine Datei
  unter `examples`, `tests` oder `benches` oder in einem tieferen Ordner unter `src/bin`, die cargo
  selbst findet. Wenn sich zwei Ziele eine Datei teilen, hat die Seite den Namen der Bibliothek,
  sonst den des Ziels, das das Manifest zuerst nennt. Eine Panic in der Bibliothek
  nennt immer die Datei im Ordner der Toolchain, auf x86_64 wird eine
  `HashMap` mit einem festen Hasher ab 100 Einträgen in anderer Reihenfolge durchlaufen und ein
  `HashSet` mit 1 bis 7 Elementen hat eine Kapazität von 7 statt 14 (Rust verspricht keines von
  beiden; die Bibliothek wird mit `--cfg miri` vorbereitet, unter dem die Tabelle eine schmalere
  Gruppe nimmt), `Backtrace::force_capture()` zeichnet nichts auf, und
  `is_x86_feature_detected!` und `is_aarch64_feature_detected!` melden nur die Merkmale, die das
  Ziel beim Kompilieren einschaltet. Die Liste steht in den Changelogs von 0.1.3 und 0.1.10.
- Ein `static` beginnt in jeder Anfrage mit seinem Anfangswert. Was eine Seite über eine Anfrage
  hinaus behält, schreibt sie in eine Datei.
- Undefiniertes Verhalten in `unsafe`-Code wird nicht erkannt.
- Jede `.rs`-Datei eines Ordners ist eine Seite, auch eine Moduldatei. Direkt angefragt, antwortet ein
  Modul, dass sein Einstiegspunkt fehlt.
- Eine Datei wird geprüft, wenn eine Anfrage eintrifft. Es gibt keinen Watcher im Hintergrund.
- Eine Analyse, die an ihrer Frist gestoppt wird, wird nicht erklärt. Die Antwort sagt nicht, was der
  Compiler gerade getan hat.
- Nur der neueste Inhalt jeder Seite wird behalten. Kehrst du zu einem früheren Inhalt zurück, wird er
  neu vorbereitet.
- Ein Thread pro Verbindung, kein Keep-Alive. Das ist ein Entwicklungsserver für eine einzelne Maschine.
- Stoppt der Interpreter eine Seite selbst, an einem Limit oder an etwas, das er nicht ausführen
  kann, wird die Ausgabe, die noch im Puffer der Standardausgabe stand, seit 0.1.41 ins Log
  geschrieben; bis 0.1.40 ging sie nach dem letzten Zeilenvorschub verloren. Seit 0.1.45 auch, wenn
  die Seite gestoppt wird, während die Standardbibliothek in diesen Puffer schreibt oder die Sperre
  der Standardausgabe nimmt. Wurde die Seite gestoppt, während der Puffer hinausging, wird er
  ausgelassen, und die Meldung sagt es, damit kein Byte doppelt geschrieben wird. Die Ausgabe bleibt
  kürzer als nativ, wo kein Limit das Programm stoppt. Außer wenn die Seite innerhalb eines
  Schreibens gestoppt wurde, läuft nach dem Stopp auch das Schließen der Standardbibliothek, mit
  einem Kontingent von 1,000,000 Schritten. Ein globaler Allokator der Seite kann darin laufen, wenn
  der Puffer freigegeben wird, und was er dort tut, geschieht: Er kann eine Datei im ausgelieferten
  Ordner schreiben oder eine zweite Meldung ausgeben. Die Antwort bleibt die des Stopps.
- Eine Seite kann gleichzeitig so viele Dateien öffnen wie das native Programm unter derselben
  weichen Grenze, und höchstens 1,021: Oberhalb einer weichen Grenze von 1,024 macht das native
  Programm bis zu seiner Grenze weiter (4,093 unter 4,096), und die Seite hält bei 1,021 an. Für die
  Deskriptoren, die er selbst hält, hebt der Server beim Start die weiche Grenze seines eigenen
  Prozesses um 64 an, innerhalb der harten Grenze, sodass eine Anfrage, die eintrifft, während eine
  Seite alle ihre Dateien hält, wie gewohnt beantwortet wird (gemessen auf Linux unter den weichen
  Grenzen 64, 256, 1,024, 4,096 und 16,384). Die Analyseprozesse und cargo erben diese Grenze, die
  weiche Grenze des Starts plus 64. Wo die harte Grenze dem Server weniger als 64 lässt, sagt er das
  beim Start in einer Zeile, und eine Seite stößt dann zuerst an die Grenze des Servers, früher als
  das native Programm. Seiten, die gleichzeitig laufen, teilen sich den Vorrat des Prozesses.
- Der MCP-Server sendet keine Benachrichtigungen. Von einer geänderten Datei erfährt ein Client, wenn
  er erneut fragt. Geprüft wurde er mit dem offiziellen TypeScript-Client für MCP und auf einem Mac
  mit Codex CLI 0.174.0 und Claude Code 2.1.336 (0.1.14); unter Linux hat ihn kein Assistent
  bedient.
- Die Schnittstelle kann keinen Server starten oder stoppen. Einen Body gibt sie einer Seite nur als
  Formular, mit `run` und `evaluate`, so wie ein Browser.
- Der Playground hält seine Sitzungen mit den Prüfungen der Schnittstelle getrennt und mit nichts
  vom Betriebssystem. Er ist für den eigenen Rechner gedacht und lauscht nur auf `127.0.0.1`. Eine
  virtuelle Maschine für jede Sitzung ist geschrieben: die Optionen, der erste Prozess des Gastes
  und ein Skript, das das Abbild baut. Nichts davon ist in einer Maschine gelaufen, weil die
  Linux-Testmaschine keinen Zugriff auf `/dev/kvm` hat: nicht das Booten, nicht die Grenzen und
  kein einziger Angriff dagegen. Der Test der elf Versuche, aus einer Sitzung auszubrechen, lief
  nur auf Linux. Ein Playground, der hart beendet wird, lässt die Ordner seiner Sitzungen zurück,
  bis der nächste am selben Port startet. `about` nennt einer Sitzung den Pfad ihres Ordners auf
  dem Rechner, und `current_dir`, `canonicalize` und `path::absolute` nennen ihn ebenso einer Seite
  dieser Sitzung.
- Die Seite des Playgrounds wurde in einem Browser geöffnet, Chromium 158 auf macOS. Firefox und
  Safari haben sie nicht gezeigt. Der Editor ist ein einfaches Textfeld für die eine Datei
  `index.rs`, ohne Hervorhebung und ohne Vervollständigung, und eine Datei von mehr als 1 MiB wird
  nicht angenommen. Die Seite in der Vorschau ist das Beispiel, wie es ist, ohne eigene Stile.
- Eine Seite in einer Vorschau liegt unterhalb von `/.rusterpret/preview/<key>/`. Ein Link oder
  ein Formular, das eine Adresse ab der Wurzel nennt, wie `href="/about"`, verlässt die Vorschau
  und bekommt 404.
- Die erste Anfrage nach einer Änderung dauert auf der Linux-Testmaschine je nach Seite 6 bis 38 ms.
  Eine Anfrage, die in dem Moment eintrifft, in dem der Server gestartet ist, dauert etwa 36 ms, und
  eine, die 0.2 Sekunden später eintrifft, 28 ms. Die Zahlen stehen in
  [`BENCHMARKS.md`](BENCHMARKS.md).
- Ein Projekt darf nur von Crates von crates.io und von seinen eigenen Bibliotheken unterhalb seines
  Ordners abhängen, ohne Build-Skript und ohne prozedurales Makro. Ein Crate von crates.io darf
  `#![feature]` nicht einschalten, weil Rusterpret cargo mit `-Zallow-features=` startet; die Antwort ist seit
  0.1.44 eine 501 und nennt das Crate. Eine
  lokale Bibliothek, die über einen Link erreicht wird, ein Crate aus git oder aus einer anderen
  Registry und ein Workspace ohne Paket an seiner Wurzel werden abgelehnt, und solange die
  Schnittstelle eingeschaltet ist, auch `members = ["crates/*"]`, wo `crates/[a-z]*` läuft. Cargo
  läuft offline: Was nicht im Cargo-Home liegt, holst du selbst mit `cargo fetch`. Eine gescheiterte Vorbereitung
  bleibt bestehen, bis sich `Cargo.toml`, `Cargo.lock` oder eine Konfigurationsdatei von cargo
  ändert oder der Server startet. Ein Server, der eine einzelne Datei ausliefert, liest keine
  `Cargo.toml`. Mit eingeschalteter Schnittstelle startet der Server nicht, wenn der Cache-Ordner im
  ausgelieferten Ordner unter einem ersten Namen ohne Punkt liegt, wie `~/Library/Caches/rusterpret`
  unter macOS, wenn der Home-Ordner selbst ausgeliefert wird (auf einem Mac mit 0.1.42 ausgeführt,
  mit einem für die Prüfung angelegten Home-Ordner); `RUSTERPRET_CACHE` nennt dann einen
  anderen Ordner. Was cargo geprüft hat, bleibt im Cache-Ordner, in einem Ordner je Projekt.
- Seit 0.1.20 bekommen eine Seite und eine lokale Bibliothek aus cargos eigenen Aufrufen des
  Compilers, was cargo einem Paket nativ gibt: die Stufen von `[lints]` in `Cargo.toml`, zehn Flags
  für den Compiler aus einer Konfiguration von cargo und aus der Umgebung und die Umgebung, die
  cargo für ein Paket setzt, wie `CARGO_PKG_NAME`. Ein Name von `[env]` seiner Konfiguration
  erreicht den Code ohne Schnittstelle; solange sie eingeschaltet ist, lehnt eine Konfiguration, die
  `[env]` setzt, das Projekt mit 501 ab. Ein Flag außerhalb der zehn lehnt das Projekt mit 501 und
  seinem Namen ab.
- Wenn `Cargo.lock` fehlt oder nicht zu `Cargo.toml` passt, etwa nachdem sich die Version einer
  lokalen Bibliothek geändert hat, schreibt Rusterpret die Datei wie `cargo run`, ohne das Netz.
  Braucht das Lockfile ein Paket, das nicht im cargo-Home liegt, antwortet es mit 500, nennt
  `cargo generate-lockfile` und schreibt nichts. Eine Sitzung des Playgrounds schreibt nie eines.
  Was cargo im bedienten Ordner hält, wird geprüft, bevor die Datei geschrieben wird; ein Projekt,
  das danach für etwas abgelehnt wird, das Rusterpret noch nicht ausführen kann, behält das
  geschriebene Lockfile, weil `cargo run` es dort ebenfalls schreibt. Durch ein `Cargo.lock`, das
  ein Link ist, wird nicht geschrieben, und es wird nicht ersetzt (501, wo cargo hindurchschreibt),
  und eines ohne Schreibrecht bleibt, wie es ist (500, wie nativ). Rusterpret hält beim Schreiben
  keine Sperre des Pakets: Ein Editor, der `Cargo.lock` im selben Augenblick speichert, kann seine
  Änderung verlieren.
- Ein Paket des Projekts mit anderen `overflow-checks` als die Seite, gesetzt mit
  `[profile.dev.package.<name>]` oder `[profile.release.package.<name>]`, läuft seit 0.1.38: Jede
  Funktion folgt dem Crate, durch dessen Code sie läuft, wie in dem Programm, das cargo baut,
  verglichen mit `cargo run`. Seit 0.1.39 gilt das auch, wo zwei Crates mit verschiedenen
  Einstellungen dieselbe Funktion exportieren: Rusterpret fragt cargo nach den Namen, die die Crates
  im Programm von `cargo run` haben, und nimmt die Kopie, die rustc nimmt. Weiter mit 501
  beantwortet werden: verschiedene Überlaufprüfungen neben verschiedenen opt-levels; ein solches
  Projekt, das für ein anderes Ziel analysiert wird; zwei Versionen eines Crates oder zwei Crates
  gleichen Namens unter den Paketen; eine Funktion, die ein Crate der Standardbibliothek und ein
  Crate des Projekts beide mit verschiedenen Einstellungen exportieren; und ein Fall, in dem cargo
  nicht jedes Crate dieses Programms nennt. Gibt man jedem Paket die Einstellung der Seite, läuft es
  immer. Ein solches Projekt zahlt für diese Frage: etwa 113 ms mehr für jede Vorbereitung der
  Abhängigkeiten, bei einem Start und nach einer Änderung von `Cargo.toml`, gemessen für 0.1.39 mit
  einer Abhängigkeit (`BENCHMARKS.md`); eine Änderung einer Seite zahlt nichts. Von 0.1.36 bis 0.1.37 wurde jedes solche Projekt mit 501 beantwortet, und vor 0.1.36 wurden
  die Funktionen der Standardbibliothek in jeder Seite geprüft.
- Seit 0.1.36 wird `include` in einer Konfiguration von cargo so genommen, wie cargo es nimmt, auch
  verschachtelt und mit `optional`: Rusterpret folgt den Dateien, bevor cargo läuft, beobachtet sie,
  und jede Regel für eine Konfiguration gilt auch in ihnen. Mit 501 abgelehnt werden eine
  eingebundene Datei, die eine benannte Pipe oder größer als 16 MiB ist, mehr als 64 eingebundene
  Dateien und, solange die Schnittstelle für Programme eingeschaltet ist, eine eingebundene Datei
  außerhalb des ausgelieferten Ordners aus einer Konfiguration darin und eine eingebundene Datei
  darin, die über einen Link erreicht wird oder einen zweiten Namen hat. In 0.1.36 wurde hinter der
  Schnittstelle jedes `include` in oder in den ausgelieferten Ordner abgelehnt; seit 0.1.37 lässt
  der Schnappschuss unten es zu. Ein Kreis von Einbindungen endet mit 500, wie cargo endet.
- Seit 0.1.37 liest cargo die Konfiguration eines Projekts einmal: Rusterpret nimmt, was
  `cargo config get` liefert, in einen Schnappschuss, prüft den Schnappschuss und führt jeden
  späteren Aufruf von cargo damit in einem eigenen leeren Ordner aus, sodass eine nach der Prüfung
  geänderte Konfiguration keinen Aufruf erreicht. Daraus folgen vier Dinge. Ein Wert der
  Konfiguration mit einem Zeilenumbruch wird mit 501 beantwortet, weil der Schnappschuss ihn nicht
  unterscheiden kann; 0.1.36 antwortete wie `cargo run`. Eine Konfiguration von
  cargo über dem Cache-Ordner, die nicht über dem Projekt liegt, wird mit 501 beantwortet, weil
  cargo sie dort nehmen würde; setze `RUSTERPRET_CACHE` auf einen anderen Ordner. Eine Liste wie
  `build.rustflags`, die sowohl eine Konfiguration als auch die Umgebung des Servers setzen, wird mit
  501 beantwortet, wo cargo die beiden verbindet. Und die Konfiguration des Cargo-Home liest cargo
  weiterhin bei jedem Aufruf selbst.
- Auf einem Dateisystem, das Groß- und Kleinschreibung oder die zwei Unicode-Formen eines
  Buchstabens nicht unterscheidet (APFS), wird ein Mitglied oder eine lokale Bibliothek, deren Name
  in einer anderen Form geschrieben ist als ihr Ordner, seit 0.1.36 genommen, wie cargo es nimmt;
  vorher antwortete es mit 501.
- Solange die Schnittstelle für Programme eingeschaltet ist, ist ein Name, der mit einem Punkt
  beginnt, vor ihr verborgen, und seit 0.1.36 auch ein Name, dessen Punkt hinter Leerraum, einem
  ignorierbaren Zeichen, einem Formatzeichen oder einem kombinierenden Zeichen steht oder ein Punkt
  einer anderen Breite ist. Auf einem Dateisystem, das mehrere Schreibweisen als einen Namen nimmt
  (APFS unter macOS), ist `.Cargo/config.toml` die Konfiguration von cargo selbst. Dort ist der
  Schutz der Konfiguration von cargo hinter der Schnittstelle allein durch diese Regel der Namen
  gezeigt und nicht durch einen Lauf: Der Test der 23 Schreibweisen lief unter Linux, wo die
  Schreibweisen verschiedene Namen sind, und wurde nicht auf einem Mac ausgeführt.
- Seit 0.1.37 wird `include` im ausgelieferten Ordner hinter der Schnittstelle angenommen, und eine
  Datei der Konfiguration, die gegen einen Link getauscht wird, bevor cargo sie liest, wird
  abgelehnt. Der Test dieses Tauschs
  (`behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused`)
  lief unter Linux und wurde nicht unter macOS ausgeführt: Der prüfende Agent auf dem Mac lehnte
  ihn ab.
  Dasselbe gilt für den Test einer eingebundenen Datei, die in diesem Fenster beginnt, eine Datei
  außerhalb einzubinden (`behind_the_interface_an_included_file_that_starts_to_include_outside_before_cargo_reads_it_is_refused`).
- Seit 0.1.36 werden `resolver.lockfile-path` und `build.build-dir` in einer Konfiguration von cargo
  und `CARGO_RESOLVER_LOCKFILE_PATH` und `CARGO_BUILD_BUILD_DIR` in der Umgebung des Servers mit 501
  beantwortet, und jeder Aufruf von cargo bekommt das Lockfile und den Build-Ordner, die
  Rusterpret ihm gibt. Vorher las und schrieb cargo ein Lockfile oder einen Build-Ordner dort, wo
  eine solche Einstellung sie nannte, auch außerhalb des ausgelieferten Ordners und auch, solange
  die Schnittstelle für Programme eingeschaltet war. Die Flags für den Compiler, die Rusterpret
  geprüft hat, erreichen cargo als `CARGO_ENCODED_RUSTFLAGS`, sodass eine nach der Prüfung geänderte
  Konfiguration keine anderen Flags bringt, und der Wrapper von Rusterpret startet kein anderes
  Programm als den Compiler seiner Toolchain. Eine Konfigurationsdatei oder ein `Cargo.lock`, das
  eine benannte Pipe oder größer als 16 MiB ist, wird ebenfalls mit 501 beantwortet, ebenso eine
  Verzeichnisquelle, deren Pakete etwas enthalten, das keine Datei ist. Seit 0.1.22 wird auch die
  `Cargo.toml` einer lokalen Bibliothek von mehr als 16 MiB mit 501 beantwortet; 0.1.19 bis 0.1.21
  lasen sie und sahen keine Änderung darin.
- Die Standardbibliothek wird mit cargo im Cache-Ordner vorbereitet, und cargo liest jede
  `.cargo/config.toml` in einem Ordner darüber, auch `~/.cargo/config.toml`, wenn der Cache an
  seinem üblichen Ort liegt. Seit 0.1.19 erreicht nichts, was eine solche Konfiguration setzt, die
  Bibliothek: Ein dort genannter Wrapper und ein Linker laufen nicht, und ein Profil, Flags, ein
  Zielordner und eine Quelle, die crates.io ersetzt, werden überstimmt, ebenso die Variablen der
  Umgebung des Servers. Was sich nicht überstimmen lässt, lehnt die Vorbereitung mit 501, der
  Datei oder dem Schlüssel und dem Grund ab: `[env]`, `paths`, `[patch]`, `include`, ein Linker in
  einer Tabelle `target.'cfg(..)'`, eine Überschreibung eines Pakets in `[profile.release]`, eine
  Tabelle, die Rusterpret nicht kennt, und eine Datei, die ein Ordner, eine Pipe, größer als
  16 MiB oder kein gültiges TOML ist. Der Server lauscht trotzdem und bereitet die Bibliothek bei
  der nächsten Anfrage vor, nachdem die Datei repariert ist; der Playground endet bei seinem Start
  mit dem Grund. Um eine solche Einstellung zu behalten, setze `RUSTERPRET_CACHE` auf einen Ordner,
  über dem keine Konfiguration von cargo liegt. Auch eine `Cargo.toml` über dem Cache bestimmt
  nichts: Das Hilfsprojekt der Vorbereitung ist ein eigener Workspace, und ein Projekt, dessen
  Kopie im Cache ein Workspace darüber als Mitglied nähme, wird mit 501 beantwortet.
- `[patch]` und `[replace]` werden an den Köpfen der Tabellen und den Schlüsseln der `Cargo.toml`
  gefunden, in jeder Schreibweise, nicht durch eine Suche nach dem Wort: Eine Abhängigkeit, die
  selbst `patch`, `replace` oder `lints` heißt, läuft. Eine `Cargo.toml`, deren Form Rusterpret
  nicht folgen kann, wird abgelehnt.
- Ein Crate liest `PATH` und `RUST_RECURSION_COUNT` so, wie das über seinen Pfad gestartete cargo
  der festgelegten Toolchain sie gibt, was seit 0.1.47 der Maßstab ist und so verglichen wird, und
  nicht wie `cargo run` über den Proxy von rustup, der `$CARGO_HOME/bin` vor `PATH` setzt und um
  eins hochzählt. Ein Crate aus einer Registry liest `RUST_TARGET_PATH` als leeren Ordner von
  Rusterpret, wo `cargo run` nichts liest, weil der Compiler denselben Namen selbst liest, um nach
  der Beschreibung eines Ziels zu suchen, und ohne ihn in der Kopie des Projekts suchen würde; eine
  lokale Bibliothek liest es wie nativ, unter Linux ausgeführt. Unter Linux und macOS gleich; der
  Vergleich der ganzen Umgebung mit `cargo run` läuft nur unter Linux, weil er `/proc` liest.
- Ein Projekt, dessen `Cargo.toml` seinen Workspace mit `package.workspace` nennt, wird mit 501
  beantwortet, „a project that belongs to a workspace named so is not supported yet“, auch wo es
  nativ läuft.
- Unter macOS antwortet nativ kompiliertes Rust im Release-Profil `sin` und `cos` eines Werts bis
  zu 1 ULP anders als dieselben Funktionen, einzeln gefragt, weil der Compiler sie zu Apples
  `__sincos_stret` zusammenlegt. Rusterpret antwortet wie der Debug-Build und wie die einzeln
  gefragten Funktionen.
- `panic = "abort"` in einem Profil wird mit 501 beantwortet. Die Seite nimmt `overflow-checks` und
  `debug-assertions` aus dem Profil ihres Pakets, wie eine lokale Bibliothek.
- Die Installation braucht den Toolchain-Manager von Rust, 1.0 bis 1.5 GB für die festgelegte Toolchain
  und 15 Sekunden beim ersten Start.
- Jede Version bereitet eine eigene Standardbibliothek vor. Nach einem Update bleibt der Ordner der
  älteren Version im Cache-Ordner, bis du ihn löschst.
- Der Server hält etwa 1.3 MiB Speicher für jede vorbereitete Seite (3 MiB bis 0.1.26). Jeder seiner
  Analyseprozesse, von denen es höchstens vier gibt, belegt vor seiner ersten Vorbereitung 30 MiB
  und danach 98 bis 140 MiB.
- Der Server sendet seinen Analyseprozessen kein Signal, wenn er endet. Jeder von ihnen endet, wenn
  er das Ende seiner Pipe liest. Ab 0.1.49 übergibt der Server jedem von ihnen seine Prozessnummer,
  und einer, der startet, wenn sein Server schon fort ist, endet, bevor er seinen Grundstock nimmt:
  0.015 s nach seinem Start im Median von 11 Starts mit dem Release-Build, wo 0.1.48 0.021 s
  brauchte, und 0.014 s statt 0.627 s mit dem Entwicklungsbuild, der seine 98.8 MB einmal bei seinem
  Start liest (ein Lauf unter Linux unter fremder Last; eine Größenordnung, keine Messung der
  Version). Was bleibt: Ein Prozess, dessen Server stirbt, während er seinen Grundstock nimmt, endet
  erst danach, und ein Prozess, den ein lebender Server gestartet hat, braucht die Zeit seines
  Starts, bevor er sieht, dass sein Server fort ist; nichts verkürzt die Zeit, die das System
  braucht, um das Programm zu laden. Unter 700 Schleifen, die nur rechnen, bei einer Last von 230
  bis 725, war ein solcher Prozess in einem von 7 Läufen mit dem Entwicklungsbuild 36.41 s nach
  seinem Server fort, und in den anderen 6 war nach 0.56 bis 1.70 s keiner mehr übrig. Nicht unter
  macOS ausgeführt.

## Lizenz

Rusterpret ist lizenziert unter einer der beiden Lizenzen

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

nach deiner Wahl.

Sofern du nicht ausdrücklich etwas anderes erklärst, wird jeder Beitrag im Sinne der Apache-2.0-Lizenz,
den du absichtlich zur Aufnahme in Rusterpret einreichst, wie oben angegeben doppelt lizenziert, ohne
zusätzliche Bedingungen oder Auflagen.
