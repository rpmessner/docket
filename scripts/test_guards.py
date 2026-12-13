"""Regression checks for the guards' public CLI and lint comparison."""
from pathlib import Path
import subprocess
import tempfile
import unittest

import lint_floor

ROOT = Path(__file__).resolve().parent.parent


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
            subprocess.run(["git", "init", "--quiet", directory], check=True)
            (root / "guard").mkdir()
            (root / "guard/text-baseline.toml").write_text("min_tests = 1\nmax_expectations = 0\n")
            (root / "lib.rs").write_text(source)
            for name, text in (extra or {}).items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(text)
            return subprocess.run(
                ["python3", str(ROOT / "scripts/guard_text.py")],
                cwd=root, capture_output=True, text=True, check=False,
            )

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


if __name__ == "__main__":
    unittest.main()
