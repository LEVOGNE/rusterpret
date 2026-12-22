# Darwin-Abnahme von Rusterpret 0.1.30

Geprüfter Commit ist 45bba70e0426494775b317576541774bf78c227e. Beim Abruf stand origin/dev-0.1.30 bereits auf dem direkten Nachfolger a465eece21edb522b724894ea8fb2d34d009fb5f. Rusterpret bestätigte ausdrücklich die Abnahme des Vorgängers. Der Nachfolger ändert ausschließlich BENCHMARKS.md und CHANGELOG.md.

Als Referenz wurde rusterpret@0.1.29 mit cargo install --locked aus crates.io in ein leeres privates Cargo-Home installiert. Paket-VCS und aufgelöster offizieller Tag stimmen auf 04e5c9dedf5823abbe032b16d25121ed7082c6e3 überein. Das installierte Programm meldet 0.1.29. Beide Stände verwenden nightly-2026-11-14 und das natürliche Hostziel aarch64-apple-darwin. Die Quell- und Instrumentierungsdifferenzen sind als Dateistatistik und Git-Blob-IDs bzw. als auf die Instrumentierung beschränkter Patch dokumentiert. Sensible Testinhalte bleiben im privaten Checkout.

## Panikorte

Sechs native Cargo-Läufe (Exit 101) entsprechen zwölf Serverantworten (Status 500). Der String heißt in allen drei Modi „fixture“. u8 und der eigene Typ erscheinen als „Box<dyn Any>“. Der String steht auf Zeile 4, u8 auf Zeile 5 und der eigene Typ auf Zeile 6. Die Spalte ist jeweils 14. Bei der lokalen Bibliothek zeigen alle Modi locallib/src/lib.rs. Bei der bereitgestellten Crate zeigen Cargo und der Server ohne API den absoluten privaten Cargo-Home-Pfad vor /vendor/samplevendor-0.1.0/src/lib.rs. Die API schreibt dafür wörtlich <cargo-home>. Der einzige für diesen Vergleich erforderliche lexikalische Schritt ist, den bekannten absoluten Cargo-Home-Präfix durch diesen Platzhalter zu ersetzen. Die lokale Darstellung benötigt keine Normalisierung.

Die HTTP-Meldung beginnt mit „rusterpret: runtime error in `run`: panicked at“. Der native Panic-Hook nennt davor den Hauptthread und dessen Laufkennung. error.location enthält denselben Dateinamen und dieselben Koordinaten wie der API-Body. probes.jsonl erhält die Meldungen und strukturierten Daten, persönliche Pfade sind mit <privates-cargo-home> bzw. <projekt> gekennzeichnet.

## Mach-O-Abschnitt

Eine mit #[used] markierte statische i32 mit Wert 200 trägt den jeweiligen Abschnittsnamen. Cargo lehnt „.ctors“ mit Exit 101 ab. Der Compiler meldet „invalid Mach-O section specifier“ an index.rs:2:25. Beide Servermodi antworten 500 mit derselben Diagnose. Das 200-Ziel für den wörtlichen Namen bleibt unerfüllt. Mit „__DATA,.ctors“ gibt Cargo 200 aus und endet mit Exit 0. Beide Servermodi antworten mit HTTP 200 und Body „200“.

## Suite und Einzeltests

Die Originalartefakte und die private Prüfkopie wurden mit cargo test --locked --no-run gebaut. --list und --ignored --list stammen vom Original. Jeder Test läuft einzeln mit --exact und --show-output. Der Dokumententest läuft vom Original. Die Einzelwiederholungen verwenden --nocapture und zählen außerhalb der Suite. Die Prüfkopie übernimmt die Portbegrenzung und die private APFS-Kopie der vorbereiteten Rust-Bibliothek aus der Abnahme 0.1.29.

Neun deaktivierte Arten sind fifo, isolation-probe, guest-network, compiler-redirect, limit-memory, duration, device-files, fs-links und case-folding. Ground::stands prüft Ground::runs vor der Prüfung einer Plattformfähigkeit. Die zwei neuen Tests kehren bei fs-links bzw. fifo bereits vor dem Anlegen des Links bzw. der Pipe zurück. Der Darwin-Loader-Test führt in der Prüfkopie nur die gewöhnliche Datenabschnitts-Assertion aus. Der Bibliotheksdiagnosetest ist auf die drei gewöhnlichen Panic-Fälle begrenzt. Beide Einschränkungen wurden vor Start in der Prüfkopie festgelegt und als Teilauslassungen protokolliert. Die vier Einzeltestnamen und ihre Original-Skipzeilen stehen unter out/single-*.tsv.

## Speicherexperiment

A bezeichnet die frisch installierte 0.1.29, B den Release-Build des Kandidaten. Grundlage ist die Darwin-Fassung von memory27.py. 24 Seiten mit abwechselnd kleinen und großen Funktionen, zuerst vollständig vorgewärmt, dann 1000 Quelländerungen mit API-Schreib- und Ausführungsanfragen pro Lauf. Je Paar und Version beginnen Projekt, Servercache, Cargo-Home, Build- und Tempverzeichnis neu. Der Betriebssystem-Dateicache wird nicht geleert. Die gemessene Zeit beginnt nach Ende der Schreibanfrage und endet mit der Ausführungsantwort. Alle Änderungen werden auf Status 200, „fresh“ und berechneten Body geprüft. Je 250 Antworten sind Rohzeiten in Millisekunden abgelegt. Das p95 ist der aufsteigend sortierte Rang 237 für 250 Beobachtungen gemäß Messskript. Die zusammenfassende Auswertung verwendet explizit den nächsten Rang nach oben.

Darwin ps liefert RSS in KiB. Server und beobachtete Kindprozesse werden über PID und PPID nach Bereitschaft, nach dem Vorwärmen und nach je 250 Änderungen einzeln erfasst. Der Zeitstempel bezeichnet die Stichprobe und ist Unix-Zeit in Sekunden. Ein zwischen den Stichproben beendeter Prozess kann fehlen. RSS enthält gemeinsam genutzte Seiten. Es wird keine Aussage über privaten oder anonymen Speicher aus diesen Werten abgeleitet. Hardware ist Apple M5 Max, 18 logische CPUs, 64 GiB RAM. macOS 27.3 (26C62), SDK 27.3. Stromquelle, CPU-Leerlauf und Last stehen je Paar in den Hostdateien. Zusätzliche Prozesslast wird je Stichprobe protokolliert.

## Nachprüfung der Dokumente

Der Erstlauf auf 45bba70e scheitert an den Überschriften des deutschen Changelogs ([1, 33, 374] gegenüber [1, 34, 384]). Auf ausdrückliche Freigabe wurde nur der Dokumententest auf 278b53ff43ef5217cbefcbb1363d77b1a685f698 wiederholt. Der Diff für src, tests, testctl.py, Cargo.toml, Cargo.lock, build.rs und server.json ist leer. Die Überschriftenprüfung gelingt. Der Originaltest endet mit Exit 101 wegen der offenen Release-Platzhalter @DATE@ und @VERIFICATION@ im englischen Changelog. Beide Platzhalter sind auch in den fünf Übersetzungen vorhanden. Der Wiederholungslauf zählt außerhalb des Originalinventars.

## Ergebnis

420 Originalnamen. 301 bestanden, 10 teilweise ausgelassen, 80 ganz ausgelassen, 28 ignoriert, 1 fehlgeschlagen, 0 vor Start ungeprüft.

documents_and_installer_stay_in_step ist fehlgeschlagen.

816 protokollierte erfolgreiche Bindungen, Portminimum 21900, Maximum 21919. Festportbelege für Testprozess und Serverkind stehen in preflight-final, binds.log und listener.log.

run1 A, n=1000, Median 6.79 ms, p95 7.16 ms. RSS (PID=Wert) warm 80128=33.70 MiB, 80282=128.36 MiB, am Ende 80128=34.62 MiB, 80282=129.95 MiB.

run1 B, n=1000, Median 6.83 ms, p95 7.16 ms. RSS (PID=Wert) warm 80310=33.81 MiB, 80457=126.77 MiB, am Ende 80310=34.69 MiB, 80457=128.34 MiB.

run2 B, n=1000, Median 6.83 ms, p95 7.20 ms. RSS (PID=Wert) warm 80494=33.81 MiB, 80635=128.77 MiB, am Ende 80494=34.64 MiB, 80635=130.34 MiB.

run2 A, n=1000, Median 5.91 ms, p95 7.16 ms. RSS (PID=Wert) warm 80654=33.75 MiB, 80795=128.16 MiB, am Ende 80654=34.67 MiB, 80795=129.78 MiB.

run3 A, n=1000, Median 6.87 ms, p95 7.21 ms. RSS (PID=Wert) warm 80838=33.73 MiB, 80981=128.72 MiB, am Ende 80838=34.59 MiB, 80981=130.38 MiB.

run3 B, n=1000, Median 6.90 ms, p95 7.26 ms. RSS (PID=Wert) warm 81000=33.72 MiB, 81144=127.73 MiB, am Ende 81000=34.64 MiB, 81144=129.30 MiB.

Die sechs Messläufe validierten 6000 Änderungen und 144 Vorwärmantworten. Die Endwerte der Server-RSS lagen auf der Referenz bei 34,59–34,67 MiB und auf dem Kandidaten bei 34,64–34,69 MiB. Bei den Analyseprozessen lagen sie bei 129,78–130,38 bzw. 128,34–130,34 MiB. Die drei Paare zeigen keinen gleichgerichteten Anstieg der RSS in beiden Prozessrollen.

Alle 420 Originalnamen wurden auf dem Kandidaten neu inventarisiert. Übernommene Testergebnisse: 0. Die 28 ignorierten Namen wurden nur gelistet. Die Test- und Serverprozesse des Laufs sind beendet. Der Referenzcheckout ist sauber. Auf dem nicht zwischen Groß- und Kleinschreibung unterscheidenden Darwin-Volume meldet Git beim Kandidaten und bei der Prüfkopie jeweils 19 abweichende versionierte Fixtures unter target-lab. Ein dritter, frisch ausgecheckter und nie getesteter Kontrollcheckout zeigt dieselben 19 Abweichungen. Der Git-Diff für target-lab hat bei allen drei Kopien dieselbe SHA-256 (45cb73cd695fc4aff2e292949a7d3b3d417e36eae0addbfc5a05d9479a244504). Der Kandidat stimmt für src, tests, testctl.py, Cargo.toml, Cargo.lock, build.rs und docs bytegenau mit HEAD überein. Damit ist der Kandidatencheckout für diese Eingaben verifiziert. Die Anforderung eines insgesamt sauberen Vollcheckouts ist auf diesem Volume nicht erfüllt. Der instrumentierte Quellvergleich beschränkt sich auf src/main.rs und tests/acceptance.rs. Portinstrumentierung und defensive Ausschnittbildung sind getrennt dokumentiert. Die Libtest-Rohprotokolle im Export enthalten Namen und Ergebniszeilen. Vollständige Skipzeilen sind separat enthalten.
