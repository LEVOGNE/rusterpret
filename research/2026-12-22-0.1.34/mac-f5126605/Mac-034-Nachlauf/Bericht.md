# Mac-Nachlauf für dev-0.1.34

Der Originalstand ist f512660514393538be01dbc59d573482b7a06c67. Der private frische Checkout entsprach dem Remote-Zweig. Der Diff gegen 5571a8c77c3eb57f7c98b3e04a87c2d49b163716 umfasst Dokumentation, Forschungsbelege und tests/acceptance.rs. Produktquellen, Manifest, Lockdatei, Buildskript und Toolchain sind identisch. Der Checkout blieb sauber.

## Ergebnisse

cargo test --locked -- --show-output endete mit Exit 1. libtest listete 443 Akzeptanzfälle und 0 Unit-Tests aus src/main.rs. Alle 443 Namen sind im Inventar genau einmal enthalten. Der Runner verwendete die originale Liste und deren Ignore-Markierungen. Die beiden zuvor einzeln geprüften Namen gingen mit ihrem Ergebnis in die Wertung ein.

Erster Gesamtlauf: 302 bestanden, 29 ignoriert, 100 ganz ausgelassen, 2 fehlgeschlagen, 10 teilweise ausgelassen.

Nach der gezielten Kontrolle: 303 bestanden, 29 ignoriert, 100 ganz ausgelassen, 10 teilweise ausgelassen, 1 fehlgeschlagen. Offen: documents_and_installer_stay_in_step.

Der Kandidat enthält im englischen CHANGELOG.md die Platzhalter @REVIEW@ (Zeile 62) und @MAC@ (64). Der Dokumentationstest schlägt an der Prüfung auf Platzhalter fehl.

Die native Kontrollanfrage von a_dependency_from_another_registry_reaches_no_network scheiterte zuerst, weil CARGO_NET_OFFLINE=true die lokale Test-Registry ausschloss. Beim Nachlauf entfiel der zusätzlich gesetzte Schalter. Erfolgreich nachgeprüft: a_dependency_from_another_registry_reaches_no_network. Die Dateien im Verzeichnis nachpruefung und die beiden Wertungstabellen zeigen den Unterschied.

## Gezielte Abnahme

Der UTF-8-Fall lief mit --exact --nocapture. Der Test legt seinen gültigen Basisordner an und übergibt den ungültigen Unterordnernamen nur als Argument. Mit und ohne --api prüft er Exit 2, die Meldung „is not valid UTF-8“ und leere Standardausgabe. Das Bindungsprotokoll blieb bei zwei Zeilen. Der Test mit der Umgebungsvariable kehrte unmittelbar durch isolation-probe zurück. single-skip.tsv ist die Original-Skipdatei. Der verbotene Testzweig lief nicht.

## Umfang und Methode

Darwin arm64, nightly-2026-11-14, natürliches Hostziel. Cargo rief den Runner über CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER auf. Dieser setzte den Bind-Interposer direkt vor dem Testprogramm. Der Festport-Vortest nutzte den originalen Serverstarter in einer temporären Kopie des Integrationstests. Testprozess und Serverkind banden 20618 und 20619, jeweils durch PID im Bindungsprotokoll belegt. Der native Cargo-Vortest meldete „reference darwin“ und Exit 17. Normale Programme wurden samt Argumenten direkt gestartet. Ein separater libtest-Prozess pro Fall begrenzte die Lebensdauer von Hilfslistenern. Alle Originaltests liefen aus den unveränderten Quellen.

Die Auswahl beruhte auf den dokumentierten RUSTERPRET_TEST_SKIP-Arten aus methode/env.sh und auf den Ignore-Markierungen der gepinnten Toolchain. Die Quellen der geänderten Zweige und der für Isolation und externe Pfade relevanten Fälle wurden vorab geprüft. Die Originalbelege zu ganz oder teilweise ausgelassenen Zweigen stehen unter skips/ und in single-skip.tsv. auslassungen.tsv zählt die tatsächlich gemeldeten Gründe je Art. Libtest-Ignores sind separat in ignored erfasst. Eine ausgelassene Prüfung belegt keine Produkteigenschaft.

823 erfolgreiche IP-Bindungen im gesamten Nachlauf, alle auf Loopback und innerhalb 20600–20619. 2 Bindversuche wurden abgewiesen. Der abschließende Test konnte alle 20 TCP-Ports gleichzeitig auf IPv4 und IPv6 belegen und gab sie wieder frei.

Die manuellen W9-, F5- und W11-Belege im Ordner uebernommen stammen vom identischen Produktstand 5571a8c7. W9 zeigte zwei bytegleiche E0061-Antworten, F5 lieferte über HTTP und Cargo jeweils 34, W11 lehnte den ungültigen Ordnernamen vor jeder Bindung ab. Das Quellarchiv Mac-034-5571a8c7.tar.gz hat SHA-256 d3b03ed81e8574d59eb268b2fecf008f837a5f4c14d55e3f2c8a807159e8425c. Die manuellen Vergleiche wurden übernommen und haben keinen zusätzlichen Zähleintrag.
