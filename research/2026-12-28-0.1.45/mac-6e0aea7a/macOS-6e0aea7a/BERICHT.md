# macOS-Nachprüfung für Rusterpret dev-0.1.45

Geprüft wurde der Stand `6e0aea7ac931a18cda2e87ae7616bc02e0137112` aus `dev-0.1.45`. Der Branchname bezeichnet den Entwicklungsstand. Das Paket meldet auf diesem Commit noch `0.1.44`. Der private Checkout blieb ohne Quelländerung oder Commit. Die mitgelieferte Toolchain `nightly-2026-11-14` lief nativ auf `aarch64-apple-darwin`. Checkout, Build, Cargo-Home, Server-Cache und Testprojekte waren getrennt vom gemeinsamen Arbeitsstand.

## F26 und F27

| Prüfung | Beobachtung |
|---|---|
| F26, unveränderte Zieltests | Die drei PWD-Varianten Link, erzwungenes und nicht erzwungenes `[env]` stimmten mit Cargo überein. Bei abweichendem Server-PWD ergab der unveränderte Test mit und ohne Start über die Shell für `--analysis-memory` dieselbe Antwort. |
| F26, direkter Start | Projekt mit eigenem Manifest und auf den Projektpfad gesetztem `PWD` in Cargo. Der Server startete aus einem anderen Verzeichnis, das auch sein `PWD` war. HTTP 200 mit genau dem nativen Projekt-PWD, jeweils mit und ohne `--analysis-memory 4096`. macOS akzeptiert die Option und meldet, dass es hier keine Adressraumgrenze erzwingt. |
| F27, unveränderte Zieltests | Der Konfigurationstest hat die reservierten Namen abgewiesen. Crate, Seite und lokale Bibliothek lieferten die vorgesehenen Abwesenheiten beziehungsweise Ablehnungen. Die Seite lief in vier Kombinationen aus HTTP-Modus und Speicheroption. Ihr zusätzlicher Blick in `/proc` ist Linux vorbehalten. |
| F27, nativer Vergleich | Eine eigene Cargo-gepackte Crate meldete für drei Schalter ausschließlich Anwesenheit oder Abwesenheit. Für Paket und alle Vendordateien wurden echte SHA-256-Prüfsummen berechnet. `cargo package` verifizierte das gepackte Crate. Natives `cargo run` lieferte drei Abwesenheiten. Rusterpret lieferte denselben Inhalt jeweils mit HTTP 200 im direkten Modus und mit `--api`. |
| Separates `ps -E` | `/bin/ps -E -p <eigene PID>` zeigte das eigene Kind `/bin/sleep`, das ausschließlich `PROBE_X=1` in seiner Umgebung bekam. Der Marker fehlte in der Ausgabe. Das Kind wurde beendet und abgewartet. Die PS-Rohausgabe wurde verworfen, das Protokoll enthält nur den Trefferstatus. |

Die erste F27-Zusatzprobe erhielt bei `--api` HTTP 501. Ihr Direktstarter hatte den Cargo-Target-Runner in die Serverumgebung übernommen. Rusterpret wies diese Cargo-Variable ausdrücklich ab. Beim Wiederlauf entfernte der Starter die Variable vor dem Serverstart, wie es auch der Acceptance-Starter im Repository tut. Die Portkontrolle über die lokale Bibliothek blieb wirksam. Die Suite verwendete diese Bereinigung über ihren unveränderten Teststarter bereits von Anfang an.

Die Linux-Spiegelprobe `a_crate_and_a_page_read_the_environment_of_cargo_run_in_the_environment_of_the_server` wurde von libtest wegen `/proc` als ignoriert gemeldet. Die Linux-Teilprüfung im korrigierten Seitentest wird im Inventar als teilweise ausgeführt geführt.

## Testumfang und Portkontrolle

Der gezielte Cargo-Lauf wurde mit den sechs freigegebenen Namensfiltern ausgeführt.

```sh
cargo test --release --locked --test acceptance -- a_value_of_the_configuration_never_steers a_crate_compiled_by_cargo_never_reads_a_switch a_page_never_reads_a_variable_rusterpret_sets a_local_library_never_reads_a_variable pwd_of_a_page_is_what_cargo_run_gives with_a_limit_a_project_reads_the_pwd_cargo_gives_it
```

Die vollständige Abnahme wiederholte `cargo test --release --locked --test acceptance` für serielle Gruppen mit jeweils bis zu zwölf exakten Testnamen und den defensiven Gates `compiler-redirect,copy-staging,device-files,duration,fifo,foreign-target,fs-race,guest-network,isolation-probe,limit-memory,limit-time,native-hooks,platform-elf,platform-proc,process-control`. Die Filterdatei enthält die Fälle ohne passendes Gate und den Grund pro Filter. Der erste Suite-Anlauf wurde vor den späten Fällen angehalten. Zwei ungesteuerte Fälle, die eine systemweite Prozessliste oder eine Kalibrierung der Rennprobe abrufen, wurden vor dem Neustart gefiltert. Der zweite Anlauf erschöpfte danach den zugewiesenen Portbereich. `Gate::open` lässt seine Listener im libtest-Prozess bestehen. Die Listenerliste und der fehlgeschlagene Einzelwiederlauf belegen die Adressbelegung. Der Gruppenlauf beendete nach jeder Gruppe seinen libtest-Prozess, damit dessen Listener frei wurden. Jede zulässige Position im Testinventar ging genau einmal in die Gruppenbilanz ein.

Der Portstarter interponierte die Bindestellen auf `127.0.0.1` und ließ dort die Ports `27740–27759` zu. Ein probeweise gestartetes Kind band im selben Cargo-Aufruf einen zweiten zugewiesenen Port. Die Positivkontrolle reichte außerdem Argument, Ausgabe und den absichtlichen Exitcode 7 durch. Lokale Unix-Sockets verwendeten private Testpfade. Das Schlussprotokoll belegt die Freigabe aller 20 TCP- und UDP-Ports.

Die sechs Zieltests liefen im verlangten Release-Profil. Der gruppierte Suite-Lauf behielt dieses Profil bei. Das übliche Acceptance-Profil laut `testctl.py` ist Debug. Die Release-Bilanz enthält native Vergleichsfehler bei Überlaufprüfungen und bei zwei Gleitkommawerten, die um je eine Einheit an der letzten Stelle abwichen. Die betroffenen Fälle wurden mit denselben Gates im Debug-Profil gegengeprüft. Release-Ergebnisse und Debug-Gegenproben sind einzeln belegt.

Die anonymisierten Rohausgaben enthalten die vollständigen Cargo-Logs und Summaries, das Testinventar, die Gate-Ereignisse, die fallweise Zuordnung und die Portbelege. Pfade des Runners wurden ersetzt. Das Testinventar unterscheidet Cargo-Ergebnis und tatsächliche Ausführung im macOS-Zweig.

Zwei weitere Tests werden durch `#[cfg(target_os = "linux")]` auf macOS nicht kompiliert. Sie betreffen die Ablehnung eines vom System nicht umsetzbaren Speicherlimits und das Laden einer Bibliothek durch die Linux-Loader-Variable. Sie gehören nicht zu den 561 Tests im macOS-Inventar.

## Ergebnisse

```text
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 555 filtered out; finished in 32.68s
Summierte Gruppenbilanz (46 Cargo-Läufe): 502 passed; 10 failed; 37 ignored; 0 measured; 12 scoped exclusions.
nicht ausgeführt (Gate)	112
bestanden im macOS-Testzweig	372
nicht ausgeführt (Filter)	12
ignoriert	37
teilweise bestanden	18
fehlgeschlagen	10
Release-Fehler im Debug-Gegenlauf bestanden	10
```

Die Cargo-Summaries aller Einzelläufe stehen vollständig unter rohausgaben/vollstaendige-summaries.txt. Die je Gruppe ausgefilterten Tests werden bei der Gesamtbilanz nur über das eindeutige Testinventar gewertet.
