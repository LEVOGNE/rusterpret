P17: Tabelle "What was actually run" des README, ausgeführt gegen den Kandidaten 0.1.34 (Commit b995b12c, meldet 0.1.33)
Programm: <tmp-other>/r034/rusterpret-b995b12c, Stand: <tmp-other>/r034/tree
Maschine: towerserver, Linux x86_64; Ports 22560 bis 22564; RUSTERPRET_CACHE=<tmp>/p17/cache für alle Server außer Zeile 30; jedes Beispiel in einer eigenen Kopie unter <tmp>/p17/work
Skripte: <tmp>/p17/rt.py (Server, HTTP, MCP), pages.py, files.py, crates.py, api.py, mcp.py, client.mjs, playground.py, timing.py, render.py; Logs: <tmp>/p17/logs
Summe: 63 Zeilen, gleich 45, abweichend 2, ausgelassen 16

Zeile 1: `rustup toolchain install` in the checkout
  README:     installs `nightly-2026-11-14` with the components from `rust-toolchain.toml`
  urteil:     ausgelassen: gehört zu Schritt 11 des Releases (Installation, Bau, Paket, Stable, erster Start mit leerem Cache), laut Auftrag nicht hier

Zeile 2: `cargo build --release`
  README:     11.59 s from a clean target directory at a load of 0.9, measured for 0.1.17 and not again since; binary of 2,679,920 bytes on the final code of 0.1.29
  urteil:     ausgelassen: gehört zu Schritt 11 des Releases (Installation, Bau, Paket, Stable, erster Start mit leerem Cache), laut Auftrag nicht hier

Zeile 3: `cargo run --release -- serve ./examples/calculator.rs`
  README:     serves on `127.0.0.1` and answers `16`
  urteil:     ausgelassen: liegt vor dem Auftragsumfang (ab der Zeile hello.rs) und braucht den Release-Bau aus target/release; gehört zu Schritt 11 des Releases

Zeile 4: `./target/release/rusterpret serve ./examples/calculator.rs`
  README:     same, without cargo
  urteil:     ausgelassen: liegt vor dem Auftragsumfang (ab der Zeile hello.rs) und braucht den Release-Bau aus target/release; gehört zu Schritt 11 des Releases

Zeile 5: `cargo install --path . --root <directory>`, then `rusterpret serve ./examples/calculator.rs`
  README:     installed command serves on `127.0.0.1` and answers `16`
  urteil:     ausgelassen: gehört zu Schritt 11 des Releases (Installation, Bau, Paket, Stable, erster Start mit leerem Cache), laut Auftrag nicht hier

Zeile 6: `cargo package`, then outside the checkout `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>`
  README:     the crate as it is published installs and serves
  urteil:     ausgelassen: gehört zu Schritt 11 des Releases (Installation, Bau, Paket, Stable, erster Start mit leerem Cache), laut Auftrag nicht hier

Zeile 7: the same install with the stable toolchain
  README:     fails as described above
  urteil:     ausgelassen: gehört zu Schritt 11 des Releases (Installation, Bau, Paket, Stable, erster Start mit leerem Cache), laut Auftrag nicht hier

Zeile 8: the first start of the installed command with an empty cache folder
  README:     prepares the standard library into 100 MB, then serves: in 14.8 to 19.2 s in the measurement of 0.1.24, and in 15.0 s in the run of this table
  urteil:     ausgelassen: gehört zu Schritt 11 des Releases (Installation, Bau, Paket, Stable, erster Start mit leerem Cache), laut Auftrag nicht hier

Zeile 9: `rusterpret serve hello.rs`, then `curl http://127.0.0.1:8787/`
  README:     `42`, and `48` after changing `6 * 7` to `6 * 8`
  ausgeführt: rusterpret serve hello.rs --port 22560, curl /, 6 * 7 -> 6 * 8, curl /
  ergebnis:   200 42 ; 200 48
  urteil:     gleich

Zeile 10: `curl http://127.0.0.1:8787/` with `examples/calculator.rs`
  README:     `16`, and `18` after changing `let x = 8;` to `let x = 9;`
  ausgeführt: serve ./calculator.rs, curl /, let x = 8 -> 9, curl /
  ergebnis:   200 16 ; 200 18
  urteil:     gleich

Zeile 11: `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, without `x` and with `?x=2000000000`, with `run(x: i32)`
  README:     `14`, `0`, the sentence about the missing parameter with status 400, and the overflow message with status 500
  ausgeführt: run(x: i32): curl ?x=7, ?x=-1, ohne x, ?x=2000000000
  ergebnis:   200 14 ; 200 0 ; 400 Parameter x is missing: `run` takes `x: i32`. Example: /?x=7 ; 500 rusterpret: runtime error in `double`: panicked at ./calculator.rs:2:5: attempt to multiply with overflow
  urteil:     gleich

Zeile 12: `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` with the page that takes three parameters
  README:     `HOHOHO`
  ausgeführt: Seite mit drei Parametern: curl '/?name=ho&times=3&loud=true'
  ergebnis:   200 HOHOHO
  urteil:     gleich

Zeile 13: `rusterpret serve ./examples/site`, then `curl` on `/`, `/about`, `/double?x=21` and `/index.rs`
  README:     the start page with `21 doubled is 42.`, the static page as HTML, `42`, and status 404 for the source
  ausgeführt: serve ./site, curl /, /about, /double?x=21, /index.rs
  ergebnis:   /: 200 enthält '21 doubled is 42.'=True ; /about: 200 text/html; charset=utf-8 ; /double: 200 42 ; /index.rs: 404
  urteil:     gleich

Zeile 14: `let x = 21;` changed to `let x = 50;` in `index.rs`
  README:     `50 doubled is 100.` on the next request
  ausgeführt: let x = 21 -> 50 in index.rs, curl /
  ergebnis:   200 enthält '50 doubled is 100.'=True
  urteil:     gleich

Zeile 15: `rusterpret serve ./examples/vorgaenge`, then `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'`
  README:     A-101 and A-103, and A-101 alone after changing the status of A-103 in `records.rs`
  ausgeführt: serve ./vorgaenge, curl '/vorgaenge?status=offen', A-103 -> Done, curl
  ergebnis:   200 <h1>Vorgänge: offen</h1> <ul> <li><strong>A-101</strong> Angebot prüfen (offen)</li> <li><strong>A-103</strong> Termin bestätigen (offen)</li> </ul> <p>2 of 3</p> ; 200 <h1>Vorgänge: offen</h1> <ul> <li><strong>A-101</strong> Angebot prüfen (offen)</li> </ul> <p>1 of 3</p>
  urteil:     gleich

Zeile 16: `rusterpret serve ./examples/formular`, then `curl -i http://127.0.0.1:8787/vorgang`
  README:     200 and the form with the button "Erledigt"
  ausgeführt: serve ./formular, curl -i /vorgang
  ergebnis:   200, Knopf 'Erledigt'=True
  urteil:     gleich

Zeile 17: `curl -i -d id=A-101 http://127.0.0.1:8787/vorgang`, then `curl -i` on the `Location` twice
  README:     `303 See Other` with `Location: /vorgang?erledigt=A-101`, then the confirmation twice, and the log shows one `POST`
  ausgeführt: curl -i -d id=A-101 /vorgang, dann zweimal GET Location
  ergebnis:   HTTP/1.1 303 See Other Location: /vorgang?erledigt=A-101 ; Bestätigung: [200, 200] ; POST-Zeilen im Log: 1
  urteil:     gleich

Zeile 18: `curl -i -d id=B-7`, `curl -i -X POST` and `curl -i -H 'Origin: http://example.com' -d id=A-101` on the same address
  README:     400 with the page's message, 400 with `Form field id is missing`, and 403
  ausgeführt: curl -i -d id=B-7, -X POST, -H 'Origin: http://example.com' -d id=A-101
  ergebnis:   400 <!doctype html> <html lang="de"> <meta charset="utf-8"> <title>Vorgang</title> <h1>Ungülti … ; 400 Form field id is missing: `post` takes `id: &str`. ; 403 A page takes a form only from its own address: a request to 127.0.0.1 or localhost on the port of this server, sent from …
  urteil:     gleich

Zeile 19: a text changed in `vorgang.rs` while the server runs
  README:     the next request shows the new text
  ausgeführt: Text in vorgang.rs geändert ('Status: offen' -> 'Status: noch offen'), GET /vorgang
  ergebnis:   200, neuer Text=True
  urteil:     gleich

Zeile 20: `rusterpret serve ./examples/formular --api` with `RUSTERPRET_TOKEN=my-secret`, then the `curl` line of the section "Forms" that sends the form through the HTTP API
  README:     the answer shown there, with status 303 and the `Location`
  ausgeführt: serve ./formular --api, RUSTERPRET_TOKEN=my-secret, curl .../api/run {page:/vorgang, form:{id:A-101}}
  ergebnis:   HTTP 200 {"status":303,"content_type":"text/html; charset=utf-8","headers":{"Location":"/vorgang?erledigt=A-101","X-Rusterpret-Steps":"960","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"fresh"},"body":"","encoding":"utf-8","bytes":0,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
  urteil:     gleich

Zeile 21: `rusterpret serve` in a copy of `examples/ablage`, then `curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge`, then `GET /vorgaenge`
  README:     `303 See Other` with `Location: /vorgaenge?erledigt=A-101`, `.daten/erledigt.txt` holds `A-101`, and the list shows A-101 as done
  ausgeführt: serve in Kopie von ablage, curl -i -d id=A-101 /vorgaenge, GET /vorgaenge
  ergebnis:   HTTP/1.1 303 See Other Location: /vorgaenge?erledigt=A-101 ; .daten/erledigt.txt='A-101\n' ; erledigt in der Liste: ['A-101']
  urteil:     gleich

Zeile 22: the same server stopped with Ctrl+C and started again, then `GET /vorgaenge`
  README:     A-101 is still done
  ausgeführt: Server mit SIGINT (Ctrl+C) beendet, neu gestartet, GET /vorgaenge
  ergebnis:   Exitcode nach SIGINT -2 ; erledigt in der Liste: ['A-101']
  urteil:     gleich

Zeile 23: `chmod 555 .daten`, then `curl -i -d id=A-102` on the same address, then `GET /vorgaenge`
  README:     500 with `Nicht gespeichert` and `Permission denied (os error 13)`, then the list as before
  ausgeführt: chmod 555 .daten, curl -i -d id=A-102 /vorgaenge, GET /vorgaenge
  ergebnis:   500 <!doctype html> <html lang="de"> <meta charset="utf-8"> <title>Vorgänge</title> <h1>Nicht gespeichert</h1> <p>Vorgang A-102 wurde nicht gespeichert: Permission denied (os error 13). Der bisherige Stand ist unverändert.</ … ; X-Rusterpret-Error='' ; Liste danach unverändert=True
  urteil:     gleich

Zeile 24: a page that changes the owner of a file, one that reads the environment and one that starts a thread
  README:     status 501 with the name of the function that was reached, and for the thread `the start of a thread`
  ausgeführt: Seiten chown.rs (std::os::unix::fs::chown), env.rs (std::env::var), thread.rs (std::thread::spawn)
  ergebnis:   chown: 501 rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::chown`, which is not supported yet ; env: 501 rusterpret: runtime error in `run`: the program reached a call to the foreign function `getenv` for another variable than `RUST_BACKTRACE` and `RUST_LIB_BACKTRACE`, which is not supported yet ; thread: 501 rusterpret: runtime error in `run`: the program reached the start of a thread, which is not supported yet
  urteil:     gleich

Zeile 25: a page that copies a file, lists its folder and asks for its working folder
  README:     the number of copied bytes, the sorted names of the folder and the served folder as the working folder
  ausgeführt: Seiten: fs::copy, fs::read_dir (sortiert), env::current_dir; Server in <tmp>/p17/work gestartet
  ergebnis:   200 10 ; 200 kopie.txt,quelle.txt ; 200 <tmp>/p17/work/working
  urteil:     gleich

Zeile 26: a page that changes its working folder, reads a file there and sets its time of modification
  README:     `true`, the content of the file and the time it set
  ausgeführt: Seite: set_current_dir("tief"), read_to_string, File::set_modified(1_000_000_000 s); danach /cwd
  ergebnis:   200 true im Unterordner 1000000000 ; nächste Anfrage /cwd: 200 <tmp>/p17/work/working
  urteil:     gleich

Zeile 27: a page that reads `../outside.txt`
  README:     status 501 and `which lies outside the served folder`
  ausgeführt: Seite liest ../outside.txt
  ergebnis:   501 rusterpret: runtime error in `run`: the program reached the file "../outside.txt", which lies outside the served folder: a page reaches only files below its folder
  urteil:     gleich

Zeile 28: a folder with `about.rs` and a file `about`, then `curl -i http://127.0.0.1:8787/about`
  README:     the program answers, with `X-Rusterpret-Hidden: about`
  ausgeführt: Ordner mit about.rs und Datei about, curl -i /about
  ergebnis:   200 7 ; X-Rusterpret-Hidden: about ; Log: note: about.rs takes precedence over about
  urteil:     gleich

Zeile 29: `rusterpret serve` in `research/2026-12-04-first-crate/project`, with `strsim` in the cargo home, then `curl http://127.0.0.1:8787/`
  README:     prepares the dependencies with cargo in 518 ms at a load of 3.1 before it prints its address, then `1`, and `3` after `index-two.rs` was copied over `index.rs`, without a restart; `cargo run` in the same project prints `1` and `3`
  ausgeführt: serve in Kopie von first-crate (strsim im Cargo-Home), curl /, index-two.rs über index.rs, curl /; cargo run --offline in einer zweiten Kopie
  ergebnis:   Vorbereitung vor der Adresse=True, 653 ms bei Last 1.36 (ready: strsim 0.11.1) ; 200 1 ; 200 3 ; cargo run: 1 und 3
  anmerkung:  README: 518 ms bei Last 3.1. Gemessen: 653 ms bei Last 1.36 (erster Start dieses Laufs, 5-Minuten-Last davor 9.8), danach drei weitere Starts in frischen Kopien mit timing.py: 348, 267 und 235 ms bei Last 0.52 (1-Minuten-Mittel beim Start)
  urteil:     gleich (Verhalten); Zeitangabe abweichend

Zeile 30: the same project with `--api`, with `RUSTERPRET_CACHE` set to its folder `cache/rusterpret`, then to `.cache/rusterpret`
  README:     the first ends with exit code 2 and names the cache folder inside the served folder; the second serves `1`, and `read` of a file below `.cache` answers 403
  ausgeführt: first-crate mit --api, RUSTERPRET_CACHE=<Kopie>/cache/rusterpret, dann <Kopie>/.cache/rusterpret; read einer Datei unter .cache
  ergebnis:   erster: Exitcode 2, Meldung: rusterpret: the cache folder <tmp>/p17/work/first-crate-api/cache/rusterpret lies inside the served folder <tmp>/p17/work/first-crate-api below cache, a name that does not start with ; zweiter: 200 1 ; read .cache/rusterpret/0.1.33-2-nightly-2026-11-14-x86_64-unknown-linux-gnu-placed/ca: 403 {"error":{"kind":"denied","message":".cache/rusterpret/0.1.33-2-nightly-2026-11-14-x86_64-unknown-linux-gnu-placed/cargo/.global-cache is not a file this server …
  urteil:     gleich

Zeile 31: `rusterpret serve` in a copy of `research/2026-12-05-local-library/project`, then `curl http://127.0.0.1:8787/`, then `self.start + 1` changed to `self.start + 2` in `mylib/src/lib.rs`
  README:     `1`, and `2` at the next request, with the page untouched and without a restart; `cargo run` in the same project prints `1` and `2`
  ausgeführt: serve in Kopie von local-library, curl /, self.start + 1 -> + 2 in mylib/src/lib.rs, curl /; cargo run --offline in zweiter Kopie
  ergebnis:   200 1 ; 200 2 ; Seite unverändert, kein Neustart ; cargo run: 1 und 2
  urteil:     gleich

Zeile 32: `RUSTERPRET_TOKEN=my-secret rusterpret serve <copy of examples/site> --api`, then the four `curl` lines of the section "The HTTP API"
  README:     the answers shown there: the description of `/double`, `42` for `x=21`, the new file `triple.rs`, and `42` from `/triple?x=14`
  ausgeführt: RUSTERPRET_TOKEN=my-secret serve <Kopie von site> --api, die vier curl-Zeilen aus 'The HTTP API'
  ergebnis:   describe 200 {"page":"/double","kind":"program","file":"double.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"state":"ready","parameters":[{"name":"x","type":"i32","example":"7"}],"returns":"integer","content_type":"text/plain; charset=utf-8","library_functions":{"kept":975,"translated":1},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}} ; run 200 {"status":200,"content_type":"text/plain; charset=utf-8","headers":{"X-Rusterpret-Steps":"443","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"reused"},"body":"42","encoding":"utf-8","bytes":2,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}} ; write 200 {"file":"triple.rs","bytes":40,"created":true} ; /triple?x=14: 200 42
  anmerkung:  einzige Abweichung: library_functions.kept ist 975, das README zeigt 973; alles andere bytegleich. describe README: {"page":"/double","kind":"program","file":"double.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"state":"ready","parameters":[{"name":"x","type":"i32","example":"7"}],"returns":"integer","content_type":"text/plain; charset=utf-8","library_functions":{"kept":973,"translated":1},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
  urteil:     abweichend

Zeile 33: the first of these `curl` lines without the token, and with the token and `Origin: http://example.com`
  README:     status 401, and status 403
  ausgeführt: erste curl-Zeile ohne Token, und mit Token und Origin: http://example.com
  ergebnis:   401 {"error":{"kind":"unauthorized","message":"This interface needs the token of the server: Authorization: Bearer <token>." … ; 403 {"error":{"kind":"denied","message":"This interface answers only requests that are addressed to 127.0.0.1 or localhost a …
  urteil:     gleich

Zeile 34: with `--api`, a page that makes a symbolic link to a file of the folder and moves it
  README:     `Ok(())` for both, and the file read through the moved link
  ausgeführt: --api, Seite: symlink("about.html", "verweis.html"), fs::rename nach verschoben.html, read_to_string durch den Link
  ergebnis:   200 Ok(()) Ok(()) true ; verschoben.html ist Link=True
  urteil:     gleich

Zeile 35: with `--api`, a page that makes a link with the target `x/../about.html`
  README:     501 with the sentence about `..` in the target of a link, and no link was made
  ausgeführt: --api, Seite: symlink("x/../about.html", "schief.html")
  ergebnis:   501 rusterpret: runtime error in `run`: the program reached a link to "x/../about.html" with `..` in its target (a link a page makes leads down from its folder or names a place from the root, so that no move of the link or of a folder above it turns it out of the served folder), which is not supported y … ; Link angelegt=False
  urteil:     gleich

Zeile 36: with `--api`, `describe` and `run` through the HTTP API and `GET` of a page with an unused variable
  README:     both carry in `diagnostics` the warning `unused_variables` at line 2, column 9, of the preparation with version 1, and `run` the body `42`; `GET` answers `42` alone
  ausgeführt: --api, describe und run über die HTTP-API und GET einer Seite mit unbenutzter Variable
  ergebnis:   describe diagnostics [('unused_variables', 2, 9, 1)] ; run diagnostics [('unused_variables', 2, 9, 1)], body '42' ; GET 200 42
  urteil:     gleich

Zeile 37: `rusterpret mcp <copy of examples/site>`, asked by the official TypeScript client for MCP
  README:     eleven tools, three prompts, the files of the folder as resources, and `42` from the tool `run` for `/double` with `x=21`
  ausgeführt: rusterpret mcp <Kopie von site>, offizieller TypeScript-Client (SDK 1.32.2)
  ergebnis:   11 Tools, 3 Prompts ['new-page', 'fix-page', 'explain-page'], Ressourcen ['about.html', 'double.rs', 'favicon.svg', 'index.rs', 'manifest.webmanifest'], run /double x=21: '42'
  urteil:     gleich

Zeile 38: `rusterpret mcp <copy of examples/site> --port 8787`, then `curl 'http://127.0.0.1:8787/double?x=21'` while the client is connected
  README:     `42`, and the tool `about` names that address
  ausgeführt: rusterpret mcp <Kopie von site> --port 22561, curl /double?x=21 bei verbundenem Client
  ergebnis:   200 42 ; about: {"name": "rusterpret", "version": "0.1.33", "toolchain": "nightly-2026-11-14-x86_64-unknown-linux-gnu", "host": "x86_64-unknown-linux-gnu", "serving": "<tmp>/p17/work/mcp-port", "address": "http://127.0.0.1:22561/", "mode": "folder", "limits
  urteil:     gleich

Zeile 39: `rusterpret mcp <copy of examples/site> --port 0`, asked over standard input
  README:     the tool `about` names a port the system picked; `/double?x=21` answers `42` with `Host` `127.0.0.1:<port>` and `localhost:<port>`, and 403 with `Host: rebound.example`; `tools/list` gives `run`, `get` and `evaluate` `readOnlyHint` false
  ausgeführt: rusterpret mcp <Kopie von site> --port 0 über stdin
  ergebnis:   about-Port 42591 ; Host 127.0.0.1:42591: 200 42 ; Host localhost:42591: 200 42 ; Host rebound.example: 403 While its interface for programs is on, this server answers only requests addressed to 127.0.0.1:425 … ; readOnlyHint {'about': True, 'pages': True, 'describe': True, 'run': False, 'get': False, 'evaluate': False, 'read': True, 'write': False, 'move': False, 'remove': False, 'log': True}
  urteil:     gleich

Zeile 40: the same with `--port <port> --host rebound.example`
  README:     `42` with `Host: rebound.example`, 403 with `Host: other.example`
  ausgeführt: rusterpret mcp <Kopie von site> --port 22562 --host rebound.example
  ergebnis:   Host rebound.example: 200 42 ; Host other.example: 403 While its interface for programs is on, this server answers only requests addressed to 127.0.0.1:225 …
  urteil:     gleich

Zeile 41: `rusterpret serve <copy of examples/site> --api`, then `GET /about.html` with `Host: rebound.example`
  README:     403, and 200 with the address of the server; without `--api` 200 under any name; `--host` without `--api` ends with the usage and exit code 2
  ausgeführt: serve <Kopie von site> --api, GET /about.html mit Host rebound.example und mit eigener Adresse; ohne --api mit Host irgendwas.example; --host ohne --api
  ergebnis:   403 While its interface for programs is on, this server answers only requests addressed to 127.0.0.1:225 … ; 200 ; ohne --api 200 ; --host ohne --api: Exitcode 2, usage ausgegeben=True
  urteil:     gleich

Zeile 42: `claude plugin validate ./claude-plugin` and `claude plugin validate .` with Claude Code 2.1.332
  README:     `✔ Validation passed` for both, and "These checks found nothing to report" for the plugin
  ausgeführt: claude plugin validate ./claude-plugin und claude plugin validate . (Kopie), Claude Code 2.1.332 (Claude Code)
  ergebnis:   Exit 0: Validating plugin manifest: <tmp>/p17/work/plugin/claude-plugin/.claude-plugin/plugin.json Provides: ❯ mcpServers: rusterpret stdio rusterpret ["mcp","${CLAUDE_PROJECT_DIR}","--port","0"] ❯ skills: rusterpret:preview-rust-page Hosts not read for: mcpServers (1), skills (1) Plugin directory checks for <tmp>/p17/work/plugin/claude-plugin. The plugin directory is the catalog that plugins are submitte ; Exit 0: Validating marketplace manifest: <tmp>/p17/work/plugin/.claude-plugin/marketplace.json ✔ Validation passed
  urteil:     gleich

Zeile 43: `mcp-publisher validate server.json` of the MCP Registry, version 1.8.33
  README:     `server.json is valid`
  ausgeführt: mcp-publisher validate server.json (Kopie), mcp-publisher 1.8.33 (commit: 1a952c8e0c
  ergebnis:   Exit 0: Validating against https://registry.modelcontextprotocol.io... ✅ server.json is valid
  anmerkung:  mcp-publisher validate fragt https://registry.modelcontextprotocol.io ab (Netzzugriff, nichts heruntergeladen außer der Prüfantwort); Werkzeug aus <tmp>-Ordner bf7b6f92…/registry-publish.puLLdR/tool, HOME auf einen leeren Ordner gesetzt
  urteil:     gleich

Zeile 44: the command line of the entry for the MCP Registry, asked over standard input: `rusterpret mcp <copy of examples/site> --port 0`, and `rusterpret mcp . --port=0` in that folder
  README:     both times `about` names the folder and an address with a port the system picked, and `/double?x=21` answers `42`; `rusterpret serve <copy of examples/site> --api=true` ends with the usage and exit code 2
  ausgeführt: rusterpret mcp <Kopie von site> --port 0 und rusterpret mcp . --port=0 im Ordner, über stdin; serve <Kopie> --api=true
  ergebnis:   mcp <Kopie> --port 0: about nennt Ordner=True, Port 39589, /double?x=21 -> 42 ; mcp . --port=0: about nennt Ordner=True, Port 44305, /double?x=21 -> 42 ; --api=true: Exitcode 2, usage=True
  urteil:     gleich

Zeile 45: the two commands of the section "Use with Codex or Claude Code"
  README:     not on the Linux test machine, where neither client has a login. They ran on a MacBook, as that section says
  urteil:     ausgelassen: das README sagt selbst, dass diese Zeile nicht auf der Linux-Testmaschine läuft

Zeile 46: opening the address in a browser, editing the file, reloading
  README:     not repeated since 0.0.1, because the browser of the test machine may not open local addresses. Last run with 0.0.1 on a Mac
  urteil:     ausgelassen: das README sagt selbst, dass diese Zeile nicht auf der Linux-Testmaschine läuft

Zeile 47: `rusterpret playground`, then the four `curl` lines of the section "A playground in the browser"
  README:     the answers shown there: a session with its preview, the description of its page, `303` with the address of the preview, and A-102 as done
  ausgeführt: rusterpret playground --port 22563 --preview-port 22564, dann die vier curl-Zeilen
  ergebnis:   Start: rusterpret 0.1.33 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in <tmp>/p17/work/playground/rusterpr ; session 200 Felder ['file', 'idle_seconds', 'isolation', 'preview', 'session'] idle 600 isolation none ; describe 200 {"page":"/","kind":"program","file":"index.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"form":{"parameters":[{"name":"id","type":"&str","example":"text"}],"returns":"response"},"state":"ready","parameters":[],"returns":"response","content_type":"text/html; charset=utf-8","library_functions":{"kept":975,"translated":250},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}} ; POST id=A-102: 303 Location /.rusterpret/preview/102abfc62ab84d6a122eec1f7f4bec5f/ ; Zeile: <li><strong>A-102</strong> Rechnung senden: erledigt</li>
  anmerkung:  einzige Abweichung: library_functions.kept ist 975, das README zeigt 973; alles andere bytegleich. describe README: {"page":"/","kind":"program","file":"index.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"form":{"parameters":[{"name":"id","type":"&str","example":"text"}],"returns":"response"},"state":"ready","parameters":[],"returns":"response","content_type":"text/html; charset=utf-8","library_functions":{"kept":973,"translated":250},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
  urteil:     abweichend

Zeile 48: in that session `read` and `write` through the API, with `"Erledigt"` changed to `"Abhaken"`, then `GET` of the preview
  README:     two buttons "Abhaken", none "Erledigt", and A-102 still done
  ausgeführt: read und write von index.rs über die API der Sitzung, "Erledigt" -> "Abhaken", GET der Vorschau
  ergebnis:   read 200, write 200 {"file":"index.rs","bytes":3486,"created":false} ; Knöpfe Abhaken 2, Erledigt 0, erledigt ['A-102']
  urteil:     gleich

Zeile 49: a second `POST` to `/.rusterpret/playground/session`, then `GET` of its preview
  README:     three buttons "Erledigt" and no case done
  ausgeführt: zweiter POST /.rusterpret/playground/session, GET seiner Vorschau
  ergebnis:   200 ; Knöpfe Erledigt 3, erledigt []
  urteil:     gleich

Zeile 50: `POST /.rusterpret/playground/reset` with the first session
  README:     the old preview answers 404 and the old session 401, and the new preview shows three buttons "Erledigt" and no case done
  ausgeführt: POST /.rusterpret/playground/reset mit der ersten Sitzung
  ergebnis:   reset 200 ; alte Vorschau 404 ; alte Sitzung 401 ; neue Vorschau Knöpfe Erledigt 3, erledigt []
  urteil:     gleich

Zeile 51: a page with a type error written into a session, then `GET` of the preview
  README:     500 with `X-Rusterpret-Error: diagnostic` and `error[E0308]: mismatched types`
  ausgeführt: Seite mit Typfehler in eine Sitzung geschrieben, GET der Vorschau
  ergebnis:   500 X-Rusterpret-Error: diagnostic ; E0308 im Körper=True
  urteil:     gleich

Zeile 52: `GET /` and `GET /about` at the port of the previews, and a preview asked for at the port of the editor
  README:     404 each
  ausgeführt: GET / und GET /about am Port der Vorschauen, Vorschau am Port des Editors
  ergebnis:   404, 404, 404
  urteil:     gleich

Zeile 53: `POST` to `/.rusterpret/playground/session` with `Origin: http://example.com`, and with `Host: example.com`
  README:     403 each
  ausgeführt: POST /.rusterpret/playground/session mit Origin: http://example.com und mit Host: example.com
  ergebnis:   403 {"error":{"kind":"denied","message":"This playground answers only requests that come from its own pa … ; 403 This playground answers at http://127.0.0.1:22563/ only, and this request asked for example.com. To  …
  urteil:     gleich

Zeile 54: `rusterpret playground --sessions 1`, then two sessions
  README:     the second answers 503 with the kind `busy`
  ausgeführt: rusterpret playground --sessions 1, zwei Sitzungen
  ergebnis:   erste 200 ; zweite 503 {"error":{"kind":"busy","message":"All 1 sessions of this playground are in use. A session ends after 600 s without use, so try again in a while."}}
  urteil:     gleich

Zeile 55: `rusterpret playground --idle 2`, a session, and its preview at once and after 3.5 seconds
  README:     200, then 404
  ausgeführt: rusterpret playground --idle 2, eine Sitzung, Vorschau sofort und nach 3,5 s
  ergebnis:   200, dann 404
  urteil:     gleich

Zeile 56: `rusterpret playground --one-address`, a session and its preview
  README:     the preview is the relative address `.rusterpret/preview/<key>/`, and its answer carries `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'`
  ausgeführt: rusterpret playground --one-address, eine Sitzung und ihre Vorschau
  ergebnis:   preview .rusterpret/preview/400f…/ ; 200 Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'
  urteil:     gleich

Zeile 57: `node tests/playground/page.mjs`, which runs the script of the page against two real playgrounds and a stand-in for the document
  README:     40 checks passed
  ausgeführt: node tests/playground/page.mjs <Programm> <Cache> (Kopie mit src/playground/app.js)
  ergebnis:   Exit 0: 40 checks of the page, 0 failed
  urteil:     gleich

Zeile 58: the page of the playground in a browser
  README:     not on the Linux test machine, which has no browser for it. The checking agent opened it in Chromium 158 on macOS 27.0.1 on the code of 0.1.13, commit `aa1e014`: 19 checks of a visitor and 2 of the browser's history passed. The files of the page did not change after 0.1.13
  urteil:     ausgelassen: das README sagt selbst, dass diese Zeile nicht auf der Linux-Testmaschine läuft

Zeile 59: a session in a virtual machine (`--machine`, `--kernel`, `--image`)
  README:     not run. The Linux test machine has no access to `/dev/kvm`. A test starts the playground with a stand-in for Firecracker and checks the plan of the machine and the way to its socket
  urteil:     ausgelassen: das README sagt selbst, dass diese Zeile nicht auf der Linux-Testmaschine läuft

Zeile 60: `cargo test`
  README:     365 tests passed, 7 ignored: the benchmark, the endurance run, the four tests of the cold start and a helper the tests start as a process of their own
  urteil:     ausgelassen: Testlauf des Release-Verfahrens (cargo test, testctl full, measure.py); der koordinierende Thread lässt die Suite im Worktree wt34 gerade selbst laufen, ein Doppellauf hätte nur die Last verdoppelt und die Messungen verfälscht

Zeile 61: `RUSTERPRET_TARGET=aarch64-apple-darwin cargo test`, which runs every test with the standard library of macOS on Apple Silicon, interpreted on Linux
  README:     every test passed except two that are left out on purpose: one compares vector code of x86_64, and one compares the arguments of a local library with `cargo check -v` for that target, for which the toolchain of the host has no standard library
  urteil:     ausgelassen: Testlauf des Release-Verfahrens (cargo test, testctl full, measure.py); der koordinierende Thread lässt die Suite im Worktree wt34 gerade selbst laufen, ein Doppellauf hätte nur die Last verdoppelt und die Messungen verfälscht

Zeile 62: `uv run --no-project measure.py <results> <program of 0.1.23> <port> benchmarks pause pages interface playground crates install`, which runs `cargo test --release --test acceptance benchmark -- --ignored --nocapture` six times and a fresh installation three times
  README:     the measurements in `BENCHMARKS.md`
  urteil:     ausgelassen: Testlauf des Release-Verfahrens (cargo test, testctl full, measure.py); der koordinierende Thread lässt die Suite im Worktree wt34 gerade selbst laufen, ein Doppellauf hätte nur die Last verdoppelt und die Messungen verfälscht

Zeile 63: `RUSTERPRET_REFERENCE=<folder with the TypeScript SDK for MCP> uv run --no-project testctl.py full`
  README:     format, lint, the fuzz package, tests, the check with the reference client, deep random run, three minutes of fuzzing for each of the four targets, the cold start and package passed
  urteil:     ausgelassen: Testlauf des Release-Verfahrens (cargo test, testctl full, measure.py); der koordinierende Thread lässt die Suite im Worktree wt34 gerade selbst laufen, ein Doppellauf hätte nur die Last verdoppelt und die Messungen verfälscht

