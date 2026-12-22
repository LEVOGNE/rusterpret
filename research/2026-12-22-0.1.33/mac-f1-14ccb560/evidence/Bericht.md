# Rusterpret 0.1.33 · F1-Nachlauf auf macOS

**F1 ist auf `14ccb5603c081f32407370b3dc28078cc025bbed` behoben.** Die vom Workspace-Stamm ausgelieferte Seite `member/src/main.rs` meldet mit und ohne `--api` dieselben Namen sowie denselben Panic-Ort und -Text wie natives Cargo im Mitglied.

| Ausführung | Erfolg | `type_name::<Kept>()` | `module_path!()` | Panic |
| --- | --- | --- | --- | --- |
| `cargo run` im Mitglied | Exit 0 | `my_pack::Kept` | `my_pack` | Exit 101 |
| HTTP ohne `--api` | HTTP 200 | `my_pack::Kept` | `my_pack` | HTTP 500 |
| HTTP mit `--api` | HTTP 200 | `my_pack::Kept` | `my_pack` | HTTP 500 |

Alle drei Ausführungen ergaben für `type_name::<Option<Kept>>()` den Wert `core::option::Option<my_pack::Kept>`. Die Panic trat jeweils bei `member/src/main.rs:4:12` mit der Meldung `my_pack::Kept gave up` auf. Die HTTP-Erfolgsausgabe entspricht der nativen Ausgabe bis auf den abschließenden Zeilenumbruch von `println!`. Die Panikhüllen von Rust und HTTP stehen in den Rohbelegen.

## Durchführung

- macOS 27.3 auf arm64. Privater, unveränderter Checkout auf der vollständigen Commit-ID. Build mit `cargo build --locked --offline --bin rusterpret` und der im Checkout gepinnten Toolchain `nightly-2026-11-14`.
- Die vier Fixture-Dateien stammen aus der Definition in `abnahme/methode/workspace.py` des alten Teamarchivs `01a29f25-8156-7521-91f2-85a966310fc1` (257.595 Byte, SHA-256 `13817f771ba7b617dbe692d070640c1b2942837a6d7e2eea2eb332cae0651c43`). Das Paket `site-root` bildet den Workspace-Stamm mit dem Mitglied `my-pack`. Die Cargo-Sperrdatei wurde offline erzeugt.
- Vier Seitenabrufe über `/member/src/main?x=0` und `/member/src/main?x=1` wie im alten Prüfskript. Nativ liefen die beiden Fälle mit `cargo run --locked --offline -q --target-dir <Prüflauf>/native-target -- 0` beziehungsweise `-- 1` aus `fixture/member`.
- Beide Starts nutzten einen ausdrücklich gesetzten Loopback-Port. `lsof` bestätigte jeweils genau einen Listener, auf `127.0.0.1:27620` bzw. `127.0.0.1:27621`. Die beiden eigenen Prozessgruppen waren nach dem Nachlauf leer. Im gesamten Bereich 27620–27639 war anschließend kein TCP-Listener offen.
- `raw/vergleich.jsonl` enthält die sechs Beobachtungen. `raw/ports.jsonl`, die Serverlogs und `raw/stand.txt` belegen Listener, Start und Toolchain. Private Pfade, Kontonamen in der Listener-Tabelle, Gerätekennungen und die native Thread-ID sind bereinigt.

## Umfang

Die alte Abweichung auf `c8d50295` ist durch das genannte Teamarchiv belegt. Ein erneuter Altlauf, die Suite und F2 liegen außerhalb dieses Nachlaufs. F2 und die Suite bleiben bis zur gesonderten Freigabe offen.
