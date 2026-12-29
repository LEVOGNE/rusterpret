# Rusterpret v0.1.44 / v0.1.45 – macOS-Kaltstart

Mac17,6 mit Apple M5 Max, 64 GiB RAM und macOS 27.3 (26C62), SDK 27.3.
Die beiden offiziellen annotierten Tags wurden über ihre vollständigen Tag-Referenzen
in ein eigenes flaches Repository geholt. Tag-Objekte und aufgelöste Commit-IDs stehen
in `tags.txt` (je Version zuerst Objekt, dann Commit). `source.txt` dokumentiert die
sauberen Checkouts. Installation je Version mit `cargo install --locked --path . --root …`
und eigenen Ordnern für Build und Installation. Alle Builds endeten vor der Messung.
Versionsausgaben und SHA-256 stehen in `binaries.txt`, Compiler und Cargo in
`environment.txt`. Die geprüften RPATHs stehen in `rpaths.tsv`.

Die Hauptreihe verwendet die gemeinsame bestehende Rustup-Toolchain.
Für die Zusatzreihe wurde dieselbe Toolchain lokal kopiert und mit den kopierten
Compiler- und Cargo-Binaries neu installiert. Die ausgeführten Compiler- und
Cargo-Dateien der beiden Toolchain-Standorte wurden byteweise verglichen.
Beide Versionen teilen sich je Reihe Toolchain-Pfad, Prüf-Home, Cargo-Home,
Arbeitsverzeichnis und Umgebung. Die lokal kopierte Toolchain hat ihren eigenen
Toolchain-Pfad, die Zusatzreihe ihr eigenes Prüf-Home. Toolchain- und Home-Aliase
stehen pro Start in `runs.jsonl`. Die Umgebung setzt Cargo offline und verwendet
den nativen Host. Beide Reihen verwenden bytegleich die Seite der v0.1.45-Abnahme
(`pub fn run() -> i32 { 6 * 7 }`).

Jeder Start erhält ein neu angelegtes leeres `RUSTERPRET_CACHE`. Systemcaches
bleiben im bestehenden Zustand. Zeitmessung mit monotoner Uhr unmittelbar vor
`Popen`. Messpunkt 1 ist das Lesen der vollständigen Adresszeile vom stdout-Pipe.
Erst danach geht das GET an dieselbe Loopback-Adresse. Messpunkt 2 endet nach
vollständig gelesenem Antwortkörper. Jeder tabellierte GET lieferte HTTP 200 und
genau zwei Bytes `42`. Die beiden Aufwärmläufe je Reihe zählen nicht zur Wertung.
Ein abgebrochener Vorlauf erreichte die Adressausgabe, blieb wegen einer vom
Python-HTTP-Client nicht unterstützten Context-Manager-Verwendung ohne GET und
liefert keinen Messwert. Das Skript wurde korrigiert und die Hauptreihe mit neuem
Prüf-Home und neuen Caches begonnen.

Vor jedem Start wurden die macOS-Lastmittel für 1/5/15 Minuten, die freie
VM-Seitenzahl multipliziert mit der Seitengröße, die CPU-Leerlaufquote aus dem zweiten
`top`-Intervall, disk0-Durchsatz aus dem Intervallwert von `iostat` sowie die
Stromquelle erfasst. Freie VM-Seiten sind freier RAM im engen Sinn.
Die Lastmittel sind systemweit. `ps` unmittelbar vor und nach jedem Start macht
konkurrierende Aktivitäten sichtbar. Als erkennbare Fremdlast wird ein
wiedererkennbarer aktiver Prozess aus den vorderen zwölf CPU-Einträgen vor dem Start
markiert, wenn er zu den beobachteten VM-, Python-, Integritätsprüfungs-, Build-
oder Browserprozessen zählt und nach dem Lauf weiter CPU-Last zeigt. Es gibt keine
CPU-Prozentschwelle. Kurze Prozesse zwischen den Stichproben und die Zuordnung von
Plattenaktivität zu einem Prozess lassen sich so nicht erfassen. Der Messlauf
änderte keine fremden Prozesse.

Die vorab vereinbarte Leseregel verwendet den Median je Version und die vollständige
Min–Max-Spanne. Bei erkennbarer Fremdlast in einem Wertungslauf lautet das Urteil
„nicht entschieden“. Ohne erkennbare Fremdlast gilt „Rückgang“ bei mehr als 5 %
Mediananstieg und getrennten Spannen. Bis 5 % gilt „kein Rückgang“. Bei einem
unentschiedenen Messpunkt nach fünf Paaren werden beide Endpunkte auf zehn Paare
erweitert. Die Wertungen der Reihen bleiben getrennt.

## Ergebnis je Messpunkt

| Reihe / Paare | Messpunkt | Median 44 (s) | Spanne 44 (s) | Median 45 (s) | Spanne 45 (s) | Änderung | Spannen überlappen | Fremdlast | Urteil |
|---|---|---:|---|---:|---|---:|---|---|---|
| Hauptreihe / 5 | Adresse | 9,242 | 9,062–9,793 | 9,018 | 8,884–9,400 | -2,43 % | ja | ja | nicht entschieden |
| Hauptreihe / 5 | HTTP 200 + 42 | 9,410 | 9,231–9,963 | 9,190 | 9,054–9,566 | -2,33 % | ja | ja | nicht entschieden |
| Hauptreihe / 10 | Adresse | 9,132 | 8,805–9,793 | 9,081 | 8,839–9,400 | -0,55 % | ja | ja | nicht entschieden |
| Hauptreihe / 10 | HTTP 200 + 42 | 9,307 | 8,969–9,963 | 9,252 | 9,002–9,566 | -0,59 % | ja | ja | nicht entschieden |
| Zusatzreihe / 5 | Adresse | 8,824 | 8,659–8,873 | 8,744 | 8,680–8,852 | -0,91 % | ja | ja | nicht entschieden |
| Zusatzreihe / 5 | HTTP 200 + 42 | 8,990 | 8,829–9,043 | 8,907 | 8,842–9,021 | -0,92 % | ja | ja | nicht entschieden |
| Zusatzreihe / 10 | Adresse | 8,868 | 8,659–10,297 | 8,824 | 8,680–9,553 | -0,50 % | ja | ja | nicht entschieden |
| Zusatzreihe / 10 | HTTP 200 + 42 | 9,037 | 8,829–10,503 | 8,991 | 8,842–9,734 | -0,51 % | ja | ja | nicht entschieden |

## Hauptreihe – alle Starts

Toolchain je Tabellenzeile: `nightly-2026-11-14`, gemeinsames Rustup / gemeinsames Prüf-Home der Hauptreihe.

| Folge | Paar | Version | Adresse (s) | HTTP (s) | Last 1/5/15 min | CPU idle (%) | RAM frei (GiB) | disk0 (MB/s) | Strom | Erkennbare Fremdlast |
|---:|---:|---|---:|---:|---|---:|---:|---:|---|---|
| 1 | Anwärmen | 0.1.44 | 9,849 | 10,027 | 11,49 / 11,13 / 11,24 | 61,52 | 16,77 | 15,51 | AC Power | chrome-headless-, python3.13      , qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 2 | Anwärmen | 0.1.45 | 9,475 | 9,642 | 10,58 / 10,94 / 11,17 | 65,58 | 16,95 | 0,99 | AC Power | chrome-headless-, python3.13      , qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 3 | 1 | 0.1.44 | 9,242 | 9,410 | 10,11 / 10,83 / 11,13 | 74,80 | 17,36 | 1,03 | AC Power | chrome-headless-, python3.13      , qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 4 | 1 | 0.1.45 | 9,195 | 9,376 | 9,24 / 10,61 / 11,04 | 72,45 | 16,38 | 0,65 | AC Power | chrome-headless-, python3.13      , qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 5 | 2 | 0.1.45 | 9,400 | 9,566 | 8,58 / 10,42 / 10,97 | 74,45 | 16,21 | 113,84 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 6 | 2 | 0.1.44 | 9,793 | 9,963 | 8,49 / 10,34 / 10,94 | 56,88 | 17,96 | 28,67 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 7 | 3 | 0.1.44 | 9,346 | 9,514 | 8,69 / 10,29 / 10,91 | 61,75 | 17,76 | 1,04 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 8 | 3 | 0.1.45 | 9,004 | 9,179 | 8,49 / 10,20 / 10,87 | 74,69 | 17,81 | 1,76 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 9 | 4 | 0.1.45 | 9,018 | 9,190 | 8,16 / 10,04 / 10,80 | 77,97 | 16,96 | 3,45 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 10 | 4 | 0.1.44 | 9,138 | 9,312 | 8,21 / 9,99 / 10,77 | 75,56 | 17,18 | 5,44 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 11 | 5 | 0.1.44 | 9,062 | 9,231 | 8,35 / 9,93 / 10,73 | 75,20 | 17,00 | 1,12 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 12 | 5 | 0.1.45 | 8,884 | 9,054 | 7,81 / 9,76 / 10,67 | 79,92 | 16,95 | 1,25 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 13 | 6 | 0.1.45 | 8,908 | 9,077 | 7,38 / 9,60 / 10,60 | 76,97 | 16,98 | 1,24 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 14 | 6 | 0.1.44 | 9,126 | 9,302 | 7,70 / 9,57 / 10,57 | 78,71 | 16,62 | 2,63 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 15 | 7 | 0.1.44 | 9,027 | 9,210 | 8,91 / 9,76 / 10,62 | 77,52 | 16,82 | 1,19 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 16 | 7 | 0.1.45 | 9,145 | 9,314 | 8,98 / 9,73 / 10,60 | 67,77 | 16,64 | 18,15 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 17 | 8 | 0.1.45 | 9,215 | 9,392 | 8,68 / 9,64 / 10,56 | 76,76 | 16,64 | 1,37 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 18 | 8 | 0.1.44 | 9,381 | 9,553 | 8,10 / 9,49 / 10,49 | 67,89 | 16,73 | 2,58 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 19 | 9 | 0.1.44 | 9,064 | 9,233 | 7,78 / 9,35 / 10,42 | 77,50 | 16,25 | 13,62 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 20 | 9 | 0.1.45 | 9,166 | 9,331 | 9,75 / 9,70 / 10,54 | 77,38 | 16,52 | 0,77 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 21 | 10 | 0.1.45 | 8,839 | 9,002 | 12,60 / 10,31 / 10,74 | 74,79 | 16,75 | 9,89 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 22 | 10 | 0.1.44 | 8,805 | 8,969 | 11,95 / 10,25 / 10,71 | 76,34 | 16,73 | 3,76 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |

## Zusatzreihe – alle Starts

Toolchain je Tabellenzeile: `nightly-2026-11-14`, kopierte Toolchain / gemeinsames privates Prüf-Home der Zusatzreihe.

| Folge | Paar | Version | Adresse (s) | HTTP (s) | Last 1/5/15 min | CPU idle (%) | RAM frei (GiB) | disk0 (MB/s) | Strom | Erkennbare Fremdlast |
|---:|---:|---|---:|---:|---|---:|---:|---:|---|---|
| 1 | Anwärmen | 0.1.44 | 9,064 | 9,230 | 11,20 / 10,14 / 10,67 | 76,47 | 16,75 | 0,97 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 2 | Anwärmen | 0.1.45 | 8,840 | 9,006 | 9,91 / 9,91 / 10,57 | 79,32 | 16,26 | 0,95 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 3 | 1 | 0.1.44 | 8,863 | 9,032 | 9,39 / 9,80 / 10,52 | 76,62 | 16,86 | 1,29 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 4 | 1 | 0.1.45 | 8,744 | 8,907 | 8,47 / 9,56 / 10,43 | 78,63 | 16,75 | 0,27 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 5 | 2 | 0.1.45 | 8,713 | 8,873 | 9,85 / 9,84 / 10,51 | 76,38 | 16,41 | 2,55 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 6 | 2 | 0.1.44 | 8,659 | 8,829 | 10,95 / 10,06 / 10,58 | 78,58 | 16,64 | 0,75 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 7 | 3 | 0.1.44 | 8,673 | 8,837 | 10,66 / 10,02 / 10,57 | 78,72 | 16,51 | 2,47 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 8 | 3 | 0.1.45 | 8,680 | 8,842 | 9,71 / 9,84 / 10,49 | 79,54 | 16,71 | 1,76 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 9 | 4 | 0.1.45 | 8,769 | 8,930 | 8,99 / 9,68 / 10,43 | 81,70 | 16,65 | 1,80 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 10 | 4 | 0.1.44 | 8,824 | 8,990 | 8,37 / 9,53 / 10,36 | 75,76 | 16,45 | 0,85 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 11 | 5 | 0.1.44 | 8,873 | 9,043 | 7,70 / 9,32 / 10,27 | 78,40 | 16,47 | 1,71 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 12 | 5 | 0.1.45 | 8,852 | 9,021 | 7,36 / 9,20 / 10,22 | 80,50 | 16,11 | 0,59 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 13 | 6 | 0.1.45 | 8,878 | 9,047 | 7,56 / 9,17 / 10,20 | 79,25 | 16,30 | 0,89 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 14 | 6 | 0.1.44 | 9,009 | 9,176 | 8,91 / 9,39 / 10,26 | 80,00 | 16,29 | 1,93 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 15 | 7 | 0.1.44 | 8,836 | 9,002 | 9,01 / 9,40 / 10,25 | 79,63 | 16,12 | 0,80 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 16 | 7 | 0.1.45 | 8,796 | 8,961 | 8,31 / 9,23 / 10,17 | 80,32 | 16,33 | 0,74 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 17 | 8 | 0.1.45 | 9,275 | 9,445 | 7,41 / 9,01 / 10,08 | 66,40 | 15,97 | 4,16 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 18 | 8 | 0.1.44 | 9,200 | 9,370 | 7,43 / 8,96 / 10,05 | 78,53 | 15,67 | 5,86 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 19 | 9 | 0.1.44 | 9,584 | 9,759 | 8,98 / 9,25 / 10,14 | 75,45 | 14,62 | 25,87 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 20 | 9 | 0.1.45 | 9,462 | 9,637 | 10,44 / 9,54 / 10,23 | 74,36 | 14,82 | 0,92 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 21 | 10 | 0.1.45 | 9,553 | 9,734 | 9,16 / 9,30 / 10,13 | 76,10 | 14,92 | 1,32 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |
| 22 | 10 | 0.1.44 | 10,297 | 10,503 | 11,32 / 9,74 / 10,28 | 73,60 | 14,43 | 25,47 | AC Power | chrome-headless-, qemu-system-aarc, qemu-system-risc, qemu-system-x86_ |

## Abschluss

Loopback-Port 21960. Belegte Ports im zugewiesenen Bereich 21960–21979 laut Bind-Probe vor/nach der Reihe: [] / [].
