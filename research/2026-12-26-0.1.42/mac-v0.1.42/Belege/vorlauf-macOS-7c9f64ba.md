# Rusterpret dev-0.1.42 auf macOS

Der gezielte Nachlauf am 26. Dezember 2026 auf dem Stammstand
`7c9f64ba231e6838916555208444cddc868f4d81` ist bestanden. Der private
Detached-Checkout war vor und nach den Läufen sauber. Die native Host-Toolchain
war `nightly-2026-11-14-aarch64-apple-darwin` gemäß `rust-toolchain.toml`.
Die Läufe benötigten keine Loopback-Ports.

| Prüfung | Exit | Ergebnis |
| --- | ---: | --- |
| `documents_and_installer_stay_in_step` | 0 | 1 bestanden, 0 fehlgeschlagen, 529 herausgefiltert. Der Originaltest prüfte vollständig die Struktur der Übersetzungen, Platzhalter sowie Version und Toolchain in Installer und README. Alle vier abschließenden Installer- und README-Assertions wurden erreicht. |
| `the_installer_installs_the_toolchain_without_updating_rustup_itself` | 0 | 1 bestanden, 0 fehlgeschlagen, 529 herausgefiltert. Der separate Originaltest prüfte den Ablauf über einen rustup-Testersatz. Er bestätigte den Toolchain-Aufruf mit `--no-self-update` und danach die Cargo-Installation der Paketversion. |
| `cargo install --locked --path . --root <INSTALL>` | 0 | Privates Cargo-Home und privates Installationsziel. Cargo nutzte das private Release-Bauverzeichnis der Tests erneut. |
| `rusterpret --version` aus dem privaten Ziel | 0 | `rusterpret 0.1.42`. Die installierte Datei ist ein arm64-Mach-O-Programm. |

Jeder Originaltest lief separat mit `cargo test --release --locked --test
acceptance <NAME> -- --exact --nocapture`. Es gab keine fehlgeschlagene Assertion.
Die Befehlseingaben, Rohprotokolle, der Diff und die Prüfstellen stehen unter
`Belege/`. Private Pfade wurden durch Platzhalter ersetzt.

## Vergleich und übernommene Belege

Der Vergleich mit `6e00004eacbe58c1a2aa8f6573eeec12f7a852af` ergibt unter `src/`
einen identischen Git-Baum. Unter `tests/` wurde ausschließlich der Name von
`the_release_build_is_one_unit_so_that_new_code_does_not_move_the_interpreter`
in `the_release_build_is_one_unit_so_that_a_build_is_the_same_in_every_folder`
geändert. Beide hier ausgeführten Testfunktionen sind unverändert. `Cargo.toml`,
`Cargo.lock`, `rust-toolchain.toml` und `install.sh` sind identisch. Änderungen
außerhalb von `src/` und `tests/` sind in `Belege/Geaenderte-Dateien.txt` verzeichnet.

Der alte Dokumentationstest brach bei `docs/de/CHANGELOG.md` ab
(`[1, 45, 493]` gegenüber `[1, 46, 498]`). Der grüne Einzellauf dokumentiert
die Behebung auf dem neuen Stand. Die übrigen Ergebnisse wurden ausschließlich
aus dem alten Belegarchiv übernommen. Dessen Inventar für `6e00004e` enthält
530 Fälle, davon 366 vollständig bestanden, 13 teilweise bestanden, 115 per
Testbedingung ausgelassen, 35 ignoriert und einen fehlgeschlagenen Test. Die
Zählung bleibt diejenige des damaligen Laufs. Eine neue vollständige Suite
war außerhalb dieses Nachlaufs.

Vorlaufarchiv `Rusterpret/0.1.42/macOS-6e00004e.zip`, Team-ID
`01a2b277-79af-7078-82d9-bb571e794790`, 405410 Bytes, SHA-256
`acb9df68767f4b8906df492da2133c518d25176767117c158ed7215ab5ff3814`.
Bytezahl, SHA-256, ZIP-Integrität und Inventar wurden erneut geprüft.
