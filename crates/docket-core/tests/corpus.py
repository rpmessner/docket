"""Opt-in independent canonical-form oracle for the real corpus.

mise exec -- python3 crates/docket-core/tests/corpus.py /path/to/main-repo ...
Reads files and foreman ls only; the manifest lives in a temporary directory.
"""
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

ORDER = "id title type status priority parent blocked_by related supersedes discovered_from labels created closed close_reason kind".split()
LISTS = {"blocked_by", "related", "supersedes", "labels"}
QUOTED = {"title", "close_reason"}


def canonical(ticket):
    lines = ["---"]
    for key in ORDER:
        value = ticket.get(key)
        if key == "kind" and value is None:
            continue
        if key in LISTS:
            value = sorted(value or [])
        if key in LISTS | QUOTED or value is None:
            value = json.dumps(value, ensure_ascii=False, separators=(",", ":"))
        lines.append(f"{key}: {value}")
    lines.append("---")
    result = "\n".join(lines) + "\n"
    if ticket["body"].strip():
        result += "\n" + ticket["body"].rstrip("\n") + "\n"
    return result


def main():
    repos = [Path(arg).resolve() for arg in sys.argv[1:]]
    assert repos, "pass main-checkout paths explicitly"
    canonical_files = []
    total = 0
    for repo in repos:
        result = subprocess.run(["foreman", "ls", "--json"], cwd=repo, capture_output=True, text=True, check=True)
        tickets = json.loads(result.stdout)
        for ticket in tickets:
            path = repo / "tickets" / f"{ticket['id']}.md"
            if path.read_bytes() == canonical(ticket).encode():
                canonical_files.append(str(path))
        total += len(tickets)
    print(f"Independent foreman-facts oracle: {len(repos)} repos, {total} files, {len(canonical_files)} canonical", flush=True)
    with tempfile.TemporaryDirectory(prefix="docket-canonical-") as temp:
        manifest = Path(temp) / "canonical-files.txt"
        manifest.write_text("\n".join(canonical_files))
        env = dict(os.environ, DOCKET_CORPUS_REPOS=os.pathsep.join(map(str, repos)), DOCKET_CANONICAL_FILES=str(manifest))
        subprocess.run(["cargo", "test", "-p", "docket-core", "--test", "codec", "corpus_round_trips_when_explicitly_requested", "--", "--nocapture"], env=env, check=True)


if __name__ == "__main__":
    main()
