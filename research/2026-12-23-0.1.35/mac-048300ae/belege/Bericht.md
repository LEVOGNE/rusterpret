# Rusterpret 0.1.35 auf macOS

Das freigegebene Cache-Delta auf `048300ae5903b962f773b990d1ba564b2f27f00a` (Remote-Branch `dev-0.1.35`) ist im geprüften Umfang bestanden. Der private Checkout blieb sauber. Der gesperrte Debug-Build lief mit `nightly-2026-11-14` auf macOS 27.3 arm64, mit natürlichem Ziel `aarch64-apple-darwin` ohne Target-Vorgabe.

## Vergleichsstand

`4051a7722270ba732b77694b5a035399b5ae6d4b` liegt zwei Commits zurück und diente dem Quellvergleich. Dazwischen liegt `feacd6c4ea2ab578b05892f6a0eac07dea40fe05`, das Archiv der früheren Mac-Prüfung. Das Gesamt-Delta enthält 567 Dateien. Der Produktcode in `src/main.rs` öffnet bei Probeläufen vorhandene Sperrdateien ohne Anlage fehlender Dateien und nennt bei belegten Sperren beide möglichen Prozessrollen. README, Changelog und der Akzeptanztest wurden ebenfalls angepasst. Das Archiv enthält die vollständige Dateiliste und die Prüfsumme des Gesamtdiffs sowie den Diff der vier Dateien außerhalb des früheren Prüfarchivs.

## Direkte CLI-Proben

- **Nur `ready`.** Dateiliste, Bytes, SHA-256 und die Änderungszeiten in Nanosekunden für Ordner und Datei waren nach `cache`, `cache prune --dry-run` und `cache prune --all --dry-run` identisch mit dem Ausgangszustand. Der echte `cache prune` entfernte den Ordner. Alle vier Aufrufe endeten mit Exit 0.
- **Vier parallele `cache prune --all`.** 20 selbst angelegte Ordner mit je 300.000 Testbytes wurden jeweils genau einmal entfernt. Insgesamt meldeten die vier Prozesse 20-mal `removed`, 34-mal `gone` und 16-mal `kept`. Bei zehn Kombinationen erschien keine Meldung. Alle vier Prozesse endeten mit Exit 0 und der private Cache war leer. Jede `kept`-Meldung lautete `another process holds its lock: a start of that version that prepares it, or another prune`. Die Variante für `in-use` blieb in dieser Parallelprobe unbeobachtet.
- **FIFO an `in-use`.** Das Fixture enthielt `ready`, eine reguläre `lock`-Datei und die eigene FIFO an `in-use`. `cache`, `cache prune --dry-run` und `cache prune` meldeten jeweils `its file in-use is no regular file`, ließen den Ordner unverändert und endeten nach 17,7, 17,0 und 17,1 ms jeweils mit Exit 0. Die äußere Ablaufgrenze betrug je drei Sekunden.

## Gezielter Originaltest

Der unveränderte Test `the_cache_command_lists_and_prunes_only_folders_it_made_of_other_versions` lief mit `--exact --nocapture`. Das Ergebnis war 1 bestanden und 449 ausgefiltert. Seine ausgeführten Zweige prüften die Auflistung und Bereinigung fremder Versionsordner, den Schutz der aktuellen Version, die Sperren `lock` und `in-use`, die Behandlung eines Symlinks auf einen eigenen Nachbarordner, vier konkurrierende Bereinigungen und ungültige CLI-Aufrufe. Die Kinderprotokolle belegen hier auch `another process holds its file in-use: a server of that version, or another prune`, ausgelöst durch die vom Test gehaltene Dateisperre.

Einziger wirksamer Skip war `fifo`. Damit entfielen im Originaltest die FIFO an `in-use`, der auf sie zeigende Symlink als `lock` und der im selben Zweig liegende Bare-Ordner mit zusätzlicher Bibliotheksdatei. Der Originaleintrag steht in `acceptance-skips-original.tsv`. Die direkten Proben deckten die FIFO an `in-use` und den Ordner mit ausschließlich `ready` separat ab. Symlink auf FIFO und Bare-Ordner mit zusätzlicher Bibliotheksdatei blieben in diesem Delta offen.

Der CLI-Wächter prüfte den privaten Cachepfad vor jedem Aufruf und gestattete ausschließlich `cache`-Befehle. Der Quellpfad verzweigt für diese Aufrufe zu `Pantry::run` vor dem Serverpfad. Die elf Kindaufrufe liefen ohne Listener. Beim ersten Start stoppte der Wächter vor der Ausführung der Produkt-CLI, weil der eingebettete Pfad `src/..` enthielt. Der Wiederanlauf mit Auflösung zum kanonischen privaten Pfad bestand. Der Bericht enthält das erste Protokoll und die Protokolle des erfolgreichen Laufs. Alle ausgeführten CLI-Proben verwendeten ausschließlich den korrigierten Stand und jeweils eigene Cachepfade.
