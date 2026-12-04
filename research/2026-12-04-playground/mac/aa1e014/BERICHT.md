# Mac-Nachprüfung des Rusterpret Playgrounds

Commit `aa1e0144e35a5afec9b44a8257faca0b2b8e9d2c`, macOS 27.0.1 (26A434), Mac17,6 mit Apple M5 Max, Chromium 158.0.8127.108. Der Release-Bau und der Debug-Bau für die Tests stammen aus demselben frischen Checkout.

## Zur Laufzeit belegt

- 19 von 19 Besucherprüfungen und beide Verlaufstests bestanden. Beim Zurückgehen erschien nach Sitzungsersatz oder Formular-Reset keine alte Vorschau.
- Die eigene Vorschau antwortete in beiden Betriebsarten auf ein vollständig übertragenes Formular mit 65.537 Bytes mit 413 und der erwarteten Sandbox-CSP. Anschließend antwortete sie wieder mit 200. Der Anwendungsendpunkt behielt bei 413 seine strikte CSP. GET / an der separaten Vorschautür ergab 404 mit Sandbox-CSP. Die Dateien http-split.json und http-joined.json enthalten die empfangenen Kopfzeilen.
- Der Abnahmetest a_request_that_cannot_be_read_gets_the_headers_of_the_door_it_reached bestand. Er vergleicht bei 40 Antworten Status und die vollständige CSP, einschließlich 408 und 431 an separaten Türen und bei gemeinsamer Adresse.
- Bei 20 s Lebensdauer und 120 s Leerlauf wurde die aktiv benutzte Sitzung beendet. Die erste beobachtete 401 lag bei 20,743 s. Die 401 nannte Reset, Leerlauf, Lebensdauer und Aufrufgrenze, die alte Vorschau antwortete mit 404 und „This preview has ended together with its session.“. Cmd+S übernahm den ungespeicherten Entwurf. Die drei Schaltflächen trugen die geänderte Beschriftung. Der Toast lautete „The session had ended. A new one runs your code, and what the page had stored is gone.“
- Rust-Suite mit zwei Testthreads und den unten aufgeführten Ausnahmen: 94 bestanden, 0 fehlgeschlagen, 4 ignoriert, 10 ausgefiltert. Beide Linux-Maschinentests werden auf macOS explizit als ignoriert ausgewiesen. Die weiteren ignorierten Tests sind benchmark und endurance. Ein bereits verwendeter lokaler Bind-Adapter begrenzte automatisch gewählte Testports auf den Threadbereich. Das Produkt im Checkout blieb unverändert.

## Im Code oder Modell belegt

- Das Rust-Modell enthält die Funktion Playground::rest wörtlich aus dem Kandidaten. Bei 10 s Leerlauf, 2 s Aufrufgrenze und einem nach 1 s beginnenden Aufruf ist der Wächter bei 2 s zum Aufwachen eingeplant. Die Frist liegt bei 3 s. Im früheren Modell stand der erste Wecktermin bei 10 s. Die obere Schranke besteht.
- Das Node-Seitenmodell lief gegen target/debug/rusterpret und einen eigenen Cache. Ergebnis: 40 Prüfungen, 0 fehlgeschlagen.

## Offen

Die echte MicroVM und der Endtermin eines hängenden Maschinenaufrufs sind auf diesem Mac ungeprüft. Der Wächterbefund beruht hier auf dem Modell. Die folgenden zehn Tests zu aktivem Ordnertausch und zum Zugriff außerhalb der Datei- oder Sitzungsgrenze wurden auf diesem Mac wie beim vorigen Kandidaten ausgelassen.

- `remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened`
- `remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
- `a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside`
- `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it`
- `an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`
- `a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
- `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
- `a_page_reaches_no_hidden_file_while_the_interface_is_on`
- `a_page_reads_nothing_outside_the_served_folder_while_the_interface_is_on`
- `a_page_of_a_visitor_reaches_nothing_outside_its_session`
