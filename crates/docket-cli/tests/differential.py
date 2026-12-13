"""Opt-in, read-only parity/timing over registered main checkouts.

python3 crates/docket-cli/tests/differential.py /absolute/path/to/release/docket
Requires foreman, git and Python 3.11+. Never invoked by the default gate.
"""
import hashlib
import json
import os
from pathlib import Path
import re
import statistics
import subprocess
import sys
import time
import tomllib

BINARY = str(Path(sys.argv[1]).resolve())
CONFIG = Path(os.environ.get("FOREMAN_CONFIG_DIR", str(Path.home() / ".config/foreman")))


def run(repo, binary, *args):
    result = subprocess.run([binary, *args, "--json"], cwd=repo, capture_output=True, text=True, timeout=30)
    if result.returncode:
        raise AssertionError((str(repo), binary, args, result.returncode, result.stderr, result.stdout))
    return json.loads(result.stdout)


def key(ident):
    return tuple((1, int(part), part) if part.isdigit() else (0, part) for part in re.split(r"([0-9]+)", ident) if part)


def natural(tickets):
    return sorted(tickets, key=lambda t: key(t["id"]))


def tree_order(tree):
    result = dict(tree)
    result["children"] = natural([tree_order(t) for t in tree["children"]])
    return result


def snapshot(repo):
    return {str(p): hashlib.sha256(p.read_bytes()).hexdigest() for p in (repo / "tickets").glob("*.md")}


def measure(repo, binary, args):
    times = []
    for _ in range(31):
        start = time.perf_counter_ns()
        result = subprocess.run([binary, *args, "--json"], cwd=repo, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=30)
        assert result.returncode == 0, result.stderr
        times.append((time.perf_counter_ns() - start) / 1_000_000)
    return dict(median_ms=statistics.median(times), min_ms=min(times), max_ms=max(times), p95_ms=sorted(times)[29])


def main():
    config = tomllib.loads((CONFIG / "foreman.toml").read_text())
    repos = {r["key"]: r for r in config["repos"]}
    overlay = CONFIG / "foreman.local.toml"
    if overlay.exists():
        for repo in tomllib.loads(overlay.read_text()).get("repos", []):
            repos[repo["key"]] = repos.get(repo["key"], {}) | repo
    total = 0
    largest = None
    size = 0
    checked = 0
    for entry in repos.values():
        repo = Path(entry["path"]).expanduser().resolve()
        if not (repo / "tickets").is_dir():
            continue
        # A linked worktree has a .git file, not the main checkout's directory.
        if not (repo / ".git").is_dir():
            raise AssertionError(f"not a registered main checkout: {repo}")
        before = snapshot(repo)
        reference = run(repo, "foreman", "ls")
        actual = run(repo, BINARY, "ls")
        assert actual == natural(reference), (repo, "ls")
        statuses = {t["id"]: t["status"] for t in reference}
        ready = run(repo, "foreman", "ready")
        omitted = [t["id"] for t in ready if statuses.get(t["parent"]) == "closed"]
        expected = sorted((t for t in ready if t["id"] not in omitted), key=lambda t: (t["priority"], t["created"], key(t["id"])))
        assert run(repo, BINARY, "ready") == expected, (repo, "ready")
        assert run(repo, BINARY, "tree") == natural([tree_order(t) for t in run(repo, "foreman", "tree")]), (repo, "tree")
        for ticket in reference:
            ident = ticket["id"]
            assert run(repo, BINARY, "show", ident) == run(repo, "foreman", "show", ident), (repo, "show", ident)
            assert run(repo, BINARY, "tree", ident) == tree_order(run(repo, "foreman", "tree", ident)), (repo, "tree", ident)
        assert snapshot(repo) == before, f"corpus changed during verification: {repo}; rerun"
        print(json.dumps(dict(repo=str(repo), tickets=len(reference), show=len(reference), tree=len(reference), ready_omitted_closed_parent=omitted, result="PASS")), flush=True)
        checked += 1
        total += len(reference)
        if len(reference) > size:
            largest, size = repo, len(reference)
    assert checked and largest is not None, "no corpus repos"
    print(json.dumps(dict(repos=checked, tickets=total, result="PASS")), flush=True)
    for args in [("ls",), ("ready",), ("tree",), ("show", run(largest, "foreman", "ls")[0]["id"])]:
        for binary in [BINARY, "foreman"]:
            print(json.dumps(dict(repo=str(largest), binary=binary, args=args, timing=measure(largest, binary, args))), flush=True)


if __name__ == "__main__":
    main()
