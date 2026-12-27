# Rusterpret 0.1.44 unter macOS

Die freigegebenen Handläufe bestanden. Stand `dev-0.1.44`, Commit
`512420fd58a6485248b84faace8262686f3a7845`, macOS 27.3 (26C62), arm64,
`nightly-2026-11-14` (`aarch64-apple-darwin`), am 27. Dezember 2026.

## Bau und Paket

| Befehl | Exit | Sekunden | Binary in Bytes | Binary-Version |
| --- | ---: | ---: | ---: | --- |
| release | 0 | 15.768 | 2408064 | rusterpret 0.1.44 |
| package | 0 | 6.949 | — | — |
| install-locked | 0 | 15.541 | 2408064 | rusterpret 0.1.44 |
| install-unlocked | 0 | 16.405 | 2408064 | rusterpret 0.1.44 |

`release` ist `cargo build --release --locked`. `package` ist `cargo package --locked`
mit regulärer Cargo-Verifikation. Das Paket umfasst 356 Dateien und 4535464
Bytes. SHA-256 `653605bb87b47b06a31db76f7d0698ddfe366e94f7bcfc3b20e714e4213a82b3`.
Die Paketprovenienz stimmt mit dem vollständigen Commit überein. Das paketierte
`Cargo.lock` ist bytegleich mit dem Checkout. Beide `cargo install --path .` liefen aus
dem entpackten Paket, jeweils mit eigenem Installations- und Zielordner.

## Echte Registry-Crates

Zwei isolierte Projekte mit `[lib] path = "index.rs"`, leerem `[workspace]` und
gepinntem `rust-toolchain.toml`. Für jedes Projekt liefen `cargo generate-lockfile`
und `cargo fetch --locked` in einem eigenen Cargo-Home. Die SHA-256 der heruntergeladenen
Registry-Archive stimmt mit der jeweiligen Prüfsumme im Lockfile überein. Der native
Binäreinstieg bindet denselben `index.rs` ein.

- `smallvec = "=1.13.2"`, Feature `may_dangle`. Nativ offline Exit 0 und Ausgabe `42`.
  Der HTTP-Text nennt `smallvec` und das instabile Compiler-Feature. Die Compilerdiagnosen
  enthalten `E0725` und `E0658`.
- `traitobject = "=0.1.0"`. Nativ offline Exit 101 mit dreimal `E0119`.
  Der Cargo-Home-Ordner trägt den wörtlichen Namen `the file is a named pipe, a socket or a device and no file the compiler can read`.
  Im HTTP-Modus ohne API erscheint der Satz als Bestandteil des Compilerpfads.
  Der Vergleich mit 0.1.43 nutzt eine Kopie des bereits früher aus crates.io mit
  `--locked` installierten macOS-Binarys.

Die Kandidatenproben verwenden das mit `--locked` aus dem Paket installierte Binary.
Je ein `GET /` über Loopback vor und hinter `--api`, mit privatem Servercache je Start.
Die Zeiten sind die beobachteten HTTP-Zeiten einschließlich kalter Vorbereitung.

| Probe | Port | HTTP | X-Rusterpret-Error-Kind | Sekunden |
| --- | ---: | ---: | --- | ---: |
| smallvec-plain | 28160 | 501 | `unsupported` | 8.127 |
| smallvec-api | 28161 | 501 | `unsupported` | 8.115 |
| traitobject-plain | 28162 | 500 | `diagnostic` | 8.080 |
| traitobject-api | 28163 | 500 | `diagnostic` | 8.095 |
| traitobject-previous-plain | 28164 | 501 | `unsupported` | 8.106 |

Die Listener waren lokal auf `127.0.0.1` gebunden. Vor und nach den Handläufen waren alle
zugewiesenen TCP-Ports 28160–28179 frei von Listenern. Der Checkout blieb sauber.
Suite, vier Fixture-Crate-Tests und Wrappervermerk waren gemäß Freigabe ausgenommen.

Im API-Modus legt der Server die ausführlichen Compilerdiagnosen im privaten Cache ab.
Die Rohdaten enthalten diese Diagnosen, Ausgaben, HTTP-Header und Antwortkörper sowie die Projektquellen
und Lockfiles. Private Namen, Pfadpräfixe und Zugangsdaten sind anonymisiert. Der HTTP-Header
`Content-Length` gibt die ursprünglich übertragene Länge an.
