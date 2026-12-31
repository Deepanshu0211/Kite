# Kite website

GitHub Pages publishes the static files in `docs/` on `main`. The homepage lives in `docs/index.html`. Edit guide content in the HTML fragments beside this file. Shared metadata, guide introductions, the sitemap and robots.txt are built by `website/build.py`. The published domain comes from `docs/CNAME`.

Run these commands from the repository root with Python 3.10 or later.

```sh
python -B website/build.py
python -B website/build.py --check
python -B benchmarks/test_report.py
python -B benchmarks/report.py --check
python -m http.server 8000 --bind 127.0.0.1 --directory docs
```

Check the homepage, its task examples, the download links, the benchmark switcher and the guides at http://127.0.0.1:8000/. Commit the generated pages along with their sources. When updating an app version or the demo, refresh the matching descriptions, file size, asset links and structured metadata. Keep the canonical URLs free of demo parameters and fragments.
