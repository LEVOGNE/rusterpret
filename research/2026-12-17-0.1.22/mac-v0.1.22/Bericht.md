# Mac-Abnahme von Rusterpret v0.1.22

Das frisch mit `cargo install rusterpret@0.1.22 --locked` installierte Paket meldet Version 0.1.22. Sein Paket-Commit stimmt mit dem aufgelösten offiziellen Tag und dem sauberen Checkout überein. Alle drei zeigen `20153e5a321271f3e0695eb2f8948bc7f7e33bcf`. Die Toolchain war nightly-2026-11-14 auf macOS 27.3, arm64, APFS.

## Prüfungen

Von 362 gelisteten Tests bestanden 299, 0 schlugen fehl, 13 waren ignoriert und 50 ausgeschlossen. Testliste.tsv nennt jeden Fall und die Gründe der Ausschlüsse. Referenz 8886800 aus Team-Archiv 01a28d01-a9de-753a-ac0a-9980ba4c646a hatte 298 bestanden, 0 fehlgeschlagen, 13 ignoriert und 50 ausgeschlossen von 361. Der einzige zusätzliche Test `a_member_named_in_another_form_of_a_letter_is_refused_where_the_file_system_takes_the_two_for_one` ergab `ok`.

Die Suite lief mit `cargo test --locked`, ohne Target-Vorgabe, in seriellen Gruppen mit exakten Namensfiltern. Der temporäre Portstarter begrenzte IPv4- und IPv6-Bindungen auf Loopback. Die Auswahl der 50 ausgeschlossenen Fälle blieb wie im Vorvergleich. Buildzielverzeichnis, Cargo-Home, temporäre Dateien und Laufzeitcache waren auf diesen Lauf beschränkt.

## Installiertes Programm

Die Seite im Serverprozess 16915 antwortete vor der Änderung mit HTTP 200 und „Wert 7“, direkt danach mit HTTP 200 und „Neuer Wert 7“. Natives Cargo lieferte für beide Globmuster „Wert 7“. Ohne API antwortete `crates/*` mit HTTP 200 und diesem Wert. Mit API meldete das gleiche Muster HTTP 501 und nannte `crates/[a-z]*` als Ausweg. Dieses Muster lieferte mit API HTTP 200 und den nativen Wert.

Im separaten APFS-Versuch bezeichneten die zusammengesetzte und die zerlegte Schreibweise von „mä“ denselben Ordner. Das Workspace-Manifest verwendete die abweichende Schreibweise eines gewöhnlichen Mitglieds. Cargo lieferte „Wert 7“. Rusterpret antwortete mit und ohne API mit HTTP 501 und benannte die abweichende Schreibweise. In beiden Fällen fehlte Cargo.lock vor dem Start, nach der Bereitschaftsmeldung unmittelbar vor dem ersten HTTP-Abruf, nach der Antwort und nach Prozessende.

probes.jsonl enthält die Antworten und Lockfilezustände in dieser Reihenfolge. plattform.txt enthält die vollständigen Versions- und Tagbelege, paket-vcs.json die Paketmetadaten. Endkontrolle.txt dokumentiert den Checkout und die Ports.
