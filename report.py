#!/usr/bin/env python3
"""Turn the runs into results: the summary, results/README.md and the
regression check.

    python3 report.py NEW.jsonl --results results --summary $GITHUB_STEP_SUMMARY

NEW.jsonl is this workflow run's rows; it is saved as results/<date>-<sha>.jsonl.
Exits 1 when Trailboard got more than 20 % worse on a case (memory or CPU)
than the newest earlier run of that case on the same CPU model, while the
other browsers moved less than 10 % (a slower runner is not a regression).
Each case is its own job, and jobs land on different CPU models (AMD EPYC
and Intel Xeon seen in one run), so runs on another CPU aren't compared.
"""
import argparse, json, os, statistics, sys, tomllib
from collections import defaultdict

WORSE = 0.20       # Trailboard this much worse than the last run: a regression
STEADY = 0.10      # ... if the other browsers moved less than this
CPU_FLOOR = 1.0    # and CPU rose by at least this many points (idle CPU is small and noisy)
CASES = ["idle", "still", "video-vp9", "video-av1", "video-h264", "pan"]


def load(path):
    rows = []
    for line in open(path):
        line = line.strip()
        if line:
            try:
                rows.append(json.loads(line))
            except ValueError:
                pass
    return rows


def medians(rows):
    """{(case, program): {...medians, n, failed, engine, version}} for one workflow run."""
    groups = defaultdict(list)
    for r in rows:
        groups[(r["case"], r["program"])].append(r)
    out = {}
    for key, rs in groups.items():
        ok = [r for r in rs if r.get("ok")]
        m = {"n": len(ok), "failed": len(rs) - len(ok), "engine": rs[0].get("engine", ""), "version": rs[0].get("version", ""),
             "runner": rs[0].get("runner", ""),
             "error": next((r.get("error") for r in rs if r.get("error")), "")}
        for k in ("pss_mib", "peak_pss_mib", "cpu_pct", "procs", "startup_s"):
            vals = [r[k] for r in ok if r.get(k) is not None]
            m[k] = statistics.median(vals) if vals else None
        out[key] = m
    return out


def history(results_dir):
    """Every saved workflow run, oldest first: [(label, meta, medians)]."""
    runs = []
    for f in sorted(os.listdir(results_dir)):
        if f.endswith(".jsonl"):
            rows = load(os.path.join(results_dir, f))
            if rows:
                runs.append((f[:-6], rows[0], medians(rows)))
    return runs


def pct(new, old):
    return None if not old or new is None else (new - old) / old


def runner_of(med, case):
    t = med.get((case, "trailboard"))
    return t["runner"] if t else ""


def baselines(new, before):
    """{case: (label, medians)}: the newest earlier run of each case on the same CPU model."""
    out = {}
    for case in CASES:
        cpu = runner_of(new, case)
        for label, _, med in reversed(before):
            if cpu and runner_of(med, case) == cpu:
                out[case] = (label, med)
                break
    return out


def regressions(new, base):
    """Cases where Trailboard got worse while the others held steady."""
    found = []
    for case in CASES:
        if case not in base:
            continue
        old = base[case][1]
        tb_new, tb_old = new.get((case, "trailboard")), old.get((case, "trailboard"))
        if not tb_new or not tb_old or tb_new["pss_mib"] is None or tb_old["pss_mib"] is None:
            continue
        for metric in ("pss_mib", "cpu_pct"):
            change = pct(tb_new[metric], tb_old[metric])
            if change is None or change <= WORSE:
                continue
            if metric == "cpu_pct" and tb_new[metric] - tb_old[metric] < CPU_FLOOR:
                continue
            others = [pct(new[k][metric], old[k][metric]) for k in new
                      if k[0] == case and k[1] != "trailboard" and k in old and new[k][metric] and old[k][metric]]
            moved = statistics.median(others) if others else 0.0
            if abs(moved) < STEADY or not others:
                found.append(f"{case}: Trailboard {'memory (MB)' if metric == 'pss_mib' else 'CPU (%)'} "
                             f"{tb_old[metric]:.1f} → {tb_new[metric]:.1f} (+{change:.0%}); the others moved {moved:+.0%}")
    return found


def fmt(v, unit=""):
    return "–" if v is None else (f"{v:.0f}{unit}" if unit == " MB" else f"{v:.1f}{unit}" if unit == "" else f"{v}{unit}")


def table(med, base):
    lines = []
    for case in CASES:
        keys = sorted([k for k in med if k[0] == case], key=lambda k: (k[1] != "trailboard", med[k]["pss_mib"] or 1e9))
        if not keys:
            continue
        prev = base[case][1] if case in base else None
        since = f"compared with {base[case][0]}" if prev else "no earlier run on this CPU to compare with"
        lines += [f"\n### {case}\n", f"Runner: {runner_of(med, case) or '?'}; {since}.\n",
                  "| Program | Engine | Memory (PSS) | Peak | CPU % of a core | Processes | Start | Change (same CPU) |",
                  "|---|---|---|---|---|---|---|---|"]
        for k in keys:
            m = med[k]
            name = f"**{k[1]}**" if k[1] == "trailboard" else k[1]
            if not m["n"]:
                lines.append(f"| {name} | {m['engine']} | failed: {m['error'][:60]} | | | | | |")
                continue
            change = ""
            if prev and k in prev and prev[k]["pss_mib"]:
                dm, dc = pct(m["pss_mib"], prev[k]["pss_mib"]), pct(m["cpu_pct"], prev[k]["cpu_pct"])
                change = f"mem {dm:+.0%}" + (f", CPU {dc:+.0%}" if dc is not None else "")
            lines.append(f"| {name} | {m['engine']} | {m['pss_mib']:.0f} MB | {m['peak_pss_mib']:.0f} MB | {m['cpu_pct']:.1f} | "
                         f"{m['procs']:.0f} | {m['startup_s']:.2f} s | {change} |")
    return "\n".join(lines)


def by_kind(rows, programs=("trailboard", "chrome")):
    """Where each program's CPU and memory go, per process kind (median of the
    runs): a section for the summary. Rows saved before CPU was split have none."""
    out = []
    for case in CASES:
        for prog in programs:
            ok = [r for r in rows if r["case"] == case and r["program"] == prog and r.get("ok")
                  and any(len(v) > 2 for v in (r.get("by_kind") or {}).values())]
            if not ok:
                continue
            kinds = sorted({k for r in ok for k in r["by_kind"]})
            cells = []
            for k in kinds:
                vals = [r["by_kind"].get(k, [0, 0, 0]) for r in ok]
                cpu = statistics.median(v[2] for v in vals)
                mem = statistics.median(v[1] for v in vals)
                cells.append((cpu, f"{k} {cpu:.1f} % / {mem:.0f} MB"))
            cells.sort(key=lambda c: -c[0])
            out.append(f"| {case} | {prog} | " + " · ".join(c[1] for c in cells) + " |")
    perf = []
    for case in CASES:
        ps = [r["perf"] for r in rows if r["case"] == case and r["program"] == "trailboard" and r.get("ok") and r.get("perf")]
        if ps:
            m = {k: statistics.median(p[k] for p in ps) for k in ps[0] if k != "lines"}
            perf.append(f"| {case} | {m['paints']:.0f} | {m['copied']:.0f} | {m['uploaded']:.0f} | {m['presented']:.0f} "
                        f"({m['partial']:.0f}) | {m['render_ms']:.1f} ms, {m['render_pct']:.0f} % |")
    text = ""
    if out:
        text += ("\n### Per process kind (CPU % of a core / PSS, medians)\n\n| Case | Program | Kinds |\n|---|---|---|\n"
                 + "\n".join(out) + "\n")
    if perf:
        text += ("\n### Trailboard's drawing, per second (TRAILBOARD_PERF, medians)\n\n"
                 "| Case | Paints | Copied MB | Uploaded MB | Frames (partial) | Render |\n|---|---|---|---|---|---|\n"
                 + "\n".join(perf) + "\n")
    return text


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("new")
    ap.add_argument("--results", default="results")
    ap.add_argument("--summary", default=os.environ.get("GITHUB_STEP_SUMMARY", "/dev/stdout"))
    a = ap.parse_args()

    rows = load(a.new)
    if not rows:
        print("no rows")
        return 1
    meta = rows[0]
    os.makedirs(a.results, exist_ok=True)
    before = history(a.results)
    name = f"{meta.get('date', 'unknown')}-{meta.get('trailboard_sha', 'unknown')[:7]}-{meta.get('run_id', '0')}"
    with open(os.path.join(a.results, name + ".jsonl"), "w") as f:
        f.writelines(json.dumps(r) + "\n" for r in rows)
    new = medians(rows)
    base = baselines(new, before)
    found = regressions(new, base)

    head = (f"## Bench: Trailboard {meta.get('trailboard_sha', '')[:7]} against {len({k[1] for k in new}) - 1} browsers\n\n"
            f"{meta.get('date', '')} · {meta.get('runs', '?')} runs each, medians · each case on its own runner · "
            f"[workflow run]({meta.get('run_url', '#')})\n")
    cases = [c for c in CASES if (c, "trailboard") in new]
    unchecked = [c for c in cases if c not in base]
    verdict = ("\n> [!WARNING]\n> **Regression:**\n" + "".join(f"> - {f}\n" for f in found)) if found else \
              (f"\n✅ No regression against earlier runs on the same CPU"
               + (f" (not checked, no earlier run on their CPU: {', '.join(unchecked)})" if unchecked else "") + ".\n"
               if len(unchecked) < len(cases) else "\nNo earlier run on these CPUs: nothing to compare with yet.\n")
    missing = sorted({k[1] for k, m in new.items() if not m["n"]})
    note = f"\nFailed to run: {', '.join(missing)} (see the logs).\n" if missing else ""
    try:
        conf = tomllib.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "browsers.toml"), "rb"))
        skips = [f"{n} ({', '.join(s['skip'])})" for n, s in conf.items() if s.get("skip")]
        if skips:
            note += f"\nNot run, by design (see browsers.toml): {'; '.join(skips)}.\n"
    except (OSError, ValueError):
        pass
    text = head + verdict + note + table(new, base) + by_kind(rows)
    open(a.summary, "a").write(text + "\n")

    runs = history(a.results)
    tb = ["| Run | Trailboard | " + " | ".join(f"{c} mem / CPU" for c in CASES) + " |", "|---|---|" + "---|" * len(CASES)]
    for label, m0, med in reversed(runs[-60:]):
        cells = []
        for c in CASES:
            t = med.get((c, "trailboard"))
            cells.append(f"{t['pss_mib']:.0f} MB / {t['cpu_pct']:.1f} %" if t and t["pss_mib"] is not None else "–")
        tb.append(f"| [{label[:15]}]({m0.get('run_url', '#')}) | `{m0.get('trailboard_sha', '')[:7]}` | " + " | ".join(cells) + " |")
    readme = (f"# Results\n\nWritten by the bench workflow after every run.\n\n"
              f"{head}{verdict}{note}{table(new, base)}\n\n## Trailboard over time (newest first)\n\n" + "\n".join(tb) + "\n")
    open(os.path.join(a.results, "README.md"), "w").write(readme)
    print(text)
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
