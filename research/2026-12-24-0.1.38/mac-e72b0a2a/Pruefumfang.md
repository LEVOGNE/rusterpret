Der isolierte Checkout enthält den Commit e72b0a2ac75fce0357f3fa56890d423683755199 aus dev-0.1.38. Das Delta gegen da3e229c3098c5ea1a22dae0de513edd2ba29c3a betrifft src/main.rs, tests/acceptance.rs und testctl.py. Die Änderungen an den Prüffällen betreffen Überlaufprofile, Profilwechsel, dynamische Methodenaufrufe und den separaten Zufallsvergleich. Cargo.toml nennt im Entwicklungsstand weiterhin 0.1.37.

Der Runner verwendet die Gates aus Gates.txt. Ground::runs wertet die erste ausgeschaltete Kategorie aus und protokolliert den Rücksprung. Die beiden Include-Rennfälle prüfen ihre Kategorien bereits am Testanfang. Die betreffenden Testkörper und die übrigen ausgeschalteten Sicherheitsproben gehören nicht zum Prüfergebnis. Die tatsächlichen Rücksprünge stehen in Skipzeilen.tsv. Beim Konfigurations-Snapshot überspringt der Originaltest auf Apple den Teilfall list ohne Logzeile.

Der Festporttest startet den Server über den gleichen Runner wie die Originaltests. Der Runner begrenzt TCP-Bindungen auf Loopback und 21940 bis 21959. Der private Cargo-Zielordner und der Cache liegen unter dem Thread-Tempordner. Die Originaltests verwenden zusätzlich einen eigenen Cache im privaten Cargo-Zielordner. Die native Cargo-Probe kontrolliert Argumentübergabe und Exitcode. Beide Target-Overrides sind ungesetzt.

Befehle im privaten Checkout:
```
RUSTERPRET_CASES=100 RUSTERPRET_SEED=20261224 cargo test --locked --test acceptance deep_random_overflow_checks -- --ignored --nocapture
cargo test --locked -- --show-output
```

Der Runner erfasst die ursprünglichen HTTP-Antworten mit Prozessnummer und die stdout-Ausgabe der nativen Cargo-Programme. Antworten.jsonl enthält die zugeordneten Aufrufe. Die Originaltests vergleichen Panics als Text „panic“ mit HTTP 500. In einer begründet abgelehnten Lage ruft der Originaltest Cargo nicht auf. Inventar.tsv zählt pro Testname einmal. Der separate Zufallslauf ist im regulären Inventar als ignoriert geführt. Hostabhängige alternative Erwartungen werden am nativen Ziel ausgewertet.
