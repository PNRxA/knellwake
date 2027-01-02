#!/usr/bin/env python3
"""Tests for release.py, with a stand-in for gh: nothing here talks to GitHub."""
import ast
import io
import json
import os
import plistlib
import re
import shutil
import subprocess
import sys
import tempfile
import unittest
import zipfile
from pathlib import Path

import yaml

sys.path.insert(0, str(Path(__file__).resolve().parent))
import release  # noqa: E402

REPO = Path(__file__).resolve().parent.parent
FILES = ("Cargo.toml", "Cargo.lock", "godot/project.godot", "godot/export_presets.cfg",
         "crates/protocol/src/lib.rs") + tuple(
             f"crates/{c}/Cargo.toml" for c in ("client", "maps", "protocol", "server", "sim"))
NOBODY = "127.0.0.1:9"  # a port where no Lilypad server listens
# A GitHub in the file $FAKE_GH: releases (newest first), tags, what breaks. Notes every call.
FAKE_GH = f"""#!{sys.executable}
import hashlib, json, os, sys
args, file = sys.argv[1:], os.environ["FAKE_GH"]
state = json.load(open(file))
state["calls"].append(args)
rel = {{r["tag_name"]: r for r in state["releases"]}}
def done(error=None):
    json.dump(state, open(file, "w"))
    sys.exit(error)
def option(name):
    return next((a.split("=")[1] if "=" in a else args[i + 1]
                 for i, a in enumerate(args) if a.split("=")[0] == name), None)
def upload(r):
    for path in args[3:]:
        name = os.path.basename(path)
        if name != "SHA256SUMS" and not name.endswith(".zip"):
            continue
        if name.startswith(state.get("broken", "-")):
            done("HTTP 500")
        r["assets"] = [a for a in r["assets"] if a["name"] != name]
        data = open(path, "rb").read()
        r["assets"].append(dict(name=name, state="uploaded",
                                digest="sha256:" + hashlib.sha256(data).hexdigest()))
        if name == "SHA256SUMS":
            r["sums"] = data.decode()
if args[0] == "api":
    path = args[2].removeprefix("repos/o/r/")
    if path.startswith(state.get("broken", "-")):
        done("HTTP 502: Bad Gateway")
    if path == "releases/latest":
        print(state["latest"])
    elif path.startswith("releases"):
        for r in state["releases"]:
            print(json.dumps(r))
    elif path.startswith("git/matching-refs"):
        for t in state["tags"]:
            print("refs/tags/" + t)
    elif path.startswith("commits/tags/"):
        print(state["tagged"])
    done()
if state.get("broken") == args[1]:
    done("HTTP 403: Resource not accessible by integration")
if args[1] == "create":
    rel[args[2]] = dict(tag_name=args[2], draft=False, prerelease=False, body="", assets=[])
    state["releases"].insert(0, rel[args[2]])
if args[1] in ("create", "upload"):
    upload(rel[args[2]])
if option("--notes-file"):
    rel[args[2]]["body"] = open(option("--notes-file")).read()
if option("--latest") == "true":
    state["latest"] = args[2]
elif args[1] != "upload" and option("--latest") != "false":
    done("say what is the latest")
done()
"""


def rel(tag, body="", **kw):
    return {"tag_name": tag, "draft": False, "prerelease": False, "body": body, "assets": []} | kw


class Release(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.dir = Path(tmp.name)
        self.root = self.dir / "repo"
        for f in FILES:
            (self.root / f).parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(REPO / f, self.root / f)
        self.ok("set", "1.2.3")
        (self.dir / "bin").mkdir()
        (self.dir / "bin/gh").write_text(FAKE_GH)
        (self.dir / "bin/gh").chmod(0o755)

    def run_it(self, *args, state=None, keep=False, **env):
        gh = self.dir / "gh.json"
        if not keep:
            self.gh = {"releases": [], "tags": [], "tagged": "abc123", "latest": "v0.1.0"}
        gh.write_text(json.dumps(self.gh | (state or {}) | {"calls": []}))
        base = {k: v for k, v in os.environ.items() if not k.startswith(("GITHUB_", "GH_"))}
        r = subprocess.run(
            [sys.executable, REPO / "scripts/release.py", *args], text=True, capture_output=True,
            env=base | {"RELEASE_ROOT": str(self.root), "FAKE_GH": str(gh),
                        "PATH": f"{self.dir / 'bin'}:{os.environ['PATH']}",
                        "GITHUB_REPOSITORY": "o/r", "GITHUB_SHA": "abc123"} | env)
        self.gh = json.loads(gh.read_text())
        self.calls = self.gh.pop("calls")
        self.gh.pop("broken", None)
        return r

    def ok(self, *args, **kw):
        r = self.run_it(*args, **kw)
        self.assertEqual(r.returncode, 0, r.stderr)
        return r.stdout

    def refused(self, why, *args, **kw):
        r = self.run_it(*args, **kw)
        self.assertNotEqual(r.returncode, 0, r.stdout)
        self.assertIn(why, r.stderr)
        self.assertFalse([c for c in self.calls if c[0] == "release"], "must publish nothing")

    def edit(self, path, old, new):
        text = (self.root / path).read_text()
        self.assertIn(old, text)
        (self.root / path).write_text(text.replace(old, new, 1))

    BUTTON = {"GITHUB_EVENT_NAME": "workflow_dispatch", "GITHUB_REF": "refs/heads/main",
              "INPUT_PUBLISH": "true"}
    TAG = {"GITHUB_EVENT_NAME": "push", "GITHUB_REF": "refs/tags/v1.2.3"}

    def test_versions_that_disagree(self):
        self.ok("check")
        for path, old, new in (
            ("Cargo.toml", '"1.2.3"', '"1.2.4"'),
            ("Cargo.lock", 'knell-sim"\nversion = "1.2.3"', 'knell-sim"\nversion = "1.2.4"'),
            ("Cargo.lock", 'knell-maps"\nversion = "1.2.3"', 'knell-maps"\nversion = "1.2.4"'),
            ("godot/project.godot", '"1.2.3"', '"1.2.4"'),
            ("godot/export_presets.cfg", 'application/bundle_',
             'application/short_version="1.2.4"\napplication/bundle_'),
            ("crates/server/Cargo.toml", "version.workspace = true", 'version = "1.2.3"'),
        ):
            with self.subTest(path=path, new=new):
                self.edit(path, old, new)
                self.refused("Cargo.toml has version", "check")
                self.edit(path, new, old)

    def test_bad_version(self):
        for bad in ("1.2", "1.2.3-rc.1", "v1.2.3", "01.2.3", ""):
            with self.subTest(bad):
                self.refused("not a valid version", "set", bad)
                self.edit("Cargo.toml", '"1.2.3"', f'"{bad}"')
                self.refused("not a valid version", "plan", **self.BUTTON)
                self.edit("Cargo.toml", f'"{bad}"', '"1.2.3"')

    def test_plan(self):
        near = {"releases": [rel("v1.2.30"), rel("v0.1.2")], "tags": ["v1.2.30"]}
        self.assertIn("publish=true", self.ok("plan", state=near, **self.BUTTON))
        self.assertIn("publish=true", self.ok("plan", **self.TAG))
        trial = self.BUTTON | {"INPUT_PUBLISH": "false"}
        for env in (trial, trial | {"GITHUB_REF": "refs/tags/v1.2.3"},
                    {"GITHUB_EVENT_NAME": "push", "GITHUB_REF": "refs/heads/main"}):
            self.assertIn("publish=false", self.ok("plan", **env))

    def test_plan_refuses(self):
        for ref in ("refs/heads/claude/x", "refs/tags/v1.2.3", "refs/tags/main"):
            self.refused("from main", "plan", **self.BUTTON | {"GITHUB_REF": ref})
        self.refused("has to be v1.2.3", "plan", **self.TAG | {"GITHUB_REF": "refs/tags/v1.2.4"})
        self.lookups("plan")

    def lookups(self, *args):
        for state, why in (
            ({"releases": [rel("v2.0.0"), rel("v1.2.3")]}, "a release v1.2.3 already"),
            ({"tags": ["v1.2.3"]}, "a tag v1.2.3 already"),
            ({"broken": "releases"}, "Could not ask GitHub"),
            ({"broken": "git/matching-refs"}, "Could not ask GitHub"),
        ):
            with self.subTest(state):
                self.refused(why, *args, state=state, **self.BUTTON)

    NOTICES = "GODOT ENGINE, RUST CRATES, RUST STANDARD LIBRARY, FONTS"

    def names(self, *parts):
        """The zips of the version in the made-up repository, with what has to be in them."""
        return {f"knellwake{kind}-1.2.3-{system}.zip": files
                for part in parts for system, program in getattr(release, part.upper()).items()
                for kind, files in (
                    ("", [program, "LICENSE", "LICENSE-AUDIO.md", "THIRD_PARTY.txt"] + [
                        "Knellwake.app/Contents/Info.plist",
                        "Knellwake.app/Contents/Resources/THIRD_PARTY.txt"] * (part == "macos")),
                    ("-server", ["knell-server" + ".exe" * ("windows" in system), "LICENSE",
                                 "THIRD_PARTY.txt"]))}

    def zips(self, part="main", app_version="1.2.3", notices=NOTICES, without=None, top=None,
             mode=0o755):
        out = self.dir / f"zips-{part}"
        shutil.rmtree(out, ignore_errors=True)
        out.mkdir()
        plist = plistlib.dumps({"CFBundleShortVersionString": app_version,
                                "CFBundleVersion": app_version})
        for name, files in self.names(part).items():
            with zipfile.ZipFile(out / name, "w") as z:
                for file in files:
                    if file != without:
                        info = zipfile.ZipInfo(f"{top or name.removesuffix('.zip')}/{file}")
                        info.external_attr = mode << 16
                        z.writestr(info, plist if file.endswith(".plist") else notices)
        return out

    def there(self, tag="v1.2.3"):
        return next(r for r in self.gh["releases"] if r["tag_name"] == tag)

    def did(self):
        return [c[1] for c in self.calls if c[0] == "release"]

    def check_sums(self, *parts, tag="v1.2.3"):
        """The release has these zips, and SHA256SUMS exactly their lines."""
        assets = {a["name"]: a["digest"] for a in self.there(tag)["assets"]}
        del assets["SHA256SUMS"]
        self.assertEqual(sorted(assets), sorted(self.names(*parts)))
        self.assertEqual(self.there(tag)["sums"], "".join(
            f"{d.removeprefix('sha256:')}  {n}\n" for n, d in sorted(assets.items())))

    def test_packages(self):
        self.assertIn("speaks protocol ", self.ok("packages", str(self.zips())))
        self.ok("packages", str(self.zips("macos")), "macos")
        self.refused("the .app says", "packages", str(self.zips("macos", "1.0")), "macos")
        self.refused("expected", "publish", str(self.zips("macos")), **self.BUTTON)
        out = self.zips()
        (out / "knellwake-server-1.2.3-windows-x86_64.zip").unlink()
        self.refused("expected", "publish", str(out), **self.BUTTON)

    def test_what_is_in_a_package(self):
        for part in ("main", "macos"):
            args = ["macos"] * (part == "macos")
            for file in {f for files in self.names(part).values() for f in files}:
                with self.subTest(file):
                    self.refused(f"has no {file}", "packages",
                                 str(self.zips(part, without=file)), *args)
            self.refused("more in it than the folder", "packages",
                         str(self.zips(part, top="x")), *args)
            self.refused("permission to run", "packages", str(self.zips(part, mode=0o644)), *args)
        for one in self.NOTICES.split(", "):
            self.refused(f"nothing about: {one}", "publish", str(self.zips(
                notices=self.NOTICES.replace(one, ""))), **self.BUTTON)

    def test_publish(self):
        out = str(self.zips())
        self.lookups("publish", out)
        self.ok("publish", out, **self.BUTTON)
        create = self.calls[-1]
        self.assertEqual(self.did(), ["create"], "everything in one command")
        self.assertEqual(create[create.index("--target") + 1], "abc123")
        self.check_sums("main")
        self.assertIn(release.MACOS_LATER, self.there()["body"])
        self.assertEqual(self.gh["latest"], "v1.2.3")
        r = self.run_it("publish", out, state={"broken": "create"}, **self.BUTTON)
        self.assertNotEqual(r.returncode, 0)
        self.assertIn("gh failed", r.stderr)

    def test_notes(self):
        out = str(self.zips())
        for given, head in (
                ("One\\n\\n- `$(id)` \"two\" ${{ x }}", "## What is new\n\nOne\n\n- `$(id)` \"two\" ${{ x }}\n\n## Which file"),
                ("- a\r\n- b \\n c\r\n", "## What is new\n\n- a\n- b \\n c\n\n## Which file"),
                ("# Mine\\ntext", "# Mine\ntext\n\n## Which file"),
                ("  \\n ", "## Which file"), ("", "## Which file")):
            with self.subTest(given):
                self.ok("publish", out, INPUT_NOTES=given, **self.BUTTON)
                self.assertTrue(self.there()["body"].startswith(head), self.there()["body"][:200])
                self.assertIn(release.MACOS_LATER, self.there()["body"])
        # They stay when the Mac's files come, and the run's summary shows them before.
        self.ok("publish", out, INPUT_NOTES="Hello", **self.BUTTON)
        self.ok("publish", str(self.zips("macos")), "macos", keep=True, **self.BUTTON)
        self.assertTrue(self.there()["body"].startswith("## What is new\n\nHello\n\n"))
        self.assertNotIn(release.MACOS_LATER, self.there()["body"])
        summary = self.dir / "summary"
        self.ok("plan", INPUT_NOTES="Hello", GITHUB_STEP_SUMMARY=str(summary),
                **self.BUTTON | {"INPUT_PUBLISH": "false"})
        self.assertIn("Hello\n\n## Which file", summary.read_text())
        self.refused("marks of the macOS part", "plan", INPUT_NOTES="<!-- macos -->", **self.BUTTON)

    def test_latest(self):
        out = str(self.zips())
        for tag, kw, latest in (("v1.10.0", {}, "v1.10.0"), ("v1.2.2", {}, "v1.2.3"),
                                ("v1.10.0", {"draft": True}, "v1.2.3"),
                                ("v2.0.0", {"prerelease": True}, "v1.2.3"),
                                ("vnext", {}, "v1.2.3")):
            with self.subTest(tag, **kw):
                self.ok("publish", out, state={"releases": [rel(tag, **kw)], "latest": tag},
                        **self.BUTTON)
                self.assertEqual(self.gh["latest"], latest)

    def test_publish_for_a_tag(self):
        out = str(self.zips())
        self.ok("publish", out, **self.TAG)
        self.assertIn("--verify-tag", self.calls[-1])
        self.assertNotIn("--target", self.calls[-1])
        self.ok("publish", out, state={"releases": [rel("v1.2.3", "By hand")]}, **self.TAG)
        self.assertEqual(self.there()["body"], f"By hand\n\n{release.MACOS_LATER}\n")
        self.check_sums("main")
        self.refused("Could not ask GitHub", "publish", out, state={"broken": "releases"},
                     **self.TAG)

    def test_macos_late(self):
        """After the next release, whichever way this one was made."""
        for env in (self.BUTTON, self.TAG):
            self.ok("publish", str(self.zips()), **env)
            body = self.there()["body"].replace("\n", "\r\n") + "\r\nAfter"
            newer = rel("v1.3.0", "Newer")
            self.ok("publish", str(self.zips("macos")), "macos", keep=True, state={
                "releases": [newer, self.there() | {"body": body}], "latest": "v1.3.0"}, **env)
            self.assertEqual(self.did(), ["upload", "upload", "edit"])
            first = next(c for c in self.calls if c[1] == "upload")
            self.assertTrue(first[-1].endswith("SHA256SUMS"), "the checksums before the zips")
            self.check_sums("main", "macos")
            self.assertEqual(self.gh["latest"], "v1.3.0")
            self.assertEqual(self.there("v1.3.0"), newer)
            self.assertIn(release.MACOS_HERE, self.there()["body"])
            self.assertNotIn("follows", self.there()["body"])
            self.assertTrue(self.there()["body"].endswith("After"))

    def test_macos_fails_and_is_repeated(self):
        """Whatever breaks, what is published stays, and a repeated run finishes the job."""
        macos = str(self.zips("macos"))
        for broken in ("SHA256SUMS", "knellwake-1", "knellwake-server", "edit"):
            with self.subTest(broken):
                self.ok("publish", str(self.zips()), **self.BUTTON)
                before = {a["name"]: a["digest"] for a in self.there()["assets"]}
                r = self.run_it("publish", macos, "macos", keep=True, state={"broken": broken},
                                **self.BUTTON)
                self.assertNotEqual(r.returncode, 0)
                self.assertIn(release.MACOS_LATER, self.there()["body"])
                self.ok("publish", macos, "macos", keep=True, **self.BUTTON)
                after = {a["name"]: a["digest"] for a in self.there()["assets"]}
                for name in self.names("main"):
                    self.assertEqual(before[name], after[name])
                self.check_sums("main", "macos")
                self.assertIn(release.MACOS_HERE, self.there()["body"])
                self.assertEqual(self.gh["latest"], "v1.2.3")

    def test_published_files_are_never_replaced(self):
        for part, args in (("main", []), ("macos", ["macos"])):
            self.ok("publish", str(self.zips()), **self.TAG)
            self.ok("publish", str(self.zips("macos")), "macos", keep=True, **self.TAG)
            before = self.there()
            out = self.zips(part)
            one = next(out.glob("*.zip"))
            with zipfile.ZipFile(one, "a") as z:
                z.writestr(f"{one.stem}/new", "built anew")
            self.ok("publish", str(out), *args, keep=True, **self.TAG)
            self.assertNotIn("upload", self.did())
            self.assertEqual(self.there(), before)

    def test_macos_refuses(self):
        out = str(self.zips("macos"))
        there = {"releases": [rel("v1.2.3")]}
        for why, state in (
            ("There is no release v1.2.3", {}),
            ("Could not ask GitHub", {"broken": "releases"}),
            ("Could not ask GitHub", there | {"broken": "commits"}),
            ("Added nothing", there | {"tagged": "def456"}),
        ):
            self.refused(why, "publish", out, "macos", state=state, **self.BUTTON)
        self.refused("the .app says", "publish", str(self.zips("macos", "1.0")), "macos",
                     state=there, **self.BUTTON)


class Workflows(unittest.TestCase):
    FILES = {p.name: p for p in (REPO / ".github/workflows").iterdir()}

    def setUp(self):
        # (YAML reads the word `on` as a yes.)
        self.flows = {n: yaml.safe_load(p.read_text()) for n, p in self.FILES.items()}
        self.jobs = self.flows["release.yml"]["jobs"]

    @staticmethod
    def on_a_mac(job):
        """What it runs on, also by a matrix; not its steps, which the systems share."""
        where = json.dumps([job.get(k) for k in ("runs-on", "strategy")]).lower()
        return "macos" in where or "darwin" in where

    @staticmethod
    def needs(job):
        needs = job.get("needs", [])
        return {needs} if isinstance(needs, str) else set(needs)

    def test_no_mac_but_for_releases(self):
        """The owner's rule: never in CI, and nothing waits for one."""
        for name, flow in self.flows.items():
            macs = {n for n, job in flow["jobs"].items() if self.on_a_mac(job)}
            self.assertEqual(macs, {"macos"} if name == "release.yml" else set(), name)
        self.assertNotRegex(json.dumps(self.flows["ci.yml"]).lower(), "macos|darwin")
        self.assertEqual(self.jobs["macos"]["if"], "needs.version.outputs.publish == 'true'")
        waits = {"macos"}
        while more := {n for n, job in self.jobs.items() if self.needs(job) & waits} - waits:
            waits |= more
        self.assertEqual(waits, {"macos", "macos-release"})

    def test_a_release_needs_all_the_rest(self):
        self.assertEqual(self.needs(self.jobs["release"]), {"version", "tests", "build"})
        self.assertEqual(self.jobs["tests"]["uses"], "./.github/workflows/ci.yml")
        self.assertEqual(self.needs(self.jobs["macos-release"]), {"version", "release", "macos"})
        self.assertEqual(set(self.flows["release.yml"][True]), {"push", "workflow_dispatch"})
        self.assertEqual(self.flows["release.yml"][True]["push"], {"tags": ["v*"]})

    def test_only_publishing_jobs_may_write(self):
        for name, flow in self.flows.items():
            self.assertEqual(flow["permissions"], {"contents": "read"}, name)
            for n, job in flow["jobs"].items():
                if name == "online.yml":
                    # (It reads the package of another run.)
                    self.assertEqual(job["permissions"], {"contents": "read", "actions": "read"})
                    continue
                writes = n in ("release", "macos-release")
                self.assertEqual("permissions" in job, writes, n)
                if writes:
                    self.assertEqual(job["permissions"], {"contents": "write"})
                    self.assertEqual(job["if"], "needs.version.outputs.publish == 'true'")

    def test_the_same_tools_and_pinned_actions(self):
        for key in ("GODOT", "RUSTUP_TOOLCHAIN"):
            self.assertEqual(*(self.flows[n]["env"][key] for n in ("ci.yml", "release.yml")))
        for name, path in self.FILES.items():
            for used in re.findall(r"uses: (\S+)", path.read_text()):
                self.assertRegex(used, r"@[0-9a-f]{40}$|^\./", name)

    def test_what_is_typed_in_never_gets_into_a_command(self):
        for name, path in self.FILES.items():
            for line in path.read_text().splitlines():
                if "inputs.notes" in line:
                    self.assertEqual(line.strip(), "INPUT_NOTES: ${{ inputs.notes }}", name)

    def test_the_online_test_is_by_hand_and_keeps_its_logs(self):
        self.assertEqual(set(self.flows["online.yml"][True]), {"workflow_dispatch"})
        self.assertNotIn("upload-artifact", self.FILES["online.yml"].read_text())
        for step in self.flows["online.yml"]["jobs"]["online"]["steps"]:
            if "smoke.sh" in step.get("run", ""):
                self.assertRegex(step["run"], r"^ONLINE=1 .* > \S+ 2>&1$")

    def test_the_online_servers_address_stands_in_one_line_only(self):
        """Anywhere else it would get into tests or builds made at home."""
        file = ".github/workflows/release.yml"
        lines = [line for line in (REPO / file).read_text().splitlines()
                 if "vars.LILYPAD_SERVER ||" in line]
        self.assertEqual(len(lines), 1)
        host, port, key = re.search(
            r"\|\| '([a-z0-9.-]+):(\d+)/([a-z2-7]{52})' \}\}$", lines[0]).groups()
        for secret in (host, key):
            r = subprocess.run(["git", "grep", "--untracked", "-IiF", "-e", secret], cwd=REPO,
                               text=True, capture_output=True)
            self.assertEqual(r.stderr, "")
            self.assertEqual(r.stdout.splitlines(), [f"{file}:{lines[0]}"])
        self.assertNotIn("LILYPAD", self.FILES["ci.yml"].read_text())
        gets = {s["name"]: s["env"]["LILYPAD_SERVER"] for s in self.jobs["build"]["steps"]
                if "LILYPAD_SERVER" in s.get("env", {})}
        self.assertEqual(gets, {"Build the game": "${{ steps.online.outputs.address }}",
                                "What is in the packages starts": NOBODY})

    def test_only_the_online_test_meets_the_real_server(self):
        """The owner's rule: neither CI nor a release opens a world on it or joins through it."""
        for name in ("ci.yml", "release.yml"):
            self.assertNotIn("ONLINE=", self.FILES[name].read_text())
            self.assertNotIn("ONLINE:", self.FILES[name].read_text())
        # Whatever starts the released game gets the address where nobody is.
        for job in ("build", "macos"):
            plays = [s for s in self.jobs[job]["steps"] if "smoke" in s.get("run", "")]
            self.assertEqual([s["env"]["LILYPAD_SERVER"] for s in plays], [NOBODY])

    def test_smoke_runs_know_no_server_but_by_hand(self):
        """smoke.sh itself, with a game that only says which server it was told of."""
        with tempfile.TemporaryDirectory() as tmp:
            scripts = Path(tmp) / "scripts"
            scripts.mkdir()
            shutil.copy(REPO / "scripts/smoke.sh", scripts)
            (scripts / "play.sh").write_text('#!/bin/bash\necho "told $LILYPAD_SERVER"\n')
            (scripts / "play.sh").chmod(0o755)
            for what in ("short", "pad", "solo", "doors"):
                for more in ({}, {"ONLINE": "1"}):
                    env = {**os.environ, "LILYPAD_SERVER": "real.invalid:1/key", **more}
                    r = subprocess.run(["bash", str(scripts / "smoke.sh"), what], env=env,
                                       text=True, capture_output=True)
                    self.assertEqual(set(re.findall("told (.*)", r.stdout)), {NOBODY}, what)


class Scripts(unittest.TestCase):
    def test_nothing_newer_than_a_macs_own_python(self):
        """3.9: there `Path.write_text` can't be told the line ends."""
        for file in sorted((REPO / "scripts").glob("*.py")):
            for node in ast.walk(ast.parse(file.read_text())):
                if isinstance(node, ast.Call) and getattr(node.func, "attr", "") == "write_text":
                    self.assertNotIn("newline", [k.arg for k in node.keywords], file.name)


if __name__ == "__main__":
    unittest.main()
