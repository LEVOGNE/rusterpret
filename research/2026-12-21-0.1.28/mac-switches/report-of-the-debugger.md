# Mac-Testauswahl für Rusterpret 0.1.28

Die 90 Ausschlüsse auf `6480c9c` bestehen aus 18 fortgeführten Ausschlüssen, 44 bereits in 0.1.20 gelisteten Tests mit geänderter Auswahl und 28 neu im Inventar aufgeführten Tests. Die **54 zusätzlichen Ausschlüsse netto** setzen sich damit aus **+28 neuen Tests, +44 geänderten Auswahlentscheidungen und −18 früheren Ausschlüssen** zusammen. Eine geänderte Auswahl ist kein Nachweis für eine neue technische Einschränkung auf macOS.

| Bestand der Ausschlüsse | Anzahl |
|---|---:|
| In beiden Berichten ausgeschlossen | 18 |
| In 0.1.20 gelistet, erst in der neueren Auswahl ausgeschlossen | 44 |
| Erst im neueren Inventar gelistet und dort ausgeschlossen | 28 |
| In 0.1.20 ausgeschlossen, in der neueren Liste nicht mehr als ausgeschlossen geführt | −18 |

Von den 18 weggefallenen Ausschlüssen waren zehn in der neueren Suite als ignoriert markiert, zwei wurden in der Suite aufgerufen und ließen den gesamten Testkörper aus, sechs sind als bestanden ausgewiesen. Unter den sechs bestandenen Tests sind die zwei Rustflags-Fälle, der native Cargo-Argumentvergleich einer lokalen Bibliothek, der Lockfile-Fall und zwei Prozesslebenszyklus-Tests. Der Abgleich erfolgt über den exakten Testnamen. Die Inventare umfassen 270 und 392 Einträge.

## Umsetzungsvorschlag

`Mac-Ausschluesse-0.1.28.tsv` enthält genau eine Zeile je aktuellem Ausschluss. Der letzte Eintrag jeder Zeile gibt die ursprüngliche Begründung aus dem Mac-Bericht wieder. Die Spalten davor konkretisieren sie aus dem Testzweck und den nachweisbaren Bedingungen. Die vorgeschlagenen Kennungen in `Skip_Kind` können in einer kommagetrennten Liste verwendet werden. Mehrere Kennungen beschreiben gemischte Tests. Für solche Fälle die Prüfungen zuerst nach Voraussetzung oder Zweig trennen, damit eine Auslassung keine gewöhnliche Funktionsprobe verdeckt.

- **Fähigkeiten prüfen.** `fifo`, `fs-links`, `fs-permissions` und der Live-Zweig von `process-control` richten sich nach dem konkreten Prozess und temporären Testordner. Der Mac-Teststarter deaktivierte FIFO-Proben. Die Archive belegen keine allgemeine FIFO-Einschränkung auf macOS.
- **Plattformabhängigkeit lokal halten.** `platform-proc` gilt für den Linux-Prozessvergleich. Der Darwin-Zweig mit `ps` kann separat bestehen. Beim Ladefunktions-Test gibt es schon einen Apple-Zweig, der durch einen Filter für `platform-elf` nicht ausgeblendet werden sollte.
- **Zeit und Ressourcen separat planen.** `limit-time`, `limit-memory`, `duration` und `fs-race` beschreiben die konkrete Anforderung. Die Berichte belegen für keinen dieser 90 Einträge Fremdlast als alleinigen Ausschlussgrund.
- **Reguläre Fälle wieder aufnehmen.** Der Kontrolltest mit statischen Prozessdaten benötigt keine laufenden Kindprozesse. Auch der normale PID-/TTY-Vergleich, ausgewählte Diagnosen, interne Modul- und Linkfälle sowie gewöhnliche HTTP- und MCP-Funktionen brauchen keine pauschale Sperre. Geeignete Einzelzweige stehen in der TSV.
- **Ausschlüsse sichtbar halten.** Ausgeschlossene Namen, aktive Kennungen und die Gründe erfassen. Compiler-Umleitungen und Isolationsproben im vereinbarten Mac-Profil separat behandeln. Eine ausgelassene Prüfung darf nicht in der Zahl bestandener Testkörper erscheinen.

Grundlage sind `raw/list.log` und `raw/exclusions.tsv` aus der Mac-Abnahme von 0.1.20 auf `b128700` (Archiv `01a28384-8a3f-72bc-8b9f-4f9b91da1012`), ferner `Status.tsv`, `Ausgeschlossen.tsv` und `Bericht.md` der Mac-Abnahme auf `6480c9c` (Teamarchiv `01a2964b-8f1d-70d5-84a3-49c5f842e5a7`) und die Testquelle auf `6480c9c`. Die Vorschläge wurden durch Sichtung erstellt. Es wurden für diese Vorarbeit keine Tests gestartet und keine Änderungen am Produkt vorgenommen.
