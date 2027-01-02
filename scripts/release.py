#!/usr/bin/env python3
"""The game's version, and the checks and commands of a release (.github/workflows/release.yml).

  scripts/release.py version         print the version (Cargo.toml, [workspace.package])
  scripts/release.py check           fail if a place that shows or packages it disagrees
  scripts/release.py set 0.2.0       raise it everywhere

In the Release workflow:
  scripts/release.py plan            what this run may publish; refuses what can't be released
                                     INPUT_NOTES: what is new, for the head of the release's text
  scripts/release.py publish DIR     create the release with them (or add them, for a pushed tag)
  scripts/release.py publish DIR macos
                                     the same for the two macOS zips, which come later: they are
                                     added to the release that is there, and its text corrected
By hand, to look at what a release would have:
  scripts/release.py packages DIR [macos]    check the zips in DIR, print the notes
A file that is published already is never replaced, except SHA256SUMS, which grows.

Tests: python3 scripts/test_release.py
"""
import hashlib
import json
import os
import plistlib
import re
import subprocess
import sys
import tempfile
import tomllib
import zipfile
from pathlib import Path

ROOT = Path(os.environ.get("RELEASE_ROOT") or Path(__file__).resolve().parent.parent)
CRATES = tuple(sorted("knell-" + p.parent.name for p in (ROOT / "crates").glob("*/Cargo.toml")))
# System -> its program, inside the folder that is in each zip.
MAIN = {"linux-x86_64": "knellwake.x86_64", "windows-x86_64": "knellwake.exe"}
MACOS = {"macos-universal": "Knellwake.app/Contents/MacOS/Knellwake"}
# The part of a release's text that changes when the macOS files are there.
MACOS_BLOCK = re.compile(r"<!-- macos -->.*?<!-- /macos -->", re.S)
MACOS_LATER = """<!-- macos -->
**macOS:** the download follows; it is built separately, which usually takes an hour or two. Players \
with different protocol versions cannot play together, so until then Mac players may have to wait, \
or everyone stays on the old version for now.
<!-- /macos -->"""
MACOS_HERE = """<!-- macos -->
**macOS:** the files are here.
<!-- /macos -->"""
# macOS and Windows want plain numbers in a program's version, so no "-rc.1".
VALID = re.compile(r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)")


def fail(message):
    prefix = "::error::" if os.environ.get("GITHUB_ACTIONS") else "error: "
    sys.exit(prefix + message)


def read(path):
    return (ROOT / path).read_text(encoding="utf-8")


def version():
    v = str(tomllib.loads(read("Cargo.toml"))["workspace"]["package"].get("version"))
    if not VALID.fullmatch(v):
        fail(f"'{v}' in Cargo.toml is not a valid version: it has to look like 1.2.3.")
    return v


def protocol():
    return re.search(r"PROTOCOL_VERSION: u16 = (\d+)", read("crates/protocol/src/lib.rs"))[1]


def check():
    """One version everywhere. The game's title screen and the server take theirs from Cargo.toml
    when they are compiled; Godot puts project.godot's into the .app and the .exe."""
    v, wrong = version(), []
    for crate in CRATES:
        path = f"crates/{crate.removeprefix('knell-')}/Cargo.toml"
        if tomllib.loads(read(path))["package"].get("version") != {"workspace": True}:
            wrong.append(f"{path} needs version.workspace = true")
    locked = {p["name"]: p["version"] for p in tomllib.loads(read("Cargo.lock"))["package"]}
    for crate in CRATES:
        if locked.get(crate) != v:
            wrong.append(f"Cargo.lock has {crate} {locked.get(crate)}")
    godot = re.search(r'^config/version="(.*)"', read("godot/project.godot"), re.M)
    if not godot or godot[1] != v:
        wrong.append(f"godot/project.godot has config/version {godot and godot[1]}")
    presets = read("godot/export_presets.cfg")
    for key, value in re.findall(
        r'^application/((?:file_|product_|short_)?version)="(.*)"', presets, re.M
    ):
        if value:
            wrong.append(f"godot/export_presets.cfg has its own {key}: leave it empty")
    if wrong:
        fail(f"Cargo.toml has version {v}, but " + "; ".join(wrong)
             + f". 'scripts/release.py set {v}' sets Cargo.lock and project.godot.")
    return v


def set_version(new):
    if not VALID.fullmatch(new):
        fail(f"'{new}' is not a valid version: it has to look like 1.2.3.")
    crates = "|".join(CRATES)
    for path, pattern in (
        ("Cargo.toml", r'(^\[workspace\.package\]\nversion = ")[^"]*'),
        ("Cargo.lock", rf'(^name = "(?:{crates})"\nversion = ")[^"]*'),
        ("godot/project.godot", r'(^config/version=")[^"]*'),
    ):
        text, n = re.subn(pattern, rf"\g<1>{new}", read(path), flags=re.M)
        if not n:
            fail(f"found no version to set in {path}")
        (ROOT / path).write_text(text, encoding="utf-8")


def gh(*args):
    return subprocess.run(["gh", *args], check=True, stdout=subprocess.PIPE, text=True).stdout


def ask(what, path, jq):
    """Lines of an answer of GitHub's API. For what may be missing, ask for a list: it is empty
    when there is nothing, so any error is a real one and never means "no"."""
    path = f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}"
    try:
        return gh("api", "--paginate", path, "--jq", jq).splitlines()
    except (subprocess.CalledProcessError, OSError) as e:
        fail(f"Could not ask GitHub for {what} ({e}). Nothing was published.")


def releases():
    """Tag -> release, the newest first; drafts only for a token that can write."""
    found = {}
    for line in ask("the releases", "releases?per_page=100",
                    ".[] | {tag_name, draft, prerelease, body, "
                    "assets: [.assets[] | {name, state, digest}]} | tojson"):
        one = json.loads(line)
        found.setdefault(one["tag_name"], one)
    return found


def refuse_existing(tag, there):
    if tag in there:
        what = "release"
    elif f"refs/tags/{tag}" in ask("the tags", f"git/matching-refs/tags/{tag}", ".[].ref"):
        what = "tag"
    else:
        return
    fail(f"There is a {what} {tag} already (it may be a draft). Raise the version, or "
         f"delete the {what} if it is a leftover.")


def by_tag():
    return os.environ["GITHUB_EVENT_NAME"] == "push" and os.environ["GITHUB_REF"].startswith(
        "refs/tags/")


def plan():
    v = check()
    tag, ref, publish = f"v{v}", os.environ["GITHUB_REF"], False
    if by_tag():
        if ref != f"refs/tags/{tag}":
            fail(f"This is {ref}, but Cargo.toml has version {v}: the tag has to be {tag}.")
        publish = True
    elif os.environ["GITHUB_EVENT_NAME"] == "workflow_dispatch" and (
            os.environ.get("INPUT_PUBLISH") == "true"):
        if ref != "refs/heads/main":
            fail(f"Releases are made from main, not from {ref}.")
        # Drafts are invisible to this job's read-only token; publish() looks again and sees them.
        refuse_existing(tag, releases())
        publish = True
    text = notes()  # (stops here if the run was given notes that can't be used)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as f:
            f.write(f"The text of the release {tag}:\n\n---\n\n{text}")
    lines = f"version={v}\npublish={str(publish).lower()}\n"
    print(lines, end="")
    if out := os.environ.get("GITHUB_OUTPUT"):
        with open(out, "a", encoding="utf-8") as f:
            f.write(lines)


def zips(part="main"):
    """Name of a zip -> the program in it."""
    v = version()
    of = {}
    for system, program in (MACOS if part == "macos" else MAIN).items():
        of[f"knellwake-{v}-{system}.zip"] = program
        of[f"knellwake-server-{v}-{system}.zip"] = "knell-server" + ".exe" * ("windows" in system)
    return of


def news():
    """What the run was given as notes, for the head of the text. The field on GitHub's page has one
    line only, so "\\n" stands for a new one there; notes that have real ones are left as they are."""
    text = os.environ.get("INPUT_NOTES", "").replace("\r\n", "\n").strip()
    if "\n" not in text:
        text = text.replace("\\n", "\n").strip()
    if "<!-- macos -->" in text or "<!-- /macos -->" in text:
        fail("The notes have the marks of the macOS part in them; leave those out.")
    if not text:
        return ""
    # (Notes that begin with a heading of their own need no other.)
    return ("" if text.startswith("#") else "## What is new\n\n") + f"{text}\n\n"


def notes():
    v = version()
    return f"""\
{news()}## Which file

| | The game | The server (only for whoever runs one) |
| --- | --- | --- |
| Windows | `knellwake-{v}-windows-x86_64.zip` | `knellwake-server-{v}-windows-x86_64.zip` |
| macOS | `knellwake-{v}-macos-universal.zip` | `knellwake-server-{v}-macos-universal.zip` |
| Linux | `knellwake-{v}-linux-x86_64.zip` | `knellwake-server-{v}-linux-x86_64.zip` |

Unzip it and start the game. Nothing is signed, so Windows and macOS ask first: \
[how to open it](https://github.com/PNRxA/knellwake/blob/v{v}/docs/PLAYING.md#starting-it). \
Your wardens stay when you update.

{MACOS_LATER}

**Playing together:** this release speaks protocol {protocol()}. Everybody in a world needs a \
version with the same one.
"""


def check_package(path, z, program):
    """One folder named like the zip, in it the program and all licences; and this version."""
    top, names, game = path.name.removesuffix(".zip"), set(z.namelist()), "-server-" not in path.name
    if any(n.split("/")[0] != top for n in names):
        fail(f"{path.name} has more in it than the folder {top}")
    wanted = [program, "LICENSE", "THIRD_PARTY.txt"] + ["LICENSE-AUDIO.md"] * game
    app = program.split("/")[0] + "/Contents"
    if ".app/" in program:  # people move it away from the files beside it
        wanted += [f"{app}/Info.plist", f"{app}/Resources/THIRD_PARTY.txt"]
    for name in wanted:
        if f"{top}/{name}" not in names:
            fail(f"{path.name} has no {name}")
    if "windows" not in top and not z.getinfo(f"{top}/{program}").external_attr >> 16 & 0o100:
        fail(f"{program} in {path.name} has lost the permission to run")
    for name in wanted:
        if name.endswith("THIRD_PARTY.txt"):
            text = z.read(f"{top}/{name}").decode("utf-8")
            for part in ["RUST CRATES", "RUST STANDARD LIBRARY"] + ["GODOT ENGINE", "FONTS"] * game:
                if part not in text:
                    fail(f"{name} in {path.name} says nothing about: {part}")
        if name.endswith("Info.plist"):
            plist = plistlib.loads(z.read(f"{top}/{name}"))
            for key in ("CFBundleShortVersionString", "CFBundleVersion"):
                if plist.get(key) != version():
                    fail(f"the .app says {key} {plist.get(key)}, not {version()}")


def packages(folder, part="main"):
    """The zips of `part` below `folder`, no more and no fewer, and with everything in them."""
    want = zips(part)
    found = sorted((p for p in Path(folder).rglob("*.zip") if p.is_file()), key=lambda p: p.name)
    if [p.name for p in found] != sorted(want):
        fail(f"expected {', '.join(sorted(want))}, got "
             f"{', '.join(p.name for p in found) or 'nothing'}")
    for path in found:
        with zipfile.ZipFile(path) as z:
            if broken := z.testzip():
                fail(f"{path.name} is damaged at {broken}")
            check_package(path, z, want[path.name])
    return [str(p) for p in found]


def with_file(name, text, *args):
    """Runs gh with a file of that name and content as its last argument."""
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp, name)
        path.write_text(text, encoding="utf-8")
        print(gh(*args, str(path)))


def sums(files, published=()):
    """SHA256SUMS for local files and for zips that are published (GitHub knows their hash)."""
    of = {}
    for a in published:
        if a["name"].endswith(".zip"):
            if not (a["digest"] or "").startswith("sha256:"):
                fail(f"GitHub gives no SHA-256 for the published {a['name']}. Added nothing.")
            of[a["name"]] = a["digest"].removeprefix("sha256:")
    for f in files:
        of[Path(f).name] = hashlib.sha256(Path(f).read_bytes()).hexdigest()
    return "".join(f"{digest}  {name}\n" for name, digest in sorted(of.items()))


def add_files(there, files):
    """Adds what the release lacks. A published zip stays as it is, also when a repeated run built
    it anew: who has it, or its checksum, must not find another one under the same name."""
    tag, repo = there["tag_name"], os.environ["GITHUB_REPOSITORY"]
    # (An upload that broke off is not "uploaded"; --clobber clears it away.)
    done = [a for a in there["assets"] if a["state"] == "uploaded"]
    names = {a["name"] for a in done}
    missing = [f for f in files if Path(f).name not in names]
    # The checksums first, so that no zip is ever there without its line.
    if missing or "SHA256SUMS" not in names:
        with_file("SHA256SUMS", sums(missing, done),
                  "release", "upload", tag, "--repo", repo, "--clobber")
    if missing:
        gh("release", "upload", tag, *missing, "--repo", repo, "--clobber")


def set_macos_text(there, block):
    """Puts `block` into the text of a release; at its end if it has none (made by hand). The
    promise that the files follow never replaces what is there: a repeated run may find them."""
    old = there["body"] or ""
    if MACOS_BLOCK.search(old):
        if block == MACOS_LATER:
            return
        new = MACOS_BLOCK.sub(lambda _: block, old, count=1)
    else:
        new = f"{old.rstrip()}\n\n{block}\n".lstrip()
    # GitHub's default for an edit is not clear, so say what is so already.
    latest = not there["draft"] and not there["prerelease"] and ask(
        "the latest release", "releases/latest", ".tag_name") == [there["tag_name"]]
    with_file("notes.md", new, "release", "edit", there["tag_name"], "--repo",
              os.environ["GITHUB_REPOSITORY"], f"--latest={str(latest).lower()}", "--notes-file")


def publish_macos(folder):
    files, tag, there = packages(folder, "macos"), f"v{version()}", releases()
    if tag not in there:
        fail(f"There is no release {tag} to add the macOS files to.")
    # A late or repeated run: the release could have been deleted and made anew since.
    built = os.environ["GITHUB_SHA"]
    tagged = "".join(ask("the tag's commit", f"commits/tags/{tag}", ".sha"))
    if tagged != built:
        fail(f"{tag} is at {tagged}, but these files are built from {built}. Added nothing.")
    add_files(there[tag], files)
    set_macos_text(there[tag], MACOS_HERE)


def is_newest(there):
    """No higher version is published (a run may be repeated after the next release)."""
    ours = [int(n) for n in version().split(".")]
    return not any(
        VALID.fullmatch(tag[1:]) and [int(n) for n in tag[1:].split(".")] > ours
        for tag, one in there.items()
        if tag.startswith("v") and not one["draft"] and not one["prerelease"])


def publish(folder):
    files, tag, there = packages(folder), f"v{version()}", releases()
    if by_tag():
        if tag in there:  # made by hand: keep its text, add the files
            add_files(there[tag], files)
            set_macos_text(there[tag], MACOS_LATER)
            return
        where = ["--verify-tag"]
    else:
        # Again: the build took a while. With a tag that exists, gh would ignore --target.
        refuse_existing(tag, there)
        where = ["--target", os.environ["GITHUB_SHA"]]
    with tempfile.TemporaryDirectory() as tmp:
        text, checksums = Path(tmp, "notes.md"), Path(tmp, "SHA256SUMS")
        text.write_text(notes(), encoding="utf-8")
        checksums.write_text(sums(files), encoding="utf-8")
        # With files, gh makes a draft, uploads, then publishes: nobody sees it without them.
        print(gh("release", "create", tag, str(checksums), *files, *where,
                 "--repo", os.environ["GITHUB_REPOSITORY"], "--title", tag,
                 f"--latest={str(is_newest(there)).lower()}",
                 "--notes-file", str(text), "--generate-notes"))


def main(args):
    match args:
        case ["version"]:
            print(version())
        case ["check"]:
            print(f"version {check()} everywhere")
        case ["set", new]:
            set_version(new)
            print(f"version {check()} everywhere")
        case ["plan"]:
            plan()
        case ["packages", folder]:
            print(*packages(folder), "", notes(), sep="\n")
        case ["packages", folder, "macos"]:
            print(*packages(folder, "macos"), sep="\n")
        case ["publish", folder, *part] if part in ([], ["macos"]):
            try:
                publish_macos(folder) if part else publish(folder)
            except subprocess.CalledProcessError as e:
                fail(f"gh failed ({e.returncode}), see above. Look at the Releases page before you "
                     "try again; docs/RELEASING.md has the known reasons.")
        case _:
            sys.exit(__doc__)


if __name__ == "__main__":
    main(sys.argv[1:])
