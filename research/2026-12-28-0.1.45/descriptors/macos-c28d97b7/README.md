# macOS-Abnahme P33 und W6

`dev-0.1.45` bei `c28d97b721057b93e46bb66b415a27d24342a4a4`. Der Paketstand im Kandidaten ist `0.1.44`.

Der unveränderte Akzeptanzlauf bestand im Debug-Profil. Beide gewählten Tests bestanden, 563 waren ausgefiltert. Libtest meldete 50,80 s, der Cargo-Aufruf dauerte insgesamt 51,14 s nach 8,64 s für den separaten Vorab-Build. Einzelzeiten meldet Libtest bei diesem Aufruf nicht.

```sh
cargo test --locked --test acceptance -- a_page_opens_files_up_to_the_soft_limit_of_the_server_less_what_the_server_holds what_a_page_stopped_inside_a_write_had_written_is_logged_once_and_nothing_else --exact
```

P33 bestätigte HTTP 200, `Some(24)` und die Grenzen für 64, 256, 1024 und 4096. Bei 4096 öffnete die Seite genau 1021 Dateien. Die echten `lsof`-Aufrufe lieferten jeweils acht numerische Deskriptoren und Exit 0. Die nativen Gegenproben lieferten 61, 253, 1021 und 4093 geöffnete Dateien, jeweils mit `Some(24)`.

Der manuelle HTTP-Nachlauf mit 256 lieferte `246 Some(24)` und HTTP 200. Während der rechnenden Anfrage ergab das tabellarische `lsof -p` 15 Zeilen. Dazu gehören die Kopfzeile und sechs nicht numerische Einträge für Arbeitsverzeichnis und geladene Programme oder Bibliotheken. Die gefilterte Ausgabe enthielt acht echte Deskriptoren. Es gilt `246 <= 253 <= 246 + 8 = 254`. Der rechnerische Unterschied von eins passt zur offenen Verbindung der rechnenden Anfrage beim Messen. Die Öffnungsanfrage lief anschließend. Der manuelle Nachlauf dauerte 3,29 s.

W6 bestätigte das Schrittlimit auch für x=11 mit Status 500 und leerer protokollierter Ausgabe. Die Speicherfälle und die drei Ausgänge der Tiefenprüfung waren ebenfalls grün. Der eigenständige Fall mit Puffermanipulation war ausgefiltert.

Der unveränderte Checkout und das private Cargo-Zielverzeichnis lagen im Thread-Tempordner. Der Debug-Build nutzte die gepinnte Toolchain. `RUSTERPRET_BINARY` wählte den beiliegenden Starter, der im Serverprozess den Bind-Schutz nach `/bin/sh` lud und per `exec` PID, Argumente und Ressourcenlimits beibehielt. Eine Bindung auf 22339 im Probelauf und alle fünf Testbindungen sind belegt. Ein Ausgabewrapper protokollierte die unveränderten Ausgaben und Exitcodes des System-`lsof` im exakten Lauf. Die manuelle Gegenprobe rief System-`lsof` direkt auf. Persönliche Pfade und Prozessmerkmale sind aus dem Archiv entfernt. Die zugewiesenen Ports 22320–22339 waren am Ende frei und der Checkout war sauber.
