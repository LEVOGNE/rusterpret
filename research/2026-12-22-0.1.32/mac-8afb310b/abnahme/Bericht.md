# Darwin-Abnahme für Rusterpret 0.1.32

Geprüft wurde Commit 8afb310b4e508dd662a680f0858eafdf1604fe02 auf aarch64-apple-darwin mit nightly-2026-11-14. Beim privaten Klonen stand origin/dev-0.1.32 bereits auf bce37afb99e5ef9fbc66b0b0bb3747d70b961395. Der geprüfte Commit ist ein Vorfahr dieser Spitze. Gegen 38e089f7c64a7e3c60c04dcd756bd1e75f7a4c6b änderten sich src/main.rs (+142/−19) und tests/acceptance.rs (+324/−3). testctl.py ist identisch. Keine Commits durch diesen Lauf.

## Zwei Server am selben frischen Cache

Zwei gleichzeitig gestartete reguläre Server mit verschiedenen PIDs lieferten jeweils HTTP 200 und exakt 42. Ihre Betreiberprotokolle enthalten zusammen eine Vorbereitungsmeldung und eine Wartemeldung. Im getrennten Lauf mit und ohne --api lieferten ebenfalls beide Seiten HTTP 200 und 42. Der Cache enthielt den regulären und den zugehörigen -placed-Ordner. Es gab zwei Vorbereitungen und keine Wartemeldung.

## Gehaltene exklusive Dateisperre

Ein eigener Python-Prozess hielt flock(LOCK_EX) auf der regulären oder der -placed-Lockdatei. Nach höchstens 45 Sekunden endet der Halter auch ohne Freigabesignal. Die maßgeblichen Messungen mit --cargo-limit 3 stehen in staged.log. Die TCP-Zeit ist die erste erfolgreiche Verbindung relativ zum Prozessstart, die Startmeldung wurde alle 10 ms geprüft.

| Messpunkt | Regulär | Mit --api |
| --- | ---: | ---: |
| TCP erreichbar | 0,028 s | 0,025 s |
| Startmeldung | 3,074 s | 3,061 s |
| GET nach Startmeldung bis HTTP 503 | 3,010 s | 3,056 s |

Eine Anfrage unmittelbar nach dem TCP-Verbindungsnachweis kam im separaten Lauf nach rund 6,1 Sekunden mit 503 zurück. Sie wartete sowohl auf den Start als auch auf den eigenen Vorbereitungsversuch. Regulär nennt die Antwort die von einem anderen Prozess länger als drei Sekunden gehaltene Sperre. Mit --api nennt die Seite die fehlgeschlagene Bibliotheksvorbereitung und den erneuten Versuch bei der nächsten Anfrage. Der authentifizierte API-Aufruf run lieferte HTTP 200 für den API-Umschlag, darin Seitenstatus 503 und Fehlerklasse compiler. Der konkrete Sperrgrund und die Dreisekundengrenze stehen im Betreiberlog. Der originale Antworttext wurde vor dem Bereinigen auf den privaten Lauf- und Benutzerpfad geprüft.

Nach der Freigabe begann jeder ursprüngliche Server bei vier Anfragen selbst eine neue Vorbereitung. Die kalte Cargo-Ausführung überschritt jedes Mal die drei Sekunden. Anschließend bereitete ein zweiter eigener Server mit 120 Sekunden Limit denselben Cache vor. Danach lieferten beide ursprünglichen Prozesse jeweils in 0,082 Sekunden HTTP 200 und 42. Eine vollständige kalte Eigenvorbereitung innerhalb der drei Sekunden gelang in diesen Läufen nicht.

## Prüfumgebung und Testumfang

Die eigenen HTTP-Proben liefen am unveränderten Binary mit festen Ports. Für libtest wurde eine zweite private Arbeitskopie gebaut. Sie begrenzt die drei Rust-Bindestellen auf Loopback und verwendet private APFS-Kopien der geliehenen Testbibliotheken. Eine zusätzliche Bindekontrolle protokolliert die tatsächlich gebundenen Ports. Der Festport-Vortest belegt PID 40320 auf 22298 und Serverkind 40321 auf 22299. Ein natives Cargo-Referenzprogramm gab das übergebene Argument als „reference darwin“ und Exit 17 zurück. Es gab keinen Cargo-Target-Runner. Das Testprogramm für den Dokumentenabgleich lief am unveränderten Checkout.

Das Inventar stammt von libtest --list und --ignored --list der Originalbinaries. Jeder aktive Name erhielt einen eigenen Prozess mit --exact und --show-output. Die gezielten Standardtests liefen zusätzlich mit --nocapture. duration war für diese beiden Tests aktiv. Der Fall mit FIFO kehrte über das originale fifo-Gate zurück. In der übrigen Suite war duration ausgeschaltet. Der ignorierte Kaltstart mit zwei Servern und zeitlich freigegebener Sperre wurde separat mit --ignored ausgeführt. Er bestand in 21,01 Sekunden.

Die beiden gemischten Regressionen besitzen innere isolation-probe-Gates. Bei a_payload_thrown_where_the_caller_is_tracked… überspringt das Gate die Fälle 7 und 8. Bei an_error_in_a_local_library_and_in_a_crate… steht das Gate hinter den drei regulären nativen Vergleichen. while_the_interface_is_on_a_path_in_a_message_is_named_with_a_placeholder hat am Funktionsanfang ein wirksames Original-Gate. Bei diesen drei geprüften Stellen sind null zusätzliche Sperren in der Prüfkopie nötig. Das Archiv enthält die tatsächlich gemeldeten Auslassungen.


431 Originaltests. 299 bestanden, 29 ignoriert, 93 ganz ausgelassen, 10 teilweise ausgelassen.
Fehlgeschlagene Fälle: keine. Der separat bestandene ignorierte Kaltstart steht im Inventar weiterhin als ignoriert. Die beiden gezielten Standardtests sind jeweils einmal gezählt.

Die tatsächlichen Skiparten und Testnamen stehen in skiparten.tsv und skipnamen.tsv. Originalmeldungen liegen in skips/ und gezielt-skips/. Alle 805 protokollierten Bindungen der Rust-Prüfkopie lagen im zugewiesenen Bereich. Der Abschluss fand keine Listener und keine laufenden Testprogramme.
