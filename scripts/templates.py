#!/usr/bin/env python3
"""Fetches single export templates out of Godot's 1.2 GB archive: templates.py 4.7.1 linux_release.x86_64 [windows_release_x86_64.exe ...]
They go where Godot looks for them."""
import io, os, sys, urllib.request, zipfile


class Remote(io.RawIOBase):
    """A file on a server, read in pieces."""

    def __init__(self, url):
        r = urllib.request.urlopen(urllib.request.Request(url, method="HEAD"))
        self.url, self.size, self.at = r.url, int(r.headers["Content-Length"]), 0

    def seekable(self):
        return True

    def readable(self):
        return True

    def tell(self):
        return self.at

    def seek(self, to, whence=0):
        self.at = to + (0, self.at, self.size)[whence]
        return self.at

    def readinto(self, b):
        end = min(self.at + len(b), self.size)
        if end <= self.at:
            return 0
        q = urllib.request.Request(self.url, headers={"Range": f"bytes={self.at}-{end - 1}"})
        data = urllib.request.urlopen(q).read()
        b[: len(data)] = data
        self.at += len(data)
        return len(data)


version, names = sys.argv[1], sys.argv[2:]
if os.name == "nt":
    base = os.path.join(os.environ["APPDATA"], "Godot")
elif sys.platform == "darwin":
    base = os.path.expanduser("~/Library/Application Support/Godot")
else:
    base = os.path.expanduser("~/.local/share/godot")
out = os.path.join(base, "export_templates", f"{version}.stable")
os.makedirs(out, exist_ok=True)
url = f"https://github.com/godotengine/godot/releases/download/{version}-stable/Godot_v{version}-stable_export_templates.tpz"
z = zipfile.ZipFile(io.BufferedReader(Remote(url), 1 << 22))
for n in names:
    with z.open(f"templates/{n}") as f, open(os.path.join(out, n), "wb") as g:
        while part := f.read(1 << 20):
            g.write(part)
    os.chmod(os.path.join(out, n), 0o755)
    print(n, os.path.getsize(os.path.join(out, n)) >> 20, "MB")
