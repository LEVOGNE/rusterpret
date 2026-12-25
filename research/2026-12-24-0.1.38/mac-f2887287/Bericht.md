# Mac-Abnahme für dev-0.1.38

Prüfstand f28872870f8e06b362d477f456417b1b977cd9d6, Vergleich 974e88c666b01e38dab44758e16643727d95bbaa. Privater detached Checkout auf Apple Silicon, macOS 27.3.0, natives Ziel aarch64-apple-darwin. Die Repo-Toolchain nightly-2026-11-14 enthält rustc 1.102.0-nightly (5f4effd57) und Cargo 1.102.0-nightly (ede6cefea). Git-Status vor und nach dem Lauf im Archiv. Eigener Buildordner und RUSTERPRET_CACHE. Die Integrationstests legen zusätzlich ihren eigenen Testcache im privaten Buildordner an.

## Änderungen gegenüber 974e88c6

- src/main.rs merkt sich beim Workerstart die Eltern-PID und prüft sie nach der Seed-Sperre sowie vor dem Speichern.
- install.sh übergibt rustup beim Installieren der gepinnten Toolchain zusätzlich `--no-self-update`.
- measure.py startet Messprozesse in eigenen Sitzungen und wartet nach dem Serverende bis zu 30 Sekunden auf die Prozessgruppe. Die Abnahme enthält den Quellvergleich für measure.py.
- tests/acceptance.rs ergänzt die Originalfälle zum verwaisten Worker, zu Installerargumenten und zum Funktionszeiger. Der bestehende Profilvergleich erhält vier Flagvarianten. Weitere Änderungen betreffen den Snapshot-Test, den Profilwechsel und den ignorierten Zufallsvergleich. Der vollständige Diff dieser vier Dateien liegt bei.

## Installer

Vorab geprüft wurden Xcode-Werkzeuge, der vorhandene rustup-Aufruf, der datierte Kanal und die installierten Komponenten. Die Kandidatendatei wurde direkt per `sh install.sh --root <privates Ziel>` gestartet. CARGO_HOME war frisch, der vorhandene Rustup blieb gemeinsam. Der vorhandene rustup überspringt den Bootstrap. Das Skript setzt PATH nur im eigenen Shellprozess. Cargo schreibt Registerdaten ins private CARGO_HOME und das Programm unter den privaten Installationsroot. Der Kanalabgleich meldete die Toolchain unverändert. rustc-dev, llvm-tools und rust-src waren aktuell. Rustup 1.29.3, vollständige Toolchain- und Komponentenliste vor und nach dem Lauf stimmen überein. Exit 0 nach 12,972 Sekunden. Das installierte Programm meldete `rusterpret 0.1.37`. Der frühere Lauf mit frischem Cargo-Home war bei der Rustup-Selbstaktualisierung abgebrochen.

## Testverfahren

`cargo test --locked -- --show-output` mit den dokumentierten Kategorien aus Gates.txt, ohne Namensfilter im Inventar. Der archivierte Mac-Starter wurde auf den zugeteilten Portbereich angepasst. Er führt jeden bei libtest gelisteten aktiven Integrationsfall seriell in einem eigenen Prozess aus. Festportprobe mitsamt Serverkind auf 27438 und 27439. Eine native Cargo-Probe im separaten Projekt gab das übergebene Argument aus und reichte Exit 17 durch. Das Hauptprogramm listete null Unit-Tests. Bei der Snapshot-Konfiguration entfällt unter Apple der Teilfall list ohne Skipzeile, er zählt als teilweise bestanden.

Die geänderten aktiven Testkörper prüfen Prozessende, Installerargumente, Snapshot-Lebensdauer und Profilsemantik. Der geänderte Zufallsvergleich ist bei libtest ignoriert. Für das Include-Rennen T1 greift fs-race am Anfang des Testkörpers, für den Include-Linktausch fs-links. Die tatsächlich ausgelassenen Zweige und deren Gründe stehen in Skipzeilen.tsv.

## Gezielte Originaltests

Der Orphan-Test bestand. Im privaten Testbaum 48899 gehörte der Server 48902 zum Test und der Analyseworker 48903 zum Server. Der Test beendete seinen Server am Seed-Haltepunkt und gab den Worker frei. Seine interne Prozessprüfung liest /proc und allein wäre sie unter Darwin kein Nachweis. Der zusätzliche Darwin-Beobachter erfasste am zuvor identifizierten Worker das Prozessende mit kqueue/NOTE_EXIT. Der zugehörige Cache war zu diesem Zeitpunkt noch vorhanden und enthielt wie vor der Freigabe null seed-Dateien. Die PIDs, der Binärpfad, der Cachepfad und beide Beobachtungen stehen in orphan.

Für die vier neuen Mischprofile stimmten 28 von 28 Antworten mit nativem Cargo überein. Die Aufrufe n=0 bis n=6 ergaben bei `on, off` der Reihe nach 44, 44, 44, 44, 44, 3, 44. Bei `off, on`, `=y` und `=true` ergaben sich jeweils 44, 44, 44, panic, panic, 3, panic. Eine native Panic entspricht HTTP 500. Der Originaltest bestand. Die separate Kombination mit abweichender Optimierungsstufe ergab das erwartete HTTP 501.

Der Funktionszeigertest bestand dreimal. Bei a-off und b-off kam in allen drei Läufen HTTP 501 mit der im Originaltest geforderten Begründung zu einer gemeinsam genutzten generischen Instanz mit unterschiedlichen Überlaufprüfungen. Bei dieser Antwort überspringt der Originaltest den nativen Cargo-Aufruf. Im Inventar steht ein Fall, die beiden Wiederholungen haben eigene Protokolle.

Der native Installer-Originaltest bestand. Seine Rustup-Attrappe prüft zwei Aufrufe, zuerst die Installation mit --no-self-update, danach das cargo install der Paketversion. Der Lauf mit echtem Rustup ist unter Installer getrennt belegt.

## Ergebnis

507 eindeutige Integrationsfälle, davon 343 vollständig und 14 teilweise bestanden, 114 durch Gates ausgelassen, 35 von libtest ignoriert und einer fehlgeschlagen. Suite-Exit 1. Das Inventar enthält alle 507 gelisteten Namen genau einmal. Skipzeilen.tsv enthält 130 tatsächlich protokollierte Auslassungen. Der Dokumententest documents_and_installer_stay_in_step scheiterte in tests/acceptance.rs:10962:13.

```text
assertion `left == right` failed: docs/de/CHANGELOG.md: headings differ from CHANGELOG.md
  left: [1, 41, 455]
 right: [1, 42, 466]
```

Der festgestellte Releaseblocker ist der abweichende Überschriftenvergleich des deutschen Changelogs. Der nächste Freigabepunkt ist dessen Nachprüfung am korrigierten Commit. Die vier gezielten Originaltests sind grün. Unter den regulär vergleichbaren Mischprofilen waren 112 von 112 Antworten in 16 Profilen Cargo-gleich.

984 protokollierte Bindungsversuche, davon 982 erfolgreich und alle erfolgreichen Bindungen auf zugeteilten Loopback-Ports. Nach den Wiederholungen waren die Ports 27420 bis 27439 sowohl auf 127.0.0.1 als auch auf ::1 frei. Checkout am Ende sauber. Es wurde kein Commit erstellt.
