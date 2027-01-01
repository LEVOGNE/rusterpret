# Mac-Nachlauf von Review und Cache-Prune für 0.1.48

Kandidat `a3d7b138abe77de29fdf7f7d6be9d2c6b1ee8441` auf `origin/wip-0.1.48-time`, Manifest 0.1.48. macOS 27.3 arm64, `nightly-2026-11-14`, Dev-Profil. Der Quellvergleich seit `4ce6cf09` bestätigt sechs zusätzliche und zwei entfernte Zeilen in `Pantry::pruned`. `src.diff` zeigt die Ausgabe vor dem Wiegen des normalen Ordners und des Überrests. Der Checkout blieb sauber und die Ports waren am Ende frei.

| Lauf | Status | Testzeit | Cargo-Aufruf |
|---|---|---:|---:|
| Review, sparsamer Modus | 1 grün | 79,81 s | 79,83 s |
| Review mit RUSTERPRET_ROUNDS=20000 | 1 grün | 832,33 s | 832,36 s |
| Cache-Filter | 3 grün, davon 2 voll und 1 an Plattformschranke | 0,67 s | 2,80 s |

Der vollständige Review-Modus sah 172 Rust-Seiten mit jeweils 19 Eingaben (3.268 Paare). Auf macOS stimmten die tatsächlichen Abweichungen für `pages/d02-environment.rs` bei 2, 8, 9 und 16 und für `pages/d05-runtime-services.rs` bei 2, 3 und 10 bis 15 mit der erwarteten Tabelle überein. In der sparsamen Probe werden die langen Seiten `pages/l10-iterators.rs` und `pages/w13-game-boards.rs` ausgelassen. Die vollständige Rusterpret-Testsuite war kein Teil dieses Nachlaufs.

Die beiden geforderten Cache-Regressionstests bestanden. Beim dritten Filterfall erschien genau diese Skip-Zeile:

```text
the_line_that_names_a_folder_is_written_before_the_folder_is_removed	platform-proc	the test not run on this platform: the write a prune waits in is read from /proc
```

Der Handtest verwendete für beide Aufrufe je einen frischen synthetischen 2-MB-Ordner in einem privaten `RUSTERPRET_CACHE`. `cache prune --all` schrieb wörtlich:

```text
removing 0.9.96-2-nightly-free
removed 0.9.96-2-nightly-free (2 MB)
freed 2 MB
```

`cache prune --dry-run` schrieb wörtlich:

```text
would remove 0.9.96-2-nightly-free (2 MB)
would free 2 MB
```

Der Dry-run ließ den Ordner stehen. Der echte Lauf entfernte ihn. stderr war bei beiden leer.

Zu C33 zeigen die vier verfügbaren eigenen Mac-Protokolle (0.1.47 Release und Dev sowie beide 0.1.48-Kandidaten vor diesem Prüfblock) für beide fraglichen Tests jeweils `ok`. Der bekannte leere Baum mit anderer Testreihenfolge wurde hier nicht eigens geprüft. Damit bleibt die Frage der Reihenfolgeabhängigkeit offen.
