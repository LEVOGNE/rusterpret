# Darwin-Abnahme von Rusterpret 0.1.29

Geprüfter Branch `origin/dev-0.1.29`, Commit `01534a72aa534ffd55641429995fd544ce88d045`. Basis `ff1499e2f838cd37ec0d3715f2935afa282ec696`. Im angeforderten Diff von src, tests und testctl.py stehen 173 hinzugefügte und 22 entfernte Zeilen in drei Dateien. Der vollständige Diff umfasst 13355 Bytes. Prüfsumme, Blob-IDs und Zeilenzahlen liegen bei. Der Originalcheckout war bei Abschluss sauber.

## Suite

| Ergebnis | Tests |
| --- | ---: |
| bestanden | 307 |
| teilweise ausgelassen | 7 |
| ganz ausgelassen | 74 |
| ignoriert | 28 |
| fehlgeschlagen | 0 |
| ungeprüft | 2 |

418 Originalnamen, jeder genau einmal im Inventar. Keine Laufresultate aus ff1499e übernommen. Das Vorarchiv 01a299e2-cd0e-7048-ad91-a5cae5fe7472 lieferte das Portverfahren und die sechs bisherigen Skip-Arten. macOS 27.3, aarch64-apple-darwin, nightly-2026-11-14 mit unverändertem Toolchain-Pin. Private normalisierte Original- und Harness-Checkouts, Cargo-Home, Build-, Cache- und Tempverzeichnisse. Original und Harness mit cargo test --locked --no-run gebaut. Ausführung einzeln über dieselben Testbinaries wie im Candidate-Verfahren mit --exact und --show-output, die beiden neuen Fälle mit --nocapture. Der Dokumentationsvergleich verwendete das Originalbinary. Die Inventarzahl schließt privaten Festport-Preflight und den ergänzenden F5-Vergleich aus.

Festport-Preflight über dieselbe Starterkette bestätigte 127.0.0.1:24538 im Test und 127.0.0.1:24539 im Serverkind. Der Harness wählt Loopback-Festports im zugeteilten Bereich. Der Bind-Interposer prüft Adresse und tatsächlichen Port im Kernel. Alle 811 erfolgreichen protokollierten IP-Bindungen lagen in 24520–24539. Die Socket-Datei im Modultest verwendet AF_UNIX. In der privaten Harness-Kopie wurden die vorbereiteten Bibliotheken im Cache-Helfer als eigene Verzeichnisse kopiert. Der F5-Harness enthält nur die lokalen Aussagen des Originaltests.

## Vier geänderte Testkörper

| Test | Regulär ausgeführt | Auslassung |
| --- | --- | --- |
| a_module_that_is_a_named_pipe_a_socket_or_a_device_is_refused_at_once | Unix-Socket und reguläre Datei ohne Leserechte, jeweils mit und ohne API | device-files für beide Gerätevarianten und fifo für die gesamte FIFO-Gruppe |
| behind_the_interface_a_page_learns_nothing_from_a_guessed_path_of_the_toolchain | Kein funktionaler Zweig | isolation-probe beendet den gesamten Körper vor der Pfadauswahl |
| while_the_interface_is_on_a_diagnostic_shows_the_source_of_a_dependency | Regulärer Typfehler beim Aufruf von strsim, HTTP-Diagnose und strukturierte describe-Antwort | isolation-probe beendet den zweiten Abschnitt |
| while_the_interface_is_on_a_place_in_the_standard_library_is_named_with_a_placeholder | Diagnose und strukturierte Dateiangabe für den vorgesehenen Platzhalter | isolation-probe sperrt den Abschnitt mit realem Pfad |

## F5 und Playground/MCP

Der lokale Originalteil mit kombiniertem include_str! und #[path] ergab mit und ohne API HTTP 200 und den Wert 14. Der eigene Vergleich trennte beide Sprachmittel. Native Cargo-Ausgabe und HTTP-Body stimmten in allen vier Fällen bytegenau überein. include_str! ergab jeweils F5-eigene-Datei, das Modul jeweils 731. Alle vier Antworten hatten Status 200. Die eigenen Dateien lagen im tatsächlich bedienten Verzeichnis <toolchain>. Der externe APFS-Existenzvergleich bleibt ungeprüft. Seine zusätzliche Auslassungszeile im Harness ist gesondert abgelegt und aus der Originalstatistik herausgerechnet.

Der neue Playground/MCP-Test bestätigte den Diagnoseplatzhalter bei lokalem Playground-HTTP und MCP über Stdio sowie das Ausbleiben einer zusätzlichen Bibliothek ohne -placed in beiden privaten Caches. Kein Browserstart.

## Auslassungen und Belege

RUSTERPRET_TEST_SKIP enthielt fifo (blockierende FIFOs), isolation-probe (Isolations- und Ausleseproben), guest-network (Gastlistener), compiler-redirect (Compilerumleitung), limit-memory (absichtliche Speichererschöpfung), duration (Dauerläufe) und neu device-files (Gerätezugriffe). platform-proc wird bei fehlender Plattformfähigkeit vom Test selbst protokolliert. Original-Skipdateien und Artenzählung liegen bei. Zwei Originaltests wurden vor dem Start zurückgestellt: der Cachepfad-Test mit externem Linkziel und der Workspace-Test mit einem APFS-Existenzvergleich zweier Unicode-Schreibweisen. Die Libtest-Ignorierungen wurden am Originalbinary bestimmt. Kein Tower-Lauf und kein Commit.

Die Rohdaten enthalten unveränderte Libtest-Ergebniszeilen und die vier Cargo-/HTTP-Wertpaare. Sensitiver Testinhalt und Diagnosekörper sind vom Export ausgenommen. Einzelstatus siehe suite.tsv und zusatz.tsv. Fehlgeschlagene Fälle: keine.
