# Mac-Abnahme Rusterpret 0.1.34

Das veröffentlichte Paket und das offizielle Tag zeigen auf 3bf24a85de767fdf0a6bc7c9cba1b7f36b680440. Das annotierte Tag-Objekt ist 6f404f3b6828eb171a976214682301321028534a. Der Prüflauf verwendete macOS 27.3, aarch64-apple-darwin und nightly-2026-11-14. Die Installation mit cargo install rusterpret@0.1.34 --locked verwendete ein neues privates CARGO_HOME, ein eigenes Buildverzeichnis und ein separates Installationsziel. Das installierte Binary meldete rusterpret 0.1.34.

## Produkt

Der installierte Server mit --api beantwortete GET / vor und nach der Änderung mit HTTP 200. PID 11274 lieferte zuerst 34, danach 35. Für W9 lieferten zwei frische Prozesse auf dieselbe gewöhnliche Typverletzung HTTP 500. Das Hinzufügen einer eigenen option.rs im Projekt ließ alle 861 Diagnosebytes unverändert. Die beiden Originalantworten enthalten „method defined here“, option.rs:1013:18 und „pub const fn unwrap(self) -> T“. Für W11 wurde der Pfad mit dem Byte FF ausschließlich als Argument übergeben. Beide Modi endeten mit Exit 2, „is not valid UTF-8“, leerer Standardausgabe und null Bindungen der jeweiligen PID.

## Suite

cargo test --locked -- --show-output am sauberen offiziellen Tag, Exit 0. Von 443 eindeutigen Fällen: {'bestanden': 304, 'ignoriert': 29, 'ganz ausgelassen': 100, 'teilweise ausgelassen': 10}. Der Dokumentations- und Installertest am Originaltag ist bestanden. Die 0 Unit-Tests, der Festport-Vortest und die manuellen Produktproben sind in den 443 Fällen nicht mitgezählt. Fehler: keine.

Die private Kopie ergänzte ausschließlich den Festport-Vortest. Vor den Originaltests belegten Testprozess und tatsächliches Serverkind mit derselben Starterkette 25638 und 25639. Der native Cargo-Vortest lieferte „reference darwin“ und Exit 17. Der Starter setzte keinen Offline-Schalter. Ein Darwin-Bind-Interposer prüfte die Loopback-Adresse und kontrollierte feste und dynamische Ports. Die Originalfälle liefen jeweils in einem separaten Testprozess. Im Protokoll stehen 824 erfolgreiche Bindungen und 2 abgewiesene Versuche. Der Abschlusstest belegte und schloss alle 20 Ports gleichzeitig über IPv4 und IPv6.

Die Auswahl kam aus der Originalliste, den Ignore-Markierungen des Tags und den dokumentierten Arten in methode/env.sh. Die Quellen der Suite und des Produkts stimmen mit dem vorgeprüften Kandidaten f5126605 überein. Die Pfadrateproben und set_var haben vor dem geschützten Zweig ein isolation-probe-Gate. Weitere Auslesezweige sind auf Darwin ignoriert oder kehren über das Gate zurück. Die Original-Skipdateien stehen unter skips/, die Anzahlen der tatsächlich gemeldeten Gründe je Art in auslassungen.tsv. Ganz und teilweise ausgelassene sowie ignorierte Zweige bleiben außerhalb der Abnahme. Lokale Benutzer- und Prüfpfade sind in den übrigen Rohprotokollen gekürzt.
