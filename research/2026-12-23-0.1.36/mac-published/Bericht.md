# Rusterpret 0.1.36 · macOS-Release-Abnahme

Die frische Paketinstallation, der vollständige Dokumenten- und Installer-Abgleich am Tag und die beiden Produktproben sind bestanden. MacBook mit macOS 27.3 (26C62), ARM64, gepinnter Projekttoolchain `nightly-2026-11-14` und natürlichem Ziel `aarch64-apple-darwin`.

## Herkunft und Installation

- GitHub-Tag `refs/tags/v0.1.36`, Objekt `3ccecc064f74f899538c42d6133663ad34ca4262`, aufgelöster Commit `56217048e179c2081a46c1ead3f280c3ef91c14d`. Die aus dem veröffentlichten crates.io-Paket gelesene `.cargo_vcs_info.json` nennt denselben Commit.
- `cargo install rusterpret --version 0.1.36 --locked` mit privatem frischem `CARGO_HOME`, eigenem Installationspräfix und eigenem Buildordner. 12,84 s verstrichen, Exit 0. Das installierte Binary meldete `rusterpret 0.1.36`.

## Produktproben mit dem installierten Binary

- Einzelstart auf `127.0.0.1:20420` mit leerem eigenem `RUSTERPRET_CACHE` und einer eigenen Rust-Seite. Monotone Zeit ab unmittelbar vor dem Prozessstart bis zur komplett eingelesenen Adresszeile **8.576,041 ms**, bis zur vollständig gelesenen ersten HTTP-Antwort **8.728,356 ms**. Die erste Anfrage selbst dauerte 152,238 ms. Einzelbeobachtung mit dieser Umgebung und Seite.
- PID 92994 antwortete vor dem Speichern mit **HTTP 200 / `42`**, nach der ersten Änderung derselben Datei mit **HTTP 200 / `48`**. Beide Bodies waren je zwei Bytes gemäß Content-Length. Die erste Anfrage nach dem Speichern dauerte 3,009 ms. Der native Cargo-Referenzlauf band in beiden Schritten dieselbe Quelldatei ein und gab `42` bzw. `48` aus, jeweils mit Exit 0.
- C4 auf `127.0.0.1:20421`, regulärer Serve-Modus, eigener Cache. Ordner `mylib`, Manifest-Pfad `MyLib`. Das APFS-Volume löste beide Pfade auf dieselbe Geräte-/Inode-Kombination auf, bestätigt für Ordner, Manifest und Bibliotheksdatei. Native Cargo-Referenz aus einem identischen Projektzwilling gab `73` (Exit 0) aus, installiertes Binary antwortete **HTTP 200 / `73`**.

## Offizieller Tag und Vorlauf

- `cargo test --locked --test acceptance documents_and_installer_stay_in_step -- --exact --nocapture` im sauberen Tag-Checkout. **1 bestanden, 0 fehlgeschlagen, 475 gefiltert, Exit 0.** Der Test erreichte sämtliche Prüfungen für Version und Toolchain in `install.sh` und README. Der Installer-Teil des Tests liest diese Dateien und prüft die Angaben. Der separat installierte CLI-Build stammt aus dem veröffentlichten Cargo-Paket. Dieser einzelne Dokumententest bindet keine Ports.
- Der Vorlauf `bbd8773e` scheiterte am Changelog-Platzhalter. Produktquellbaum, Manifest, Lockfile, Buildskript, Toolchain und Installer haben auf beiden Ständen jeweils identische Git-Objekte. Der ältere grüne C4-Fall mit identischer Testfunktion ist ergänzender Kandidatenbeleg. Der C4-Lauf mit dem veröffentlichten Binary ist unabhängig davon neu belegt. Für die Tag-Abnahme zählen die hier ausgeführten Läufe.
- **Offen auf macOS am Tag:** Der Flag-Auswahltest erlaubt jetzt auf Apple bei HTTP 501 ausschließlich die erwartete Diagnose zum Fremdziel und geht danach zum nächsten Fall. Der Zeitfenstertest zählt jetzt Freigaben an der Startschranke, ordnet Anfragen anhand protokollierter Zeitpunkte ein, passt das Wellenintervall auf 1.500 ms an und prüft Überlappung sowie Antwortzeiten expliziter. Beide Testfunktionen änderten sich. Das Flag-Ergebnis vom Kandidaten wurde nicht übernommen. Der Zeitfenstertest war beim Kandidaten über das Duration-Gate ausgelassen, obwohl libtest den Testprozess als erfolgreich meldete. Diese beiden Fälle wurden am Mac-Tag nicht ausgeführt. Eine komplette Tag-Suite lag außerhalb des Prüfblocks.

## Portabschluss und Ablage

Eigene Server beendet. Alle 20 zugewiesenen TCP-Ports 20420–20439 waren beim Abschluss auf IPv4- und IPv6-Loopback bindbar. Nach Schließen aller 40 Prüfsockets zeigte `lsof` keinen Listener im Bereich. Checkout sauber, kein Commit. Die Rohbelege enthalten die Produktmessung, Paketrevision, Tag-Daten, Testausgabe, Delta-Übersicht, ausgewählte Kandidatenbelege und die temporären Produkt-Fixtures. Private Dateipfade in Logs wurden gekürzt.

[Offizieller Release v0.1.36](https://github.com/LEVOGNE/rusterpret/releases/tag/v0.1.36)
