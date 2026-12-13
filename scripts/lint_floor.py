#!/usr/bin/env python3
"""Check lint levels, priorities, workspace inheritance and release overflow checks."""
import json
from pathlib import Path
import subprocess
import sys
import tomllib

RANK = {"allow": 0, "warn": 1, "deny": 2, "forbid": 3}


def load(path):
    with open(path, "rb") as source:
        return tomllib.load(source)


def lints(doc):
    tables = doc.get("lints") or doc.get("workspace", {}).get("lints", {})
    return {
        (tool, name): (value, 0) if isinstance(value, str)
        else (value["level"], value.get("priority", 0))
        for tool, table in tables.items()
        for name, value in table.items()
    }


def check(floor_doc, actual_doc):
    floor, actual = lints(floor_doc), lints(actual_doc)
    bad = []
    for key, (want, priority) in sorted(floor.items()):
        got, actual_priority = actual.get(key, (None, None))
        if want != "allow" and (got is None or RANK.get(got, -1) < RANK[want]):
            bad.append(f"{key}: floor {want}, found {got or 'missing'}")
        if got is not None and actual_priority != priority:
            bad.append(f"{key}: priority changed from {priority} to {actual_priority}")
    for key, (got, _) in sorted(actual.items()):
        if got == "allow" and floor.get(key, (None,))[0] != "allow":
            bad.append(f"{key}: allow is not in the floor")
    if actual_doc.get("profile", {}).get("release", {}).get("overflow-checks") is not True:
        bad.append("release overflow-checks must be true")
    return bad


def main():
    floor_path, manifest_path = map(Path, sys.argv[1:])
    floor_doc, actual_doc = load(floor_path), load(manifest_path)
    bad = check(floor_doc, actual_doc)
    metadata = json.loads(subprocess.check_output([
        "/usr/sbin/mise", "exec", "--", "cargo", "metadata", "--no-deps",
        "--format-version", "1", "--locked", "--manifest-path", str(manifest_path),
    ], text=True))
    members = set(metadata["workspace_members"])
    for package in metadata["packages"]:
        if package["id"] in members:
            manifest = load(package["manifest_path"])
            if manifest.get("lints") != {"workspace": True}:
                bad.append(f"{package['name']}: must inherit workspace lints without overrides")
    if bad:
        print("lint floor violated:\n  " + "\n  ".join(bad))
        return 1
    print(f"lint floor ok ({len(lints(floor_doc))} entries, {len(members)} crates)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
