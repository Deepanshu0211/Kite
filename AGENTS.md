# Kite release instructions

Keep benchmark history current with every Kite update on GitHub. Preserve the user's sole authorship and never add an assistant co-author or attribution trailer.

## Changing the app

1. For a new app version, update Cargo.toml and Cargo.lock. Run the tests and Clippy. Use an interactive Windows x64 desktop for release measurements.
2. Run `./benchmarks/record.ps1` in PowerShell. It measures the release, saves new raw samples and build metadata in a fresh version directory, then rebuilds the all-version tables. Keep every previous snapshot intact. For a new metric, update the harness, reporting schema and tests in the same change. Mark older versions without that metric as unavailable.
3. Review the public data for privacy. Include the raw timings, build metadata, `benchmarks/history.csv`, the generated `docs/performance.js`, both READMEs and any relevant methodology changes in the release commit. Never publish clipboard text, personal file paths, app lists or logs.
4. Run `python -B benchmarks/test_report.py` and `python benchmarks/report.py --check` before pushing. Check the executable SHA-256 against the measured build before releasing the exact binary.
5. After pushing main and publishing the authorized release with its Kite.exe and checksum, run `python benchmarks/report.py --publish`. This refreshes the version comparison and detailed results on every published GitHub release. Verify the public notes and the download digest before reporting completion.

For documentation-only changes, keep the existing measurements. Run the report checks, then sync the release notes after the GitHub update. Do not create a new app version for documentation alone. If a measurement is blocked, describe the gap and keep the earlier values under their original version.
