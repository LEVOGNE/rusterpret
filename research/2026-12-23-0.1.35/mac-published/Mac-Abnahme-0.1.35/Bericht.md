# Mac-Abnahme Rusterpret 0.1.35

Das veröffentlichte Paket und das offizielle Tag v0.1.35 verweisen auf d3b43ca4ec0cae7fa31f17a4048aa55a358ae68e. Tagobjekt a1e45b4e67d9eceb58a2c9a6a57a9b8beeb31521. Der Produktquelltext unter src stimmt vollständig mit 8b63bc5f332605604036511a906f3cd44369ed16 überein. Das Release ergänzt gegenüber diesem Stand 54 Zeilen Akzeptanztests. Die Installation mit cargo install rusterpret@0.1.35 --locked nutzte ein neu angelegtes privates CARGO_HOME und getrennte Build- und Installationsverzeichnisse. Paket-VCS-Datei und Versionsausgabe sind beigefügt. Plattform macOS 27.3, aarch64-apple-darwin, nightly-2026-11-14.

## Produkt

Das installierte Original lieferte für GET / nach einer Änderung derselben Datei HTTP 200 mit den Bodies 35 und 36. Mit serve --api <Ordner> --port 26417 lieferten beide Antworten PID 38420. Derselbe Start mit wörtlichem Port 0 lief auf PID 39183 und Loopback-Port 26400. Vorher wurde die aktive Bind-Umleitung am selben installierten Programm mit dem Festport geprüft. Die PIDs und tatsächlichen Ports stehen in binds.log.

Im neuen privaten Cache lagen eine nachgebildete Bibliothek der Version 0.1.34, eine der aktuellen Version und eine Kontrolldatei. Vor jedem CLI-Aufruf wurden reale Lage, Gerät und Inode des Caches und beider Bibliotheken geprüft. cache, prune --dry-run und prune --all --dry-run ließen Namen, Dateilängen, Inhaltsprüfsummen und sämtliche mtimes unverändert. Ohne --all schützt die CLI Versionen vor 0.1.35. Der echte Aufruf mit --all entfernte ausschließlich die alte Fixture. Die vollständigen Bestandsvergleiche stehen in cache-inventare.json.

## Suite

cargo test --locked -- --show-output im unveränderten Checkout, Exit 0. Sauberer Git-Status vorher und nachher. Von 451 eindeutigen Fällen bestanden 310 vollständig und 11 teilweise. 100 wurden vollständig über Gates ausgelassen, 30 von libtest ignoriert. Fehlgeschlagen waren 0. Dokumenten- und Installertest am unveränderten Tag: bestanden. Der Dateisperrentest bestand vollständig in 1,16 Sekunden, ohne Gate. Beide Antwortzeitgrenzen hielten. Die 1-Minuten-Systemlast lag vor und nach dem Test bei 5,94.

Die private Vortestkopie ergänzte ausschließlich einen Festportfall. PID 31721 band 26418 und das Serverkind 31722 band 26419. Ein nativer Cargo-Vortest gab reference darwin und Exit 17 zurück. Der Starter führte alle aktiven Fälle aus der libtest-Liste seriell in Einzelprozessen aus. Ignorierte und über Gates ausgelassene Fälle sind separat erfasst. Der Vortest und das Unit-Testprogramm mit null Fällen zählen nicht zum Inventar. Die aktivierten Skip-Schalter stehen in methode/env.sh. Pfadratezweige sind durch isolation-probe gedeckt. Der externe Leseversuch ist auf Darwin ignoriert. Die verschachtelten Beweisaufrufe haben ein isolation-probe/duration-Gate. Bei den geprüften Rate- und Auslesezweigen fand sich keine offene Gate-Lücke. Die Auslassungsgründe je Art stehen in auslassungen.tsv, unveränderte Originalmeldungen unter skips/. Alle ausgelassenen und ignorierten Zweige bleiben offen.

834 erfolgreiche Bindungen in 26400–26419, 2 abgewiesene Bindungen. Beim Abschluss ließen sich alle 20 Ports gleichzeitig an IPv4- und IPv6-Loopback binden und abhören. Die Prüfungen erzeugten keinen Commit.
