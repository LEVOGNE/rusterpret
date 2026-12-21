# Rusterpret v0.1.28 auf macOS 27.3 arm64

Der offizielle annotierte Tag und die Git-Metadaten des frisch mit Cargo installierten Pakets rusterpret 0.1.28 zeigen auf `bbc9418f01ca628ad45ef0014eb97a3c027ceb5a`. Geprüft mit nightly-2026-11-14, natürlichem Hostziel und privaten Verzeichnissen. Der Originalcheckout ist sauber.

## Ergebnisse

411 Originaltests im Integrationstarget, keine Binär-Unittests. Ergebnis je Test in Inventar.tsv. Summen: {'bestanden': 315, 'Teilauslassung': 2, 'ausgelassen': 0, 'ignoriert': 28, 'ausgeschlossen': 66, 'fehlgeschlagen': 0}. Für diesen Lauf gab es Ausnahmen. Der gemischte Modultest mit FIFO und Geräteverweisen wurde einschließlich seines Socketzweigs ausgelassen. Die Begründungen stehen im Inventar, die vom Testprozess geschriebenen Skip-Dateien bei den Rohprotokollen.

Der Dokumenten- und Installertest lief direkt am Originaltag. Das Paket besitzt kein Bibliotheksziel für Cargo-Rustdoc-Tests. Der Regressionstest für Neuübersetzung lief einmal und zählt einmal. Zusätzlich lieferte das installierte Original nach Änderungen an Seite und lokaler Bibliothek in beiden Betriebsarten jeweils HTTP 200 mit den Werten 41, 42 und 43. Jede Antwort stimmt mit einem frischen Cargo-Aufruf überein. Je Betriebsart blieb die Server-PID über alle drei Antworten gleich.

## Prüfbedingungen

Original und private Prüfkopie wurden mit cargo test --locked --no-run gebaut. Ihre Inventare stimmen bis auf den zusätzlichen Festport-Preflight überein. Die ausgewählten Tests liefen seriell einzeln mit --exact und --show-output. Der Testprozess erhielt keine Zielvorgabe und kein RUSTERPRET_TEST_SKIP. Referenzarchiv 01a2985e-0185-73fe-a632-5ab59ce63c02 diente dem Portverfahren. Die Quellensichtung und die Auswahldatei gehören zum aktuellen Tag.

Nach dem Festport-Preflight an 28078 und 28079 wurden die Bindungen durch die private Listener-Instrumentierung und die Systembindung protokolliert. Beide Logs stimmen für alle 841 erfolgreichen Bindungen einschließlich Preflight überein. Die IP-Adresse war jeweils 127.0.0.1, die verwendeten Ports waren [28060, 28061, 28062, 28078, 28079]. Das installierte Original lief separat mit expliziten Ports 28076 und 28077. Endkontrolle.txt enthält den Abschlussbefund.
