"""Local report checks. No desktop, real GitHub writes or user clipboard needed."""
import csv
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import report


class HistoryTests(unittest.TestCase):
    def test_linux_preview_is_separate(self):
        linux = report.linux_history()
        tag = "v0.5.1-linux.1"
        self.assertEqual(linux[tag]["times"][256], (19900, 35000, 124000))
        self.assertEqual(linux[tag]["times"][10000], (1378700, 3212600, 4302900))
        self.assertIn(tag, report.linux_summary())
        preview, windows = report.site_data(report.history()).split("const releases = ")
        self.assertNotIn("0.5.1-linux.1", windows)
        previews = json.loads(preview.split("const linuxReleases = ")[1])
        row = next(row for row in previews if row["version"] == "0.5.1-linux.1")
        self.assertEqual(row["small"], ["19.9", "35.0", "124.0"])
        self.assertEqual(row["expanded"], ["1.379", "3.213", "4.303"])
        self.assertEqual(row["exe_bytes"], "620.6")
        self.assertIn(tag, report.release_text("Release notes", report.history()))
        with tempfile.TemporaryDirectory() as work:
            base = Path(work)
            shutil.copytree(report.BASE/"linux"/tag, base/"linux"/tag)
            csv_path = base/"linux"/tag/"ranking.csv"
            csv_path.write_bytes(csv_path.read_bytes().splitlines(keepends=True)[0])
            with patch.object(report, "BASE", base), self.assertRaises(ValueError):
                report.linux_history()

    def test_percentiles_and_incomplete_data(self):
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "inputs.csv"
            path.write_text("sample,nanoseconds\n1,30\n2,20\n3,10\n4,40\n")
            self.assertEqual(report.read_series(path,4), (30,40,40))
            with self.assertRaises(ValueError):
                report.read_series(path,5)
            path.write_text("sample,nanoseconds\n1,10\n1,20\n")
            with self.assertRaises(ValueError):
                report.read_series(path,2)

    def test_live_historical_values(self):
        snapshots = report.history()
        builds = {b["version"]:b for b in snapshots}
        self.assertIn("validation", builds["0.5.1"]["results"])
        self.assertNotIn("validation", builds["0.5.0"]["results"])
        for metric in ("windows", "quicklinks", "snippets"):
            self.assertIn(metric, builds["0.5.0"]["results"])
            self.assertNotIn(metric, builds["0.4.0"]["results"])
        self.assertNotIn("aliases",builds["0.3.0"]["results"])
        self.assertIn("command",builds["0.4.0"]["results"])
        self.assertNotIn("indexed",builds["0.2.0"]["results"])
        self.assertEqual(builds["0.3.0"]["results"]["indexed"], (16813300,56525500,58801600))
        self.assertEqual(set(builds["0.4.0"]["foreground"]),{"reopen","typing","first_frame","command"})
        self.assertIn("interactive_command",report.summary_csv(snapshots))
        rows = list(csv.DictReader(report.summary_csv(snapshots).splitlines()))
        self.assertEqual(len(rows),sum(len(b["results"])+len(b["foreground"])+3 for b in snapshots))
        for row in rows:
            self.assertEqual(bool(row["single"]),row["samples"]=="1")

    def test_site_reports_match_history(self):
        builds=report.history()
        rows=json.loads(report.site_data(builds).split("const releases = ")[1])
        self.assertEqual([row["version"] for row in rows], [b["version"] for b in reversed(builds)])
        v4=next(row for row in rows if row["version"]=="0.4.0")
        self.assertEqual(v4["reopen"],"24.125")
        self.assertEqual(v4["locked"]["reopen"],"4.096")
        self.assertNotIn("validation", v4)
        v51 = next(row for row in rows if row["version"] == "0.5.1")
        self.assertEqual(v51["validation"], "5.569")
        self.assertEqual(v51["indexed"], "4.507")
        self.assertEqual((v4["desktop"],v4["ui"]),("locked","interactive"))

    def test_release_notes_keep_manual_changes(self):
        builds=report.history()
        manual="## Changes\n\nKeep these links.\n"
        first=report.release_text(manual,builds)
        self.assertTrue(first.startswith(manual))
        self.assertEqual(first,report.release_text(first,builds))
        self.assertEqual(first.count(report.START),1)
        with self.assertRaises(ValueError):
            report.replace_block(manual+report.START,"bad")

    def test_future_version_and_missing_metric(self):
        with tempfile.TemporaryDirectory() as work:
            root=Path(work)
            base=root/"benchmarks"
            base.mkdir()
            for b in report.history():
                shutil.copytree(report.BASE/b["dir"],base/b["dir"])
            source=base/"local"/"test"
            shutil.copytree(base/report.history()[0]["dir"],source)
            meta=json.loads((source/"build.json").read_text(encoding="utf-8-sig"))
            meta["version"]="99.0.0"
            (source/"build.json").write_text(json.dumps(meta))
            (root/"Cargo.toml").write_text('version = "99.0.0"\n')
            path=source/"indexed.csv"
            path.unlink()
            with patch.object(report,"BASE",base),patch.object(report,"ROOT",root):
                with self.assertRaises(FileNotFoundError):
                    report.record(source)
                self.assertFalse((base/"v99.0.0").exists())
                shutil.copyfile(base/"v0.3.0"/"indexed.csv",path)
                report.record(source)
                results=report.history()
                self.assertEqual(results[0]["version"],"99.0.0")
                self.assertIn("v0.2.0",report.release_text("Existing notes",results))
                self.assertIn("v99.0.0",report.comparison(results))
                with self.assertRaises(ValueError):
                    report.record(source)


if __name__=="__main__":
    unittest.main()
