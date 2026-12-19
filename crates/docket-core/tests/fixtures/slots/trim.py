"""Trim docket-nwi.7's replay timeline into the slot replay fixture (docket-nwi.9).

Reads builds/docket-nwi.7/timeline.json through the prototype's own loader, keeps only what the
replay reads, and records the prototype's grants for scenario A (total 8, lending off) as the
expected result. Times are integer microseconds since the Unix epoch.

Usage, from the repository root: python3 crates/docket-core/tests/fixtures/slots/trim.py
"""
import json
import os
import sys
from datetime import datetime, timezone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", ".."))
PROTOTYPE = os.path.join(ROOT, "builds", "docket-nwi.7")
sys.path.insert(0, PROTOTYPE)

import replay  # noqa: E402  (the prototype, unchanged)

EPOCH = datetime(1970, 1, 1, tzinfo=timezone.utc)


def micros(iso):
    if iso is None:
        return None
    delta = datetime.fromisoformat(iso) - EPOCH
    return (delta.days * 86400 + delta.seconds) * 1_000_000 + delta.microseconds


def float_micros(seconds):
    return None if seconds is None else round(seconds * 1_000_000)


def main():
    data = replay.load()
    d, w0, w1, tickets, go, closed, waiters, jobs = data
    first_ids = set(replay.first_after_go(jobs, d["go_mark"]).values())
    sim_from = w0 - 2 * 86400

    # The prototype's grants, in the order its rank returned them.
    calls = []
    real_rank = replay.rank

    def recording_rank(queue, running, cfg):
        grants = real_rank(queue, running, cfg)
        calls.extend((int(g.ticket.split("#")[1]), g.slot) for g in grants)
        return grants

    replay.rank = recording_rank
    scenario = {"rule": "new", "limit": 8 - len(replay.ORDER), "eligible": "early"}
    result = replay.simulate(data, scenario)
    replay.rank = real_rank

    kept = [j for j in jobs if sim_from <= j["start"] < w1]
    needed = set(d["go"]) | {j["ticket"] for j in kept}
    for tid, t in tickets.items():
        if t["blocked_by"]:
            needed.add(tid)
            needed.update(t["blocked_by"])
    raw = json.load(open(os.path.join(PROTOTYPE, "timeline.json")))
    out_tickets = {}
    for tid in sorted(needed):
        t = raw["tickets"].get(tid, {})
        mark = raw["go"].get(tid)
        out_tickets[tid] = {
            "priority": t.get("priority", 2),
            "blocked_by": sorted(t.get("blocked_by", [])),
            "closed": micros(t.get("closed_at")),
            "created": micros(t.get("created_at")),
            "go": micros(mark["at"]) if mark else None,
        }
    out_jobs = [
        {
            "id": j["id"],
            "ticket": j["ticket"],
            "project": j["project"],
            "kind": j["kind"],
            "start": float_micros(j["start"]),
            "end": float_micros(j["end"]),
            "prev": j["prev"],
            "first": j["id"] in first_ids,
        }
        for j in kept
    ]
    grants = [[float_micros(result["start"][jid]), jid, slot] for jid, slot in calls]
    fixture = {
        "source": "builds/docket-nwi.7/timeline.json via crates/docket-core/tests/fixtures/slots/trim.py",
        "window": [micros(raw["window"][0]), micros(raw["window"][1])],
        "order": list(replay.ORDER),
        "tickets": out_tickets,
        "jobs": out_jobs,
        "prototype_grants": grants,
    }
    with open(os.path.join(HERE, "replay.json"), "w") as f:
        json.dump(fixture, f, separators=(",", ":"), sort_keys=True)
        f.write("\n")
    print(f"{len(out_tickets)} tickets, {len(out_jobs)} jobs, {len(grants)} prototype grants")


if __name__ == "__main__":
    main()
