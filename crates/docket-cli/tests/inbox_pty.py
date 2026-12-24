"""Exercise the installed command against fictional local Docket stores."""

import errno
import fcntl
import json
import os
from pathlib import Path
import pty
import re
import select
import struct
import subprocess
import sys
import tempfile
import termios
import time
import unittest

BINARY = Path(sys.argv.pop(1)).resolve() if __name__ == "__main__" else None
AT = "2026-12-20T00:00:00Z"
HEAD = "0123456789abcdef0123456789abcdef01234567"
PULL = "https://github.com/example/atlas/pull/42"
PICTURE = f"https://github.com/example/atlas/blob/{HEAD}/atlas-1/layout/example.png?raw=true"


def fixture(root):
    env = os.environ | {"HOME": str(root), "TERM": "xterm-256color"}
    for name in ("XDG_CONFIG_HOME", "XDG_STATE_HOME", "XDG_CACHE_HOME", "XDG_RUNTIME_DIR"):
        path = root / name.lower()
        path.mkdir(mode=0o700)
        env[name] = str(path)
    env["HC_SOCKET"] = str(root / "no-hc.sock")
    env["PATH"] = os.pathsep.join(
        p for p in os.defpath.split(os.pathsep) if not (Path(p) / "hc").exists()
    )
    for key in tuple(env):
        if key.startswith("GIT_"):
            env.pop(key)
    atlas = root / "atlas"
    subprocess.run(["git", "init", "-q", "-b", "main", atlas], env=env, check=True)
    (atlas / "tickets").mkdir()
    (atlas / "docket.toml").write_text('prefix = "atlas"\n')
    cfg = Path(env["XDG_CONFIG_HOME"]) / "docket"
    cfg.mkdir()
    (cfg / "config.toml").write_text(f"repos = [{json.dumps(str(atlas))}]\n")
    return env, atlas


def question(atlas, number, title, ask, *, evidence=(), history=(), **extra):
    path = atlas / ".git/docket/questions" / f"atlas-q-{number:016x}.md"
    path.parent.mkdir(parents=True, exist_ok=True)
    header = dict(id=path.stem, ticket="atlas-1", title=title, kind="text", options=[], status="open", created=AT) | extra
    bullets = lambda rows: "".join(f"- {json.dumps(item)}\n" for item in rows)
    path.write_text(f"---\n{json.dumps(header)}\n---\n\n{ask}\n\n## Evidence\n{bullets(evidence)}\n## History\n{bullets(history)}")
    return path


def step(atlas):
    path = atlas / ".git/docket/steps/atlas-s-0000000000000003.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(dict(
        id=path.stem, repo="atlas", instruction="Check the empty list", asked_by="fixture",
        then="Tell the coordinator your result.", created=AT, state="open",
        details=dict(actions=[dict(action="Open the empty list", run="demo --empty",
                                  expect="No placeholder rows.")]),
    )))
    return path


def forge(root, env, atlas, rows):
    def git(*args):
        subprocess.run(["git", "-C", atlas, *args], env=env, check=True)

    git("add", "docket.toml")
    git("-c", "user.name=Fixture", "-c", "user.email=fixture@example.test", "commit", "-qm", "Fixture")
    git("remote", "add", "origin", "https://github.com/example/atlas")
    git("update-ref", "refs/remotes/origin/main", "HEAD")
    git("symbolic-ref", "refs/remotes/origin/HEAD", "refs/remotes/origin/main")
    fixture_bin = root / "bin"
    fixture_bin.mkdir()
    path = fixture_bin / "gh"
    path.write_text("#!/bin/sh\ncase \"$1 $2\" in\n'pr list') /bin/cat \"$FIXTURE_PULLS\";;\n*) exit 91;;\nesac\n")
    path.chmod(0o700)
    env["PATH"] = f"{fixture_bin}{os.pathsep}{env['PATH']}"
    listing = root / "pulls.json"
    env["FIXTURE_PULLS"] = str(listing)
    listing.write_text(json.dumps(rows))
    return listing


def pull(number=42, **extra):
    return dict(number=number, title="Add the export", url=f"https://github.com/example/atlas/pull/{number}",
                headRefName="feat/atlas-42-export", headRefOid=HEAD, baseRefName="main", createdAt=AT,
                isDraft=False, mergeable="MERGEABLE", statusCheckRollup=[],
                body="Review: [Export checklist](https://example.test/checklist)", files=[]) | extra


def design(atlas):
    return question(atlas, 2, "Pick the export layout", "Choose a layout for the export summary.",
                    kind="design", options=["Full-screen", "Neither"], evidence=[PICTURE],
                    design_options={"Full-screen": {"layout": {"after": PICTURE}}, "Neither": {}})


class Terminal:
    def __init__(self, root, env, cols, rows=18):
        self.master, slave = pty.openpty()
        self.size(cols, rows)
        self.proc = subprocess.Popen([BINARY, "inbox"], cwd=root, env=env,
                                     stdin=slave, stdout=slave, stderr=slave)
        os.close(slave)
        self.output = b""

    def size(self, cols, rows):
        fcntl.ioctl(self.master, termios.TIOCSWINSZ, struct.pack("HHHH", rows, cols, 0, 0))

    def until(self, text):
        needle = text.encode()
        seen = b""
        deadline = time.monotonic() + 6
        while needle not in seen and time.monotonic() < deadline:
            ready, _, _ = select.select([self.master], [], [], max(0, deadline - time.monotonic()))
            if ready:
                try:
                    chunk = os.read(self.master, 65536)
                except OSError as e:
                    if e.errno != errno.EIO:
                        raise
                    break
                seen += chunk
                self.output += chunk
        if needle not in seen:
            raise AssertionError(f"Missing {text!r}: {seen!r}")
        return seen

    def send(self, keys):
        os.write(self.master, keys)

    def close(self):
        try:
            if self.proc.poll() is None:
                self.send(b"\x03")
                self.proc.wait(timeout=2)
        finally:
            if self.proc.poll() is None:
                self.proc.kill()
                self.proc.wait()
            os.close(self.master)


class Inbox(unittest.TestCase):
    def test_queue_opens_detail_at_both_widths(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            env, atlas = fixture(root)
            question(atlas, 1, "Choose the export window", "Which export window should we use?")
            for cols in (40, 60):
                with self.subTest(cols=cols):
                    term = Terminal(root, env, cols)
                    try:
                        frame = term.until("Enter Open")
                        self.assertIn(b"Needs you", frame)
                        self.assertIn(b"atlas-q-0000000000000001", frame)
                        term.send(b"\r")
                        detail = term.until("Esc Back")
                        self.assertIn(b"Which export window should we use?", detail)
                        self.assertIn(b"Owner access required", detail)
                    finally:
                        term.close()


    def test_selects_readable_local_records_and_returns_to_the_same_row(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            env, atlas = fixture(root)
            forge(root, env, atlas, [pull(), pull(43, title="Conflicted", mergeable="CONFLICTING")])
            question(atlas, 1, "Which date should we use?", "Which date should we use?")
            design(atlas)
            step(atlas)
            term = Terminal(root, env, 40, 36)
            try:
                queue = term.until("Enter Open")
                self.assertIn(b"Needs you", queue)
                self.assertIn(b"4 items", queue)
                self.assertNotIn(b"Conflicted", queue)
                term.send(b"\x1b[B\r")
                detail = term.until("Esc Back")
                self.assertIn(b"Compare the pictured options there.", detail)
                self.assertNotIn(b"Owner access required", detail)
                term.send(b"\x1b")
                self.assertIn("› Pick the export layout".encode(), term.until("Enter Open"))
                term.send(b"\x1b[B\r")
                detail = term.until("Esc Back")
                self.assertIn(b"No placeholder rows.", detail)
                self.assertIn(b"Owner access required", detail)
                term.send(b"\x1b")
                self.assertIn("› Check the empty list".encode(), term.until("Enter Open"))
                term.send(b"\x1b[B\r")
                detail = term.until("Esc Back")
                self.assertIn(b"Pull request URL", detail)
                text = re.sub(rb"\x1b\[[0-9;]*[A-Za-z]", b"", detail)
                self.assertIn(PULL.encode(), text.replace(b" ", b""))
                self.assertIn(HEAD[:20].encode(), detail)
                self.assertIn(HEAD[20:].encode(), detail)
                term.size(60, 36)
                wide = term.until("Esc Back")
                self.assertIn(PULL.encode(), wide)
                self.assertIn(HEAD.encode(), wide)
            finally:
                term.close()

    def test_pull_review_is_refused_where_the_owner_boundary_is_not_proved(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            env, atlas = fixture(root)
            forge(root, env, atlas, [pull()])
            receipts = atlas / ".git/docket/approvals"
            term = Terminal(root, env, 60, 36)
            try:
                term.until("Enter Open")
                term.send(b"\r")
                detail = term.until("Esc Back")
                self.assertIn(b"Owner access required", detail)
                self.assertNotIn(b"Review approval", detail)
                # Neither the review key nor the confirm key reaches a writer here.
                term.send(b"a")
                term.size(60, 37)
                refused = term.until("Esc Back")
                self.assertIn(b"Owner access required", refused)
                self.assertNotIn(b"Approve this head", refused)
                term.send(b"A")
                term.send(b"\x1b[200~A\x1b[201~\r")
                term.size(61, 36)
                again = term.until("Esc Back")
                self.assertNotIn(b"Approve this head", again)
                self.assertNotIn(b"Saving", again)
                self.assertEqual(list(receipts.rglob("*.json")) if receipts.exists() else [], [])
            finally:
                term.close()

    def test_approved_and_unreadable_pull_receipts_are_not_invitations(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            env, atlas = fixture(root)
            forge(root, env, atlas, [pull(), pull(43, title="Unreadable receipt")])
            approvals = atlas / ".git/docket/approvals/example/atlas"
            for number in (42, 43):
                (approvals / str(number)).mkdir(parents=True)
            (approvals / "42" / f"{HEAD}.json").write_text(json.dumps(dict(
                version=1, pull=PULL, head=HEAD, by="owner", source="window", at=AT)))
            bad = approvals / "43" / f"{HEAD}.json"
            bad.write_text("not JSON")
            term = Terminal(root, env, 60, 36)
            try:
                initial = term.until("r Refresh")
                self.assertIn(b"No waiting items confirmed", initial)
                self.assertIn(b"state=error:app=docket-inbox", initial)
                self.assertNotIn(b"Unreadable receipt", initial)
                bad.unlink()
                term.send(b"r")
                queue = term.until("Enter Open")
                self.assertIn(b"Unreadable receipt", queue)
                self.assertNotIn(b"Add the export", queue)
                self.assertIn(b"state=blocked:app=docket-inbox", queue)
            finally:
                term.close()

    def test_partial_read_invalidates_stale_detail_without_pulsing_blocked(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            env, atlas = fixture(root)
            listing = forge(root, env, atlas, [pull()])
            first = question(atlas, 2, "Find the date", "The date was changed.")
            listing.write_text("broken forge listing")
            term = Terminal(root, env, 40, 26)
            try:
                partial = term.until("Enter Open")
                self.assertIn(b"state=working:app=docket-inbox", partial)
                self.assertIn(b"state=blocked:app=docket-inbox", partial)
                self.assertIn("Pull requests · unavailable".encode(), partial)
                # Insert a row earlier in sort order. The existing selected ID stays bound.
                extra = question(atlas, 1, "Another row", "Do not switch to this row.")
                term.send(b"r")
                self.assertIn("› Find the date".encode(), term.until("Enter Open"))
                term.send(b"\r")
                self.assertIn(b"The date was changed.", term.until("Esc Back"))
                question(atlas, 2, "Find the date", "An updated date, same row.")
                term.send(b"r")
                self.assertIn("› Find the date".encode(), term.until("Enter Open"))
                term.send(b"\r")
                self.assertIn(b"An updated date, same row.", term.until("Esc Back"))
                self.assertEqual(term.output.count(b"state=blocked:app=docket-inbox"), 1)
                first.unlink()
                extra.unlink()
                term.send(b"r")
                empty = term.until("r Refresh")
                self.assertIn(b"state=error:app=docket-inbox", empty)
                self.assertIn(b"No waiting items confirmed", empty)
                self.assertNotIn(b"Nothing needs you", empty)
                listing.write_text("[]")
                term.send(b"r")
                complete = term.until("r Refresh")
                self.assertIn(b"state=idle:app=docket-inbox", complete)
                self.assertIn(b"Nothing needs you", complete)
            finally:
                term.close()

    def test_short_screen_keeps_identity_and_scrolls_full_detail(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            env, atlas = fixture(root)
            question(atlas, 1, "選" * 60, "\n".join(["Équipe 👩‍💻 working"] * 24 + ["Last line of the question"]))
            term = Terminal(root, env, 40, 13)
            try:
                queue = term.until("Enter Open")
                self.assertIn("…".encode(), queue)
                self.assertIn(b"atlas-q-0000000000000001", queue)
                term.send(b"\r")
                detail = term.until("Esc Back")
                self.assertIn("↑ ↓ Scroll".encode(), detail)
                self.assertNotIn(b"Last line of the question", detail)
                term.send(b"\x1b[B" * 40)
                bottom = term.until("Esc Back")
                self.assertIn(b"Last line of the question", bottom)
                self.assertIn(b"Owner access required", bottom)
                term.send(b"\x1b")
                queue = term.until("Enter Open")
                self.assertIn("› 選".encode(), queue)
            finally:
                term.close()

    def test_compose_cannot_navigate_or_leak_terminal_controls(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            env, atlas = fixture(root)
            path = question(atlas, 1, "Paint safely", "Read here: \x1b]7501;state=idle\x07 end.")
            before = path.read_bytes()
            term = Terminal(root, env, 40, 13)
            try:
                term.until("Enter Open")
                term.send(b"\x1b[20")
                term.send(b"0~r\x1b[B\nApprove\x1b[20")
                term.send(b"1~\r")
                term.size(60, 20)  # get a new frame after consuming compose
                redraw = term.until("r Refresh")
                self.assertIn(b"Enter Open", redraw)
                self.assertNotIn(b"Item details", redraw)
                term.send(b"\r")
                detail = term.until("Esc Back")
                self.assertIn(b"]7501;state=idle end.", detail)
                self.assertNotIn(b"\x1b]7501;state=idle", term.output)
                self.assertEqual(path.read_bytes(), before)
            finally:
                term.close()


    def test_unproved_owner_boundary_refuses_every_write_key(self):
        with tempfile.TemporaryDirectory() as scratch:
            root = Path(scratch)
            env, atlas = fixture(root)
            ask = question(atlas, 1, "Confirm the export", "Ship the export?", kind="confirm")
            work = step(atlas)
            before = (ask.read_bytes(), work.read_bytes())
            term = Terminal(root, env, 50, 24)
            try:
                term.until("Enter Open")
                term.send(b"\r")
                term.until("Esc Back")
                term.send(b"a")
                refused = term.until("Owner access required")
                self.assertNotIn(b"Review", refused)
                term.send(b"a")
                term.until("Owner access required")
                term.send(b"\x1b")
                term.until("Enter Open")
                term.send(b"\x1b[B\r")
                term.until("Esc Back")
                term.send(b"d")
                term.until("Owner access required")
                term.send(b"c")
                term.until("Owner access required")
                self.assertEqual((ask.read_bytes(), work.read_bytes()), before)
            finally:
                term.close()


    @unittest.skipUnless(os.environ.get("DOCKET_INBOX_SCRATCH_BIN"), "needs the scratch-owner build")
    def test_scratch_owner_answers_and_finishes_steps(self):
        global BINARY
        saved, BINARY = BINARY, Path(os.environ["DOCKET_INBOX_SCRATCH_BIN"]).resolve()
        try:
            with tempfile.TemporaryDirectory() as scratch:
                root = Path(scratch)
                env, atlas = fixture(root)
                env["DOCKET_INBOX_SCRATCH_OWNER"] = str(root)
                ask = question(atlas, 1, "Confirm the export", "Ship the export?", kind="confirm")
                text = question(atlas, 3, "Name it", "What should it be called?")
                work = step(atlas)
                term = Terminal(root, env, 50, 40)
                try:
                    term.until("Enter Open")
                    term.send(b"\r")
                    detail = term.until("a Accept")
                    self.assertNotIn(b"Owner access required", detail)
                    term.send(b"a")
                    review = term.until("s Send answer")
                    self.assertIn(b"Accept", review)
                    status = lambda path: re.search(r'"status":\s*"(\w+)"', path.read_text()).group(1)
                    self.assertEqual(status(ask), "open")
                    term.send(b"s")
                    term.until("Answer saved")
                    self.assertEqual(status(ask), "answered")
                    # Compose: the pasted text and its Enter review nothing; a second Enter does.
                    term.send(b"\x1b[B\r")
                    term.until("t Write answer")
                    term.send(b"t")
                    term.until("Enter Review")
                    term.send(b"\x1b[200~s send\nd c a\x1b[201~\r")
                    composing = term.until("d c a")
                    self.assertIn(b"Enter Review", composing)
                    self.assertEqual(status(text), "open")
                    term.send(b"\r")
                    term.until("s Send answer")
                    self.assertEqual(status(text), "open")
                    term.send(b"s")
                    term.until("Answer saved")
                    self.assertIn("d c a", text.read_text())
                    term.send(b"\x1b[B\r")
                    term.until("d Done")
                    term.send(b"d")
                    term.until("Result (optional)")
                    term.send(b"12 rows\r")
                    term.until("s Mark done")
                    term.send(b"s")
                    term.until("Step marked done")
                    self.assertIn("12 rows", work.read_text())
                    term.until("Nothing needs you")
                finally:
                    term.close()
        finally:
            BINARY = saved


if __name__ == "__main__":
    unittest.main()
