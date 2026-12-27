# Rusterpret dev-0.1.44 auf macOS

Freigegebener Commit `e521ef809b43816f6f8e73e9c409d975150d9b6d`, Darwin arm64, `nightly-2026-11-14`. Manifest, Script und Binaries melden `0.1.43`.

## Ausgeführt

| Schritt | Exit | Echtzeit |
|---|---:|---:|
| cargo build --release --locked -vv | 0 | 17,93 s |
| cargo package --locked einschließlich Paketverifikation | 0 | 7,27 s |
| cargo install --path aus entpackter Crate, mit --locked | 0 | 16,70 s |
| cargo install --path aus entpackter Crate, ohne --locked | 0 | 16,75 s |

Paket-VCS-Info stimmt mit dem Commit überein. Das Release-Binary sowie beide Installationsbinaries haben je 2.408.064 Byte und dieselbe SHA-256. Der Release-Compileraufruf enthält kein `align-loops`. `install.sh` bestand die Syntaxprüfung, die lokale Darwin-Vorprüfung und zwei inerte Aufrufe mit `--root <Pfad>` bzw. `--root=<Pfad>`. Der Rustup-Ersatz protokollierte die Argumente und legte keine Installation an.

Vier Cargo-Einzelläufe lieferten je 1 bestanden, 0 fehlgeschlagen, 0 ignoriert und 547 herausgefiltert. Die vollständigen Zusammenfassungen stehen in `raw/test-*.log`. Die zwei Originaltests zum übergeordneten Manifest und zum Workspace oberhalb des Caches liefen unverändert. Die zwei anderen nutzten eine private Arbeitskopie mit einem Filter vor dem Aufbau der vendorten Varianten. 38 Serverstarts der Tests sowie ein nachgewiesener Start zur Prüfung des Portstarters blieben auf TCP 23920. Es gab keinen Ground-Skip. Die Tests liefen mit einem eigenen TMPDIR unter /var/tmp und eigenen Rusterpret-Caches.

Beide Installationen lieferten jeweils mit und ohne `--api` 200 mit `42`, 501 `unsupported` für das übergeordnete Manifest mit `cargo-features` und 500 `diagnostic` für das SPECIAL-Zitat aus einer lokalen Bibliothek. Für die Kontrollseite und das übergeordnete Manifest endete natives Cargo mit Exit 0. Für die SPECIAL-Diagnose und den Workspace ohne passenden Eintrag endete Cargo mit Exit 101. Die SPECIAL-Diagnose hat keinen Rust-Fehlercode. Die Workspace-Diagnose stammt von Cargo. Beide installierten Binaries lieferten für letzteren Fall im Standardmodus HTTP 500 `diagnostic`. Der zusätzliche K4-Lauf mit dem gesperrt installierten Binary lieferte HTTP 500 `diagnostic` und beide erwarteten Sätze über die private Manifestkopie im Cache, direkt und hinter einem symbolischen Link. Das ergibt 16 gültige HTTP-Produktantworten und vier native Cargo-Läufe.

Der erste API-Kontrollaufruf wurde durch eine Cargo-Umgebungsvariable des Teststarters abgewiesen. Die erste Runde liegt unter `raw/attempt-01`. Der vollständige Wiederlauf verwendet eine normale Serverumgebung und reicht `--offline` nur an natives Cargo. Alle zugewiesenen Ports 23920–23939 waren zum Ende frei und konnten auf Loopback für TCP und UDP gebunden und wieder geschlossen werden. Der Kandidaten-Checkout blieb sauber.

## Übernommen

Keine Prüfergebnisse eines früheren Stands. Die gepinnte, bereits installierte Toolchain wurde verwendet.

## Übersprungen

- `a_note_of_a_special_file_laid_before_the_call_decides_nothing` manipuliert gezielt einen internen Wrappervermerk.
- Vier vendorte Compilerfeature- und acht vendorte Zitatvarianten leeren die Cargo-Dateiprüfsummen. Der Filter greift vor dem Aufbau. Die zwölf übrigen Compilerfeature- und acht lokalen Zitatvarianten liefen mit den ursprünglichen Fall-Assertions.
- Die SPECIAL-Produktprobe verwendet ausschließlich einen inerten Meldungstext in `compile_error!`.

## Nicht ausführbar in diesem Block

Dokumententest, Tag-Installer und README-Einzeiler sind für die Abnahme des veröffentlichten `0.1.44` vorgesehen.

Die Rohdaten und Startskripte sind pfadanonymisiert. Die Platzhalter `<WORK>`, `<TMPDIR-UNDER-VAR>` und `<USER-HOME>` ersetzen die lokalen Wurzeln.
