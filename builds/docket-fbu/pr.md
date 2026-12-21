## Summary

Tickets: docket-fbu
Design: None: nothing a user sees changes.

An agent can no longer ask you to choose between structures in words alone on a design ticket.

```diff
 docket question new
+  if kind is choice or multi, the ticket has the design label, and it has options:
+    need at least as many distinct captures as options
+      (pinned pr-assets PNGs in unlinked repos, relative PNG paths in linked repos;
+       no download or file check)
+    otherwise refuse, save nothing:
+      "Ask with --kind design and a capture for each option.
+       A rough mockup is enough for a structure question."
   other kinds, unlabelled tickets, --kind design validation: unchanged
```

The matching design-pack skill change is skills PR 282 (sk-wn3).

## Try it

From the build worktree:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-cli --no-default-features --locked --test questions design_ticket_refuses_choice_or_multi_without_enough_distinct_captures
```

One passing test: the real CLI refuses both kinds, prints the next step, and saves nothing.

## Evidence

- **Before:** the same CLI call exited 0 and saved a choice question with `evidence: []`.
- **After:** 48 question tests pass. Refused: no, non-image, too few, duplicate and wrong-ticket captures, each with exit 2, the recovery text, and `question ls --json` still empty. Allowed: an unlabelled choice, text and confirm questions on a design ticket, enough pinned or linked captures, and a mapped design proposal.
- The merge-approval verification (`verify-merge`) passed with zero mismatches.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at bf1783c0 on base 40833877.

## Merge Danger

**Door:** two-way

**Blast Radius:** questions

Agents asking choice questions on design tickets get refused until they attach captures.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
