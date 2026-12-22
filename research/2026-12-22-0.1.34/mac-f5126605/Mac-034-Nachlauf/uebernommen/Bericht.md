# Mac-Prüfung von Rusterpret 0.1.34

Der private Checkout von dev-0.1.34 stand auf 5571a8c77c3eb57f7c98b3e04a87c2d49b163716. Cargo.toml und das gebaute Binary meldeten 0.1.34. macOS 27.3, aarch64-apple-darwin, nightly-2026-11-14. Der vorherige Messauftrag 87848829-95b3-4028-a4f5-051290c4ea33 war vor dem ersten Bau endgültig abgeschlossen. Der Checkout war zum Abschluss sauber.

## Produktverhalten

- W9. Beide GET-Anfragen bei aktivem --api gaben HTTP 500 und bytegleich 861 Bytes E0061 zurück. Der fehlerhafte Aufruf stand bei index.rs:1:31. „method defined here“ verwies auf option.rs:1013:18 und zitierte „pub const fn unwrap(self) -> T“. Die Vergleichsdatei im eigenen Projekt hatte 4000 Zeilen. Beide Antwortkörper liegen bei.
- F5. Das lokale Modul unter <toolchain>/part.rs lieferte über HTTP 200 exakt die zwei Bytes 34, ebenso das native Cargo-Programm. Der bestehende F5-Test prüfte außerdem beide Servervarianten und übersprang seinen externen Zweig.
- W11. APFS verweigerte mkdir mit Byte FF und errno 92 (EILSEQ). Das unveränderte OS-Argument wurde trotzdem übergeben. Mit und ohne --api endete das gepatchte Binary mit Exit 2 und „is not valid UTF-8“. In beiden Prozesslaufzeiten blieb das Bindungsprotokoll bytegleich. Der Repository-Test scheiterte bei der Verzeichnisanlage vor dem Binary-Aufruf. Für diesen Test fehlt die Behandlung der Dateisystemfähigkeit.

## Umfang

443 Akzeptanztests gelistet. Zehn gegenüber v0.1.33 neue Testnamen. Fünf bestanden vollständig, drei übersprangen ihren gesamten Körper, bei einem scheiterte die Vorbereitung, einer blieb ungeprüft. inventar.tsv nennt jeden Status. F5 und die manuellen Produktprüfungen sind separat ausgewiesen.

Der angeforderte Gesamtlauf mit cargo test --locked -- --show-output blieb offen. Der neue set_var-Test in tests/acceptance.rs ab Zeile 3390 führt seine interpretierten Aufrufe ohne Gate aus. Ein Gesamtlauf nur mit den dokumentierten Gates kann den freigegebenen Umfang auf diesem Stand nicht einhalten. Als kleinste Folgeänderung das isolation-probe-Gate vor den Testkörper setzen und die W11-Verzeichnisanlage an die lokale Dateisystemfähigkeit anpassen.

Die gezielten Repository-Tests liefen einzeln mit cargo test --locked --test acceptance NAME -- --exact --show-output. Beim Test der Zugriffsrechte wurde allein für diesen namentlich geprüften Test isolation-probe aktiviert (Testkörper zugelassen). Der eigene Lockfile-Inhalt und die Inode blieben erhalten, der Server antwortete nach Wiederherstellung der Rechte erneut mit 200. Der Registry-Test nutzte einen lokalen Cargo-Index offline. Cargo-Home im Projekt und MCP über stdin mit Crate sowie Playground mit Cargo.toml bestanden. Der Link nach außen und die Konfigurationsänderung während des Cargo-Wartens wurden durch isolation-probe ausgelassen, der Socketfall durch platform-proc. Originale Skips liegen in skips/.

## Teststarter und Ports

Der erste Festport-Vortest ließ sich mit include! wegen der Crate-Attribute nicht bauen. Der zweite nutzte eine temporäre Kopie desselben Integrationstests mit angehängtem Vortest. Beide Festportbindungen (25198 im Test und 25199 im Serverkind) wurden mit den tatsächlichen PIDs bestätigt. Der native Cargo-Vortest über denselben Runner lieferte „reference darwin“ und Exitcode 17. Alle 21 protokollierten Bindungen lagen im Bereich 25180–25199. Zum Abschluss fand lsof keinen TCP-Listener, alle 20 Ports konnten auf beiden Loopback-Adressen gebunden werden. Rohbelege enthalten vereinheitlichte lokale Pfade.
