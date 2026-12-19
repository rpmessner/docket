"""PROTOTYPE (docket-nwi.7): docket's build-slot allocation rule as data plus one pure function.

Throwaway. Not wired into docket. The decisions it encodes are docket-nwi.3, .4, .5 and .8:

    total slots = build limit + number of unparked projects
    each unparked project's first running build sits in its own guaranteed slot;
    every other build (and every build of a parked or unlisted project) uses the shared limit.

rank(queue, running, config) -> grants is pure: no clock, no IO. A caller runs it whenever a slot
frees or the queue changes and starts what it returns. Nothing is ever preempted.
"""
from dataclasses import dataclass, field

# --- The rule as data ---------------------------------------------------------------------------

# Slot kinds. A grant names the kind it uses.
SLOTS = {
    "guaranteed": "One per unparked project, outside the limit. Filled by that project's first running build.",
    "spare": "The shared build limit. Every further build, and any build of a parked or unlisted project.",
}

# Passes, in order. Each pass fills only its own slot kind.
PASSES = [
    {
        "pass": "guaranteed",
        "who": "each unparked project with no running build and at least one startable candidate",
        "order": "project waiting longest since its last build start first (never started = longest)",
        "takes": "that project's best candidate by TIERS",
        "guard": "free total slots > 0 (only binds when the limit is already overrun, e.g. by parked builds)",
    },
    {
        "pass": "spare",
        "who": "every remaining candidate of an unparked project",
        "order": "TIERS below",
        "takes": "candidates in order while spare slots are free",
        "guard": "running in spare slots < limit, and total running < limit + unparked",
    },
]

# Sort tiers for candidates, highest first. Each is (name, how the key is built, source decision).
TIERS = [
    ("finishing", "fix round, resume, model step-up, real build after a design pick: 0, else 1", "nwi.3"),
    ("unblocker", "unblock count >= 1: 0, else 1", "nwi.4"),
    ("unblock count", "higher count first", "nwi.4"),
    ("project order", "index in the owner's project list; unlisted last", "nwi.8"),
    ("priority", "ticket priority, 0 first", "nwi.1"),
    ("size", "Jev size bucket small < medium < large; missing = medium", "nwi.6"),
    ("time since Go", "earlier Go first", "nwi.5"),
    ("ticket id", "final, deterministic tie-break", "-"),
]

SIZE_ORDER = {"small": 0, "medium": 1, "large": 2}
FINISHING_KINDS = {"fix_round", "resume", "step_up", "after_pick"}
NEW_KINDS = {"new", "design_round"}  # design rounds rank like a new start of their ticket


# --- Inputs -------------------------------------------------------------------------------------

@dataclass(frozen=True)
class Candidate:
    """A startable unit of work: ready, has Go, not held, not waiting on the owner."""
    ticket: str
    project: str
    kind: str  # one of FINISHING_KINDS | NEW_KINDS
    priority: int = 2
    size: str = "medium"
    go_at: float = 0.0  # any sortable time
    unblocks: int = 0  # open Go tickets waiting on this one, transitive to depth 3, across projects


@dataclass(frozen=True)
class Running:
    ticket: str
    project: str


@dataclass(frozen=True)
class Config:
    limit: int  # the shared build limit (spare slots)
    project_order: tuple  # owner-ordered project list
    parked: frozenset = frozenset()
    last_start: dict = field(default_factory=dict)  # project -> time of its last build start


@dataclass(frozen=True)
class Grant:
    ticket: str
    project: str
    slot: str  # "guaranteed" | "spare"
    why: str


# --- The rule -----------------------------------------------------------------------------------

def sort_key(c: Candidate, cfg: Config):
    order = list(cfg.project_order)
    proj = order.index(c.project) if c.project in order else len(order)
    return (
        0 if c.kind in FINISHING_KINDS else 1,
        0 if c.unblocks >= 1 else 1,
        -c.unblocks,
        proj,
        c.priority,
        SIZE_ORDER.get(c.size, 1),
        c.go_at,
        c.ticket,
    )


def unparked(cfg: Config):
    return [p for p in cfg.project_order if p not in cfg.parked]


def why(c: Candidate) -> str:
    if c.kind in FINISHING_KINDS:
        return f"finishing ({c.kind})"
    if c.unblocks:
        return f"unblocks {c.unblocks}"
    return "new start" if c.kind == "new" else "design round"


def rank(queue, running, cfg: Config):
    """Return the grants to make now. Pure."""
    up = unparked(cfg)
    cands = sorted((c for c in queue if c.project in up), key=lambda c: sort_key(c, cfg))
    run_by = {}
    for r in running:
        run_by[r.project] = run_by.get(r.project, 0) + 1
    g_used = sum(1 for p in up if run_by.get(p, 0) >= 1)
    spare_used = len(running) - g_used
    free_total = cfg.limit + len(up) - len(running)
    grants, taken = [], set()

    # Pass 1: guaranteed slots, longest-waiting project first.
    hungry = [p for p in up if run_by.get(p, 0) == 0 and any(c.project == p for c in cands)]
    hungry.sort(key=lambda p: (cfg.last_start.get(p, float("-inf")), up.index(p)))
    for p in hungry:
        if free_total <= 0:
            break
        c = next(c for c in cands if c.project == p)
        grants.append(Grant(c.ticket, p, "guaranteed", why(c) + "; first build of project"))
        taken.add(c.ticket)
        free_total -= 1

    # Pass 2: spare slots, by TIERS.
    spare_free = min(cfg.limit - spare_used, free_total)
    for c in cands:
        if spare_free <= 0:
            break
        if c.ticket in taken:
            continue
        grants.append(Grant(c.ticket, c.project, "spare", why(c)))
        taken.add(c.ticket)
        spare_free -= 1
    return grants


def unblock_counts(waiters, eligible_waiter, depth=3):
    """waiters: ticket -> set of tickets that wait on it (blocked_by or hold target), any project.
    eligible_waiter(t) -> bool: open, has Go, not started. Returns a function ticket -> count."""

    def count(t):
        seen, frontier = set(), {t}
        for _ in range(depth):
            nxt = set()
            for x in frontier:
                for w in waiters.get(x, ()):
                    if w not in seen and w != t:
                        seen.add(w)
                        nxt.add(w)
            frontier = nxt
        return sum(1 for w in seen if eligible_waiter(w))

    return count
