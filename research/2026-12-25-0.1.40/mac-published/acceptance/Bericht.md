# Mac-Abnahme v0.1.40

Offizieller annotierter Tag e77e2b9fa64a66b1ab6841854a4e3b869d31df8d. Commit und Paket-VCS 5956e2aa23ea46acdfc722ade7629bd9caf3cd34. Sauberer Checkout. macOS 27.3, arm64.

## Ausgeführt

- tag, rusterpret 0.1.40, drei Erfolge. Median 15.807 s, p95 16.606 s (aufgerundeter Rang 3).
- main, rusterpret 0.1.41, drei Erfolge. Median 16.071 s, p95 16.828 s (aufgerundeter Rang 3).

Je Lauf eigenes Cargo-Heim mit vorab kopierter privater Registry, leerer Build- und Installationsort. Cargo offline. Der Originalinstaller ruft Cargo ohne --locked auf, die Pakete haben keine Cargo-Abhängigkeiten. Die Zeit umfasst auch Shell und Rustup. Beim README-Weg umfasst sie zusätzlich HTTPS-Abruf von main und Bytevergleich mit dem geprüften Skript vor der Übergabe an sh. Der direkte Tag-Weg liest das Skript lokal. Auf dem geteilten Rechner seriell gemessen.

Vorprüfung der Skripte ergab als einzigen Unterschied die Paketversion. Xcode-Werkzeuge und rustup lagen vor. Der unveränderte rustup-Aufruf benötigt Schreibzugriff auf seinen temporären Verwaltungsordner. Die Messläufe verwendeten eine private Kopie der Verwaltungsdaten mit Verweisen auf die installierten gemeinsamen Toolchains. Sandbox-Schreibschutz für Original-Rustup und gemeinsames Cargo-Heim. Beide Inventare der gemeinsamen Installation sind bytegleich.

- Skript tag/install.sh, SHA-256 a2ab9c5a8eeb94abc354cd5e97511948762dbb104171a579533f976613c1b0e7
- Skript main.sh, SHA-256 78eecb746a6568f2129b85844d423495a343efe67ef2115b8bd28f5d9a7c90b9

Update über cargo install --locked --offline in denselben privaten Installationsordner. Beide Versionen beantworteten die Seite mit HTTP 200 bei identischem Cachepfad. Danach separater v0.1.40-Kaltstart mit leerem Cache. GET unmittelbar nach Ausgabe der Adresse. Auflösung der Adressbeobachtung ungefähr 2 ms.
Adresse nach 8735.208 ms, erste vollständige Antwort nach 8888.788 ms. Beide Bodies vor und nach Änderung bytegleich mit cargo run. Server-PID 62227. lsof und Portprobe siehe Rohdaten.

documents_and_installer_stay_in_step am unveränderten Tag vollständig bestanden. Ausführung mit cargo test --offline --locked --test acceptance documents_and_installer_stay_in_step -- --exact --nocapture. Der Test liest Dateien und öffnet keinen Listener.

## Übernommen

Vergleichsarchiv mac-0.1.40.zip, Team-ID 01a2b243-d8ca-7492-b7c8-33741a043c33. Cargo-Installation je vier Läufe, Median/p95 für 0.1.39 11,326/11,849 s und für 0.1.40 15,477/15,590 s. HTTP fib(27) je 120 Messungen, Median/p95 21,637/22,945 ms und 20,668/21,909 ms. Bereits durch das erste Archiv belegt.

## Übersprungen

Volle Suite und eigenständige Abnahme von 0.1.41 liegen außerhalb dieses Ergänzungsauftrags.
