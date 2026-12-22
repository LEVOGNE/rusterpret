# Mac-Kurzlauf für Rusterpret 0.1.31

**Die Abnahme bleibt offen.** Der eigene Kaltstart mit schreibgeschütztem Cache hielt den privaten Pfad in beiden Schreibweisen aus der HTTP-Antwort. Die Serverausgabe enthielt den Betriebssystemfehler, aber keinen Cache-Pfad. Zwanzig frühe native Vergleiche sind wegen eines Fehlers im Teststarter nicht verwertbar.

## Stand und Umfang

Frischer privater Checkout von origin/dev-0.1.31, bdb15625ccca4eecf76d171c1308a15c8af94902, gegen 275b08e04006058c09f3ecb1c589d9a44ac91827. Auf src und tests beschränkt enthielt src/main.rs 22 zusätzliche und 5 entfernte Zeilen, tests/acceptance.rs 515 zusätzliche und 32 entfernte Zeilen. Larder trennt die Meldung über die Vorbereitung der Standardbibliothek für Client und Betreiber. Graph verallgemeinert die Angabe zum übergeordneten Workspace hinter der API. Crates entfernt bei der Darstellung von Compilerargumenten den direkten Ersetzungsfall für das Cargo-Home. Der Antwortwächter liest Kopfzeilen und Body. Unter den beiden Ratetests greift isolation-probe vor dem Aufbau. Der separate Pfadratetest in einer Compilerdiagnose hat kein solches Gate.

## Ergebnis

| Klasse | Originaltests |
|---|---:|
| Bestanden | 277 |
| Teilweise ausgeführt und bestanden | 8 |
| Ganz ausgelassen | 94 |
| Ignoriert | 28 |
| Fehlgeschlagen | 21 |
| Gesamt | 428 |

Die Zählung folgt den Libtest-Ergebnissen. Die 20 ungültigen nativen Vergleiche zählen unter fehlgeschlagen. Der per Cargo konfigurierte Starter behandelte anfangs auch die von den Tests über cargo run gestarteten Referenzprogramme wie Libtest-Binärdateien. Dadurch blieb ihre Standardausgabe leer. Während des Laufs erhielt der Starter eine Weiche, die native Programme direkt ausführt. Frühe Erfolgsmeldungen beruhen auf den jeweils erreichten Assertions. Die Läufe wurden nicht wiederholt. Die exakten Testnamen und die Diagnose stehen in statistik.json, ergebnisse.tsv und libtest/.

Der Dokumententest meldete für docs/de/CHANGELOG.md die Überschriftenzahlen [1, 34, 386], für das Original [1, 35, 393]. Er brach beim ersten Unterschied ab.

## Die vier Einzelprüfungen

| Einzelprüfung mit --nocapture | Ergebnis |
|---|---|
| Vorbereitung der Standardbibliothek | Bestanden. Konfigurationsfälle jeweils HTTP 501, schreibgeschützter Cache HTTP 503. Dieser Originaltest prüft beim geschlossenen Cache den Pfad im Betreiberlog nur indirekt, sein Erfolgswert lässt ihn offen. |
| Projekt unter übergeordnetem Workspace | Bestanden. Alle fünf Konstellationen wurden mit HTTP 501 und der erwarteten Diagnose abgewiesen. |
| Angezeigte Compilerargumente | Bestanden. Seite und Bibliothek in beiden Projekten geprüft, Cache-Pfade tragen den Platzhalter, das Argument mit Leerzeichen bleibt erhalten. |
| Antwortwächter und Liste der ausgenommenen Tests | Teilweise bestanden. isolation-probe übersprang den rekursiven Listennachweis. Die erwarteten und abgefangenen Treffer waren der API-Log-Body mit der Klasse `the home folder` und dem Text `<pruef-home>/printed`, die synthetische Kopfzeile `Location: <pruef-home>/x` derselben Klasse und der synthetische Body `it lies in <pruef-cargo-home>/vendor` der Klasse `the cargo home`. Die normalen Namen im Fixture waren absolute Darwin-Pfade unter dem eigenen Prüfverzeichnis; Eingabe und kanonische Schreibweise waren dort identisch. |

## Eigener Kaltstart

Zwei getrennte Prozesse aus dem unveränderten Checkout, jeweils mit --api und Festport 28677. Beide verwendeten denselben eigens angelegten Cache mit Modus 0555 und leerem Inhalt. Die Anfragen gingen an die eigene gewöhnliche Seite. Beide Antworten hatten Status 503 und Fehlerklasse compiler. Weder Kopfzeilen noch Body enthielten den individuellen Verzeichnisnamen. Das Betreiberlog enthielt in beiden Fällen wörtlich `rusterpret: cannot prepare the standard library: Permission denied (os error 13)`. Weder /tmp/<pruefung>/cache noch /private/tmp/<pruefung>/cache kam vor. In Library::build schlägt das Anlegen des versionsbezogenen Unterverzeichnisses über fs::create_dir_all(folder) fehl. Die Abbildung des io::Error übernimmt nur seinen Text. Der Lauf erreicht das Anlegen der Sperrdatei nicht. Die beiden HTTP- und Betreiberprotokolle liegen getrennt bei.

## Auslassungen und Belege

Die Original-Skipdateien stehen unter skips/. auslassungen.tsv zählt betroffene Testnamen und Ereignisse je Art. Mehrere Arten dürfen denselben Test betreffen. Drei Namen blieben vor dem Testkörper separat ausgelassen, weil im Original die erforderliche Abtrennung für diese Probe fehlt. Diese drei haben folglich keine Original-Skipdatei. Es handelt sich um while_the_interface_is_on_a_path_in_a_message_is_named_with_a_placeholder, a_payload_thrown_where_the_caller_is_tracked_names_the_place_cargo_run_names und an_error_in_a_local_library_and_in_a_crate_of_a_registry_names_the_place_cargo_run_names. Die letzten beiden mischen normale Vergleiche mit weiteren Prüfzweigen. Die ganze Funktion blieb offen.

RUSTERPRET_TEST_SKIP enthielt fifo, isolation-probe, guest-network, compiler-redirect, limit-memory, duration, device-files, fs-links, case-folding, limit-time, process-control, native-hooks und fs-race. Befehlszeile der Suite war cargo test --locked -- --show-output auf dem natürlichen Hostziel aarch64-apple-darwin mit nightly-2026-11-14. Der Starter leitete die Namen aus den Libtest-Inventaren ab. Alle vier Einzelprüfungen waren in dieses Inventar integriert. Das unveränderte Originalinventar wurde separat per --list abgeglichen. Der Wert gefilterter Tests im Libtest-Protokoll umfasst die zusätzliche ignorierte Portprobe. Der Cargo-Starter aggregiert die Einzel-Exitcodes nicht. Die Ergebnisklassen wurden aus den Einzelprozessen gebildet.

Die private Prüfkopie begrenzte drei Bindestellen auf 127.0.0.1 und ersetzte beim Ausleihen der vorbereiteten Bibliothek den Symlink durch eine APFS-Kopie. Der Festportnachweis vor den Originaltests verbindet PID 54946 mit Port 28678 und sein Serverkind PID 54947 mit Port 28679. pruefkopie.diff zeigt die Instrumentierung. binds.tsv, die Kaltstartprotokolle und portabschluss.txt belegen die Bindungen. Für die Weitergabe wurden Libtest- und Betreiberprotokolle redigiert. rohprotokolle-sha256.tsv hält Bytezahl und Prüfsumme vor der Redaktion fest.

Im geprüften Umfang schlug kein Test wegen eines unerwarteten Treffers des Antwortwächters fehl.
