# macOS-Nachlauf Rusterpret 0.1.36

Geprüfter Commit dc01154daf91dec91a5f5a63bd8aa7f6ec047905, Vorfahr der geholten Spitze von dev-0.1.36. Sauberer privater Checkout vor und nach den Prüfungen. Diff gegen c5eb895a79340cdcbd27d226f0fb1890ca3f6bc1 in diff. Zehn Dateien, 354 hinzugefügte und 76 entfernte Zeilen. Produkt meldet rusterpret 0.1.36. macOS 27.3, APFS, arm64, nightly-2026-11-14, natürliches Darwin-Ziel. Kein Commit.

## C4 mit nativem Cargo

Alle zwölf Dateisystemvergleiche und alle zwölf Lockfile-Vergleiche des Originaltests bestanden. Für die beobachteten Werte enthielten die beiden Originaltests zusätzliche Ausgaben. Die Assertions und Fixtures blieben identisch. Beide liefen einzeln mit --exact --nocapture.

| Schreibweise | Verwendung | --api | Cargo-Exit | Cargo-Ausgabe | HTTP | Antwort |
|---|---|---|---:|---|---:|---|
| NFC → NFD | Mitglied | nein | 0 | 1 | 200 | 1 |
| NFC → NFD | Mitglied | ja | 0 | 1 | 200 | 1 |
| NFC → NFD | Pfadabhängigkeit | nein | 0 | 1 1 | 200 | 1 1 |
| NFC → NFD | Pfadabhängigkeit | ja | 0 | 1 1 | 200 | 1 1 |
| NFD → NFC | Mitglied | nein | 0 | 1 | 200 | 1 |
| NFD → NFC | Mitglied | ja | 0 | 1 | 200 | 1 |
| NFD → NFC | Pfadabhängigkeit | nein | 0 | 1 1 | 200 | 1 1 |
| NFD → NFC | Pfadabhängigkeit | ja | 0 | 1 1 | 200 | 1 1 |
| mylib → MyLib | Mitglied | nein | 0 | 1 | 200 | 1 |
| mylib → MyLib | Mitglied | ja | 0 | 1 | 200 | 1 |
| mylib → MyLib | Pfadabhängigkeit | nein | 0 | 1 1 | 200 | 1 1 |
| mylib → MyLib | Pfadabhängigkeit | ja | 0 | 1 1 | 200 | 1 1 |

Referenz aus Teamarchiv 01a2a21b-8a5d-72fd-b85f-615e08c9acc2. Alle sechs Mitglieder bestanden bereits. Bei Pfadabhängigkeiten lieferte NFC → NFD zweimal HTTP 500 (TOML-Parsefehler), NFD → NFC und Groß-/Kleinschreibung je zweimal HTTP 503 (Compilereinstellungen unbekannt). Die alte Version wurde nicht gestartet.

Der Einzeltest a_pattern_for_members_meets_the_folders_cargo_meets bestand. Für m/A meldeten beide Modi auf diesem APFS HTTP 200 mit 1, wie natives Cargo mit Exit 0 und Ausgabe 1. Auf c5eb895a hatte der Test für plain noch 501 erwartet.

## Suite

cargo test --locked -- --show-output im sauberen Checkout, Exit 1. Das Unit-Test-Binary enthält 0 Fälle. Der Starter verteilte die Integrationsfälle seriell auf getrennte Prozesse. Die Ergebnisse des abgelösten Vorlaufs 1712a56c gehen an keiner Stelle in die Suite ein. Zwei gesonderte Läufe desselben Kandidaten zählen je einmal. Einzeltestprotokolle, vollständiges Inventar, aktivierte Ausschlüsse (gates) und Original-Skipdateien sind beigefügt.

472 eindeutige Integrationsfälle. Ausgeführt 434, übernommen 2, vor Aufruf übersprungen 36. Davon unvollständig ausgeführt 11 (Teilzweige ausgelassen oder an Assertion abgebrochen).

Voll bestanden 319, teilweise 10, ganz ausgelassen 111, ignoriert 31, fehlgeschlagen 1.

## Offene Zweige

Geschützte Schreibpfade über alternative Namen, Konfigurationsrennen, Einschleusen weiterer Einstellungen sowie Rate-, Auslese- und Exploitproben bleiben ungeprüft. Vorhandene Ganztest- und Zweigschalter wurden über RUSTERPRET_TEST_SKIP genutzt. Die Gründe der einzelnen Produktschalter stehen in skips/. Fehlende Zweigschalter im unveränderten Stand:

- a_lockfile_is_written_only_where_cargo_run_writes_it_and_never_before_a_refusal — fs-links fehlt am Schreibtest mit Zweitnamen einer Lockdatei.

- a_preparation_is_kept_under_the_mark_of_the_bytes_cargo_read — fs-race fehlt am Wechsel von Manifest und Lockdatei während der Prüfung.

- behind_the_interface_no_spelling_of_the_folder_of_the_configuration_of_cargo_is_written — isolation-probe fehlt vor den Schreibprüfungen. case-folding wird erst am Ende protokolliert und sperrt keinen Zweig.

- http_edges_are_answered — isolation-probe fehlt am Zweig zur Trennung von HTTP-Kopfzeilen.

- while_the_interface_is_on_the_start_decides_by_where_the_cache_folder_resolves — fs-links fehlt beim Cache-Schreibziel mit alternativer Pfadauflösung.

## Fehlgeschlagene Fälle

- documents_and_installer_stay_in_step auf dc01154d — panicked at tests/acceptance.rs:10847:13:
assertion `left == right` failed: docs/de/README.md: code blocks differ from README.md

Der statische Vergleich über alle fünf Übersetzungen steht in dokumentvergleich.txt. Die erste fehlgeschlagene Assertion des Originaltests entscheidet über den Exitcode.

Die zwölf regulären C4-Kombinationen meldeten folded=true. Der Schalter case-folding war aktiv, also nicht in der Ausschlussliste. Der Schreibpfadtest wurde vor dem Start vollständig ausgenommen. Sein nachgelagerter Vermerk case-folding sperrt keinen Schreibversuch.

## Vortests und Ports

Der temporäre Libtest bestätigte Festport 28038 im Testprozess und 28039 im Serverkind. Der native Cargo-Vortest lieferte probe apple und Exit 17. Portbeschränkung für Testbinärdateien und ihre Kinder per Darwin-Interposer. 899 erfolgreiche protokollierte Bindungen innerhalb 28020–28039, 2 abgelehnte Bindungen. Abschließend ließen sich alle 20 Ports auf beiden Loopback-Adressen binden und abhören.
