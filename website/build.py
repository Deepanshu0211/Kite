"""Build the static guides and discovery files. The Pages CNAME selects the public origin."""
from dataclasses import dataclass
from html import escape
from pathlib import Path
from urllib.parse import quote
import argparse
import json
import struct

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
DOCS = ROOT / "docs"
REPO = "https://github.com/Deepanshu0211/Kite"
PAGES = "https://deepanshu0211.github.io/Kite/"
DOMAIN = "https://kiteweb.xyz/"
BASE = DOMAIN if (DOCS / "CNAME").exists() else PAGES
EXE = f"{REPO}/releases/latest/download/Kite.exe"
PREVIEW = f"{REPO}/releases/tag/v0.5.1-linux.1"


@dataclass(frozen=True)
class Page:
    slug: str
    title: str
    description: str
    heading: str = ""
    intro: str = ""
    image: str = ""
    alt: str = ""
    query: str = ""

    @property
    def url(self):
        return BASE + (self.slug + "/" if self.slug else "")


HOME = Page("", "Kite – Fast App Launcher for Windows 11 and Linux",
            "Find files, switch windows and paste saved replies with Kite, a free keyboard launcher for Windows 11. Try the browser demo or get the Linux preview.")
GUIDES = [
    Page("windows", "Kite for Windows 11 – Portable App Launcher & Shortcuts",
         "Install the 705 KiB portable Windows launcher. Find your notes by window title, assign a shortcut to Sound Settings and pin the apps you use every day.",
         "Kite for Windows 11", "Your meeting notes are somewhere behind twelve windows. Type part of the title and go straight back to them.",
         "switcher.png", "Kite window switcher with matching window titles", "notes"),
    Page("linux", "Kite for Linux – GTK 4 App Launcher for x86-64",
         "Install the Kite Linux preview on Debian 12 or use the portable archive. Set a keyboard shortcut, pin frequent apps and search GitHub from the launcher.",
         "Kite for Linux", "Launch an app, open a GitHub search or copy a saved reply. The Linux preview pairs Kite’s Rust search engine with a native GTK 4 interface.",
         "linux.png", "Kite’s Linux preview ranking applications on a sample desktop", "gh rust"),
    Page("file-search", "Find Files by Name on Windows 11 with Kite",
         "Find a spreadsheet by part of its name, open its folder or copy the path. Learn what Kite searches and how to find files outside the Windows Search index.",
         "Find a file by name", "You remember “budget” but forgot which folder you used. Find the spreadsheet, open the folder or copy its full path from the same search.",
         "files.png", "Kite file results with matching document names and parent folders", "budget"),
    Page("snippets", "Text Snippets for Windows – Save and Paste Replies in Kite",
         "Turn a short keyword into a reusable reply, signature or dated note. Learn how Kite saves snippets and when to use clipboard history instead.",
         "Save a reply once", "Turn a short keyword into a complete reply. With Kite for Windows you can bring up a saved answer without leaving a draft to search old messages.",
         "settings-snippet.png", "Kite’s snippet editor with a signature and a date placeholder", ";thanks"),
    Page("raycast-alternative", "Kite – A Lightweight Raycast Alternative for Windows 11",
         "Considering Kite as a Raycast alternative? Check app search, hotkeys, snippets, clipboard history and missing features before switching launchers on Windows.",
         "Switching from Raycast?", "Start with the things you do every day. Kite handles app search, files and reusable text on Windows 11. Check the gaps before you switch.",
         "shortcuts.png", "Kite shortcut editor for an app alias and a global shortcut", "budget"),
]


def metadata(page):
    site = {"@type": "WebSite", "@id": BASE + "#website", "name": "Kite",
            "url": BASE, "inLanguage": "en"}
    web = {"@type": "WebPage", "@id": page.url + "#page", "url": page.url,
           "name": page.title, "description": page.description, "inLanguage": "en",
           "isPartOf": {"@id": site["@id"]}}
    graph = [site, web]
    if page.slug:
        web["breadcrumb"] = {"@id": page.url + "#breadcrumbs"}
        graph.append({"@type": "BreadcrumbList", "@id": page.url + "#breadcrumbs",
                      "itemListElement": [
                          {"@type": "ListItem", "position": 1, "name": "Kite", "item": BASE},
                          {"@type": "ListItem", "position": 2, "name": page.heading, "item": page.url}]})
        web["primaryImageOfPage"] = {"@type": "ImageObject", "url": BASE + page.image}
    if page.slug in ("", "windows", "linux"):
        linux = page.slug == "linux"
        app = {"@type": "SoftwareApplication",
               "@id": BASE + ("linux/#app" if linux else "#app"),
               "name": "Kite for Linux" if linux else "Kite",
               "url": BASE + ("linux/" if linux else ""),
               "applicationCategory": "UtilitiesApplication",
               "operatingSystem": "Linux x86-64" if linux else "Windows 11 x64",
               "softwareVersion": "0.5.1-linux.1" if linux else "0.5.1",
               "description": page.intro if linux else HOME.description,
               "isAccessibleForFree": True, "sameAs": REPO,
               "offers": {"@type": "Offer", "price": 0, "priceCurrency": "USD"},
               "screenshot": BASE + ("linux.png" if linux else "settings.png"),
               "downloadUrl": PREVIEW if linux else EXE}
        if not linux:
            app["fileSize"] = "705 KiB"
        web["mainEntity"] = {"@id": app["@id"]}
        graph.append(app)
    if page == HOME:
        graph.append({"@type": "VideoObject", "@id": BASE + "#tour",
                      "name": "Find a budget file, switch to meeting notes and paste a saved reply",
                      "description": "Three tasks in Kite for Windows, illustrated with sample data.",
                      "thumbnailUrl": BASE + "walkthrough.webp?v=3",
                      "uploadDate": "2026-12-31T06:42:09Z", "duration": "PT15S",
                      "contentUrl": BASE + "Kite-demo.mp4?v=3",
                      "isPartOf": {"@id": web["@id"]}})
    schema = json.dumps({"@context": "https://schema.org", "@graph": graph},
                        ensure_ascii=False, indent=2)
    title, desc = escape(page.title), escape(page.description)
    return f"""<title>{title}</title>
<meta name="description" content="{desc}">
<meta name="robots" content="max-image-preview:large,max-video-preview:-1">
<meta name="theme-color" content="#ff674e">
<link rel="canonical" href="{page.url}">
<meta property="og:site_name" content="Kite">
<meta property="og:type" content="website">
<meta property="og:url" content="{page.url}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{desc}">
<meta property="og:image" content="{BASE}share.png">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="Kite keyboard launcher for Windows and Linux">
<meta name="twitter:card" content="summary_large_image">
<meta name="twitter:title" content="{title}">
<meta name="twitter:description" content="{desc}">
<meta name="twitter:image" content="{BASE}share.png">
<script type="application/ld+json">
{schema}
</script>"""


def guide(page):
    content = (HERE / (page.slug + ".html")).read_text(encoding="utf-8").strip()
    # Reserve the screenshot's native aspect ratio so the guide doesn't jump on load.
    with (DOCS / page.image).open("rb") as shot:
        header = shot.read(24)
        if header[:8] != b"\x89PNG\r\n\x1a\n":
            raise ValueError(f"Expected PNG screenshot: {page.image}")
        width, height = struct.unpack(">II", header[16:24])
    links = "".join(f'<a href="../{p.slug}/">{escape(p.heading)} →</a>' for p in GUIDES if p != page)
    action = PREVIEW if page.slug == "linux" else REPO + "/releases/latest"
    label = "Get Linux preview" if page.slug == "linux" else "Get Kite for Windows"
    return f"""<!doctype html>
<!-- Generated by website/build.py. Edit website/{page.slug}.html and rebuild. -->
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
{metadata(page)}
<link rel="icon" href="../kite.svg">
<link rel="preload" as="font" href="../fonts/jost.woff2" type="font/woff2" crossorigin>
<link rel="stylesheet" href="../kite.css?v=3">
<link rel="stylesheet" href="../guide.css">
</head>
<body class="guide">
<header>
  <a class="brand" href="../"><img src="../kite.svg" width="38" height="38" alt="">Kite</a>
  <nav aria-label="Main"><a href="../#guides">Guides</a><a href="../#demo">Try Kite</a><a href="../#speed">Benchmarks</a></nav>
  <a class="git" href="{REPO}">GitHub ↗</a>
</header>
<main>
  <section class="intro">
    <div>
      <h1>{escape(page.heading)}</h1>
      <p>{escape(page.intro)}</p>
      <div class="actions">
        <a class="button" href="{action}">{label} ↓</a>
        <a href="../?try={quote(page.query)}#demo">Try the demo ↗</a>
      </div>
    </div>
    <figure><img src="../{page.image}" alt="{escape(page.alt)}" width="{width}" height="{height}" fetchpriority="high"></figure>
  </section>
  <article>
{content}
  </article>
</main>
<footer><a class="brand" href="../">Kite</a><nav aria-label="Related guides">{links}</nav></footer>
</body>
</html>
"""


def outputs():
    if BASE == DOMAIN and (DOCS / "CNAME").read_text().strip() != "kiteweb.xyz":
        raise ValueError("Check the GitHub Pages custom domain before generating the site")
    home = DOCS / "index.html"
    source = home.read_text(encoding="utf-8")
    start, end = source.index("<title>"), source.index('<link rel="icon"')
    yield home, source[:start] + metadata(HOME) + "\n" + source[end:]
    for page in GUIDES:
        yield DOCS / page.slug / "index.html", guide(page)
    urls = "".join(f"  <url><loc>{p.url}</loc></url>\n" for p in [HOME, *GUIDES])
    yield DOCS / "sitemap.xml", ('<?xml version="1.0" encoding="UTF-8"?>\n'
                                 '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n'
                                 + urls + "</urlset>\n")
    yield DOCS / "robots.txt", f"User-agent: *\nAllow: /\n\nSitemap: {BASE}sitemap.xml\n"
    for path in [ROOT / "README.md", ROOT / "ROADMAP.md"]:
        text = path.read_text(encoding="utf-8")
        yield path, text.replace(PAGES, BASE).replace(DOMAIN, BASE)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    check = parser.parse_args().check
    for path, text in outputs():
        if path.exists() and path.read_text(encoding="utf-8") == text:
            continue
        if check:
            raise SystemExit(f"Outdated {path.name}. Run python website/build.py")
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8", newline="\n")
        print(path.relative_to(ROOT))
