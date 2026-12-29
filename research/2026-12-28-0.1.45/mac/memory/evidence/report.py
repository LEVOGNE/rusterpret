#!/usr/bin/env python3
"""Build a Markdown report plus a per-process CSV from a completed measurement."""
import csv
from datetime import datetime
import json
from pathlib import Path
import statistics

OUT = Path(__file__).resolve().parent

def read(path):
    return json.loads(path.read_text())


def time_seconds(value):
    seconds = 0.0
    for part in value.split(":"):
        seconds = seconds * 60 + float(part)
    return seconds


def parallel_cpu(telemetry, host):
    """Approximate mean CPU busy outside the measured server process group."""
    if len(host) < 2:
        return None
    wall = lambda entry: datetime.fromisoformat(entry["at"]).timestamp()
    selected = [s for s in telemetry if "processes" in s and len(s["processes"]) == 5]
    if len(selected) < 2:
        return None
    start, end = selected[0], selected[-1]
    near = lambda item: min(host, key=lambda x: abs(wall(x)-wall(item)))
    before, after = near(start), near(end)
    elapsed = wall(end)-wall(start)
    if elapsed < 20 or set(start["processes"]) != set(end["processes"]):
        return None
    ticks = [y-x for x,y in zip(before["ticks_user_system_idle_nice"],
                                after["ticks_user_system_idle_nice"])]
    if not sum(ticks) or min(ticks) < 0:
        return None
    own = sum(time_seconds(p["cpu_time"]) for p in end["processes"].values()) - sum(
              time_seconds(p["cpu_time"]) for p in start["processes"].values())
    total_pct = 100*(sum(ticks)-ticks[2])/sum(ticks)
    own_pct = 100*own/(elapsed*read(OUT/"platform.json")["cpu_count"])
    return total_pct, own_pct, max(0,total_pct-own_pct)


def series(path):
    samples = [json.loads(s) for s in (path / "samples.jsonl").read_text().splitlines()]
    stats = read(path / "summary.json")
    cleanup = read(path / "cleanup.json")
    telemetry = [json.loads(s) for s in (path / "telemetry.jsonl").read_text().splitlines()]
    load = [s["load"][0] for s in telemetry if "load" in s]
    census = {}
    for sample in sorted(telemetry + samples, key=lambda a: a.get("s", 0)):
        for pid, proc in sample.get("processes", {}).items():
            if proc["kind"] == "worker":
                entry = census.setdefault(pid, [sample["s"], sample["s"], proc["start"]])
                entry[1] = sample["s"]
    host = [json.loads(line) for line in (OUT / "host-cpu.jsonl").read_text().splitlines()]
    split = parallel_cpu(telemetry,host)
    cpu = (f'Im Mittel {split[0]:.1f} % CPU am gesamten Mac, davon ungefähr {split[1]:.1f} '
           f'Prozentpunkte im Server und den vier Workern. Übrige Last rund {split[2]:.1f} '
           'Prozentpunkte, einschließlich Messclients. Auf 18 logische CPUs normiert. '
           if split else '')
    verdict = {"flat": "flach", "not flat": "nicht flach", "open": "offen"}[stats["verdict"]]
    result = [
        f"## {path.name} · {verdict}",
        "",
        f'{stats["preparations"]:,} bestätigte Vorbereitungen bei {stats["attempts"]:,} Anfragen. '
        f'{stats["elapsed_s"]:.1f} s, {stats["per_s"]:.2f} Vorbereitungen/s. '
        f'Kaltstart {stats["startup_s"]:.2f} s. '
        f'{stats["http_non_200"]} HTTP-Antworten mit anderem Status als 200, '
        f'{stats["transport"]} Transportfehler.',
        "",
        f'Pro Seite bestätigte Vorbereitungen {stats["per_page"]}, letzte Versionen {stats["last_versions"]}. '
        f'Journalabgleich {stats["crosscheck"]}.',
        "",
        f'Lastmittel über 1 min (min/Median/max) {min(load):.2f}/{statistics.median(load):.2f}/{max(load):.2f}. '
        f'{sum("error" in s for s in telemetry)} Stichprobenfehler bei der Prozessbeobachtung. '
        f'{cpu}Das Hostprotokoll enthält aggregierte CPU-Ticks in 10-s-Abständen, das Serverprotokoll die Arbeiterdiagnosen.',
        "",
        f'Worker bei Dienstbereitschaft {sorted(int(pid) for pid,p in samples[0]["processes"].items() if p["kind"]=="worker")}, '
        f'am ersten 4.000er-Punkt {sorted(int(pid) for pid,p in samples[1]["processes"].items() if p["kind"]=="worker")}, '
        f'am Ende {sorted(int(pid) for pid,p in samples[-1]["processes"].items() if p["kind"]=="worker")}. '
        f'Beobachtete Identitäten mit erster/letzter Sichtung in Sekunden und Startzeit {census}.',
        "",
        f'Port {cleanup["loopback_port"]} nach dem Ende ohne Listener, übrige PIDs der Servergruppe '
        f'{cleanup["remaining_group_pids"]}. Serverexit {cleanup["exit"]} nach geplantem Stopp.',
        "",
        f'Leseregel angewendet auf {stats.get("metric", "keine vollständige Messreihe")}. '
        f'{stats.get("reason", "")}'.strip(),
    ]
    for worker in stats.get("workers", []):
        result.append(f'- PID {worker["pid"]}, ab 20.000 Vorbereitungen {worker["min"]:.3f} bis '
                      f'{worker["max"]:.3f} MiB, Spanne {worker["range"]:.3f} MiB, '
                      f'Ende minus Anfang {worker["delta"]:+.3f} MiB.')
        points = [(row["processes"][str(worker["pid"])]["footprint_bytes"] / 2**20,
                   row["preparations"], row["s"]) for row in samples if row["preparations"] >= 20_000]
        if stats.get("metric") == "footprint":
            peak, at_peak, seconds = max(points)
            max_increase = max(b[0]-a[0] for i,a in enumerate(points) for b in points[i:])
            result.append(f'  - Maximum {peak:.3f} MiB bei {at_peak:,} ({seconds:.1f} s), '
                          f'grösster Anstieg zwischen zwei Messpunkten {max_increase:.3f} MiB.')
        for step in worker["steps"]:
            result.append(f'  - Stufe bei {step["at"]:,} Vorbereitungen ({step["s"]:.1f} s), '
                          f'{step["before"]:.3f} → {step["after"]:.3f} MiB.')
    result.extend(["", "| Vorbereitungen | Sekunden | Worker-RSS nach PID (MiB) | Worker-RSS Σ | Server-RSS | Worker-Footprint nach PID (MiB) | Worker-Footprint Σ | Server-Footprint |",
                   "| ---: | ---: | --- | ---: | ---: | --- | ---: | ---: |"])
    for sample in samples:
        workers = sorted((p for p in sample["processes"].values() if p["kind"] == "worker"), key=lambda p:p["pid"])
        server = next((p for p in sample["processes"].values() if p["kind"] == "server"), {})
        rss = [w["rss_kib"]/1024 for w in workers]
        fp = [w["footprint_bytes"] / 2**20 if w.get("footprint_bytes") is not None else None for w in workers]
        show = lambda x: f"{x:.3f}" if x is not None else "—"
        show_pids = lambda pairs: " / ".join(f"{p['pid']}={show(v)}" for p,v in pairs) or "—"
        row = [f'{sample["preparations"]:,}', f'{sample["s"]:.2f}', show_pids(zip(workers,rss)),
               show(sum(rss) if len(rss) == 4 else None),
               show(server["rss_kib"]/1024 if server else None), show_pids(zip(workers,fp)),
               show(sum(fp) if len(fp) == 4 and None not in fp else None),
               show(server["footprint_bytes"]/2**20 if server.get("footprint_bytes") is not None else None)]
        result.append("| " + " | ".join(row) + " |")
    with (path / "per-process.csv").open("w", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(("preparations","attempted","seconds","pid","kind","rss_KiB","footprint_bytes","method",
                         "footprint_seconds","cpu_time","started","PPID","PGID","sample_utc"))
        for sample in samples:
            for proc in sample["processes"].values():
                writer.writerow((sample["preparations"],sample["attempted"],sample["s"],proc["pid"],proc["kind"],
                                 proc["rss_kib"],proc.get("footprint_bytes"),proc.get("footprint_method"),
                                 proc.get("footprint_s"),proc.get("cpu_time"),proc["start"],proc["ppid"],
                                 proc["pgid"],sample["at"]))
    return "\n".join(result)


def main():
    platform = read(OUT / "platform.json")
    d = sorted(OUT.glob("series-*"))
    assert d
    report = [
        "# Rusterpret v0.1.44 · macOS-Speicherlauf für 0.1.45",
        "",
        "**Befund offen.** In beiden abgeschlossenen Serien überschritten je zwei Worker die "
        "3-MiB-Spanne ab 20.000 Vorbereitungen. Es gab keine anhaltende Stufe nach der unten "
        "dokumentierten Regel und keinen Anstieg über 5 MiB zwischen zwei Messpunkten in diesem Abschnitt.",
        "",
        f'{platform["hardware_model"]} ({platform["chip"]}, {platform["cpu_count"]} logische CPUs, '
        f'{platform["memory_bytes"]/2**30:.0f} GiB RAM), macOS {platform["macOS"]} ({platform["build"]}), '
        f'{platform["arch"]}. Frei vor dem Lauf {platform["disk_free_bytes"]/2**30:.1f} GiB.',
        "",
        "cargo +nightly-2026-11-14 install rusterpret@0.1.44 --locked in privates Verzeichnis. "
        "Tag-Commit und Paket-VCS stimmen überein. "
        f'Binary-SHA-256 `{platform["binary_sha256"]}`.',
        "",
        "Vier getrennte Clients bearbeiteten jeweils eine Kopie der 196-zeiligen Vorlage. "
        "Jeder schrieb pro Runde eine Zahl im Kommentar fort, rief seine Seite mit x=7 auf und las die Antwort vollständig. "
        "Die Auswertung ordnet HTTP 200 mit fresh und steigender Versionsnummer einem erfolgreich vorbereiteten "
        "Seitenstand im Serverjournal zu. Stichproben nach je 4.000 Runden folgen measure.py long/lasting. "
        "RSS stammt aus ps. Footprint stammt aus dem Feld phys_footprint in Bytes, mit vmmap als Ersatzquelle. "
        "Jede Vierersumme enthält ausschließlich Worker. Der Server steht separat. "
        "Footprint und RSS sind macOS-Messgrößen. Eine Gleichsetzung mit dem anonymen Speicher unter Linux ist unzulässig.",
        "",
        "Für eine Stufe zwischen zwei Punkten gilt ein Abstand von mindestens 1 MiB zwischen zwei "
        "zusammenhängenden Messpunkten auf jeder Seite, wenn deren jeweilige Spanne höchstens 0,25 MiB beträgt. "
        "Ein isolierter Sprung über 3 MiB ohne bestätigte Stufe führt bei ansonsten unklarem Verlauf zu offen. "
        "Der frühe Start von bis zu vier Worker-PIDs ist als regulärer Aufbau erfasst. "
        "Ein Starterprobelauf wurde beendet, bevor die Messserie mit frischem Cache begann.",
    ]
    if (OUT / "host-cpu.jsonl").exists():
        ticks = [json.loads(line) for line in (OUT / "host-cpu.jsonl").read_text().splitlines()]
        busy = []
        for a,b in zip(ticks, ticks[1:]):
            delta = [y-x for x,y in zip(a["ticks_user_system_idle_nice"],b["ticks_user_system_idle_nice"])]
            if sum(delta)>0 and min(delta)>=0:
                busy.append(100*(sum(delta)-delta[2])/sum(delta))
        if busy:
            report.extend(["", f"CPU-Auslastung des gesamten Macs inkl. Messlauf über 10-s-Intervalle "
                           f"(min/Median/max) {min(busy):.1f}/{statistics.median(busy):.1f}/{max(busy):.1f} %. "
                           f"{len(busy)} Intervalle. Die Restlast wurde aus aggregierten Daten berechnet."])
    for path in d:
        report.extend(["",series(path)])
    (OUT / "BERICHT.md").write_text("\n".join(report) + "\n")

if __name__ == "__main__":
    main()
