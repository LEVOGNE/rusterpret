# Mac-Kandidatenprüfung dev-0.1.38

Commit `f870961867c206b65708975affd85b64c9883f3d`, privater abgetrennter Checkout, vor und nach dem Lauf sauber. Cargo-Paketversion 0.1.37. Repo-Toolchain nightly-2026-11-14, nativer Host und Build aarch64-apple-darwin.

## Cargo-Vergleich

204/204 Aufrufe stimmen nach der Vergleichsregel des Repositorys mit nativem Cargo überein. HTTP 200 wird am Rückgabewert gemessen, HTTP 500 mit Panic-Diagnose am nativen Ergebnis `panic`. Lokale Pfadpräfixe sind in den Belegen ersetzt. Alle HTTP-Texte und nativen Zeilen stehen in Einzelantworten.tsv, jede Abweichung zusätzlich in Abweichungen.tsv. Der generische Drop steht in jedem Profil bei Aufruf 16. Die nativen Standardausgaben je Profil stehen unter nativ/.

| opt-level | Seite an, Bibliothek an | Seite an, Bibliothek aus | Seite aus, Bibliothek an | Seite aus, Bibliothek aus |
|---|---:|---:|---:|---:|
| 0 | 17/17 | 17/17 | 17/17 | 17/17 |
| 1 | 17/17 | 17/17 | 17/17 | 17/17 |
| 3 | 17/17 | 17/17 | 17/17 | 17/17 |

Der Wechsel bei laufendem Server ergab 17/17, 17/17 und 17/17 Cargo-gleiche Antworten, durchgehend mit PID 86608. Seite durchgehend an, Bibliothek an → aus → an. In allen drei Phasen wurde die gleich konfigurierte native Fixture mit Cargo ausgeführt.

Geteilte generische Instanz zweier Bibliotheken, Originaltest vollständig. Tatsächliche Antwort:

OBS SHARED 501 "rusterpret: index.rs is valid Rust, but it goes beyond what this version can run.\n\nNot supported yet:\n  two libraries share an instance of a generic function with other overflow checks, and which of them the page would take is not followed yet\n\nVersion 0.1.37 interprets one source file per page. The entry point is `pub fn run` with parameters of integer types up to 128 bits, `bool`, `&str` or `Option<&str>`, returning an integer, `String`, `&'static str` or a struct with the fields `status: u16`, `location: Option<String>` and `body: String`. Its parameters are taken from the address by name. An integer is sent as plain text, text as HTML. `pub fn post` answers a form sent with POST.\n"

Tangle 21, 8/8 Antworten wie Cargo über normalen HTTP-Zugriff und API-Modus, jeweils vor und nach der Quelländerung. Originaltest fehlgeschlagen.

Tangle 21c, 8/8 Antworten wie Cargo über normalen HTTP-Zugriff und API-Modus, jeweils vor und nach der Quelländerung. Originaltest fehlgeschlagen.

## Testkörper und Schalter

F16, regulärer Include innerhalb des bedienten Ordners, Originaltest vollständig. Der Test fordert für die direkte und die über `missing/../inward.toml` geschriebene Adresse jeweils HTTP 200 und den Inhalt `1`, einmal mit und einmal ohne API. Vor diesen Anfragen steht kein Gate.

Relatives `CARGO_HOME=../site/../cargo-home` steht vor dem Gate für die späteren Druck- und Leseversuche. Der Test prüft den Registry-Ort unter `<cargo-home>/vendor/`. Gesamttest teilweise. Die Skipzeile protokolliert den Rücksprung nach dem relativen Fall.

Pending-Datei, Originaltest vollständig. Die Fixture erstellt nach dem Stoppen des ersten eigenen Servers eine freie Sperre mit synthetischer PID und eine gleichnamige `-pending`-Datei. Sie prüft deren Entfernung durch den zweiten Server und den Erhalt der separat gehaltenen Sperre.

T1 und Linktausch wurden jeweils vor dem Aufbau der Fixture durch den ursprünglichen Rücksprung ausgelassen. Alle 14 Schalter entsprechen dem Vorlauf. Die tatsächlich ausgelösten 130 Skipzeilen stehen in Skipzeilen.tsv.

## Defensive Suite

497 gelistete Tests, 330 vollständig bestanden, 14 teilweise bestanden, 114 durch Schalter ausgelassen, 34 ignoriert, 5 fehlgeschlagen. Inventar.tsv nennt jeden Test genau einmal. Fehlgeschlagene Tests:

- documents_and_installer_stay_in_step
- a_running_server_follows_the_overflow_checks_of_a_library_when_they_change_and_change_back
- overflow_checks_of_a_page_and_its_library_follow_each_instance_as_cargo_run
- tangle_a_page_without_overflow_checks_and_a_library_with_them_answers_as_cargo_run
- tangle_a_profile_with_other_overflow_checks_for_one_package_of_the_chain_answers_as_cargo_run

Der Dokumententest erreichte diese Assertion:

```text
assertion `left == right` failed: docs/de/CHANGELOG.md: headings differ from CHANGELOG.md
  left: [1, 41, 455]
 right: [1, 42, 462]
```

Der Apple-Zweig des Akzeptanztests verwendet `Foreign::apple()`. Die Abweisung im Produkt setzt zusätzlich voraus, dass Analyseziel und Host verschieden sind. Die nativen Ergebnisse und die Erwartungen dieser Apple-Testzweige werden deshalb separat ausgewiesen.

Als nächsten Patch die 501-Erwartung in den betroffenen vier Tests an den Vergleich zwischen Analyseziel und Host binden. Bei nativem Apple-Ziel dieselben Cargo-Vergleiche wie auf anderen nativen Hosts verlangen. Die Überschriften der deutschen Änderungsliste separat angleichen.

## Durchführung

`cargo test --locked -- --show-output` mit privatem Cargo-Compilerwrapper und Target-Runner, seriell pro Libtest-Fall wie im Teamarchiv. Kein Handfilter. Der Wrapper kompilierte für den Akzeptanztest eine beobachtete Kopie des Testtexts. Alle Produktquellen und die im Checkout gelesenen Dateien stammen unverändert vom Kandidaten. Der Beobachtungscode protokolliert die vorhandenen Antworten und ergänzt bei unterschiedlichen Einstellungen die im Apple-Test fehlenden Aufrufe 1–16. In Matrix, Wechsel und beiden Tangle-Fällen werden betroffene Assertionfehler erst am Ende des jeweiligen Falls weitergereicht, damit alle Messwerte desselben Laufs vorliegen. Die Änderungen an der Messkopie stehen unter methode/. Produktdiff gegen 3760904c und Testdiff einschließlich testctl.py gegen 1e8f9848 siehe diffstat.

Der Festportnachweis vor der Suite erfasste Elternprozess auf 20638 und Serverkind auf 20639. Die native Cargo-Probe gab `probe through` und Exitcode 17 zurück. Alle 951 erfolgreichen protokollierten Bindungen lagen zwischen 20620 und 20639. Abschließend ließen sich alle 20 zugewiesenen Ports auf IPv4- und IPv6-Loopback binden und abhören. Die Release-Abnahme 0.1.37 war ein separater Auftrag.
