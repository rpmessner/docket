## Summary

docket can now check a design line and a design pull request body itself, with the same code the window's checklist uses. You asked to "critique our integrations with our various python scripts and see if things can be brought inside the app"; the dispatch scripts were re-checking both with their own parsers.

```diff
 who decides "this design pull request body is complete"
   the window's checklist         -> docket-core design_review
-  closeout.py (publish)          -> 110 lines of its own regular expressions
-  launch.py (brief Design line)  -> its own check, three times per publish
+  docket pull check-body FILE BASE HEAD TICKET...   -> docket-core design_review
+  docket pull verify-design "TICKET QUESTION PROPOSAL OPTION"   -> the same replay of your pick
```

Both commands only read. They do not contact GitHub, record anything, or stand in for your approval: only `pull show` checks an approval. The scripts are not changed here; the skills repository switches over separately.

## Try it

After this is installed, from the docket checkout:

```sh
docket pull verify-design "docket-bmw docket-q-6966f188c8d74d7f 6751eb95d47a431fe16abf83f222693af78877c7263135e628c35717e66f0601 Summary"
```

It should report the line as complete. Change one character of the hash and it names `proposal` as the gap and exits 1.

## Evidence

- **Before:** no docket command; the rules lived in Python.
  **After:** seven real bodies published on 2026-12-14 and 15 give the same result through the new command as through the window's checklist (`published::december_15_bodies`).
- One failing example per rule: wrong question, hash or option; a superseded pick; a missing change row; a picture URL not pinned to a commit; a `Captured` line naming another head; a missing `Visual change` line; a reused mockup picture.
- A fault found in review and fixed: if the reader of the output closed early, a gap could have been reported as success. `a_closed_reader_cannot_turn_a_gap_into_success` failed before and passes now.
- `scripts/gate.sh` exited 0.

**Not verified:** nothing calls these commands yet. Live GitHub and the external merge guard are untouched and were not exercised.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

Two new read-only commands and a pure function moved within docket-core. `pull show`, question replay, approvals and the merge guard are unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
