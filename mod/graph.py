#!/usr/bin/env python3
"""PROTOTYPE stand-in for `docket graph --json`. Usage: graph.py <repo>. Throwaway."""
import json, os, subprocess, sys
epics = []; roots = {}
for repo in sys.argv[1:]:
    name = os.path.basename(repo.rstrip("/")); roots[name] = repo
    T = json.loads(subprocess.run(["foreman", "ls", "--json"], cwd=repo, check=True, capture_output=True, text=True).stdout)
    by = {t["id"]: t for t in T}
    def state(t):
        if t["status"] == "closed": return "closed"
        if t["status"] == "in_progress": return "building"
        return "blocked" if any(by.get(b, {}).get("status") != "closed" for b in t["blocked_by"]) else "ready"
    def nat(i):
        return [int(p) if p.isdigit() else p for p in i.replace("-", ".").split(".")]
    for e in sorted((t for t in T if t["type"] == "epic"), key=lambda t: (t["status"] == "closed", t["created"]), reverse=False):
        kids = sorted((t for t in T if t["parent"] == e["id"]), key=lambda t: nat(t["id"]))
        if not kids: continue
        ids = {k["id"] for k in kids}; layer = {}
        def depth(i, seen=()):
            if i in layer: return layer[i]
            ins = [b for b in by[i]["blocked_by"] if b in ids and b not in seen]
            layer[i] = 1 + max((depth(b, seen + (i,)) for b in ins), default=-1); return layer[i]
        for k in kids: depth(k["id"])
        nodes = []
        E = [(b, k["id"]) for k in kids for b in k["blocked_by"] if b in ids]
        # Sugiyama-style: long edges get a virtual node in every layer they pass (one chain per source),
        # then rows are ordered by repeated barycenter sweeps down and up to cut crossings.
        L = max(layer.values()) + 1
        order = [[] for _ in range(L)]; pred = {}; succ = {}
        def link(u, v): succ.setdefault(u, []).append(v); pred.setdefault(v, []).append(u)
        for k in kids: order[layer[k["id"]]].append(k["id"])
        reach = {}
        for a_, b_ in E: reach[a_] = max(reach.get(a_, 0), layer[b_])
        for a_, far in reach.items():
            prev = a_
            for l in range(layer[a_] + 1, far):
                order[l].append((a_, l)); link(prev, (a_, l)); prev = (a_, l)
        for a_, b_ in E: link(a_ if layer[b_] == layer[a_] + 1 else (a_, layer[b_] - 1), b_)
        linked = lambda n: n in pred or n in succ
        order[0].sort(key=lambda n: (not linked(n), nat(n)))
        for _ in range(12):
            for sweep, nb in ((range(1, L), pred), (range(L - 2, -1, -1), succ)):
                for l in sweep:
                    other = {n: i for i, n in enumerate(order[l - 1 if nb is pred else l + 1])}
                    cur = {n: i for i, n in enumerate(order[l])}
                    def key(n):
                        ns = [other[x] for x in nb.get(n, []) if x in other]
                        return (0, sum(ns) / len(ns), cur[n]) if ns else ((0, cur[n], cur[n]) if linked(n) else (1, 0, cur[n]))
                    order[l].sort(key=key)
        rowof = {n: i for l in range(L) for i, n in enumerate(order[l])}
        for k in kids:
            l = layer[k["id"]]; r = rowof[k["id"]]
            d = os.path.join(repo, "builds", k["id"])
            docs = sorted(os.listdir(d)) if os.path.isdir(d) else []
            nodes.append({"root": repo, "id": k["id"], "title": k["title"], "type": k["type"], "state": state(k), "status": k["status"],
                "layer": l, "row": r, "priority": k["priority"], "labels": k["labels"], "created": k["created"], "closed": k["closed"],
                "close_reason": k["close_reason"], "blocked_by": k["blocked_by"], "body": k["body"] or "", "docs": docs,
                "unblocks": sum(1 for o in T if o["status"] != "closed" and k["id"] in o["blocked_by"])})
        edges = [[a_, b_, [rowof[(a_, l)] for l in range(layer[a_] + 1, layer[b_])]] for a_, b_ in E]
        epics.append({"repo": name, "root": repo, "id": e["id"], "title": e["title"], "status": e["status"], "nodes": nodes, "edges": edges})
epics.sort(key=lambda e: (e["status"] == "closed", -len(e["edges"])))
qs = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "questions.json")))
print(json.dumps({"repos": list(roots), "roots": roots, "epics": epics, "questions": qs}))
