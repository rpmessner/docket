"""PROTOTYPE (docket-nwi.7): read last week's records into one timeline file.

Read-only. Sources, as in docket-nwi.1:
- Go time: <git-common>/docket/notices.json ready.<id>.mark, plus current .git/docket/go marks
  (via `docket ready --go --json`, which also resolves inherited Go).
- Build jobs: pi sessions (~/.pi/agent/sessions/*/*.jsonl). A job starts at a user message
  "Read <repo>/builds/<id>/<brief>.md and do what it says". A session is cut into active segments
  at idle gaps over IDLE_GAP; a later segment with no new brief message is a resume.
- Tickets: tickets/*.md frontmatter (priority, blocked_by, labels, status, closed date).
- Created time: 00:00 US Eastern on the ticket's created date (the earliest it could have existed).
  The first commit adding the file is kept for reference only: tickets are committed in batches,
  often after their build started.
- Close time: first commit on any branch that adds `status: closed` to the ticket file; else the
  file's mtime if it falls on the closed date; else noon US Eastern on the closed date.
- Current holds: <git-common>/docket/hold/<id> (live snapshot only; released holds are gone).

Writes timeline.json next to this file. Usage: python3 extract.py
"""
import glob, json, os, re, subprocess, sys
from datetime import datetime, timedelta, timezone

HERE = os.path.dirname(os.path.abspath(__file__))
HOME = os.path.expanduser("~")
REPOS = {
    "docket": f"{HOME}/dev/utils/docket",
    "skills": f"{HOME}/dev/utils/skills",
    "dotfiles": f"{HOME}/dev/dotfiles",
}
WIN_END = datetime(2026, 12, 19, 4, 20, tzinfo=timezone.utc)
WIN_START = WIN_END - timedelta(days=7)
SCAN_FROM = WIN_START - timedelta(days=2)
IDLE_GAP = timedelta(minutes=30)
BRIEF = re.compile(r"Read (\S+?)/builds/([\w.\-]+)/([\w.\-/]+\.md) and do what it says")
EASTERN = timezone(timedelta(hours=-5))


def parse_ts(s):
    s = s.replace("Z", "+00:00")
    m = re.match(r"(.*?\.\d{6})\d*(.*)", s)
    if m:
        s = m.group(1) + m.group(2)
    return datetime.fromisoformat(s).astimezone(timezone.utc)


def frontmatter(path):
    txt = open(path).read()
    if not txt.startswith("---"):
        return {}
    fm = txt.split("---", 2)[1]
    out = {}
    for line in fm.splitlines():
        if ":" not in line:
            continue
        k, v = line.split(":", 1)
        v = v.strip()
        try:
            out[k.strip()] = json.loads(v)
        except Exception:
            out[k.strip()] = v.strip('"')
    return out


def close_commits(root):
    """ticket id -> earliest commit time adding 'status: closed' (any branch)."""
    log = subprocess.run(
        ["git", "-C", root, "log", "--all", "--since=2026-12-01", "-p", "--format=@@C %cI", "--", "tickets/"],
        capture_output=True, text=True).stdout
    out, cur_t, cur_f = {}, None, None
    for line in log.splitlines():
        if line.startswith("@@C "):
            cur_t = parse_ts(line[4:])
        elif line.startswith("+++ b/tickets/"):
            cur_f = line[len("+++ b/tickets/"):-3]
        elif line == "+status: closed" and cur_f:
            if cur_f not in out or cur_t < out[cur_f]:
                out[cur_f] = cur_t
    return out


def add_commits(root):
    """ticket id -> earliest commit time that adds the ticket file (any branch)."""
    log = subprocess.run(
        ["git", "-C", root, "log", "--all", "--since=2026-12-01", "--diff-filter=A", "--name-only", "--format=@@C %cI",
         "--", "tickets/"], capture_output=True, text=True).stdout
    out, cur_t = {}, None
    for line in log.splitlines():
        if line.startswith("@@C "):
            cur_t = parse_ts(line[4:])
        elif line.startswith("tickets/") and line.endswith(".md"):
            tid = line[len("tickets/"):-3]
            if tid not in out or cur_t < out[tid]:
                out[tid] = cur_t
    return out


def tickets(project, root):
    commits = close_commits(root)
    adds = add_commits(root)
    out = {}
    for p in glob.glob(f"{root}/tickets/*.md"):
        fm = frontmatter(p)
        if "id" not in fm:
            continue
        tid = fm["id"]
        closed_at, src = None, None
        if fm.get("status") == "closed":
            if tid in commits:
                closed_at, src = commits[tid], "git"
            else:
                mt = datetime.fromtimestamp(os.path.getmtime(p), timezone.utc)
                cd = str(fm.get("closed") or "")
                if cd and mt.astimezone(EASTERN).date().isoformat() == cd:
                    closed_at, src = mt, "mtime"
                elif cd:
                    closed_at, src = datetime.fromisoformat(cd + "T12:00:00-05:00").astimezone(timezone.utc), "date"
        # Tickets are filed uncommitted and committed later in batches, so the add commit is often after the
        # build started. Use the created date's first minute (US Eastern) as the earliest the ticket existed.
        created_at, csrc = None, None
        if fm.get("created"):
            created_at, csrc = datetime.fromisoformat(str(fm["created"]) + "T00:00:00-05:00").astimezone(timezone.utc), "date"
        added = adds.get(tid)
        out[tid] = {
            "project": project,
            "created_at": created_at.isoformat() if created_at else None,
            "created_src": csrc,
            "first_committed_at": added.isoformat() if added else None,
            "priority": fm.get("priority", 2),
            "blocked_by": fm.get("blocked_by") or [],
            "parent": fm.get("parent"),
            "type": fm.get("type"),
            "labels": fm.get("labels") or [],
            "status": fm.get("status"),
            "closed_at": closed_at.isoformat() if closed_at else None,
            "closed_src": src,
        }
    return out


def go_marks(project, root):
    gc = subprocess.run(["git", "-C", root, "rev-parse", "--git-common-dir"], capture_output=True, text=True).stdout.strip()
    gc = gc if os.path.isabs(gc) else os.path.join(root, gc)
    out = {}
    try:
        n = json.load(open(f"{gc}/docket/notices.json"))
        for tid, v in n.get("ready", {}).items():
            if v.get("mark"):
                out[tid] = {"at": parse_ts(v["mark"]).isoformat(), "src": "notices"}
    except FileNotFoundError:
        pass
    r = subprocess.run(["docket", "ready", "--go", "--json"], cwd=root, capture_output=True, text=True)
    try:
        for t in json.loads(r.stdout):
            g = t.get("go") or {}
            if g.get("at") and t["id"] not in out:
                out[t["id"]] = {"at": parse_ts(g["at"]).isoformat(), "src": "go"}
    except Exception as e:
        print("ready --go failed for", project, e, file=sys.stderr)
    holds = {}
    for p in glob.glob(f"{gc}/docket/hold/*"):
        try:
            h = json.load(open(p))
        except Exception:
            h = {"raw": open(p).read()[:200]}
        # Reasons are not copied: they can name other machines' projects, and this folder is public.
        holds[os.path.basename(p)] = {"waits_on": h.get("waits_on"), "slot_wait": "build slot" in (h.get("reason") or "")}
    return out, holds


def project_of(repo_path):
    for k, v in REPOS.items():
        if os.path.realpath(repo_path) == os.path.realpath(v):
            return k
    return "other"


def brief_kind(repo_path, tid, brief):
    p = f"{repo_path}/builds/{tid}/{brief}"
    try:
        txt = open(p).read()
        m = re.search(r"^## Design\n+(.*)$", txt, re.M)
        return "design" if m and m.group(1).startswith("Design round") else "build"
    except OSError:
        return "build"


def sessions():
    jobs = []
    for f in glob.glob(f"{HOME}/.pi/agent/sessions/*/*.jsonl"):
        if datetime.fromtimestamp(os.path.getmtime(f), timezone.utc) < SCAN_FROM:
            continue
        msgs = []  # (time, brief match or None)
        with open(f) as fh:
            for line in fh:
                try:
                    o = json.loads(line)
                except Exception:
                    continue
                if o.get("type") != "message" or "timestamp" not in o:
                    continue
                t = parse_ts(o["timestamp"])
                m = None
                if o["message"].get("role") == "user":
                    c = o["message"].get("content")
                    if isinstance(c, list):
                        c = " ".join(x.get("text", "") for x in c if isinstance(x, dict))
                    m = BRIEF.search(c or "")
                msgs.append((t, m))
        if not any(m for _, m in msgs):
            continue
        cur = None
        last_t = None
        for t, m in msgs:
            gap = last_t is not None and t - last_t > IDLE_GAP
            if m or (gap and cur):
                if cur:
                    jobs.append(cur)
                if m:
                    repo, tid, brief = m.groups()
                    cur = {"session": os.path.basename(f)[:40], "repo": repo, "project": project_of(repo), "ticket": tid,
                           "brief": brief, "brief_kind": brief_kind(repo, tid, brief), "seg": "brief",
                           "start": t, "end": t}
                else:
                    cur = dict(cur, seg="resume", start=t, end=t)
            if cur:
                cur["end"] = t
            last_t = t
        if cur:
            jobs.append(cur)
    jobs = [j for j in jobs if j["end"] >= SCAN_FROM]
    for j in jobs:
        if j["project"] == "other":  # keep other projects anonymous
            j["repo"], j["ticket"], j["session"] = "other", "other:" + str(abs(hash(j["ticket"])) % 10**6), ""
    for j in jobs:
        j["start"], j["end"] = j["start"].isoformat(), j["end"].isoformat()
    return sorted(jobs, key=lambda j: j["start"])


def main():
    data = {"window": [WIN_START.isoformat(), WIN_END.isoformat()], "tickets": {}, "go": {}, "holds": {}}
    for proj, root in REPOS.items():
        data["tickets"].update(tickets(proj, root))
        g, h = go_marks(proj, root)
        data["go"].update(g)
        data["holds"].update(h)
    data["jobs"] = sessions()
    json.dump(data, open(f"{HERE}/timeline.json", "w"), indent=1, default=str)
    print(len(data["tickets"]), "tickets;", len(data["go"]), "go marks;", len(data["jobs"]), "job segments;",
          len(data["holds"]), "holds")


if __name__ == "__main__":
    main()
