# Die 66 Ausschlüsse der Mac-Release-Abnahme v0.1.28

55 der 66 Testkörper haben am Tag `bbc9418` bereits eine Anbindung an `RUSTERPRET_TEST_SKIP`. 48 verwenden `Ground::runs` direkt, davon 21 zusätzlich `Ground::stands`. Sieben verwenden ausschließlich `Ground::stands`. Diese Fähigkeitsprüfung ruft zuerst `Ground::runs` für die zugehörigen Arten auf. Bei elf Testkörpern gibt es keinen direkten Aufruf einer dieser beiden Funktionen. Das sagt nichts über mögliche Voraussetzungen in aufgerufenen Helfern aus.

In der Release-Abnahme blieb `RUSTERPRET_TEST_SKIP` ungesetzt. Die 66 Testkörper wurden vor dem Start ausgewählt und konnten deshalb keine eigene Schalter- oder Fähigkeitsmeldung schreiben. Die zwei Original-Skipdateien des Laufs betreffen Teilprüfungen mit Linux-`/proc` und gehören zu den aufgerufenen Tests. Der TSV-Abgleich verwendet die Liste vom Vormittag (53 gleiche Testnamen) als Referenz für die bisherigen Vorschläge und übernimmt die aktuellen Ausschlussgründe unverändert aus dem Release-Inventar.

| Ausschlussgrund im Release-Lauf | Testkörper |
|---|---:|
| Gemischte Prüfung mit Zugriff oder Umleitung über eine Schutzgrenze | 47 |
| FIFO als Sperre oder nicht reguläre Eingabe mit möglichem Hänger | 15 |
| Kombinierter Geräte- und FIFO-Modultest | 1 |
| Ressourcenerschöpfung oder Zufallsanfragen | 2 |
| Netzwerkoperation im Gast ohne belegte Portzuweisung | 1 |

Eine Plattformbedingung ist nur sinnvoll, wo eine Plattformvoraussetzung belegt ist. Die frühere FIFO-Fähigkeitsprobe auf demselben Mac gelang mit echtem `mkfifo`. Eine generelle macOS-Ausnahme für FIFO lässt sich daraus nicht ableiten. Reguläre HTTP-, MCP-, Cargo- und Diagnosezweige sollen separat ausführbar sein. Bei Dateisystem- und Prozessfällen kann der Test die vorhandenen Fähigkeiten direkt prüfen. Für den Gast-Netzwerkfall fehlt der Nachweis, dass der Zielport der Runner-Zuweisung folgt. Für Gerätefälle und diesen Netzwerkzweig nennt die TSV optionale neue Arten, falls eine Trennung über die vorhandenen Testprofile nicht genügt.

Die TSV enthält je Test den Archivgrund, die unmittelbar im Testkörper sichtbare Anbindung, deren Arten und einen Änderungsvorschlag. Grundlage sind `logs/Inventar.tsv` im Release-Archiv `01a2998c-7dfc-7399-a5b2-6ad8fa84aeef`, die morgendliche TSV `01a29650-000d-74e4-9bf7-4ded07333cea` und der Quellstand `bbc9418` (`tests/acceptance.rs`, `testctl.py`, `CONTRIBUTING.md`). Für diese Auskunft wurden keine Tests gestartet und keine Änderungen am Produkt vorgenommen.
