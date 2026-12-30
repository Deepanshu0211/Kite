"""Build Kite's public performance history from immutable release samples."""
import argparse
import csv
import io
import json
import re
import subprocess
import sys
import tempfile
from decimal import Decimal, ROUND_HALF_UP
from pathlib import Path

BASE = Path(__file__).resolve().parent
ROOT = BASE.parent
REPO = "Deepanshu0211/Kite"
URL = f"https://github.com/{REPO}"
START = "<!-- kite-performance:start -->"
END = "<!-- kite-performance:end -->"
# series -> label, required number of samples, display unit
TIMES = {
    "local": ("Rank local catalog", 10000, "µs"),
    "expanded": ("Rank 10,000 entries", 2000, "ms"),
    "indexed": ("Indexed file lookup", 25, "ms"),
    "history": ("Filter 50 sample clips", 2000, "µs"),
    "aliases": ("Rank 1,000 items with 2,000 aliases", 2000, "\u00b5s"),
    "windows": ("Filter 50 window titles", 2000, "\u00b5s"),
    "quicklinks": ("Resolve URL from 100 quicklinks", 2000, "\u00b5s"),
    "snippets": ("Filter 1,000 snippets", 2000, "\u00b5s"),
    "command": ("Search Files hotkey to drawing", 25, "ms"),
    "typing": ("Edit to drawing", 120, "ms"),
    "reopen": ("Reopen to drawing", 25, "ms"),
    "first_frame": ("First drawing", 1, "ms"),
    "discovery": ("App discovery and indexing", 1, "ms"),
    "validation": ("App change check", 25, "ms"),
}
SIZES = {
    "exe_bytes": ("Executable", "KiB"),
    "private_bytes": ("Idle private memory", "MiB"),
    "working_set_bytes": ("Idle working set", "MiB"),
}
SCALE = {"µs": 1000, "ms": 1000000, "KiB": 1024, "MiB": 1048576}
PLACES = {"µs": 1, "ms": 3, "KiB": 1, "MiB": 2}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def version(text):
    require(re.fullmatch(r"\d+\.\d+\.\d+", text), f"Invalid version {text}")
    return tuple(map(int, text.split(".")))


def read_series(path, count):
    with path.open(encoding="utf-8-sig", newline="") as stream:
        reader = csv.reader(stream)
        require(next(reader, None) == ["sample", "nanoseconds"], f"Invalid header in {path}")
        times = []
        for i, row in enumerate(reader, 1):
            require(len(row) == 2 and row[0] == str(i) and row[1].isdecimal(),
                    f"Invalid sample {i} in {path}")
            times.append(int(row[1]))
    require(len(times) == count, f"Expected {count} rows in {path}, got {len(times)}")
    times.sort()
    return tuple(times[count * p // 100] for p in (50, 95, 99) if count > 1 or p == 50)


def read_build(path):
    record = json.loads(path.read_text(encoding="utf-8-sig"))
    v = record["version"]
    expected = "windows-x64" if v == "0.2.0" else f"v{v}"
    require(path.parent.name == expected, f"Directory does not match version {v}")
    require(re.fullmatch("[0-9a-f]{64}", record["sha256"]), f"Invalid SHA-256 for {v}")
    for key in (*SIZES, "entries", "apps", "scale_percent"):
        require(type(record[key]) is int and record[key] > 0, f"Invalid {key} for {v}")
    for key in ("cpu", "os", "rust"):
        require(re.fullmatch(r"[\w .()+@,-]{1,150}", record[key]), f"Invalid {key} for {v}")
    if version(v) >= (0, 4, 0):
        require(record.get("desktop") in ("locked", "interactive"), "Unknown desktop mode")
    series = {k: n for k, (_, n, _) in TIMES.items()
              if (version(v) >= (0, 3, 0) or k not in ("indexed", "history"))
              and (version(v) >= (0, 4, 0) or k not in ("aliases", "command"))
              and (version(v) >= (0, 5, 0) or k not in ("windows", "quicklinks", "snippets"))
              and (version(v) >= (0, 5, 1) or k != "validation")}
    actual = {p.stem for p in path.parent.glob("*.csv")}
    require(actual == set(series), f"Unexpected or missing series in {v}: {actual ^ set(series)}")
    record["results"] = {k: read_series(path.parent / f"{k}.csv", n) for k, n in series.items()}
    record["foreground"] = {}
    foreground = path.parent / "foreground"
    if foreground.is_dir():
        keys = ("typing", "reopen", "command", "first_frame")
        require(record["desktop"] == "locked" and {p.stem for p in foreground.glob("*.csv")} == set(keys),
                f"Expected all four supplemental UI measurements for {v}")
        record["foreground"] = {k: read_series(foreground / f"{k}.csv", TIMES[k][1]) for k in keys}
    record["dir"] = path.parent.name
    return record


def record(source):
    """Validate a fresh run in staging before adding versioned history."""
    import shutil
    source = source.resolve()
    require(source.is_relative_to((BASE / "local").resolve()), "Expected an ignored local run")
    meta = json.loads((source / "build.json").read_text(encoding="utf-8-sig"))
    v = meta["version"]
    version(v)
    require(set(meta) == {"version", "apps", "entries", "cpu", "os", "rust", "scale_percent", "desktop",
                          "sha256", *SIZES}, "Unexpected build metadata")
    target = BASE / f"v{v}"
    require(not target.exists(), f"Refusing to overwrite {target.name}")
    require(version(v) > max(version(p.name[1:]) for p in BASE.glob("v[0-9]*") if p.is_dir()),
            "The new version must follow the last published version")
    with tempfile.TemporaryDirectory(dir=BASE / "local") as work:
        staging = Path(work) / target.name
        staging.mkdir()
        for name in ["build.json", *(key + ".csv" for key in TIMES)]:
            shutil.copyfile(source / name, staging / name)
        read_build(staging / "build.json")
        require(v == cargo_version(), "Build metadata and Cargo version differ")
        staging.rename(target)


def cargo_version():
    manifest = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    return re.search(r'^version\s*=\s*"([^"]+)"', manifest, re.M).group(1)


def history():
    paths = [BASE / "windows-x64" / "build.json"]
    paths.extend(p / "build.json" for p in BASE.glob("v[0-9]*") if p.is_dir())
    builds = sorted(map(read_build, paths), key=lambda b: version(b["version"]), reverse=True)
    current = cargo_version()
    require(current == builds[0]["version"], f"Record benchmarks for {current} before publishing")
    return builds


def number(value, unit):
    amount = Decimal(value) / SCALE[unit]
    rounded = amount.quantize(Decimal(1).scaleb(-PLACES[unit]), rounding=ROUND_HALF_UP)
    return f"{rounded:,f}"


def table(headers, rows):
    def line(cells):
        return "| " + " | ".join(cells) + " |"
    return "\n".join([line(headers), line(["---"] + ["---:"] * (len(headers)-1)),
                      *(line(row) for row in rows)])


def comparison(builds):
    headers = ["Metric"] + [f"[v{b['version']}]({URL}/releases/tag/v{b['version']})" for b in builds]
    rows = [["Apps / local entries", *(f"{b['apps']} / {b['entries']}" for b in builds)]]
    rows.append(["UI session", *("Interactive" if b["foreground"] else b.get("desktop", "interactive").title() for b in builds)])
    for key, (label, count, unit) in TIMES.items():
        row = [label + (" · median" if count > 1 else "")]
        for b in builds:
            result = b["foreground"].get(key) or b["results"].get(key)
            row.append(f"{number(result[0], unit)} {unit}" if result else "—")
        rows.append(row)
    for key, (label, unit) in SIZES.items():
        rows.append([label, *(f"{number(b[key], unit)} {unit}" for b in builds)])
    note = ""
    if any(b["foreground"] for b in builds):
        note = ("\n\nThe v0.4.0 UI figures above come from an unlocked rerun. Search, discovery and "
                "memory were measured while locked. Full results include both UI runs.")
    elif any(b.get("desktop") == "locked" for b in builds):
        note = ("\n\n**Locked sessions** measure app work through GDI flush without foreground input delivery. "
                "Focus and desktop load differ. Compare UI times only within the same session type.")
    if builds[0].get("desktop") == "locked" and not builds[0]["foreground"]:
        note += (f"\n\n**v{builds[0]['version']} ran while locked.** Its drawing figures exclude "
                 "foreground delivery. Compare those with the locked v0.4.0 run in the full results.")
    return table(headers, rows) + note


def full_report(builds, raw_base=""):
    sections = []
    for b in builds:
        v = b["version"]
        folder = raw_base + b["dir"]
        rows = []
        for key, result in b["results"].items():
            label, count, unit = TIMES[key]
            values = [f"{number(t,unit)} {unit}" for t in result]
            if key in b["foreground"]:
                extra = [f"{number(t,unit)} {unit}" for t in b["foreground"][key]]
                rows.append([f"[{label} (interactive)]({folder}/foreground/{key}.csv)", f"{count:,}",
                             *extra, *(["—"] * (3-len(extra)))])
                label += " (locked)"
            rows.append([f"[{label}]({folder}/{key}.csv)", f"{count:,}", *values,
                         *(["—"] * (3-len(values)))])
        for key, (label, unit) in SIZES.items():
            rows.append([f"[{label}]({folder}/build.json)", "1",
                         f"{number(b[key], unit)} {unit}", "—", "—"])
        sections.append(f"### v{v} · {b['apps']} apps, {b['entries']} entries\n\n"
                        f"{b['cpu']} · {b['os']} · {b['scale_percent']}% scale · Rust {b['rust']}\n\n"
                        + table(["Measurement", "Samples", "Median or single value", "p95", "p99"], rows)
                        + f"\n\n[Build metadata]({folder}/build.json) · SHA-256 `{b['sha256']}`")
    return "\n\n".join(sections)


def summary_csv(builds):
    stream = io.StringIO()
    writer = csv.writer(stream, lineterminator="\n")
    writer.writerow(["version","metric","unit","samples","single","median","p95","p99","apps","entries"])
    for b in builds:
        def write(key, unit, count, values):
            writer.writerow([b["version"], key, unit, count, *values, b["apps"], b["entries"]])
        for key, values in b["results"].items():
            n = TIMES[key][1]
            write(key,"ns",n,("",*values) if n > 1 else (values[0],"","",""))
        for key, values in b["foreground"].items():
            n = TIMES[key][1]
            write("interactive_"+key,"ns",n,("",*values) if n > 1 else (values[0],"","",""))
        for key in SIZES:
            write(key,"bytes",1,(b[key],"","",""))
    return stream.getvalue()


def replace_block(current, report):
    block = f"{START}\n{report.strip()}\n{END}"
    require(current.count(START) == current.count(END) <= 1, "Malformed benchmark markers")
    if START not in current:
        return current.rstrip() + "\n\n" + block + "\n"
    left, rest = current.split(START)
    require(END in rest, "Reversed benchmark markers")
    return left + block + rest.split(END)[1]


def site_data(builds):
    rows = []
    for b in reversed(builds):
        row = {"version": b["version"], "entries": b["entries"],
               "desktop": b.get("desktop", "interactive"),
               "ui": "interactive" if b["foreground"] else b.get("desktop", "interactive")}
        for key in b["results"]:
            value = (b["foreground"].get(key) or b["results"][key])[0]
            row[key] = number(value, TIMES[key][2])
        for key in SIZES:
            row[key] = number(b[key], SIZES[key][1])
        if b["foreground"]:
            row["locked"] = {key: number(b["results"][key][0], TIMES[key][2])
                             for key in b["foreground"]}
        rows.append(row)
    linux = []
    for meta in linux_history().values():
        timing = meta["times"]
        linux.append({
            "version": meta["version"],
            "small": [number(ns, "µs") for ns in timing[256]],
            "expanded": [number(ns, "ms") for ns in timing[10000]],
            "exe_bytes": number(meta["executable"]["bytes"], "KiB"),
        })
    linux.sort(key=lambda row: tuple(map(int, re.findall(r"\d+", row["version"]))))
    return ("// Generated by benchmarks/report.py from the published samples.\n"
            "const linuxReleases = " + json.dumps(linux, indent=2) + "\n"
            "const releases = " + json.dumps(rows, indent=2) + "\n")


def linux_history():
    """Keep emulated Linux measurements out of the native Windows series."""
    releases = {}
    for path in sorted((BASE / "linux").glob("v*/build.json")):
        meta = json.loads(path.read_text(encoding="utf-8"))
        tag = path.parent.name
        require(tag == "v" + meta["version"] and re.fullmatch(r"v\d+\.\d+\.\d+-linux\.\d+", tag),
                f"Unexpected Linux tag {tag}")
        require(set(meta["assets"]) == {"kite-linux-amd64.deb", "kite-linux-x86_64.tar.gz",
                                       "SHA256SUMS.txt"}, f"Missing Linux asset for {tag}")
        for asset in [meta["executable"], *meta["assets"].values()]:
            require(asset["bytes"] > 0 and re.fullmatch("[0-9a-f]{64}", asset["sha256"]),
                    f"Invalid Linux metadata for {tag}")
        series = {256: [], 10000: []}
        with (path.parent / "ranking.csv").open(encoding="utf-8", newline="") as stream:
            reader = csv.reader(stream)
            require(next(reader, None) == ["entries", "sample", "nanoseconds"], "Bad Linux CSV header")
            for entries, sample, ns in reader:
                times = series[int(entries)]
                require(int(sample) == len(times) + 1 and int(ns) >= 0, f"Invalid sample for {tag}")
                times.append(int(ns))
        require(len(series[256]) == 1000 and len(series[10000]) == 200, f"Incomplete Linux run for {tag}")
        meta["times"] = {n: tuple(sorted(times)[len(times)*p//100] for p in (50, 95, 99))
                         for n, times in series.items()}
        releases[tag] = meta
    return releases


def linux_summary():
    rows = []
    base = URL + "/blob/main/benchmarks/linux"
    for tag, build in linux_history().items():
        for size, times in build["times"].items():
            unit = "µs" if size == 256 else "ms"
            rows.append([f"[{tag}]({base}/{tag}/ranking.csv)", f"{size:,}",
                         *(f"{number(value, unit)} {unit}" for value in times)])
    if not rows:
        return ""
    return ("\n\n### Linux preview benchmarks\n\n"
            "Synthetic in-memory ranking under QEMU software emulation on Debian x86-64. "
            "These timings are separate from native Windows results. "
            f"[Linux tests, environment and builds]({base}/README.md)\n\n"
            + table(["Release", "Entries", "Median", "p95", "p99"], rows))


def documents(builds):
    short = comparison(builds)
    linux = linux_summary()
    intro = ("Windows x64 release measurements. A dash means the feature was unavailable. "
             "The first drawing and indexing times are single observations. "
             "Idle memory was sampled five seconds after launch.")
    brief = ("File timings exclude the typing delay. Drawing ends at the GDI flush. "
             "Desktop load and app catalogs vary between runs.")
    home, details = ROOT / "README.md", BASE / "README.md"
    return {
        home: replace_block(home.read_text(encoding="utf-8"),
            f"{intro}\n\n{short}\n\n{brief} "
            "[All percentiles and raw timings](benchmarks/README.md) · [Download CSV](benchmarks/history.csv)" + linux),
        details: replace_block(details.read_text(encoding="utf-8"),
            f"## All versions\n\n{intro}\n\n{short}\n\n"
            f"[Download exact nanoseconds and bytes](history.csv){linux}\n\n## Full results\n\n{full_report(builds)}"),
        BASE / "history.csv": summary_csv(builds),
        ROOT / "docs" / "performance.js": site_data(builds),
    }


def gh(*args):
    return subprocess.check_output(["gh", *args], encoding="utf-8", cwd=ROOT)


def release_text(current, builds):
    # Keep the feature notes and upgrade instructions outside our markers.
    base = URL + "/blob/main/benchmarks/"
    section = ("### Windows performance across Kite versions\n\n" + comparison(builds)
               + "\n\nA dash means the feature was unavailable. Single observations cover first drawing, "
                 "indexing, executable size and memory after five seconds. Drawing ends at GDI flush. "
                 "File lookup excludes the typing delay. These are individual runs on a shared PC.\n\n"
               + f"[Methodology and raw samples]({base}README.md) · [Exact values]({base}history.csv)\n\n"
               + "<details>\n<summary>All versions, sample counts, p95, p99 and build hashes</summary>\n\n"
               + full_report(builds, base) + "\n\n</details>" + linux_summary())
    return replace_block(current, section)


def publish(builds):
    # Validate every tag and asset before changing any release description.
    head = subprocess.check_output(["git","rev-parse","HEAD"], cwd=ROOT, text=True).strip()
    main = gh("api",f"repos/{REPO}/commits/main","--jq",".sha").strip()
    require(head == main, "Push the checked report to main before updating public notes")
    dirty = subprocess.check_output(["git","status","--porcelain","--","README.md","benchmarks","docs/performance.js"], cwd=ROOT)
    require(not dirty, "Commit the benchmark files before publishing")
    releases = json.loads(gh("api","--paginate","--slurp",f"repos/{REPO}/releases?per_page=100"))
    releases = {r["tag_name"]:r for page in releases for r in page if not r["draft"]}
    linux = linux_history()
    require(set(releases) == {"v"+b["version"] for b in builds} | set(linux),
            "Public releases and reports differ")
    edits = {}
    for b in builds:
        tag = "v"+b["version"]
        release = releases[tag]
        exe = next((a for a in release["assets"] if a["name"]=="Kite.exe"), None)
        require(exe and exe["size"]==b["exe_bytes"] and exe["digest"]=="sha256:"+b["sha256"],
                f"Executable mismatch on {tag}")
    for tag, build in linux.items():
        release = releases[tag]
        require(release["prerelease"], f"Expected a Linux preview for {tag}")
        assets = {a["name"]: a for a in release["assets"]}
        for name, saved in build["assets"].items():
            asset = assets.get(name)
            require(asset and asset["size"] == saved["bytes"]
                    and asset["digest"] == "sha256:" + saved["sha256"], f"Mismatch on {tag} {name}")
    for tag, release in releases.items():
        old = (release["body"] or "").replace("\r\n","\n")
        updated = release_text(old, builds)
        if old.rstrip() != updated.rstrip():
            edits[tag] = updated
    with tempfile.TemporaryDirectory() as work:
        notes = Path(work) / "notes.md"
        for tag, content in edits.items():
            notes.write_text(content,encoding="utf-8",newline="\n")
            gh("release","edit",tag,"--repo",REPO,"--notes-file",str(notes))
    print(f"{len(releases)} releases checked, {len(edits)} descriptions updated.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--check",action="store_true",help="Check the reports without writing")
    modes.add_argument("--publish",action="store_true",help="Sync verified history into GitHub releases")
    modes.add_argument("--record",type=Path,help="Import a completed local run for a new version")
    args=parser.parse_args()
    if args.record:
        record(args.record)
    builds=history()
    for path, text in documents(builds).items():
        if args.check or args.publish:
            require(path.exists() and path.read_text(encoding="utf-8")==text, f"Stale report: {path}")
        else:
            path.write_text(text, encoding="utf-8",newline="\n")
    print(f"Validated {len(builds)} Windows versions and {len(linux_history())} Linux previews from raw samples.")
    if args.publish:
        publish(builds)


if __name__=="__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(str(error))
