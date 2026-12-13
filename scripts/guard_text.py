#!/usr/bin/env python3
"""Conservative text checks supplement Clippy, not a Rust parser or sandbox."""
from pathlib import Path
import re
import subprocess
import sys
import tomllib


def main():
    paths = subprocess.check_output(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],
    ).decode().split("\0")
    baseline = tomllib.loads(Path("guard/text-baseline.toml").read_text())
    bad = []
    expectations = tests = 0
    patterns = {
        "unsafe code": r"\bunsafe\b",
        "ignored test": r"#\s*\[\s*ignore\b",
        "disabled code": r"\bcfg\s*\(\s*(?:any\s*\(\s*\)|false)\s*\)",
        "discarded assignment": r"(?m)^\s*_\s*=(?![=>])",
        "erased error": r"\bdyn\s+(?:(?:std|core)::error::)?Error\b",
    }
    for name in sorted(set(paths)):
        path = Path(name)
        if not name or not path.is_file():
            continue
        # Accepted prototypes are not part of the Rust workspace.
        if path.parts[0] in {"mod", "probe-gpui"}:
            continue
        if path.name == "build.rs":
            bad.append(f"{name}: build scripts are forbidden")
        if path.suffix == ".rs":
            text = path.read_text()
            for label, pattern in patterns.items():
                if re.search(pattern, text):
                    bad.append(f"{name}: {label}")
            attributes = re.findall(r"#\s*!?\s*\[\s*expect\s*\((.*?)\)\s*\]", text, re.S)
            expectations += len(attributes)
            for attribute in attributes:
                if not re.search(r'\breason\s*=\s*"[^"\s][^"]*"', attribute):
                    bad.append(f"{name}: expectation needs a nonempty reason")
            tests += len(re.findall(r"#\s*\[\s*test\s*\]", text))
        if path.suffix in {".toml", ".yaml", ".yml", ".json"} or path.parts[0] == ".cargo":
            if re.search(r"RUSTFLAGS|rustflags|cap-lints|RUSTC_BOOTSTRAP", path.read_text()):
                bad.append(f"{name}: compiler-lint bypass in configuration")
    if expectations > baseline["max_expectations"]:
        bad.append(f"expectations {expectations} exceed baseline {baseline['max_expectations']}")
    if tests < baseline["min_tests"]:
        bad.append(f"tests {tests} below baseline {baseline['min_tests']}")
    if bad:
        print("text guard violated:\n  " + "\n  ".join(bad))
        return 1
    print(f"text guard ok ({tests} tests, {expectations} expectations)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
