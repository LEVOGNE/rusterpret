# Rusterpret 0.1.17 auf macOS

Die Veröffentlichung wurde am 15. Dezember 2026 um 21:44 Uhr CET mit `cargo search rusterpret` und dem Git-Remote bestätigt. Der Tag `v0.1.17` löst auf `58c0f9d33c28cbdb04f579cea9773ee4186699c6` auf. Dieser Commit steht auch in `.cargo_vcs_info.json` des crates.io-Pakets. `checkout.log` dokumentiert den sauberen Checkout, `status-after.txt` den sauberen Stand nach dem Lauf.

Apple M5 Max (arm64), macOS 27.0.1 (26A434), SDK 27.3 (26C57), Rust und Cargo 1.102.0-nightly aus `nightly-2026-11-14`. Installiert mit `cargo +nightly-2026-11-14 install --registry crates-io --version '=0.1.17' --locked --root … rusterpret`. Installation, Build, Probe und Cache lagen im Thread-TMPDIR. Die Probe mit `strsim` 0.11.1 lieferte auf Port 25180 in Prozess 38431 vor und nach der Änderung von `index.rs` HTTP 200 mit `1` und `3`. Natives `cargo run --locked` ergab dieselben Werte. Die Antwortheader weisen Version 1 und 2 aus.

Der vollständige Lauf am Tag verwendete `cargo test --locked` mit `RUSTERPRET_TARGET=aarch64-apple-darwin`. Der Teststarter führte die Integrationstests seriell in Gruppen von jeweils höchstens fünf Fällen aus, damit der Prozess seine Hilfslistener zwischen den Gruppen freigibt. Er beschränkte alle TCP-Bindungen der Suite einschließlich Hilfslistener auf 25181–25199 und setzte `SO_REUSEADDR` bei TCP für geschlossene Listeneradressen. Der erste Lauf scheiterte ab einem vollen Portbereich. Der zweite wurde abgebrochen, nachdem weiterhin offene Hilfslistener als Ursache erkannt waren. Ihre Protokolle stehen in `suite-first.log` und `suite-second.log`. `suite-inventory.txt`, `suite.log` und `verification.txt` belegen den vollständigen korrigierten Lauf.

## Darwin-Befunde

- `c` mit `+verbatim`: Der Test erwartet einen nativen Linkfehler. Natives Cargo meldet Erfolg, während Rusterpret HTTP 501 mit `X-Rusterpret-Error: unsupported` liefert.
- `__rust_dealloc`: Natives Cargo meldet den doppelten Symbolnamen als Linkerwarnung, endet mit Status 0 und gibt `11` aus. Der Test erwartet einen Linkfehler und bricht vor der HTTP-Prüfung ab. Eine separate Probe derselben Seite liefert HTTP 501 und benennt die Funktion.
- Cargo-Umgebung: Der Test erwartet in `cargo check -vv` `LD_LIBRARY_PATH`. Das native Cargo auf diesem Mac meldet `DYLD_FALLBACK_LIBRARY_PATH`. Die Vorbedingung schlägt vor der HTTP-Prüfung fehl.
- Argumentvergleich für die lokale Bibliothek `helper`: In der verglichenen Argumentliste von Rusterpret fehlt das von nativem Cargo gelieferte `-C split-debuginfo=unpacked`.
