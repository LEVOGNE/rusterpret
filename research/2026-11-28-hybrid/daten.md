# Experimentdaten (2026-11-28, MacBook Pro M5 Max, Last ca. 2,1–2,6)

## E0 Vollständigkeit der Mischform
- user.rs (struct, enum, Vec, HashMap, Closures, Iteratoren, {:?}, Probe-Crate): 384 Instanzen, 291 interpretierbar (9 Nutzercode), 30 nativ, 26 Intrinsics, 4 fremde Funktionen (Allocator), 2 virtuell, 2 Funktionszeiger, 0 Lücken. Analyse 65 ms.
- user2.rs (serde derive + serde_json von crates.io): 517 Instanzen, 406 interpretierbar, 35 nativ, 14 Intrinsics, 4 fremd, 1 Konstruktor (Value::Number), 0 Lücken. Analyse 82 ms.
- Aufrufkonventionen: nur direct, pair, indirect, ignore. Kein cast.
- Layout probe::Card: 32 Bytes, Ausrichtung 8, title bei 0, votes bei 24.

## E1 Native Aufrufe
- shout(String)->String, total(Vec<i32>)->i32, words(&str)->Vec<String>, render(&Card)->String: alle richtig.
- 800.000 Aufrufe, 111 ns pro Aufruf inkl. Arbeit, Speicher 2,7 -> 3,1 MB (kein Leck).
- Gemeinsame libstd.dylib nötig: Rusterpret-Server enthält std statisch in librustc_driver, deshalb Arbeiter als eigener Prozess.

## E2 Rückrufe und Panics
- fn-Zeiger, dyn Debug (Vtable: drop, size, align, fmt), dyn FnMut (drop, size, align, call_once, call_mut): alle richtig.
- Panic in nativem Code und im Rückruf quer durch native Rahmen: abgefangen, Meldung erhalten, Arbeiter läuft weiter.
- 300.000 Aufrufe mit Rückruf: 63 ns pro Aufruf. 40.000 Panics: 12,9 us pro Panic. Kein Leck.

## E3 Geschwindigkeit (Median aus 15 Läufen)
| Programm | nativ | Node 24 | Python 3.14 | Rusterpret heute | B getypt | D Byte-Speicher | E verschmolzen |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fib(27) | 0,26–0,53 ms | 1,18 ms | 14,6–14,8 ms | 20,7 ms | 7,0 ms | 7,1–7,2 ms | 5,0 ms |
| Schleife 1 Mio. | 0,22 ms | 0,32 ms | 15,9 ms | ca. 17 ms | 4,8–4,9 ms | 5,3 ms | 3,2–4,7 ms |

## E4 Stufenweise Ausführung (Seite nativ bauen, Abhängigkeiten schon gebaut)
| Seite | -O0 | -O1 | -O2 | -O3 |
| --- | --- | --- | --- | --- |
| user.rs (struct, Vec, HashMap, Probe) | 111 ms | 156 ms | 171 ms | 171 ms |
| user2.rs (serde derive, serde_json) | 120 ms | 239 ms | – | 267 ms |
- Fehler unterwegs: zuerst als cdylib gemessen (80–87 ms), die Dateien waren leer, weil cdylib nur extern "C" exportiert. Mit dylib wiederholt.
- Frisch gebaute Seite laden (dlopen): 9–22 ms. Seitenaufruf nativ: 0,58 us (user.rs), 0,53 us (serde JSON hin und zurück), 1,36 us bei -O0.

## E5 Antwortzeit pro Änderung im selben Prozess
| Programm | Frontend + MIR (Median) | + Durchlauf durch alle Bibliotheksfunktionen (ohne nm) |
| --- | --- | --- |
| user3.rs | 4,3 ms | – |
| user.rs | 7,8 ms | ca. 10 ms (384 Instanzen) |
| user2.rs (serde) | 10,4 ms | ca. 15 ms (517 Instanzen) |
- Erster Lauf im Prozess 14–17 ms. nm auf libstd kostet 25 ms und gehört einmal an den Start, nicht in jede Änderung.
- Frontend als eigener Prozess (rustc --emit=metadata): 39–42 ms.

## E6 Vollständigkeit im Großen (user4.rs: BTreeMap, Rc<RefCell>, Box<dyn Trait>, Formatbreiten, Unicode, ?, Datei, Zeit, Thread, regex)
- 1201 Instanzen, 917 interpretierbar (23 Nutzercode), 75 nativ, 36 Intrinsics (neu: atomics, catch_unwind, cttz, is_val_statically_known), 4 fremd, 7 virtuell, 5 Funktionszeiger, 1 Konstruktor, 0 Lücken. Analyse als Prozess 102 ms.
- Datei, Zeit, Threads laufen über native std-Funktionen (fs::read_to_string::inner, Instant::now, Thread::new). Kein Systemaufruf im Interpreter nötig.
- Entwurfspunkte: thread::spawn startet interpretierte Closures in neuen OS-Threads (Interpreter pro Thread). Vtables aus nativem Code (regex Strategy) verlangen eine Adresstabelle: nativer Code oder Sprungstück.

## E7 Neustart eines Arbeiters
- Neuer Prozess mit libstd + serde-Bibliothek + 10.001 Seitenaufrufen: 11,8–14,1 ms (Median 12,0). Ohne die Aufrufe (ca. 5 ms) und Messaufwand (leerer Prozess 5,5 ms): wenige Millisekunden.

## E8 Name
- crates.io: rusti vergeben (Download-Werkzeug, 2019, 8.066 Downloads). GitHub: murarth/rusti, Rust-REPL, 1.320 Sterne, archiviert 2019.
- Vergeben: rustie, rustli, rustin, rustive. Frei: rusti-engine, liverust, rusterpret, rustvm, rustlet.
- Gewählt: Crate und Befehl rusterpret.

## E9 Befehlssatz (Zählung über alle interpretierten Funktionen von user, user2, user3, user4)
- Speicherformen der Locals: Scalar 16.873, ScalarPair 3.347, Memory 4.349, SimdVector 138.
- Typen: Referenz 5.865, struct/enum 5.661, Rohzeiger 3.477, usize 3.208, unit 1.862, bool 1.462, isize 829, u64 549, tuple 396, closure 210, u8 173, u32 142, i32 122, array 88, fn pointer 84, i64 58, u16 40, char 28, f64 25, i8 25, pattern types 95.
- Werte: copy 3.109, Aggregate Adt 2.027, const 2.012, Transmute 1.819, move 1.399, Ref Shared 957, PtrToPtr 985, discriminant 720, Offset 457, RawPtr Const 342, Add 339, IntToInt 334, PtrMetadata 334, Eq 314, Sub 269, Lt 218, Tuple 221, Aggregate RawPtr 185, Unsize 157, BitOr 144, BitAnd 141, Shl 131, Gt 130, Le 159, … dazu Div, Rem, Shr, BitXor, Ne, Ge, Cmp, Neg, Not, Unchecked- und WithOverflow-Varianten, IntToFloat, BoxDerefTransmute, ReifyFnPointer, ClosureFnPointer, PointerExposeProvenance, Repeat.
- Anweisungen: StorageLive/Dead, assume 123, copy_nonoverlapping 77. Zugriffspfade: Deref 462, Field 528, Downcast 2.
- Sprünge: Call 3.447, Goto 3.020, SwitchInt 2.676, Return 1.625, Drop 1.023, UnwindResume 332, Unreachable 318, Assert 62.
- Größte Funktionen: join_generic_copy 180 Blöcke, VecDeque::wrap_copy 152, run (user4) 136.
- Folgerung: Ohne echtes Speichermodell mit Zeigern geht es nicht. Der Befehlssatz ist endlich und überschaubar (rund 60 Bausteine plus rund 40 Intrinsics).

## E10 Mini-Interpreter mit echtem Byte-Speichermodell (Prototyp, ca. 900 Zeilen)
Bauweise: interpretiert instance_mir direkt (auch das optimierte MIR von std und Crates), Locals im Layout des Compilers, Zeiger sind echte Adressen, Enums mit direkter und Nischen-Kodierung, Konstanten samt eingebetteter Zeiger, Drop-Glue, Intrinsics, native Aufrufe über fn_abi.
| Programm | Ergebnis interpretiert | nativ | Schritte | interpretierte / native Aufrufe | Zeit (Median) |
| --- | --- | --- | --- | --- | --- |
| user5: Vec::push, Slice-Iterator, String::from | 105 (x=10), 54 (x=7) | gleich | 1.574 | 50 / 7 | 0,8 ms |
| user6: format!, probe::shout/words/render/total, vec! | 126123 | 126123 | 817 | 48 / 21 | 0,5 ms |
| user8: serde_json::to_string (Prüfsumme) | 4276882 | 4276882 | 11.603 | 489 / 36 | 8,1 ms |
| user7: serde derive, to_string + from_str | 42071 | 42071 | 11.048 | 541 / 48 | 8,6 ms |
Unterwegs ergänzt (jeweils am echten Halt erkannt): BoxDerefTransmute, Subslice, compare_bytes, integer_min/max, Ganzzahl-Intrinsics, Funktionszeiger auf native Funktionen.
Fehler von mir: Nach nativen Aufrufen und Intrinsics wurde der Anweisungszähler nicht zurückgesetzt; der Folgeblock lief ohne seine Anweisungen. Gefunden über falsches JSON ("         1"), Eingrenzung per Prüfsumme, Aufrufverfolgung und MIR-Ausgabe. user5/user6 waren vorher nur zufällig richtig.
Noch nicht im Prototyp: Vtables für interpretierte Typen (dyn Trait), Sprungstücke für Rückrufe aus nativem Code, Floats, Threads, Panics im Interpreter, Geschwindigkeit (der Prototyp fragt Layouts bei jedem Schritt neu ab).

### E10b dyn Trait und Rückrufe im Mini-Interpreter
| Programm | interpretiert | nativ | Schritte | interpretierte / native Aufrufe | Zeit (Median) |
| --- | --- | --- | --- | --- | --- |
| user10: Box<dyn Shape> mit Standardmethode, derive(Debug) per format!, fn-Zeiger und &mut dyn FnMut an native Crate, &dyn Debug an native Crate | 63143204 | 63143204 | 1.547 | 80 / 32 | 1,0 ms |
- Vtables baut der Interpreter selbst nach vtable_entries. Interpretierte Methoden bekommen echte, aufrufbare Sprungstücke (Pool von 32), native Methoden ihre echte Adresse.
- Ruft nativer Code ein Sprungstück, betritt es den Interpreter erneut (verschachtelt). Ruft der Interpreter selbst über ein Sprungstück, erkennt er die Adresse und interpretiert direkt.
- Beobachtete Verschachtelung: format_inner (nativ) -> <Level as Debug>::fmt (interpretiert) -> debug_struct_field2_finish (nativ) -> <&String as Debug>::fmt (interpretiert).
- dyn-Drops laufen wie in der Codegenerierung über Eintrag 0 der Vtable.
- Geschwindigkeit des Prototyps: etwa 0,6 us pro MIR-Schritt, weil er Layouts und Instanzen bei jedem Schritt neu abfragt. Die Bauweise aus E3 (vorbereiteter, getypter Code) liegt bei etwa 1 ns pro Befehl.

## E11 Falscher Code: Panics mit Position (Mini-Interpreter gegen natives Rust)
| Fall | natives Rust | Mini-Interpreter |
| --- | --- | --- |
| values[x as usize + 5] | user11.rs:4:20: index out of bounds: the len is 3 but the index is 6 | identisch |
| None.unwrap() | user11.rs:5:26: called `Option::unwrap()` on a `None` value | identisch (Text im Prototyp abgebildet, siehe unten) |
| "abc".parse::<i32>().unwrap() | user11.rs:6:35: called `Result::unwrap()` on an `Err` value: ParseIntError { kind: InvalidDigit } | Position identisch, Fehlerwert fehlt |
| checked_div(0).expect("teilen durch null") | user11.rs:7:31: teilen durch null | identisch |
| x * i32::MAX | user11.rs:8:14: attempt to multiply with overflow | identisch |
| panic!("eigener Fehler bei x = {x}") | user11.rs:9:14: eigener Fehler bei x = 6 | identisch |
- Umgesetzt: versteckte Aufrufer-Position für #[track_caller] (caller_location_span, span_as_caller_location, fn_span des Aufrufs), Übergabe nativ und interpretiert, Intrinsic caller_location, Erkennung nie zurückkehrender nativer Funktionen, Meldungstexte im Wortlaut von Rust.
- Grenze des Prototyps: Er läuft im Prozess des Compilers mit einer anderen Kopie der std und kann eine native Panic nicht selbst ausführen und fangen. Im Arbeiterdesign (gemeinsame libstd, E2) wird die native Panic ausgeführt und gefangen; Text und Fehlerwert kommen dann vollständig mit.
- Fehler von mir unterwegs: Panic-Erkennung stand hinter der Prüfung auf ein Sprungziel (nie zurückkehrende Aufrufe haben keins); Spalte zunächst aus dem Ausdruck statt aus fn_span; leeres Feld von Location als ":0" ausgegeben.

## E12 Cranelift (Messung 2026-11-28 12:10, Last ca. 2,4–3,1, Median aus 15 Läufen, drei Durchgänge)
### A: eigener Befehlscode -> Cranelift 0.137.1 im Prozess (jit/, Rohdaten e12a.txt)
| Programm | nativ LLVM release | nativ LLVM mit Prüfungen | Interpreter B | Interpreter E | JIT mit Prüfungen | JIT ohne Prüfungen | Übersetzen |
| --- | --- | --- | --- | --- | --- | --- | --- |
| fib(27) | 0,28 ms | 0,76–0,80 ms | 6,9–7,0 ms | 5,0–5,3 ms | 0,91–0,93 ms | 0,91–0,92 ms | 59–72 us |
| Schleife 1 Mio. | 0,23 ms | 0,23–0,25 ms | 4,8–4,9 ms | 3,9–4,6 ms | 0,54–0,70 ms | 0,23 ms (speed) | 29–50 us |
- Prüfungen: Überlauf (sadd/ssub_overflow), Schrittgrenze 100 Mio., Tiefe 1.000. Fehlerfälle Überlauf, Endlosschleife, Endlosrekursion liefern im JIT dieselben Fehler wie Interpreter B.
- Schrittzähler im Register statt im Speicher: fib speed 1,20 -> 0,91–0,93 ms, Schleife 0,70 -> 0,54 ms (schwankt bis 0,70).
- LLVM mit denselben Prüfungen hebt die Schrittprüfung aus der Schleife (0,24 ms), Cranelift nicht. Bei fib liegt der Abstand JIT zu LLVM mit Prüfungen bei Faktor 1,2; LLVM ohne Prüfungen ist 3,2-mal schneller als der JIT.
- Maschinencode 76–380 Bytes. Übersetzungszeit gilt für diese kleinen Programme, nicht für eine ganze Seite.
### B: ganze Seiten mit rustc und Cranelift-Backend (Komponente rustc-codegen-cranelift, e12b.sh, Rohdaten e12b.txt)
| Seite | LLVM -O0 | LLVM -O3 | Cranelift -O0 | Cranelift -O3 |
| --- | --- | --- | --- | --- |
| user.rs bauen | 104 ms | 162 ms | 100 ms | 102 ms |
| user.rs Aufruf | 1,39 us | 0,59 us | 1,60 us | 1,43 us |
| user2.rs (serde) bauen | 108 ms | 266 ms | 105 ms | 111 ms |
| user2.rs Aufruf | 1,89 us | 0,52 us | 2,04 us | 1,67 us |
- Alle acht Seiten liefern dasselbe Ergebnis wie zuvor.
- Zerlegung user2.rs (-Ztime-passes): Linker 38–42 ms, Metadaten der dylib 16–22 ms, Codegen bei -O0 10–25 ms, LLVM -O3 zusätzlich ca. 180 ms. Cranelift spart beim Seitenbau fast nichts, weil Linker und Metadaten den Großteil ausmachen.
- Erstes Laden einer neu gebauten dylib 8–23 ms (einmal 3 s beim allerersten Lauf), erneutes Laden derselben Datei 0,3 ms: die Kosten liegen bei der Prüfung neuer Dateien durch macOS.
- Folgerung: Die mittlere Stufe gehört als JIT in den Arbeiterprozess (kein Linker, keine Metadaten, Mikrosekunden). LLVM -O3 im Hintergrund bleibt die schnellste Stufe.

## E13 Namen (crates.io, 2026-11-28)
- Vergeben: irust (IRust, Rust-REPL, 1.77.0, ca. 319.000 Downloads, aktiv), rustint (RGB-Farben), rint, rsint, rsi, rui, rux, rsrun, rustr, oxi, rusk.
- Frei auf crates.io: inpruster, inprust (beide auch ohne GitHub-Repository dieses Namens), rusint, rustip, rinterp, rli, rlive, rustlet.
