# README-Abnahme mit Codex und Claude Code

Gewertet nach `3c3de39`, gebaut und isoliert installiert von `45d925eb5b036a4bdb5a8cd5eda41519a5694565`. Der Vergleich der Git-Stände bestätigt identischen Produktcode, identische Tests und identische Plugin-Dateien. Die späteren Textänderungen ändern die aufgezeichneten Befehle und den Prompt nicht. Mac17,6 mit Apple M5 Max, macOS 27.0.1 (26A434), Chromium 158.0.8127.108, Codex CLI 0.174.0 und Claude Code 2.1.336.

## Zur Laufzeit belegt

Die beiden Client-Befehle wurden interaktiv mit `--port 0` und dem englischen Prompt aus section.md ausgeführt. Beim Start des Servers übersetzte der Mitschneider 0 in den dem Thread zugeteilten Port 29480. Im warmen Codex- und in beiden warmen Claude-Läufen wurde die Antwort auf den Seitenaufruf kurz gehalten, während Chromium die vom Server ausgegebene Adresse aufrief. Für alle drei Läufe liegen je zwei Browserbilder und die gelesenen Antworttexte bei. Zuerst 500 mit E0308 in index.rs:2:22, danach 200 mit „Rusterpret“ und „Total: 42“. Der Testaufruf mit anderem Host ergab jeweils 403 und die erwartete Erklärung mit der tatsächlichen Adresse.

| Lauf | Werkzeuge in beobachteter Reihenfolge | Freigaben | Vom Prompt bis zur sichtbaren Antwort |
|---|---|---|---:|
| 1 · Codex | write, get, write, get, about | vor beiden write und beiden get, keine vor about | 151,82 s |
| 2 · Claude, vorhandener automatischer Modus | write, about, get, write, get | keine | 14,06 s |
| 2b · Claude mit zusätzlichem `--permission-mode default` | write, get, write, about, get | vor allen fünf Aufrufen | 83,41 s |

Die Zeiten enthalten das Lesen und Bestätigen der Freigaben und das Aufnehmen der Browserbilder. Sie sind keine Geschwindigkeitsmessung. Codex fragte „Allow the rusterpret MCP server to run tool "write"?“ und entsprechend „Allow the rusterpret MCP server to run tool "get"?“. Jeweils wurde einmal „Allow“ gewählt. In Lauf 1 erschien die lokale Shell-Suche mit pwd und rg --files nach AGENTS.md, index.rs, README*, Cargo.toml und .rusterpret*. Dafür erschien keine Frage. In diesem Terminalmitschnitt von Lauf 1 ist keine zusätzliche Ressourcenabfrage sichtbar. Im früheren Kaltlauf mit Codex 0.172.0 waren solche Abfragen sichtbar. Codex 0.174.0 zeigte auch hier „Starting MCP servers (5/6)“. Der Client startete also weitere konfigurierte Server.

Claude zeigte in Lauf 2 „auto mode on“ und in Lauf 2b „manual mode on“. Im manuellen Modus erschien unter dem jeweils benannten Write-, Get- oder About-Werkzeug wörtlich „Do you want to proceed?“. Jeweils wurde „1. Yes“ gewählt. Eine eigene Aufforderung zur Genehmigung des Starts von Rusterpret erschien in diesen Läufen nicht. Die tatsächlichen Fragen und die Antworten der Modelle stehen in den jeweiligen Laufordnern.

### Kaltstart und Modell eines langsamen Starts

| Client und Lauf | Prompt nach Start | Erste zugestellte Werkzeugliste nach Start | Erster Benutzerturn |
|---|---:|---:|---|
| Codex kalt | 2,25 s | 14,867 s | E0308, Korrektur, Total: 42 |
| Claude kalt | 0,84 s | 12,124 s | E0308 und Total: 42 über run |
| Codex mit 15-s-Schranke | 2,27 s | 17,407 s | E0308 und Total: 42 über get |
| Claude mit 15-s-Schranke | 0,94 s | 15,499 s | E0308 und Total: 42 über get |

Die eine 15-s-Schranke begann mit der ersten Clientnachricht und galt für sämtliche Antworten über alle vom Client gestarteten Prozesse dieses Laufs. Anfragen gingen sofort an den Server. Beide Clients schickten zunächst server/discover und noch vor Fristende initialize. Bei Codex war bei der ersten Verbindung die Antwort auf initialize nicht mehr zustellbar. Die Werkzeugliste kam auf der zweiten Verbindung über server/discover und tools/list. Bei Claude ging die initialize-Antwort im Kaltstart bei +12,121 s und im Modell bei +15,496 s an den Client. Die Laufordner enthalten alle relativen Zeitpunkte. Ein erster Codex-Modellversuch, dessen Mitschneider die Frist nach einem Neustart nochmals setzte, wurde verworfen.

| Codex 0.174.0 | Prozess 1 ab/bis | Prozess 2 ab/bis | Vorbereitungsmeldungen | Werkzeuge |
|---|---|---|---:|---|
| Kaltstart | 1,915–14,544 s | 14,845–42,424 s | 1 | Verbindung 2 |
| Modell, warmer Cache | 2,089–17,094 s | 17,383–46,891 s | 0 | Verbindung 2 |

Die Prozesse überschnitten sich in keinem dieser beiden Läufe. Der zweite Prozess sah beim Start bereits ready. Nach dem Kaltstart waren ready und die Namen und Größen aller 50 Bibliotheksdateien wie bei der warmen Kontrolle. Es blieben weder target noch Dateien mit .tmp, .part oder .partial zurück. Die Protokolle enthalten die vom Tester ausgelösten Enden der interaktiven Clients. Codex wurde nach der fertigen Antwort und einer optionalen Modellwechselanzeige über das Testterminal geschlossen (SIGHUP, kein numerischer Exitcode). Die interaktiven Claude-Läufe meldeten Exitcode 0.

### Lokales Claude-Plugin

Die vier gedruckten Befehle validierten beide Manifeste und installierten den Marktplatz und das Plugin in einem privaten, unangemeldeten Profil mit Standardbereich. Für den angemeldeten Durchlauf wurden Marktplatz und Plugin ausschließlich im Testprojekt mit `--scope local` aktiviert. Claude wurde dort ohne MCP-Konfigurationsargument gestartet. Unter /mcp stand „✔ plugin:rusterpret:rusterpret   11 tools“. Der Agent nannte http://127.0.0.1:29480/?name=Lena. Chromium zeigte dort bei Status 200 „Hallo, Lena!“. Seine vollständige Antwort, die Seite im Browser und das Bild liegen unter plugin/.

Die erste über MCP geschriebene Fassung enthielt wörtlich `pub fn run(name: Option<String>) -> String {`. Rusterpret antwortete mit 501. Die vollständige, unveränderte Meldung liegt in plugin/diagnose-501.txt. Claude änderte den Parameter in `Option<&str>`. Der Mitschnitt zeigt anschließend erfolgreiche Seitenaufrufe; für die Korrektur erschien kein zweiter MCP-Aufruf von write.

Vor der lokalen Installation und nach dem Aufräumen meldete der Client 42 Plugins und 2 Marktplätze, identische Prüfsummen der normalisierten Listen und keinen Rusterpret-Eintrag. Während des Laufs waren es 43 und 3. Im privaten Profil wurden Plugin und Marktplatz ebenfalls entfernt. Für die vollständigen Listen wurde die lokale Registrierung zusätzlich einmal kurz wiederholt. plugin/plugin-local/ enthält sowohl die Zustandsnachweise des ursprünglichen Durchlaufs als auch die Listen dieser Wiederholung. Andere Einträge haben darin stabile anonyme Kennungen.

### Rust-Suite

87 bestanden, 0 fehlgeschlagen, 2 ignoriert (benchmark und endurance), 11 ausgefiltert. Für die übrigen Bindungen mit Port 0 verwendete die Suite den Portadapter des Threads. Die Gründe für jeden ausgelassenen Test stehen in suite/ausnahmen-mit-grund.txt. Der Playground-Test für fremde Sitzungen gehört nicht zu diesem Zweig.

## Im Code oder Modell belegt

Die empfangenen Werkzeugbeschreibungen stimmten in allen sieben README-Läufen mit den erwarteten elf Werkzeugen und ihren Lese-, Änderungs- und Außenwelt-Hinweisen überein. Lauf 4 stellt die Zeitverhältnisse eines langsamen Starts auf dem Mac nach. Es war kein Lauf auf einem Linux-Rechner.

## Offen

Die freie Wahl des Ports durch macOS und die elf genannten Tests sind mit dieser Abnahme nicht belegt. Gleichzeitige Vorbereitung zweier Server wurde nicht erzeugt oder beobachtet. Die Messergebnisse gelten für die angegebenen Clientversionen und die vorhandenen Profile. Die Einreichungen sind ein eigener Auftrag.
