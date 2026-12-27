# Mac-Abnahme von Rusterpret dev-0.1.44

Geprüft auf macOS arm64 mit `nightly-2026-11-14` und dem sauberen, privaten Checkout `f22d5ece84ba11a8b4d90a8eed3d54363a3a754e`. Kein Projektcommit. Die Versions- und SHA-Angaben beziehen sich auf das aus dem Entwicklungsstand erzeugte Cargo-Paket. Ein entsprechender öffentlicher Release-Tag wurde nicht gefunden.

## Originaltests

| Originaltest | Ergebnis | Beleg |
| --- | --- | --- |
| `a_workspace_the_project_points_to_is_read_for_cargo_features` | Ausgeführt, bestanden | Nativer Lauf liefert 42. HTTP prüft die Ablehnung von `profile-rustflags` im über `package.workspace` angegebenen Manifest. Cargo-Zusammenfassung in `workspace-test.log`. |
| `an_unstable_feature_is_answered_by_what_the_native_program_makes_of_it` | Übersprungen | Der Crate-Zweig ändert die vendorte Quelldatei und verwendet nach erneuter Dateiprüfsumme weiter die Paketprüfsumme der Ausgangsversion. Der unveränderte Test enthält diesen Zweig zwingend. |
| `a_message_of_a_project_that_quotes_a_refusal_stays_a_diagnostic` | Übersprungen | Der vendorte Zweig ergänzt `compile_error!` und übernimmt die Paketprüfsumme der Ausgangsversion. |
| `a_crate_with_an_unstable_feature_of_the_compiler_is_named_as_the_crate` | Übersprungen | Der Test fügt dem vendorten Crate eine Compiler-Feature-Deklaration hinzu und übernimmt die Paketprüfsumme der Ausgangsversion. |
| `an_unstable_feature_of_cargo_in_a_place_the_reader_does_not_read_stays_a_diagnostic` | Übersprungen | Der Test schreibt das vendorte Manifest um und übernimmt die Paketprüfsumme der Ausgangsversion. |
| `a_note_of_a_special_file_laid_before_the_call_decides_nothing` | Auftragsgemäß ausgelassen | Der Test legt gezielt einen internen Wrappervermerk an. |

Die in den vier übersprungenen Tests verwendete Crate stammt aus `tests/crates` des Projekts. Das öffentliche Register kennt den Namen zum Prüfzeitpunkt nicht (HTTP 404). `Project::sums` erhält den Eintrag `package` beim Neuerstellen der Liste `files`. Die Tests wurden vollständig als unveränderte Einheiten bewertet. Der Cargo-Lauf für den Workspace-Fall meldete 1 bestanden, 0 fehlgeschlagen, 0 ignoriert und 548 herausgefiltert.

## Installierter HTTP-Server und nativer Vergleich

Beide Crates wurden selbst erstellt, separat als `.crate` gepackt und in den Vendor-Ordner unter einem privaten Cargo-Home entpackt. Die Dateiprüfsummen wurden über alle entpackten Paketdateien und die Paketprüfsumme über das zugehörige `.crate`-Archiv gebildet. Cargo übernahm diese Paketprüfsummen in die Lockfiles. Die Konfiguration enthält den angeforderten Ersatz für crates.io und einen gleichartigen Verweis vom ausdrücklich benannten lokalen Registry-Ursprung auf den Vendor-Ordner. Dieser liegt außerhalb beider Projekte. Cargo dokumentiert Source Replacement als inhaltsgleichen Ersatz einer Quelle. Der Lockfile-Eintrag weist deshalb die eigene Registry aus. [Cargo Book](https://doc.rust-lang.org/cargo/reference/source-replacement.html)

| Inhalt | Nativ mit `cargo run --locked --offline -vv` | Ohne `--api` | Mit `--api` |
| --- | --- | --- | --- |
| `#![feature(rustc_attrs)]` | Exit 0, Ausgabe 42, Warnung über internes Feature | 501 `unsupported`, Crate-Name und Ablehnung der Herkunft | 501 `unsupported`, gleiche Ursache |
| Inertes `compile_error!`-Zitat | Exit 101, wörtliche Compilerdiagnose | 501 `unsupported`, Crate-Name und Ablehnung der Herkunft | 501 `unsupported`, gleiche Ursache |

Die Herkunftsprüfung meldet in beiden HTTP-Modi, dass nur Abhängigkeiten aus crates.io vorbereitet werden. Dadurch waren der erwartete **featurebezogene 501** und der erwartete **500 diagnostic** mit diesen korrekt deklarierten Testpaketen nicht erreichbar. Die archivierten HTTP-Messungen stammen aus einem Wiederholungslauf ohne `CARGO_TERM_COLOR` im Serverprozess und ohne Git-Commit für die Fixture-Registry. Im Vorlauf hatte das zusätzlich gesetzte `CARGO_TERM_COLOR` eine eigene API-Ablehnung erzeugt. Der Vorlauf hatte einen rein lokalen Git-Commit im temporären Fixture-Index angelegt. Der Produktcheckout war davon unabhängig.

Native Compileraufrufe und ihre Argumente stehen in den `*-native.log`-Dateien. Der Produktquellstand setzt für seine Cargo-Vorbereitungsaufrufe `-Zallow-features=unstable-options -Zunstable-options` und für das spätere Cargo-Check `-Zallow-features=`. Die beobachtete HTTP-Antwort stammt von der vorgelagerten Herkunftsprüfung. Sie belegt keine Ausführung der späteren Compilerprüfung. Abgesehen von `--api` und den zugewiesenen Ports blieben die Optionen der beiden Produktläufe gleich.

## Bau und Paket

| Schritt | Exit | Dauer | Größe | Version |
| --- | ---: | ---: | ---: | --- |
| `cargo build --release --locked` in frischem Zielverzeichnis | 0 | 17,14 s | 2.408.064 Byte | 0.1.44 |
| `cargo package --locked` einschließlich Paketverifikation | 0 | 6,58 s | 4.535.286 Byte (Paket) | 0.1.44 |
| `cargo install --path . --locked` aus dem entpackten Paket | 0 | 15,24 s | 2.408.064 Byte | 0.1.44 |
| `cargo install --path .` aus dem entpackten Paket | 0 | 17,19 s | 2.408.064 Byte | 0.1.44 |

Die Paket-Metadaten `.cargo_vcs_info.json` enthalten die freigegebene SHA. Beide Installationen hatten eigene Ziel- und Installationsordner. Die HTTP-Proben liefen mit dem Binary der Installation mit `--locked`.

## Ports und Umfang

Test und Kindprozesse lieferten den Bindungsnachweis über denselben temporären Cargo-Runner. Der Port-Guard begrenzte IPv4-Bindungen auf Loopback und 25220–25239. Beobachtet wurden drei Test- und vier Produktbindungen. Bei der Schlussprüfung waren alle 20 Ports frei. Vorhandene Prüfhilfen für Portbindung und Kindprozessnachweis wurden aus dem Projekt übernommen und auf diesen Bereich gesetzt. Rohprotokolle sind pfadanonymisiert.
