"""PROTOTYPE tests for rule.py. Run: python3 -m unittest test_rule.py (from this folder)."""
import unittest

from rule import Candidate as C, Config, Running as R, rank, unblock_counts

ORDER = ("docket", "skills", "dotfiles")


def cfg(limit=5, parked=(), last_start=None):
    return Config(limit, ORDER, frozenset(parked), last_start or {})


def ids(grants):
    return [(g.ticket, g.slot) for g in grants]


class Rank(unittest.TestCase):
    def test_total_is_limit_plus_unparked(self):
        q = [C(f"d{i}", "docket", "new", go_at=i) for i in range(10)]
        q += [C("s1", "skills", "new"), C("f1", "dotfiles", "new")]
        g = rank(q, [], cfg(limit=5))
        self.assertEqual(len(g), 8)
        self.assertEqual([t for t, s in ids(g) if s == "guaranteed"], ["d0", "s1", "f1"])
        self.assertEqual([t for t, s in ids(g) if s == "spare"], ["d1", "d2", "d3", "d4", "d5"])

    def test_running_first_build_holds_the_guaranteed_slot(self):
        running = [R("s0", "skills")]
        q = [C("s1", "skills", "new"), C("d1", "docket", "new")]
        g = rank(q, running, cfg(limit=1))
        # skills' running build is in its guaranteed slot; docket gets its own; s1 takes the one spare.
        self.assertEqual(ids(g), [("d1", "guaranteed"), ("s1", "spare")])

    def test_spare_goes_strictly_by_project_order(self):
        running = [R("d0", "docket"), R("s0", "skills")]
        q = [C("s1", "skills", "new", priority=0, go_at=0), C("d1", "docket", "new", priority=3, go_at=9)]
        g = rank(q, running, cfg(limit=1))
        self.assertEqual(ids(g), [("d1", "spare")])

    def test_finishing_beats_higher_project_and_unblockers(self):
        running = [R("d0", "docket"), R("f0", "dotfiles")]
        q = [C("d1", "docket", "new", unblocks=4), C("f9", "dotfiles", "fix_round")]
        g = rank(q, running, cfg(limit=1, parked=("skills",)))
        self.assertEqual(ids(g), [("f9", "spare")])

    def test_unblocker_beats_project_order_and_higher_count_first(self):
        running = [R("d0", "docket"), R("s0", "skills"), R("f0", "dotfiles")]
        q = [C("d1", "docket", "new", priority=0), C("f1", "dotfiles", "new", unblocks=1),
             C("s1", "skills", "new", unblocks=3)]
        g = rank(q, running, cfg(limit=2))
        self.assertEqual(ids(g), [("s1", "spare"), ("f1", "spare")])

    def test_design_round_ranks_like_new_start(self):
        running = [R("d0", "docket")]
        q = [C("d2", "docket", "design_round", priority=1, go_at=5), C("d1", "docket", "new", priority=2, go_at=0)]
        g = rank(q, running, cfg(limit=1, parked=("skills", "dotfiles")))
        self.assertEqual(ids(g), [("d2", "spare")])

    def test_parked_projects_get_nothing_and_their_builds_use_the_limit(self):
        running = [R("x0", "games")]  # an unlisted/parked project's build still running
        q = [C("s1", "skills", "new"), C("d1", "docket", "new"), C("d2", "docket", "new", go_at=1)]
        g = rank(q, running, cfg(limit=1, parked=("skills",)))
        # docket's guaranteed slot is free; the one spare slot is taken by the parked build.
        self.assertEqual(ids(g), [("d1", "guaranteed")])

    def test_guarantee_order_when_short_of_slots(self):
        # Two parked builds overrun the limit of 1, so only one of the 3 slots is free.
        running = [R("x0", "games"), R("x1", "games")]
        q = [C("d1", "docket", "new"), C("s1", "skills", "new")]
        g = rank(q, running, cfg(limit=1, parked=("dotfiles",), last_start={"docket": 50, "skills": 10}))
        self.assertEqual(ids(g), [("s1", "guaranteed")])

    def test_nothing_to_start_leaves_guaranteed_slot_idle(self):
        running = [R("d0", "docket")]
        q = [C("d1", "docket", "new")]
        g = rank(q, running, cfg(limit=0))
        self.assertEqual(g, [])  # skills' and dotfiles' guaranteed slots stay empty


class Unblock(unittest.TestCase):
    def test_transitive_depth_three_across_projects(self):
        waiters = {"a": {"b"}, "b": {"sk-c"}, "sk-c": {"d"}, "d": {"e"}}
        count = unblock_counts(waiters, lambda t: True)
        self.assertEqual(count("a"), 3)  # b, sk-c, d; e is depth 4

    def test_only_open_go_waiters_count(self):
        waiters = {"a": {"b", "c"}}
        count = unblock_counts(waiters, lambda t: t == "c")
        self.assertEqual(count("a"), 1)


if __name__ == "__main__":
    unittest.main()
