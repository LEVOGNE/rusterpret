# Mac-Prüfung des Playground-Kandidaten d8a8cfd

Geprüft am 4. Dezember 2026 auf macOS 27.0.1 (26A434), Mac17,6, arm64, Chromium 158.0.8127.108. Der frische Checkout und der Release-Build stammen vom Commit `d8a8cfd4acf64db4a21ea8e94e0978aa67f786c8`. Die Besucherregression ist grün. Zwei Laufzeitbefunde und ein Befund aus dem Zeitmodell halten die Gesamtabnahme offen.

## Zur Laufzeit belegt

| Prüfung | Ergebnis |
| --- | --- |
| Aussehen gegen fba5524 | Zwölf Bildpaare aus Ready, Resetdialog und sichtbarem Toast, je hell und dunkel, breit (1600 × 900) und schmal (390 × 844). Alle sechs schmalen Paare waren pixelgleich. Beide breiten Varianten unterschieden sich jeweils nur in der Kopfzeile. Der Markenname rückte von x=160 auf x=32. Unter der Kopfzeile unterschied sich kein Pixel. |
| Besucherregression | 19/19 Hauptprüfungen, 2/2 Verlaufstests. Nach Reset funktionierte das Formular in der neuen Vorschau. Nach Leerlauf und Browser-Zurück blieb die Ersatzsitzung sichtbar. Nach Formular und Reset führte der gesamte Verlauf zur neuen Liste, zur Vorseite und zum leeren Tab. |
| Lebensdauer bei Nutzung | Bei --lifetime 20 und --idle 120 las der Client ungefähr alle 750 ms die eigene Quelldatei. Letztes 200 nach 19,907 s und erstes 401 nach 20,659 s ab Beginn des Besuchs. Die alte Vorschau ergab 404. Cmd+S speicherte den Entwurf in einer neuen Sitzung, drei Knöpfe zeigten „Lebensdauer“. **Befund:** Der Toast schreibt den Ablauf fälschlich der Nichtbenutzung zu. Das Serverlog nennt korrekt die maximale Lebensdauer. |
| Kapazität | Bei --sessions 1 sah der zweite Tab „No session“ und eine lesbare Meldung, dass alle Plätze belegt sind. Die Antwort war 503 mit kind busy. Bei der Standardkapazität ließ sich der achte Platz nutzen, die neunte Anfrage erhielt ebenfalls 503 busy. |
| Schnittstelle | Normaler Abruf der eigenen Vorschau ergab 200. Fehlender oder nachweislich unbenutzter Schlüssel und eigenes Bearer-Token anstelle des Vorschau-Schlüssels ergaben 404. Der Vorschau-Schlüssel als Token und die API ohne Token ergaben 401. Fremde Origin, unbekannter Host und Cross-Site-Metadaten an der Verwaltungs-API ergaben 403. Falsche Vorschau-Methode ergab 405, falscher Medientyp 415. |
| Zu großer Formularinhalt | Bei 65.537 Byte wurde das Limit mit 413 durchgesetzt. **Befund:** Der Antwortheader war in beiden Adressmodi `default-src 'none'; frame-ancestors 'none'`, ohne die zugesagte sandbox-Direktive. Die reguläre Vorschau antwortete anschließend auf derselben Adresse mit 200 und sandbox. Fremder Seiteninhalt wurde bei diesen Prüfungen nicht beobachtet. |
| Harmloser Fehler- und Erholungsablauf | In Sitzung A führten Typfehler, nicht unterstützter Rückgabetyp und gewöhnliche Panic zu 500 diagnostic, 501 unsupported und 500 runtime. Nach der Korrektur lieferte A wieder 200 mit 42. Sitzung B lieferte nach jedem Schritt weiter 200 mit 77. |
| Normales MCP gegen v0.1.12 | Je neun vollständige JSON-RPC-Antworten im Ordner- und Einzeldateimodus waren mit dem lokal gebauten Release-Tag 6b6a426 identisch. Der Vergleich umfasste auch Ressourcenlisten, einen erfolgreichen Lesezugriff und die Antwort auf eine fehlende Ressource. |
| Suite und Seitentest | Gefilterte Rust-Suite: 94 bestanden, 0 fehlgeschlagen, 2 regulär ignoriert, 10 ausgefiltert. Laufzeit 98,88 s. Der Dokumenttest bestand. Der als bestanden gezählte Maschinentest kehrt auf macOS vor seinen Assertions zurück. Der Node-Seitentest gegen das Debug-Programm bestand alle 35 Prüfungen. |

Der Pixelvergleich verwendete denselben Chromium auf beiden Commits, reduzierte Bewegung und ausgeblendete Schreibmarke für stabile Aufnahmen. Beide Versionen wurden tatsächlich im Browser bedient. In den UI-Läufen ging der Verkehr nur an die eigenen Loopback-Ports. Die Suite verwendete zwei Testthreads und eine lokale Portzuweisung für Tests, die Port 0 anfordern. Die Test- und Browserprogramme verwendeten eigene Rusterpret-Caches.

## Im Code oder Modell belegt

**Dritter Befund:** Beginnt ein Sitzungsaufruf nach dem Einschlafen des Wächters, setzt Session::call die neue Frist, ohne den Wächter zu wecken. Das Modell mit dem unveränderten Playground::rest des Kandidaten berechnet zuerst ein Aufwachen nach zehn Sekunden. Ein bei Sekunde eins beginnender Aufruf mit zwei Sekunden Grenze müsste bis Sekunde drei geprüft werden. Die dazugehörige Assertion schlägt fehl. Für diese Prüfung wurde keine lang laufende Analyse gestartet. Ausgaben und Modell liegen unter review/.

Der Code trennt Verwaltungs- und Vorschauzugang. Die authentifizierte eigene about-Antwort enthält im lokalen Modell den Vorschau-Schlüssel im Arbeitsordner. Die Sitzungsantwort enthält Token und Vorschau-Adresse bestimmungsgemäß. In den geprüften Serverlogs standen keine vollständigen Berechtigungswerte. Ein unvertraulicher Query-Marker blieb sichtbar. Die Einzelbewertung von App-Origin, Schlüsseln, Sitzungszustand, Desk, Line, Plug, Hull und Analysegrenzen steht in review/Codepruefung.md.

review/Testabdeckung.md nennt für jede der elf neuen Testfunktionen den tatsächlichen Nachweis und seine Grenze. Der Linux-Test mit Ersatzprozess prüft den Maschinenplan, das Socket-Protokoll und das Beenden. Der Node-Test verwendet die echte Anwendung und einen echten Server mit einem modellierten Dokument und Browserverlauf.

## Offen

Die aktive Prüfung von Traversalvarianten und die Ausführung der Besucherprogramme zum Verlassen der Sitzung sind offen. Der gezielte --nocapture-Lauf für diesen Test fand nicht statt. Die statische Prüfung und die harmlosen Fehlerproben sind gesondert dokumentiert. Die Suite wurde entsprechend gefiltert. Folgende Testnamen wurden vollständig ausgenommen:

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

Benchmark und Dauerlauf sind die beiden vom Projekt regulär ignorierten Tests. Firefox, Safari, öffentlicher Betrieb, ein echtes KVM-/Firecracker-System und die Ressourcenbegrenzung eines realen Gasts bleiben ungeprüft.
