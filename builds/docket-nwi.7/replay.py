"""PROTOTYPE (docket-nwi.7): replay last week's Go queue through rule.rank and compare with what happened.

Reads timeline.json (from extract.py). Prints the tables used in report.md and writes replay.json.
Usage: python3 replay.py
"""
import heapq, json, os, statistics
from collections import defaultdict
from datetime import datetime, timedelta

from rule import Candidate, Config, Running, rank, unblock_counts

HERE = os.path.dirname(os.path.abspath(__file__))
ORDER = ("docket", "skills", "dotfiles")
MIN_DUR = 60.0  # seconds; a one-message job still holds a slot briefly


def T(s):
    return datetime.fromisoformat(s).timestamp() if s else None


def load():
    d = json.load(open(f"{HERE}/timeline.json"))
    w0, w1 = T(d["window"][0]), T(d["window"][1])
    tickets = d["tickets"]
    go_mark = {k: T(v["at"]) for k, v in d["go"].items()}
    # Effective Go: an inherited Go mark can predate the ticket itself, so count from whichever is later.
    go = {k: max(g, T(tickets[k]["created_at"]) or g) if k in tickets else g for k, g in go_mark.items()}
    d["go_mark"] = go_mark
    closed = {k: T(v["closed_at"]) for k, v in tickets.items()}
    waiters = defaultdict(set)
    for tid, t in tickets.items():
        for b in t["blocked_by"]:
            waiters[b].add(tid)

    # Jobs per ticket, classified.
    by_ticket = defaultdict(list)
    for j in d["jobs"]:
        by_ticket[j["ticket"]].append(j)
    jobs = []
    for tid, js in by_ticket.items():
        js.sort(key=lambda j: j["start"])
        prev = None
        for j in js:
            s, e = T(j["start"]), T(j["end"])
            if prev is None:
                kind = "design_round" if j["brief_kind"] == "design" else "new"
            elif j["seg"] == "resume" or j["brief"] == prev["brief"]:
                kind = "resume"
            elif j["brief_kind"] == "design":
                kind = "design_round"
            elif prev["brief_kind"] == "design":
                kind = "after_pick"
            else:
                kind = "fix_round"
            jobs.append({"id": len(jobs), "ticket": tid, "project": j["project"], "kind": kind, "start": s,
                         "end": max(e, s + MIN_DUR), "prev": None if prev is None else prev["_id"],
                         "brief": j["brief"]})
            j["_id"] = jobs[-1]["id"]
            prev = j
    return d, w0, w1, tickets, go, closed, waiters, jobs


def first_after_go(jobs, go):
    """The job nwi.1 measures: the first job of a ticket that starts at or after its Go mark."""
    out = {}
    for j in sorted(jobs, key=lambda j: j["start"]):
        g = go.get(j["ticket"])
        if g is not None and j["start"] >= g and j["ticket"] not in out:
            out[j["ticket"]] = j["id"]
    return out


def eligibility(j, go, tickets, closed, first_ids, model):
    """When a job could first start, before slots. Returns (time, reason)."""
    if model == "late" or j["project"] not in ORDER:
        return j["start"], "actual start"
    if j["prev"] is not None and j["id"] not in first_ids.values():
        return None, "after previous job"  # resolved in the sim from the previous job's replayed end
    g = go.get(j["ticket"])
    if g is None or g > j["start"]:
        return j["start"], "no Go before start"
    t, why = g, "Go"
    for b in tickets.get(j["ticket"], {}).get("blocked_by", []):
        c = closed.get(b)
        if c and c > t:
            t, why = c, f"blocker {b} closed"
    if t > j["start"]:
        return j["start"], "started before blocker closed (stacked)"
    return t, why


def simulate(data, scenario):
    d, w0, w1, tickets, go, closed, waiters, jobs = data
    first_ids = first_after_go(jobs, d["go_mark"])
    sim_from = w0 - 2 * 86400
    jobs = [j for j in jobs if j["start"] >= sim_from and j["start"] < w1]
    byid = {j["id"]: j for j in jobs}
    nexts = defaultdict(list)
    for j in jobs:
        if j["prev"] in byid:
            nexts[j["prev"]].append(j)
    limit = scenario["limit"]
    model = scenario["eligible"]
    cfg_base = dict(limit=limit, project_order=ORDER, parked=frozenset())

    start, end = {}, {}
    ev = []  # (time, seq, type, job)
    seq = 0

    def push(t, typ, j):
        nonlocal seq
        heapq.heappush(ev, (t, seq, typ, j["id"]))
        seq += 1

    eligible_at = {}
    for j in jobs:
        j["fixed"] = j["start"] < w0 or j["project"] not in ORDER
    for j in jobs:
        if j["fixed"]:
            push(j["start"], "fixed", j)
            continue
        if j["prev"] in byid and j["id"] not in first_ids.values():
            continue  # pushed when its previous job ends
        if j["prev"] is not None and j["id"] not in first_ids.values():
            t, why = j["start"], "previous job outside the replay"
        else:
            t, why = eligibility(j, go, tickets, closed, first_ids, model)
        eligible_at[j["id"]] = (t, why)
        push(t, "eligible", j)

    queue, running, last_start = {}, {}, {}
    reasons = defaultdict(int)
    idle = []  # (from, to, waiting tickets, idle guaranteed projects)
    started_ticket = set()

    def schedule_next(j, t_end):
        for n in nexts.get(j["id"], []):
            if n["fixed"] or n["id"] in first_ids.values():
                continue
            if model == "late":
                t = n["start"] if t_end <= n["start"] else t_end
            else:
                t = t_end + max(0.0, n["start"] - j["end"])
            eligible_at[n["id"]] = (t, f"after {j['kind']} + actual gap")
            push(t, "eligible", n)

    def begin(j, t):
        start[j["id"]] = t
        end[j["id"]] = t + (j["end"] - j["start"])
        running[j["id"]] = j
        last_start[j["project"]] = t
        started_ticket.add(j["ticket"])
        push(end[j["id"]], "end", j)

    def waiter_ok_at(t):
        return lambda w: (go.get(w) is not None and go[w] <= t and (closed.get(w) is None or closed[w] > t)
                          and w not in started_ticket)

    last_t = None
    while ev:
        t = ev[0][0]
        if t > w1 + 3 * 86400:
            break
        while ev and ev[0][0] == t:
            _, _, typ, jid = heapq.heappop(ev)
            j = byid[jid]
            if typ == "fixed":
                begin(j, j["start"])
            elif typ == "eligible":
                queue[jid] = j
            elif typ == "end":
                running.pop(jid, None)
                schedule_next(j, t)
        count = unblock_counts(waiters, waiter_ok_at(t))
        cands = []
        for jid, j in queue.items():
            g = go.get(j["ticket"])
            cands.append(Candidate(ticket=f"{j['ticket']}#{jid}", project=j["project"], kind=j["kind"],
                                   priority=tickets.get(j["ticket"], {}).get("priority", 2), size="medium",
                                   go_at=g if g is not None else eligible_at[jid][0],
                                   unblocks=count(j["ticket"]) if j["kind"] in ("new", "design_round") else 0))
        run = [Running(r["ticket"], r["project"]) for r in running.values()]
        if scenario["rule"] == "new":
            grants = rank(cands, run, Config(**cfg_base, last_start=dict(last_start)))
            gids = [int(g.ticket.split("#")[1]) for g in grants]
            if w0 <= t < w1:
                for g in grants:
                    reasons[(g.slot, g.why.split(";")[0].split(" (")[0].split(" ")[0])] += 1
        else:  # today's rule, approximated: one global limit, finishing work takes any free slot, then priority, then first come
            free = limit - len(run)
            order = sorted(cands, key=lambda c: (0 if c.kind not in ("new", "design_round") else 1, c.priority,
                                                 eligible_at[int(c.ticket.split("#")[1])][0], c.ticket))
            gids = [int(c.ticket.split("#")[1]) for c in order[:max(0, free)]]
        for jid in gids:
            begin(queue.pop(jid), t)
        # Idle slots the rule leaves while work waits.
        if scenario["rule"] == "new":
            cap = limit + len(ORDER)
            if queue and len(running) < cap and w0 <= t < w1:
                proj_running = {r["project"] for r in running.values()}
                idle_g = [p for p in ORDER if p not in proj_running]
                nxt = ev[0][0] if ev else t
                idle.append({"from": t, "to": min(nxt, w1), "slots": cap - len(running),
                             "waiting": sorted({queue[q]["ticket"] for q in queue}), "idle_guaranteed": idle_g})
        last_t = t
    return {"reasons": dict(reasons), "start": start, "end": end, "eligible": eligible_at, "idle": idle, "first_ids": first_ids, "jobs": byid}


def pct(xs, p):
    if not xs:
        return None
    xs = sorted(xs)
    k = (len(xs) - 1) * p
    lo = int(k)
    hi = min(lo + 1, len(xs) - 1)
    return xs[lo] + (xs[hi] - xs[lo]) * (k - lo)


def main():
    data = load()
    d, w0, w1, tickets, go, closed, waiters, jobs = data
    scenarios = {
        "A": {"rule": "new", "limit": 8 - len(ORDER), "eligible": "early",
              "label": "New rule, limit 5 + 3 guaranteed = 8 total"},
        "B": {"rule": "new", "limit": 8, "eligible": "early", "label": "New rule, limit 8 + 3 guaranteed = 11 total"},
        "T": {"rule": "today", "limit": 8, "eligible": "early",
              "label": "Today's rule (approx.), limit 8, same eligibility as A/B"},
        "A-late": {"rule": "new", "limit": 8 - len(ORDER), "eligible": "late",
                   "label": "New rule, limit 5 + 3, each job eligible only at its actual start"},
    }
    res = {k: simulate(data, s) for k, s in scenarios.items()}
    first_ids = res["A"]["first_ids"]

    # Measured set: tickets in the three projects with Go in the window and a first job after Go.
    rows = []
    for tid, jid in first_ids.items():
        j = res["A"]["jobs"].get(jid)
        if not j or j["project"] not in ORDER or not (w0 <= d["go_mark"][tid] < w1):
            continue
        row = {"ticket": tid, "project": j["project"], "kind": j["kind"], "go": go[tid],
               "actual": max(0.0, j["start"] - go[tid]) / 3600, "eligible_why": res["A"]["eligible"].get(jid, (None, "?"))[1],
               "eligible": res["A"]["eligible"].get(jid, (None,))[0]}
        for k in scenarios:
            s = res[k]["start"].get(jid)
            row[k] = None if s is None else max(0.0, s - go[tid]) / 3600
        rows.append(row)
    go_in_win = defaultdict(int)
    for tid, g in d["go_mark"].items():
        p = tickets.get(tid, {}).get("project")
        if p and w0 <= g < w1:
            go_in_win[p] += 1

    for r in rows:
        r["actual_mark"] = (res["A"]["jobs"][first_ids[r["ticket"]]]["start"] - d["go_mark"][r["ticket"]]) / 3600
        r["created_after_mark"] = go[r["ticket"]] > d["go_mark"][r["ticket"]] + 60
    out = {"scenarios": scenarios, "rows": rows, "go_in_window": go_in_win}
    print("nwi.1 method (from the Go mark, even when it predates the ticket), actual median / p90:")
    for p in ORDER:
        xs = [r["actual_mark"] for r in rows if r["project"] == p]
        print(f"  {p:9} {pct(xs, .5):6.2f} / {pct(xs, .9):6.2f}  tickets filed after their inherited Go: "
              f"{sum(1 for r in rows if r['project'] == p and r['created_after_mark'])}")
    print("Per project, Go -> start, hours (median / p90), n")
    for p in ORDER:
        rs = [r for r in rows if r["project"] == p]
        line = f"{p:9} Go in window {go_in_win[p]:3} measured {len(rs):3} | actual {pct([r['actual'] for r in rs], .5):6.2f} / {pct([r['actual'] for r in rs], .9):6.2f}"
        for k in scenarios:
            xs = [r[k] for r in rs if r[k] is not None]
            miss = sum(1 for r in rs if r[k] is None)
            line += f" | {k} {pct(xs, .5):6.2f} / {pct(xs, .9):6.2f}" + (f" (+{miss} not started)" if miss else "")
        print(line)
    out["per_project"] = {
        p: {k: (pct([r[k] for r in rows if r["project"] == p and r[k] is not None], .5),
                pct([r[k] for r in rows if r["project"] == p and r[k] is not None], .9))
            for k in ["actual", *scenarios]} for p in ORDER}

    # Slot wait inside the replay (start - eligible), to separate the rule from the eligibility model.
    print("\nReplayed slot wait (start - eligible), minutes: median / p90 / max, by project")
    for k in scenarios:
        for p in ORDER:
            ws = []
            for jid, (e, _) in res[k]["eligible"].items():
                j = res[k]["jobs"][jid]
                if j["project"] == p and jid in res[k]["start"] and w0 <= e < w1:
                    ws.append((res[k]["start"][jid] - e) / 60)
            if ws:
                print(f"  {k:6} {p:9} n={len(ws):3} {pct(ws, .5):7.1f} / {pct(ws, .9):7.1f} / {max(ws):7.1f}"
                      f"  waited>0: {sum(1 for w in ws if w > 0.01)}")

    print("\nReplayed slot wait by kind, minutes (median / p90 / max, n waited>0 of n)")
    for k in scenarios:
        for grp, kinds in (("finishing", {"fix_round", "resume", "after_pick"}), ("new start", {"new", "design_round"})):
            ws = []
            for jid, (e, _) in res[k]["eligible"].items():
                j = res[k]["jobs"][jid]
                if j["project"] in ORDER and j["kind"] in kinds and jid in res[k]["start"] and w0 <= e < w1:
                    ws.append((res[k]["start"][jid] - e) / 60)
            print(f"  {k:6} {grp:9} {pct(ws, .5):6.1f} / {pct(ws, .9):6.1f} / {max(ws):6.1f}  {sum(1 for w in ws if w > .01)} of {len(ws)}")
    for k in ("A", "B"):
        print(f"grants by slot and reason, {k}:", dict(sorted(res[k]["reasons"].items())))
    print("\nTop 10 differences, actual vs A")
    diffs = sorted((r for r in rows if r["A"] is not None), key=lambda r: -abs(r["actual"] - r["A"]))[:10]
    for r in diffs:
        print(f"  {r['ticket']:16} {r['project']:8} actual {r['actual']:6.2f} h  A {r['A']:6.2f} h  B {r['B']:6.2f}  T {r['T']:6.2f}  eligible by: {r['eligible_why']}")
    out["top10"] = diffs
    for a, b in (("T", "A"), ("T", "B")):
        print(f"\nTop 10 differences, {a} (today's rule, same eligibility) vs {b} (new rule)")
        dd = sorted((r for r in rows if r[a] is not None and r[b] is not None), key=lambda r: -abs(r[a] - r[b]))[:10]
        for r in dd:
            print(f"  {r['ticket']:16} {r['project']:8} {r['kind']:12} {a} {r[a]*60:6.1f} min  {b} {r[b]*60:6.1f} min")
        out[f"top10_{a}_{b}"] = dd
    print("\nTop 10 differences, actual vs A-late (eligible only at actual start)")
    dd = sorted((r for r in rows if r["A-late"] is not None), key=lambda r: -abs(r["actual"] - r["A-late"]))[:10]
    for r in dd:
        print(f"  {r['ticket']:16} {r['project']:8} actual {r['actual']:6.2f} h  A-late {r['A-late']:6.2f} h")
    out["top10_late"] = dd

    for k in ("A", "B"):
        idle = [i for i in res[k]["idle"] if i["to"] > i["from"]]
        mins = sum(i["to"] - i["from"] for i in idle) / 60
        print(f"\nIdle slots with work waiting, scenario {k}: {len(idle)} stretches, {mins:.1f} min total")
        for i in sorted(idle, key=lambda i: i["from"] - i["to"])[:8]:
            print(f"  {datetime.utcfromtimestamp(i['from']):%m-%d %H:%M}-{datetime.utcfromtimestamp(i['to']):%H:%M}"
                  f" free {i['slots']} idle guaranteed {i['idle_guaranteed']} waiting {i['waiting'][:6]}")
        out[f"idle_{k}"] = idle

    # Concurrency check in the replay.
    for k in scenarios:
        pts = []
        for jid, s in res[k]["start"].items():
            pts += [(s, 1), (res[k]["end"][jid], -1)]
        pts.sort()
        cur = peak = 0
        for _, dlt in pts:
            cur += dlt
            peak = max(peak, cur)
        print(f"peak concurrency {k}: {peak}")
    # Actual concurrency from the same jobs.
    pts = []
    for j in jobs:
        if w0 <= j["start"] < w1:
            pts += [(j["start"], 1), (j["end"], -1)]
    pts.sort()
    cur = peak = 0
    above = 0.0
    for i, (t, dlt) in enumerate(pts):
        cur += dlt
        peak = max(peak, cur)
        if i + 1 < len(pts) and cur > 5:
            above += pts[i + 1][0] - t
    print(f"actual peak concurrency (pi jobs only): {peak}; minutes with more than 5 running: {above / 60:.0f}")
    json.dump(out, open(f"{HERE}/replay.json", "w"), indent=1, default=str)


if __name__ == "__main__":
    main()
