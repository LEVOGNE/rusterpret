from pathlib import Path
import re
import sys

d = Path(sys.argv[1])
r = d / "raw"
def read(name):
    return (r / name).read_text().strip()

def summary(name):
    return next(line for line in read(name).splitlines() if line.startswith("test result:"))

def fence(text):
    return f"```text\n{text}\n```"

version = read("version.log")
binary_sha = read("binary-sha256.log").split()[0]
assert re.fullmatch(r"[a-f0-9]{64}", binary_sha)
assert read("exact.exit") == read("unix-recheck.exit") == read("redo.exit") == "0"
exact_pids = [line.split()[0] for line in read("exact.binds").splitlines()]
exact_samples = [pid for pid in exact_pids if (r / f"{pid}.status").exists()]
assert len(exact_samples) == 4
for pid in exact_samples:
    assert read(f"{pid}.status") == "0"
    assert sum(line.startswith("f") for line in read(f"{pid}.out").splitlines()) == 8

text = f"""# Rusterpret 0.1.45 auf macOS

Geprüfter Kandidat ist `dev-0.1.45` bei `e27d2df0eac630728143d821eb93dc057a1a2036`. Der private Checkout blieb sauber. Der Testlauf lief nativ auf macOS 27.3 arm64 mit der in `rust-toolchain.toml` gepinnten Toolchain `nightly-2026-11-14`.

## P33 und W6

{fence(summary("exact.log"))}

Cargo-Exit 0. P33 bestätigte für 64, 256, 1024 und 4096 die Grenze `interpretiert ≤ min(nativ, 1021) ≤ interpretiert + gehalten` und bei 4096 genau 1021. Die vier `lsof`-Aufrufe lieferten jeweils acht numerische Deskriptoren und Exit 0. W6 bestätigte bei x=11 HTTP 500, Schrittlimit und leere Ausgabe. Dazu kamen die übrigen regulären Schritt-, Speicher- und Rekursionsfälle. Der separate Eingriff in den Ausgabepuffer war gefiltert.

## Gruppierte Acceptance-Suite

Die Bilanz zählt jeden gelisteten Test einmal. Sie verwendet für 01–18 den vollständigen Neulauf und für 19–69 den Lauf mit bereits korrigiertem Starter. Die Gruppen liefen mit `cargo test --locked --test acceptance` im Debug-Profil und jeweils bis zu acht exakten Namen seriell. Die zusätzlich gezielten Einzelprüfungen stehen außerhalb der Gruppenbilanz.

{fence(read("gruppenbilanz.txt"))}

`rohausgaben/testausfuehrung.tsv` führt pro Test den Cargo-Status, die tatsächliche Abdeckung und jeden protokollierten Ausschlussgrund. Die zugehörigen Gate-Zeilen und Cargo-Ausgaben stehen in den Gruppenprotokollen. `rohausgaben/filters.tsv` nennt die vollständig ausgefilterten Tests samt Grund. Zwei nur unter Linux kompilierte Fälle fehlen im macOS-Inventar, `a_limit_of_memory_the_system_refuses_ends_the_start_and_no_server_runs_without_it` und `a_library_named_for_the_loader_under_env_of_a_project_is_loaded_into_no_process`.

## Korrektur des Teststarters

Der erste Lauf von Gruppe 15 meldete beim Unix-Socket-Hilfslistener `PermissionError: [Errno 13] Permission denied`. Der ursprüngliche Starter ließ IPv4-Loopback zu. Der korrigierte Starter akzeptiert auch lokale Unix-Socket-Dateien im privaten Prüfordner. Eine Positivprobe zeigte, dass der Python-Helfer dort binden und lauschen kann. Für IP-Sockets blieb der Bereich 23040–23059 auf 127.0.0.1 fest.

{fence(summary("unix-recheck.log"))}

Die gezielte Wiederholung hatte Exit 0. Geräte und FIFO-Fälle blieben per Gate ausgeschaltet. Gruppen 01–18 waren vor dem Wechsel gestartet und wurden vollständig unter dem korrigierten Starter wiederholt. Beide Sätze von Rohausgaben liegen bei. Die unveränderten Quelltests und der Produktstand blieben erhalten.

## Installation und Schlussprüfung

`cargo install --locked --path .` lief mit eigenem Installations-Root und privatem Cargo-Cache. Das installierte Binary meldete `{version}`.

Binary SHA-256 `{binary_sha}`.

{fence(read("ports-end.log"))}

Der Starterbeleg, das Testinventar, die vollständigen Cargo-Summaries und die Schlussprüfung des Checkouts sind in den anonymisierten Rohausgaben enthalten.
"""
(d / "BERICHT.md").write_text(text)
