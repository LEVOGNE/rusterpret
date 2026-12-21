# Releaseprüfung Rusterpret 0.1.29 auf macOS

Lauf f3e33428, begonnen am 21.12.2026. Offizieller Tag v0.1.29 im Repository LEVOGNE/rusterpret, Commit `04e5c9dedf5823abbe032b16d25121ed7082c6e3`. Das frisch mit `cargo install rusterpret@0.1.29 --locked` installierte Paket meldete rusterpret 0.1.29. Sein git.sha1 stimmt mit dem aufgelösten Tag überein. macOS 27.3 arm64, nightly-2026-11-14, natürliches Hostziel aarch64-apple-darwin. Der normalisierte Tag-Checkout war bei Abschluss sauber.

## Installiertes Original

PID 21612 lieferte vor und nach Änderung der Seite HTTP 200 mit 41 und 42. Der private Cache war leer, auch ein Ordner von 0.1.28 fehlte. Ohne API entstand `0.1.29-2-nightly-2026-11-14-aarch64-apple-darwin`. Beim nächsten Start mit API kam `0.1.29-2-nightly-2026-11-14-aarch64-apple-darwin-placed` hinzu. Beide enthalten library. Die JSON-Protokolle enthalten den Verzeichnisstand vor dem Start und nach den Abrufen. Einzelmessung ab Prozessstart mit monotoner Uhr: TCP-Verbindungsannahme nach 0.016880 s, erste vollständig gelesene Seite nach 7.577778 s (einschließlich der Listenerkontrolle per lsof). Der zweite Start verwendete den Cache des ersten Starts.

Beide Server meldeten bei Vec::<u64>::with_capacity(usize::MAX - x) für x=0 den arithmetischen Capacity-Overflow vor einer Allokation. HTTP 500, capacity overflow, alloc/src/raw_vec/mod.rs:29:5. Ohne API begann die Ortsangabe mit dem von rustc gemeldeten Sysroot, mit API mit <toolchain>/. Im Export ersetzt [Toolchainpfad] den persönlichen Teil der ersten Ortsangabe.

## Tests am Tag

Originalinventar 418. Dokumentations- und Installertest im unveränderten Checkout: bestanden. Die übrigen aktiven Tests liefen auf einer separaten Prüfkopie. Der Diff enthält die Festportbindung, den zusätzlichen Vortest und private Kopien der Testbibliothek. Die Prüfung der vorbereiteten Bibliothek betrifft das Artefakt der instrumentierten Kopie. Die HTTP-Proben oben betreffen das installierte Original.

Beide Bauten liefen mit cargo test --locked --no-run. Ausführung einzeln per libtest --exact --show-output anhand des Originalinventars. Keine manuellen Ausschlüsse. Der Vergleich gegen 5640826 ergab identische Tests, Produktquellen, build.rs und testctl.py. Die im Referenzlauf geprüften neun Gates waren damit unverändert. suite.py dokumentiert die gesetzten Arten. Original-Skipdateien stehen unter skips/, Zeilen und Namen je Art in arten.tsv. suite.tsv enthält jeden Originalnamen genau einmal.

| Ergebnis | Anzahl |
|---|---:|
| bestanden | 303 |
| teilweise ausgelassen | 9 |
| ganz ausgelassen | 78 |
| ignoriert | 28 |
| fehlgeschlagen | 0 |
| ungeprüft | 0 |

Festport-Vortest bis zum Serverkind auf 29818 und 29819 bestanden. 807 erfolgreiche Bindungen in der Prüfkopie, jeweils mit PID und tatsächlichem Loopback-Port gegen den Kernelbefund abgeglichen. Die Originalserver lauschten auf 29816 und 29817. Bei Abschluss lief kein aufgezeichneter Listenerprozess dieses Laufs mehr.
