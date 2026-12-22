# Darwin-Abnahme von Rusterpret 0.1.31

**Die Abnahme bleibt offen.** Von 424 Originaltests bestanden 301 vollständig. 10 liefen teilweise, 84 wurden vollständig ausgelassen, 28 waren auf diesem Host ignoriert, 1 schlugen fehl. 0 Originalnamen blieben ungeprüft.

## Stand und Vergleich

Der private saubere Checkout von origin/dev-0.1.31 entspricht `275b08e04006058c09f3ecb1c589d9a44ac91827`. Die Referenz aus `cargo install rusterpret@0.1.30 --locked` meldete 0.1.30. Sowohl ihre Paketmetadaten als auch der veröffentlichte Tag v0.1.30 zeigen auf `8919f1d81629028f5926e7e643907de4406031f2`. Build und Installation verwendeten nightly-2026-11-14 und das natürliche Hostziel aarch64-apple-darwin mit getrennten lokalen Verzeichnissen. Beide Checkouts wurden auf vollständige Dateien, Unicode- und Groß-/Kleinschreibkollisionen geprüft. Die Quell- und Testdifferenz hat in src/main.rs +72/−130 und in tests/acceptance.rs +207/−39 Zeilen. testctl.py ist identisch. diff.txt enthält den Hash des vollständigen Diffs. produkt.diff enthält die Produktänderung.

## Suite

Die Inventare stammen aus den unveränderten Binärdateien von `cargo test --locked --no-run`. Jeder aktive Name wurde einmal als einzelner Libtest-Prozess aufgerufen. Der Dokumententest lief am Original, die übrigen Namen in einer privaten Prüfkopie. Standardausgabe über `--show-output`, die vier angeforderten Einzeltests über `--nocapture`. Die vollständige Zuordnung steht in suite.tsv. Die beiden Inventare enthalten auch die ignorierten Namen. skipzeilen.tsv enthält jedes vom Testharness aufgezeichnete Ereignis, skipnamen.tsv jedes eindeutige Paar aus Art und Testname. libtest/ enthält bereinigte Protokollauszüge, privatprotokolle.tsv Bytezahl und Prüfsumme der lokal behaltenen Originale.

Der Schalter RUSTERPRET_TEST_SKIP enthielt die neun Arten fifo, isolation-probe, guest-network, compiler-redirect, limit-memory, duration, device-files, fs-links und case-folding aus der 0.1.30-Abnahme. Die dort dokumentierten defensiven Änderungen am Darwin-Loader-Test, am Bibliotheksdiagnosetest und am gemischten Aufruforttest wurden übertragen. Der Vergleich der beiden geänderten Teststände und das Originalinventar bildeten die Grundlage. Im Test while_the_interface_is_on_a_path_in_a_message_is_named_with_a_placeholder besteht der gesamte Prüfkörper aus einer Pfadrateprobe. Die private Prüfkopie schaltet deshalb vor dem ersten Fixture-Schritt über isolation-probe ab. Auch beide behind_the_interface_a_right_guess-Tests meldeten diese Art und sind ganz ausgelassen. a_cache_folder_below_a_workspace_is_named_and_the_answer_hides_its_paths lief mit dem regulären Projektzustand vollständig.

documents_and_installer_stay_in_step brach am deutschen CHANGELOG ab. Bei den Überschriftenebenen 1/2/3 stehen im Original 1/35/393 und in der deutschen Fassung 1/34/386. Alle fünf übersetzten Changelogs beginnen bei 0.1.30, das Original bei 0.1.31. Nach der ersten fehlgeschlagenen Assertion erreichte der Test die weiteren Dokumentprüfungen nicht.

## Ausgabeaudit

Neun reguläre Fixtures liefen mit zwei Pfadkonfigurationen. Der private Cache wurde einmal über /tmp und einmal über /private/tmp angesprochen. Beide Namen bezeichneten dasselbe Verzeichnis. Beim privaten Cargo-Home unter /Users ergab die Kanonisierung denselben Pfad. Die zweite Konfiguration nutzte deshalb einen selbst angelegten Symlink. Beide Cargo-Home-Namen bezeichneten ebenfalls dasselbe Verzeichnis.

Pro Fall und Schreibweise sind der direkte HTTP-GET hinter --api, je fünf Operationen über die JSON-API, MCP über HTTP und MCP über stdio sowie die stdio-Initialisierung belegt. Die fünf Operationen waren get, run, evaluate, describe und log. **Alle 306 Aufzeichnungen waren frei von den vier privaten Präfixen**, einschließlich Treffern im Inneren von Texten, Headern, Fehlerobjekten und eingebetteten JSON-Texten. 80 Antworten enthielten absichtlich sichtbare Pfade des eigenen Projekts. projektpfade.tsv ordnet diese Antworten zu. Die Betreiberjournale wurden privat getrennt behalten. „Bytes“ in ausgabeaudit.tsv bezeichnet die vollständige private Aufzeichnung vor der Exportredaktion.

| Fall | Beobachtung |
| --- | --- |
| Reguläre Seite, lokale Bibliothek, Verzeichnis-Crate | Native Ergebnisse 37, 38 und 39. Hinter der API und im direkten HTTP dieselben Ergebnisse. |
| Typfehler der Seite | HTTP 500, E0308 in index.rs. |
| Warnung der lokalen Bibliothek | HTTP 200, Ergebnis 38. describe enthält unused_variables in local/src/lib.rs, Zeile 1, Spalte 27. |
| Panic der Verzeichnis-Crate | HTTP 500. Der native Ort und der API-Ort stimmen bis auf die Darstellung des Cargo-Home überein. Die API meldet `<cargo-home>/vendor/ordinary-0.1.0/src/lib.rs:1:51` und „ordinary panic“. |
| Typfehler der lokalen Bibliothek | HTTP 500, E0308 in local/src/lib.rs. |
| cargo check mit fehlerhafter eigener Verzeichnis-Crate | HTTP 500. cargo check beendete sich mit Status 101. Die Antwort nennt das eigene Projektmanifest und verweist auf die Cargo-Meldung unter `<cache>/`. |
| Eigenes Manifest mit [patch] | HTTP 501. Die Diagnose benennt die nicht unterstützte Einstellung. |

Für die reguläre Crate enthalten die vollständigen describe-Argumente über alle drei Schnittstellen `<cache>/` innerhalb der Compilerargumente. antworten/ enthält die vollständigen pfadbereinigten Antwortdaten. Die Referenz und der Kandidat verwendeten für den Vergleich ohne API denselben Fixture-Pfad. Für Seite, lokale Bibliothek und Crate waren die UTF-8-Bodybytes, der Status und sämtliche Headerpaare in ihrer Reihenfolge identisch. Für diesen Vergleich waren keine Ersetzungen erforderlich. vergleich.tsv enthält die Body-Prüfsummen.

Bei der ersten Audit-Anfrage wurde ein lokaler Namenskonflikt im Prüfskript vor dem Versand korrigiert. In einem Vorlauf der Cargo-Fälle löste CARGO_NET_OFFLINE eine reguläre Ablehnung der Serverumgebung aus. Die betroffenen Auditfälle wurden mit korrigierter Umgebung erhoben. Direktes GET und die API-Operation get erhielten unterschiedliche Dateinamen, nachdem die Groß-/Kleinschreibung des Dateisystems beide Protokollnamen zusammengeführt hatte. Nur die endgültigen Daten gehen in die 306 Aufzeichnungen ein.

## Port- und Abschlussbelege

Die private Portinstrumentierung beschränkte IP-Bindungen auf Loopback und 23600–23619. Der Vorlauf durch denselben Teststarter belegte Port 23618 im Testprozess und 23619 im Serverkind vor dem ersten Originaltest. ports.tsv enthält erfolgreiche und erfolglose Bindungsversuche, listener.txt die vom instrumentierten Listener bestätigten Adressen. Es gab 871 erfolgreiche Bindungen. Beim Abschluss zeigte lsof keinen Listener im Bereich. Die Kinder benutzten rustc und cargo der gepinnten Toolchain außerhalb des Checkouts. kind-toolchain.txt dokumentiert die beobachteten Unterprozesse. Es gab keine Tower-Läufe oder Benchmarks.

Für die Releaseentscheidung ist der Dokumententest erneut fällig, sobald die Übersetzungen vorliegen. Die ausgelassenen und ignorierten Prüfkörper sind im Ergebnis ausdrücklich offen.
