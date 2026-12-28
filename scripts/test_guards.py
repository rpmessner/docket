"""Regression checks for the guards' public CLI and lint comparison."""
from collections import Counter
from pathlib import Path
import os
import re
import subprocess
import tempfile
import tomllib
import unittest

import lint_floor

ROOT = Path(__file__).resolve().parent.parent


def clean_env():
    """The environment without git's variables.

    Inside a commit hook git exports GIT_DIR, so a bare `git init <dir>` would
    re-initialise the real repository and mark it bare.
    """
    return {key: value for key, value in os.environ.items() if not key.startswith("GIT_")}


class LintFloorTests(unittest.TestCase):
    def setUp(self):
        self.floor = lint_floor.load(ROOT / "guard/lints.floor.toml")
        self.actual = lint_floor.load(ROOT / "Cargo.toml")

    def test_current_table_passes(self):
        self.assertEqual(lint_floor.check(self.floor, self.actual), [])

    def test_weakened_missing_and_new_allow_fail(self):
        table = self.actual["workspace"]["lints"]["clippy"]
        table["unwrap_used"] = "warn"
        del table["wildcard_enum_match_arm"]
        table["new_lint"] = "allow"
        self.assertEqual(len(lint_floor.check(self.floor, self.actual)), 3)

    def test_priority_change_fails(self):
        self.actual["workspace"]["lints"]["clippy"]["all"]["priority"] = 1
        self.assertIn("priority changed", "\n".join(lint_floor.check(self.floor, self.actual)))

    def test_strengthening_passes(self):
        self.actual["workspace"]["lints"]["clippy"]["unwrap_used"] = "forbid"
        self.assertEqual(lint_floor.check(self.floor, self.actual), [])

    def test_missing_release_overflow_check_fails(self):
        del self.actual["profile"]["release"]["overflow-checks"]
        self.assertIn("overflow-checks", "\n".join(lint_floor.check(self.floor, self.actual)))


class TextGuardTests(unittest.TestCase):
    def run_guard(self, source, extra=None):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            subprocess.run(["git", "init", "--quiet", directory], check=True, env=clean_env())
            (root / "guard").mkdir()
            (root / "guard/text-baseline.toml").write_text("min_tests = 1\nmax_expectations = 0\n")
            (root / "lib.rs").write_text(source)
            for name, text in (extra or {}).items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
            return subprocess.run(
                ["python3", str(ROOT / "scripts/guard_text.py")],
                cwd=root, capture_output=True, text=True, check=False, env=clean_env(),
            )

    def test_inherited_git_dir_leaves_that_repository_alone(self):
        # A commit made from a linked worktree exports that worktree's git directory.
        with tempfile.TemporaryDirectory() as directory:
            env = clean_env()
            real = Path(directory) / "real"
            git = ["git", "-C", str(real), "-c", "user.name=t", "-c", "user.email=t@example.invalid"]
            subprocess.run(["git", "init", "--quiet", str(real)], check=True, env=env)
            subprocess.run([*git, "commit", "--quiet", "--allow-empty", "-m", "init"], check=True, env=env)
            subprocess.run(
                [*git, "worktree", "add", "--quiet", "-b", "linked", str(Path(directory) / "linked")],
                check=True, env=env, capture_output=True,
            )
            config = real / ".git/config"
            before = config.read_text()
            previous = os.environ.get("GIT_DIR")
            os.environ["GIT_DIR"] = str(real / ".git/worktrees/linked")
            try:
                result = self.run_guard("#[test]\nfn test() {}\n")
            finally:
                if previous is None:
                    del os.environ["GIT_DIR"]
                else:
                    os.environ["GIT_DIR"] = previous
            self.assertEqual(result.returncode, 0, result.stdout)
            self.assertEqual(config.read_text(), before)

    def test_wildcard_match_is_not_discarded_assignment(self):
        result = self.run_guard("#[test]\nfn test() {}\nfn f() { match 1 { _ => () } }\n")
        self.assertEqual(result.returncode, 0, result.stdout)

    def test_forbidden_constructs_fail(self):
        for source, label in [
            ("unsafe {}", "unsafe code"),
            ("#[ignore]", "ignored test"),
            ("#[cfg(any())]", "disabled code"),
            ("#[cfg(false)]", "disabled code"),
            ("_ = thing();", "discarded assignment"),
            ("Box<dyn std::error::Error>", "erased error"),
            ('#[expect(clippy::float_arithmetic, reason = "pixels")]', "exceed baseline"),
            ("#[expect(clippy::float_arithmetic)]", "nonempty reason"),
        ]:
            with self.subTest(source=source):
                result = self.run_guard("#[test]\nfn test() {}\n" + source)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(label, result.stdout)

    def test_build_script_and_config_bypass_fail(self):
        for name, text, label in [
            ("build.rs", "fn main() {}", "build scripts"),
            (".cargo/config.toml", 'rustflags = ["--cap-lints=allow"]', "compiler-lint bypass"),
        ]:
            with self.subTest(name=name):
                result = self.run_guard("#[test]\nfn test() {}", {name: text})
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(label, result.stdout)

    def test_missing_tests_fail(self):
        result = self.run_guard("")
        self.assertNotEqual(result.returncode, 0)
        self.assertIn("below baseline", result.stdout)


class WindowControlTests(unittest.TestCase):
    def test_screens_use_the_shared_controls(self):
        crate = ROOT / "crates/docket-window"
        legacy = tomllib.loads((crate / "control-markers.toml").read_text())
        self.assertEqual(window_control_violations(crate / "src", legacy), [], "use the shared kit")

    def test_planted_controls_are_reported_but_kit_controls_are_not(self):
        with tempfile.TemporaryDirectory() as directory:
            src = Path(directory)
            (src / "kit").mkdir()
            for role in ("Button", "ComboBox", "Tab", "Link"):
                with self.subTest(role=role):
                    control = f'div().id("planted").role(gpui::Role::{role})'
                    (src / "kit" / "fixture.rs").write_text(control)
                    (src / "screen.rs").write_text(control)
                    self.assertEqual(window_control_violations(src, {}), [f"screen.rs:1: {role}"])
            (src / "screen.rs").write_text('div().id("planted").cursor_pointer()')
            self.assertEqual(window_control_violations(src, {}), ["screen.rs:1: cursor_pointer"])
            (src / "screen.rs").write_text('kit::secondary(t, "ordinary", label, state)')
            self.assertEqual(window_control_violations(src, {}), [])


# A screen can attach handlers to kit controls, or handle input on a canvas or
# layout surface. Drawing its own pointer/focus affordance or declaring an
# interactive role must go through the kit. Existing bespoke surfaces have a
# per-file budget by marker, so they don't grant an exemption to new screens.
CONTROL_MARKER = re.compile(
    r"\.\s*(?:(cursor_pointer|focusable)\s*\(\s*\)"
    r"|role\s*\(\s*(?:gpui::)?Role::(Button|CheckBox|ComboBox|Link|MenuItem|RadioButton|Tab)\b)"
)


def window_control_violations(src, legacy):
    violations = []
    for path in sorted(src.rglob("*.rs")):
        relative = path.relative_to(src)
        if relative.parts[0] in ("kit", "kit.rs", "input_tests", "input_tests.rs"):
            continue
        name = relative.as_posix()
        seen = Counter()
        source = path.read_text()
        for match in CONTROL_MARKER.finditer(source):
            marker = match.group(1) or match.group(2)
            seen[marker] += 1
            if seen[marker] > legacy.get(name, {}).get(marker, 0):
                line = source.count("\n", 0, match.start()) + 1
                violations.append(f"{name}:{line}: {marker}")
    return violations


if __name__ == "__main__":
    unittest.main()
