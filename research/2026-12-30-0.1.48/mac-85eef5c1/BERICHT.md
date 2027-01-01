# Mac-Abnahme des Kandidaten 0.1.48

Geprüfter Stand `85eef5c15a9324469a6f7b0b9b99c6d327c4f71c` auf `origin/wip-0.1.48-time`. `src/`, `build.rs`, `Cargo.toml` und `Cargo.lock` sind bytegleich zu `a3d7b138`. Der frische Checkout war vor und nach dem Lauf sauber. macOS 27.3 (26C62), arm64, 18 logische CPUs, `nightly-2026-11-14` mit rustc 1.102.0-nightly (5f4effd57).

`cargo test --locked -- --show-output` endete im Dev-Profil nach 1.442,642 Sekunden einschließlich Build mit Exit 0. Vier Unit-Tests und 560 Acceptance-Tests bestanden. Null fehlgeschlagen und 37 ignoriert. In Acceptance liefen 396 voll, 22 teilweise und 142 endeten an einer Schranke. Die 81 seriellen Gruppen deckten alle 597 Acceptance-Einträge ab. Der temporäre Cargo-Runner begrenzte die Bindungen auf die zugewiesenen Loopback-Ports 21900–21919. Für die beiden genannten FIFO-Tests wurde die FIFO-Schranke geöffnet. Die übrigen bisherigen macOS-Testschranken sind in `active-gates.txt` festgehalten. Der Portbereich war am Ende frei.

| Geänderter Test | Ergebnis | Testzeit |
|---|---|---:|
| `threads_that_sleep_wake_in_the_order_of_their_times_and_the_machine_waits_once_for_all` | `platform-linux`. Die nativen Fälle 5 und 8 liefen auf macOS nicht. | 0,00 s |
| `waiting_for_an_analysis_process_counts_against_the_limit` | bestanden | 30,24 s |
| `a_configuration_of_cargo_that_takes_in_a_pipe_is_refused_before_cargo_reads_it_and_a_file_is_taken` | bestanden, ohne Skip-Zeile | 8,98 s |
| `a_link_laid_where_the_note_belongs_while_cargo_waits_is_neither_written_nor_read` | bestanden, ohne Skip-Zeile | 3,11 s |

Beide C33-Tests bestanden im Gesamtblock. Die vollständige Cargo-Ausgabe liegt in `cargo-full.log`. Die Gruppenprotokolle, Skip-Datei und die Zuordnung aller Testfälle sind enthalten.

Die Last schwankte erheblich. Der 1-Minuten-Load lag am Anfang bei 30,19, im Median bei 15,56 und am Ende bei 22,79. Der Messbereich auf 18 logischen CPUs lag bei 8,70–33,82. Die 23 CPU-Stichproben zeigten minimale freie CPU-Zeit von 0,00 Prozent und im Median 38,70 Prozent. `load.jsonl` protokolliert die 72 Stichproben mit Zeitstempel.

Paketinstallation und Nutzerabnahme der veröffentlichten Version gehören zum folgenden Auftrag.
