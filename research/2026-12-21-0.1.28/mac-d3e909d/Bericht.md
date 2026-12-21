# Rusterpret 0.1.28 auf macOS am 21. Dezember 2026

Auf d3e909dc26d5bd09049d0668285285813035aebb bestanden 313 der 411 Originaltests vollständig. Zwei weitere bestanden im auf macOS ausgeführten Umfang. Kein ausgeführter Test schlug fehl. Das Original markiert 28 Tests auf diesem Host als ignoriert. Weitere 68 Testkörper blieben ungeprüft. Inventar.tsv nennt jeden Originaltest genau einmal mit Status und Grund. Alle 315 Ausführungen sind neu. Es wurden null Ergebnisse aus dem Referenzarchiv übernommen.

## Funktion und Statuszuordnung

Die Neuübersetzungsregression a_crate_compiled_again_is_the_crate_the_page_answers_with bestand. Sie vergleicht vor und nach der Änderung die HTTP-Antwort mit einem eigenen nativen Cargo-Lauf, einmal ohne API, einmal mit API und einmal mit API als Workspace-Mitglied. Die Ergebnisse für Module, lokale Bibliotheken, Registry-Crates, Workspaces, Reload, Dokumentation, Installer und registrierte Befehle stehen einzeln im Inventar.

Beim unabhängigen Zusatzfall lag part.rs im eigenen temporären Projekt. Dieselbe Seite band sie mit mod part ein. Die reguläre Datei lieferte HTTP 200 und den Wert 42. Nach Ersatz durch den eigenen gebundenen Unix-Socket antwortete der Server mit HTTP 501 und der Diagnose unsupported. Ohne API dauerte die HTTP-Anfrage 3,76 ms, mit API 3,72 ms. Der Client kommunizierte ausschließlich über die HTTP-Verbindung. Nach Wiederherstellung der regulären Moduldatei kam vom selben Serverprozess HTTP 200 mit dem geänderten Wert 43. Dieser Zusatzfall zählt separat. Der gemischte Originaltest a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once und der ältere kombinierte include_str!-Test a_page_that_takes_in_a_named_pipe_or_a_socket_is_refused_at_once blieben ungeprüft.

Beim Größenlimit für Cargo-Dateien entfielen drei Linux-Spitzenspeichermessungen über /proc. Beim Prozessvergleich entfiel der /proc-Zweig. Die beiden Originaldateien mit der Endung .skips stehen in neu/ bei ihren Testprotokollen.

## Prüfbedingungen

Der private saubere Checkout und sein origin/dev-0.1.28 zeigten beide auf den genannten Commit. Die Referenz 8cb73fad9095c185d2d957ce16670e0fced43aab unterscheidet sich in src/main.rs und tests/acceptance.rs. Das Referenzarchiv 01a29824-f42d-7400-9b65-ba081a677566 hatte 274281 Byte und SHA-256 8f973f05b2854f5bfe38797c17cbf9acac8a42fd4880968a9f02c46ff31cefa7.

macOS 27.3, aarch64-apple-darwin, nightly-2026-11-14 mit rustc 5f4effd57950. Das Hostziel wurde von der Toolchain gewählt. Temporärordner, Cargo-Home, Buildziele und Rusterpret-Caches gehörten diesem Lauf. Original und Harness wurden mit cargo test --locked --no-run gebaut. Das Original enthält 411 Integrationstests und null Binär-Unittests. Die private Harness-Kopie ergänzt die Prüfbindung am Server, an den Hilfslistenern und einen Festport-Preflight. harness.diff dokumentiert die Änderungen. Der Originalcheckout blieb sauber. Es gab keinen Commit.

Vor den fachlichen Fällen banden der Libtest-Prozess 8109 und sein Serverkind 8115 mit derselben Starterkette an 127.0.0.1 auf 23958 und 23959. Anschließend lief jeder ausgewählte Test seriell in einem eigenen Libtest-Prozess mit --exact und --show-output. selection und extra dokumentieren die disjunkten Teilmengen. Der Standardumfang des Review-Katalogs war auf 300 Runden eingestellt. Der Preflight und die Socket-Einzelprüfung erhöhen die Suite-Zahlen nicht.

Die Protokolle des Harness und der Systembindung stimmen bei allen 815 erfolgreichen Bindungen nach Prozess und Port überein. Alle lagen auf IPv4-Loopback im zugeteilten Bereich 23940 bis 23959. Am Ende waren alle eigenen Testprozesse beendet und sämtliche Ports des Bereichs frei. Endkontrolle.txt enthält die Prozess-, Arbeitsverzeichnis-, TCP- und UDP-Kontrollen.
