# F8 auf macOS am 22. Dezember 2026

**F8 ist in beiden Ständen reproduziert.** Der eigene und der Standard-Panic-Hook sehen den nativen Aufrufort. Die Fehlerantwort für eine ungefangene Panic nennt bei der markierten Funktion den Ort von `panic_any` in der Bibliothek. Der strukturierte API-Ort und der Antworttext stimmen dabei überein.

Kandidat `45bba70e0426494775b317576541774bf78c227e` von `origin/dev-0.1.30`. Die Branch-Spitze stand beim Abruf bereits auf dem Nachfolgerstand `d76278e9e22b60c22d5c315c264b7b2818f1a5a2`. Referenz ist das veröffentlichte v0.1.29 mit Paket-VCS und Tag-Commit `04e5c9dedf5823abbe032b16d25121ed7082c6e3`. Die unveränderten Release-Binärdateien wurden aus der vorausgegangenen macOS-Abnahme kopiert und anhand von deren SHA-256-Werten geprüft. Alle Läufe verwenden macOS 27.3 (26C62), `nightly-2026-11-14` und das Hostziel `aarch64-apple-darwin`.

## Standardhook, ungefangene Panic

| Aufruf | Nativ, Exit 101 | Ohne `--api`, HTTP 500 | Mit `--api`, HTTP 200 / Seitenstatus 500 | Ortsvergleich |
| --- | --- | --- | --- | --- |
| Direkt, `#[track_caller]` | `index.rs:16:14` | `mylib/src/lib.rs:3:5` | `mylib/src/lib.rs:3:5` | abweichend |
| Direkt, ohne Attribut | `mylib/src/lib.rs:7:5` | `mylib/src/lib.rs:7:5` | `mylib/src/lib.rs:7:5` | identisch |
| Markierte Funktion über Funktionszeiger | `mylib/src/lib.rs:2:1` | `mylib/src/lib.rs:3:5` | `mylib/src/lib.rs:3:5` | abweichend |

Die Tabelle gilt für beide Rusterpret-Stände. Der Panic-Text lautet bytegleich `F8 local panic`. Beide Servermodi klassifizieren den Seitenfehler als `runtime` mit Art `panic`. Die Standardhook-Ausgabe im Serverlog und in `printed` der API nennt in allen drei Fällen die nativen Orte aus der zweiten Spalte.

## Eigener Hook, gefangene Panic

Der Hook liefert in allen drei Fällen dieselbe Datei, Zeile, Spalte und denselben Text wie natives Rust. Nativ enden die Läufe mit Exit 0 und `caught` auf stdout. Ohne API folgt HTTP 200 mit `caught`, der Hook-Text steht im Serverlog. Mit API folgen HTTP 200 und Seitenstatus 200 mit `caught`, der Hook-Text steht in `printed`. Die Hook-Orte entsprechen der nativen Spalte der Tabelle.

## Aufbau und Abschluss

Die identische Seite und lokale Cargo-Bibliothek liegen unter `site/`. Der native Einstieg ruft diese Seite per `cargo run --offline --locked --target aarch64-apple-darwin` auf. Die Server starten nacheinander in eigenen Prozessgruppen. Eine vorgeschaltete Bind-Prüfung begrenzt IP-Bindungen auf `127.0.0.1:24740`. Vor dem ersten Request bestätigen Bind-Protokoll und Listener den erwarteten Server-PID. Nach jedem Lauf beendet das Skript die Prozessgruppe und prüft auf verbliebene Gruppenmitglieder und Listener. Der letzte Kontrollaufruf fand keinen Listener. Dateien im Verzeichnis `raw/` enthalten bereinigte Ausgaben und die Provenienz.

Beim ersten API-Start führte die vom nativen Aufbau geerbte Variable `CARGO_NET_OFFLINE` zu Seitenstatus 501. Nur die beiden API-Modi wurden nach Entfernen der Variable wiederholt. Ein Beispiel je Stand und die Abschlussprotokolle der abgewiesenen Starts liegen separat bei. Die Rust-Quellen blieben gleich. Ausgeführt wurden nur die F8-Minimalprobe und ihre Gegenproben. Beide Veröffentlichungsstände sind belegt. Ein späterer Fixstand wurde nicht geprüft.
