"""Package an x86-64 Linux release built with Cargo. Requires Python 3.11+."""
import argparse
import gzip
import hashlib
from io import BytesIO
from pathlib import Path
import tarfile
import tomllib

ROOT = Path(__file__).resolve().parent
APP_ID = "io.github.Deepanshu0211.Kite"


def archive(files):
    buf = BytesIO()
    with tarfile.open(fileobj=buf, mode="w", format=tarfile.GNU_FORMAT) as tar:
        directories = set()
        for name, data, mode in files:
            for parent in reversed(Path(name).parents):
                if parent == Path(".") or parent in directories:
                    continue
                entry = tarfile.TarInfo("./" + parent.as_posix() + "/")
                entry.type, entry.mode = tarfile.DIRTYPE, 0o755
                entry.uname = entry.gname = "root"
                tar.addfile(entry)
                directories.add(parent)
            info = tarfile.TarInfo(name)
            info.size, info.mode = len(data), mode
            info.uname = info.gname = "root"
            tar.addfile(info, BytesIO(data))
    return gzip.compress(buf.getvalue(), mtime=0)


def debian(control, data):
    out = BytesIO()
    out.write(b"!<arch>\n")
    for name, body in (("debian-binary", b"2.0\n"), ("control.tar.gz", control),
                       ("data.tar.gz", data)):
        out.write(f"{name:<16}{0:<12}{0:<6}{0:<6}{100644:<8}{len(body):<10}`\n".encode())
        out.write(body)
        if len(body) % 2:
            out.write(b"\n")
    return out.getvalue()


def main():
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("binary", type=Path)
    args.add_argument("output", type=Path)
    opts = args.parse_args()
    binary = opts.binary.read_bytes()
    if binary[:6] != b"\x7fELF\x02\x01" or binary[18:20] != b"\x3e\x00":
        args.error("Expected an x86-64 Linux executable")
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]
    debver = version.replace("-linux.", "~linux.")
    desktop = (ROOT / (APP_ID + ".desktop")).read_bytes().replace(b"\r\n", b"\n")
    icon = (ROOT.parent / "docs/kite.svg").read_bytes()
    guide = (ROOT / "README.md").read_bytes().replace(b"\r\n", b"\n")
    files = [
        ("./usr/bin/kite", binary, 0o755),
        (f"./usr/share/applications/{APP_ID}.desktop", desktop, 0o644),
        (f"./usr/share/icons/hicolor/scalable/apps/{APP_ID}.svg", icon, 0o644),
        ("./usr/share/doc/kite-launcher/README.md", guide, 0o644),
    ]
    control = f"""Package: kite-launcher
Version: {debver}
Section: utils
Priority: optional
Architecture: amd64
Maintainer: Deepanshu0211 <Deepanshu0211@users.noreply.github.com>
Depends: libc6 (>= 2.34), libgcc-s1, libgtk-4-1 (>= 4.8), libglib2.0-0 (>= 2.74)
Homepage: https://github.com/Deepanshu0211/Kite
Description: Keyboard launcher for Linux
 Search desktop apps, launch quicklinks, use snippets and calculate.
"""
    packages = {
        "kite-linux-amd64.deb": debian(
            archive([("./control", control.encode(), 0o644)]), archive(files)),
        "kite-linux-x86_64.tar.gz": archive([
            ("kite", binary, 0o755), ("README.md", guide, 0o644),
            (APP_ID + ".desktop", desktop, 0o644), (APP_ID + ".svg", icon, 0o644)]),
    }
    opts.output.mkdir(parents=True, exist_ok=True)
    hashes = []
    for name, content in packages.items():
        (opts.output / name).write_bytes(content)
        hashes.append(f"{hashlib.sha256(content).hexdigest()}  {name}\n")
    (opts.output / "SHA256SUMS.txt").write_bytes("".join(hashes).encode())


if __name__ == "__main__":
    main()
