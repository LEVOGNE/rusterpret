# Rusterpret 0.1.33 auf macOS
Geprüft an c8d5029511d011fcaaedcadeb9d39c0c4bc10fd0, macOS 27.3 arm64, nightly-2026-11-14, natürliches Darwin-Ziel. Die manuelle HTTP-Matrix verwendet das unveränderte Debug-Binary. Alle Pakete heißen my-pack. flat und deep sind getrennte Projekte mit src/bin/x.rs und src/bin/x/main.rs. explicit bindet other/tool.rs als named-bin ein. libname verwendet other_lib. workspace ist ein Mitglied unter einem virtuellen Workspace. shared erklärt zuerst second und danach first für shared.rs.

Für die Bibliotheken ruft das kleine native Binary observe die öffentliche Funktion my_pack::run bzw. other_lib::run auf. Für src/foo.rs bindet die Bibliothek das Modul mit pub mod foo ein, observe ruft my_pack::foo::run auf. Die beobachteten Namen stammen jeweils aus der Funktion selbst. Für main lief cargo run ohne Zielparameter, sonst cargo run --bin mit dem genannten Ziel. x=0 liefert type_name::<Kept>(), module_path!() und die Debug-Darstellung von type_name::<Option<Kept>>(). x=1 löst die Panic am Typnamen aus. Native Exitcodes, stderr und vollständige HTTP-Bodies enthält matrix.jsonl.

| Fall | Modus oder Cargo-Binary | Phase | Status / Exit | Ausgabe oder Panic |
|---|---|---|---:|---|
| lib | observe | nativ | 0 | my_pack::Kept my_pack "core::option::Option<my_pack::Kept>" |
| lib | observe | nativ | 101 | thread 'main' (5419684) panicked at src/lib.rs:4:12:<br>my_pack::Kept gave up |
| lib | plain | initial | 200 | my_pack::Kept my_pack "core::option::Option<my_pack::Kept>" |
| lib | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at src/lib.rs:4:12:<br>my_pack::Kept gave up |
| main | my-pack | nativ | 0 | my_pack::Kept my_pack "core::option::Option<my_pack::Kept>" |
| main | my-pack | nativ | 101 | thread 'main' (5431601) panicked at src/main.rs:4:12:<br>my_pack::Kept gave up |
| main | plain | initial | 200 | my_pack::Kept my_pack "core::option::Option<my_pack::Kept>" |
| main | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at src/main.rs:4:12:<br>my_pack::Kept gave up |
| flat | x | nativ | 0 | x::Kept x "core::option::Option<x::Kept>" |
| flat | x | nativ | 101 | thread 'main' (5432207) panicked at src/bin/x.rs:4:12:<br>x::Kept gave up |
| flat | plain | initial | 200 | x::Kept x "core::option::Option<x::Kept>" |
| flat | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at src/bin/x.rs:4:12:<br>x::Kept gave up |
| deep | x | nativ | 0 | x::Kept x "core::option::Option<x::Kept>" |
| deep | x | nativ | 101 | thread 'main' (5432850) panicked at src/bin/x/main.rs:4:12:<br>x::Kept gave up |
| deep | plain | initial | 200 | x::Kept x "core::option::Option<x::Kept>" |
| deep | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at src/bin/x/main.rs:4:12:<br>x::Kept gave up |
| explicit | named-bin | nativ | 0 | named_bin::Kept named_bin "core::option::Option<named_bin::Kept>" |
| explicit | named-bin | nativ | 101 | thread 'main' (5433509) panicked at other/tool.rs:4:12:<br>named_bin::Kept gave up |
| explicit | plain | initial | 200 | named_bin::Kept named_bin "core::option::Option<named_bin::Kept>" |
| explicit | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at other/tool.rs:4:12:<br>named_bin::Kept gave up |
| explicit | plain | removed | 200 | rusterpret_source::Kept rusterpret_source "core::option::Option<rusterpret_source::Kept>" |
| explicit | plain | restored | 200 | named_bin::Kept named_bin "core::option::Option<named_bin::Kept>" |
| libname | observe | nativ | 0 | other_lib::Kept other_lib "core::option::Option<other_lib::Kept>" |
| libname | observe | nativ | 101 | thread 'main' (5434293) panicked at src/lib.rs:4:12:<br>other_lib::Kept gave up |
| libname | plain | initial | 200 | other_lib::Kept other_lib "core::option::Option<other_lib::Kept>" |
| libname | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at src/lib.rs:4:12:<br>other_lib::Kept gave up |
| workspace | my-pack | nativ | 0 | my_pack::Kept my_pack "core::option::Option<my_pack::Kept>" |
| workspace | my-pack | nativ | 101 | thread 'main' (5434918) panicked at member/src/main.rs:4:12:<br>my_pack::Kept gave up |
| workspace | plain | initial | 501 | rusterpret: the project asks for what this version does not prepare:<br><br>  Cargo.toml belongs to the workspace of <Prüflauf>/cases/workspace, whose manifest decides the profiles, and a project inside the workspace of a folder above is not supported yet<br><br>Rusterpret prepares dependencies from crates.io with cargo check, which runs no code of theirs, and refuses before that what would run natively.<br> |
| workspace | plain | initial | 501 | rusterpret: the project asks for what this version does not prepare:<br><br>  Cargo.toml belongs to the workspace of <Prüflauf>/cases/workspace, whose manifest decides the profiles, and a project inside the workspace of a folder above is not supported yet<br><br>Rusterpret prepares dependencies from crates.io with cargo check, which runs no code of theirs, and refuses before that what would run natively.<br> |
| shared | second | nativ | 0 | second::Kept second "core::option::Option<second::Kept>" |
| shared | second | nativ | 101 | thread 'main' (5435352) panicked at shared.rs:4:12:<br>second::Kept gave up |
| shared | first | nativ | 0 | first::Kept first "core::option::Option<first::Kept>" |
| shared | first | nativ | 101 | thread 'main' (5435598) panicked at shared.rs:4:12:<br>first::Kept gave up |
| shared | plain | initial | 200 | first::Kept first "core::option::Option<first::Kept>" |
| shared | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at shared.rs:4:12:<br>first::Kept gave up |
| module | observe | nativ | 0 | my_pack::foo::Kept my_pack::foo "core::option::Option<my_pack::foo::Kept>" |
| module | observe | nativ | 101 | thread 'main' (5436218) panicked at src/foo.rs:4:12:<br>my_pack::foo::Kept gave up |
| module | plain | initial | 200 | rusterpret_source::Kept rusterpret_source "core::option::Option<rusterpret_source::Kept>" |
| module | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at src/foo.rs:4:12:<br>rusterpret_source::Kept gave up |
| lib | api | initial | 200 | my_pack::Kept my_pack "core::option::Option<my_pack::Kept>" |
| lib | api | initial | 500 | rusterpret: runtime error in `run`: panicked at src/lib.rs:4:12:<br>my_pack::Kept gave up |
| main | api | initial | 200 | my_pack::Kept my_pack "core::option::Option<my_pack::Kept>" |
| main | api | initial | 500 | rusterpret: runtime error in `run`: panicked at src/main.rs:4:12:<br>my_pack::Kept gave up |
| flat | api | initial | 200 | x::Kept x "core::option::Option<x::Kept>" |
| flat | api | initial | 500 | rusterpret: runtime error in `run`: panicked at src/bin/x.rs:4:12:<br>x::Kept gave up |
| deep | api | initial | 200 | x::Kept x "core::option::Option<x::Kept>" |
| deep | api | initial | 500 | rusterpret: runtime error in `run`: panicked at src/bin/x/main.rs:4:12:<br>x::Kept gave up |
| explicit | api | initial | 200 | named_bin::Kept named_bin "core::option::Option<named_bin::Kept>" |
| explicit | api | initial | 500 | rusterpret: runtime error in `run`: panicked at other/tool.rs:4:12:<br>named_bin::Kept gave up |
| explicit | api | removed | 200 | rusterpret_source::Kept rusterpret_source "core::option::Option<rusterpret_source::Kept>" |
| explicit | api | restored | 200 | named_bin::Kept named_bin "core::option::Option<named_bin::Kept>" |
| libname | api | initial | 200 | other_lib::Kept other_lib "core::option::Option<other_lib::Kept>" |
| libname | api | initial | 500 | rusterpret: runtime error in `run`: panicked at src/lib.rs:4:12:<br>other_lib::Kept gave up |
| workspace | api | initial | 501 | rusterpret: the project asks for what this version does not prepare:<br><br>  Cargo.toml belongs to the workspace of a folder above the served folder, whose manifest decides the profiles, and a project inside the workspace of a folder above is not supported yet<br><br>Rusterpret prepares dependencies from crates.io with cargo check, which runs no code of theirs, and refuses before that what would run natively.<br> |
| workspace | api | initial | 501 | rusterpret: the project asks for what this version does not prepare:<br><br>  Cargo.toml belongs to the workspace of a folder above the served folder, whose manifest decides the profiles, and a project inside the workspace of a folder above is not supported yet<br><br>Rusterpret prepares dependencies from crates.io with cargo check, which runs no code of theirs, and refuses before that what would run natively.<br> |
| shared | api | initial | 200 | first::Kept first "core::option::Option<first::Kept>" |
| shared | api | initial | 500 | rusterpret: runtime error in `run`: panicked at shared.rs:4:12:<br>first::Kept gave up |
| module | api | initial | 200 | rusterpret_source::Kept rusterpret_source "core::option::Option<rusterpret_source::Kept>" |
| module | api | initial | 500 | rusterpret: runtime error in `run`: panicked at src/foo.rs:4:12:<br>rusterpret_source::Kept gave up |
| workspace-root | my-pack | nativ | 0 | my_pack::Kept my_pack "core::option::Option<my_pack::Kept>" |
| workspace-root | my-pack | nativ | 101 | thread 'main' (5451960) panicked at member/src/main.rs:4:12:<br>my_pack::Kept gave up |
| workspace-root | plain | initial | 200 | rusterpret_source::Kept rusterpret_source "core::option::Option<rusterpret_source::Kept>" |
| workspace-root | plain | initial | 500 | rusterpret: runtime error in `run`: panicked at member/src/main.rs:4:12:<br>rusterpret_source::Kept gave up |
| workspace-root | api | initial | 200 | rusterpret_source::Kept rusterpret_source "core::option::Option<rusterpret_source::Kept>" |
| workspace-root | api | initial | 500 | rusterpret: runtime error in `run`: panicked at member/src/main.rs:4:12:<br>rusterpret_source::Kept gave up |

## Produktbefunde

Bibliothek, Standardbinary, beide automatischen x-Ziele, explizites Binary und abweichender Bibliotheksname stimmen in beiden Modi mit Cargo überein. Das gilt auch für die Unterstriche im Crate-Namen des Pakets my-pack. Bei shared.rs meldet Cargo unter --bin second den Namen second und unter --bin first den Namen first. Rusterpret liefert bei beiden Servermodi first, obwohl second zuerst im Manifest steht. Die Vergleichstabelle hält je nativem Binary auch den Abgleich von Panic-Ort und Nutztext fest.

Beim Abruf über die pakettragende Workspace-Wurzel liefert member/src/main.rs in beiden Modi rusterpret_source. Natives cargo run -p my-pack --bin my-pack liefert my_pack. Der Panic-Ort stimmt überein, der Typ im Panic-Text weicht ab. Graph::named wertet nur die Ziele des Pakets am bedienten Wurzelmanifest aus. Beim separaten Start direkt im Mitglied unter einer virtuellen Workspace-Wurzel antworten beide Modi auf beide Aufrufe mit 501 und nennen den übergeordneten Workspace als Grund. Beim freiwilligen Modulfall liefert Cargo my_pack::foo und Rusterpret rusterpret_source.

Nach Umschreiben des expliziten Zielpfads im Manifest wechselte dieselbe URL von named_bin zu rusterpret_source und nach Wiederherstellung zurück zu named_bin, jeweils HTTP 200. Regulär blieb PID 88436 erhalten, mit --api PID 91630.

## Harnessbefunde

Beim ersten Start las das Matrixskript vor der Bereitschaftsmeldung die Meldung zur Cachevorbereitung. Es folgte die Korrektur des Wartens vor dem ersten HTTP-Messwert. Der erste API-Durchgang enthielt CARGO_NET_OFFLINE in der Serverumgebung und erhielt deshalb 501. Nur die betroffenen Requests wurden mit bereinigter Serverumgebung wiederholt. api-vorlauf.jsonl enthält die ausgesonderten Antworten. Der Cargo-Vortest und die Suite liefen getrennt von dieser zusätzlichen Matrix.

## Suite und Prüfhilfen

433 eindeutige Fälle, 304 bestanden, 29 ignoriert, 90 ganz ausgelassen, 10 teilweise ausgelassen. Cargo-Exit 0. Der Zielnamen-Test bestand zusätzlich mit --nocapture. Im Inventar ist er einmal enthalten. Der private Festporttest ist separat. cargo test --locked -- --show-output verwendete die per libtest ermittelten Namen, je Fall ein Prozess. Portfilter und private Kopie mit drei begrenzten Bindestellen, APFS-Kopien für geliehene Bibliotheken. Festport-Vortest bis zum Serverkind auf 26898/26899, native Cargo-Weiterleitung mit Ausgabe reference darwin und Exit 17. Alle 20 Ports waren am Ende gleichzeitig frei und bindbar. Original-Skipdateien stehen unter skips/, Einträge pro Art in skiparten.tsv.

Fehlgeschlagene Fälle: keine.

Auslassungen nach Art (Originaleinträge): case-folding 1, compiler-redirect 10, device-files 1, fifo 18, fs-links 7, fs-race 10, guest-network 1, isolation-probe 41, limit-memory 2, limit-time 3, native-hooks 1, platform-proc 3, process-control 5.
