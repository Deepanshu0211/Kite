"""Alternate two release latency.exe builds. Save anonymous per-run medians to stdout."""
import argparse
import csv
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


METRICS = ("discovery", "local", "expanded", "indexed", "history", "aliases")


def measure(exe: Path):
    with TemporaryDirectory() as root:
        subprocess.run([exe.resolve()], check=True, stdout=subprocess.DEVNULL,
                       env=dict(os.environ, KITE_BENCH_DIR=root))
        for name in METRICS:
            with (Path(root) / f"{name}.csv").open(newline="") as file:
                data = sorted(int(row["nanoseconds"]) for row in csv.DictReader(file))
            yield data[len(data) // 2]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("v040", type=Path)
    parser.add_argument("v051", type=Path)
    args = parser.parse_args()
    builds = [("0.4.0", args.v040), ("0.5.1", args.v051)]
    out = csv.writer(sys.stdout, lineterminator="\n")
    out.writerow(["pair", "version", *(f"{name}_ns" for name in METRICS)])
    for pair in range(1, 7):
        for version, exe in (builds if pair % 2 else reversed(builds)):
            out.writerow([pair, version, *measure(exe)])


if __name__ == "__main__":
    main()
