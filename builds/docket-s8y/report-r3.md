# Report: docket-s8y, round 3 (sandboxed hover capture retry)

Status: PARTIAL. Hover captures are not produced. The guard refused the sandbox setup again.

## Summary
- Tip moved to d84186e2. Merged `origin/feat/docket-dnc.37.3-split-desk` (FETCH_HEAD) cleanly. Head 5dfd1650 contains d84186e2.
- Gate ran without the outer flock, per your instruction: `check_gate docket-s8y: ok`, `gates fix/docket-s8y-hover-reflow: ok`, EXIT 0.
- Retry of the sandboxed hover capture (owner approval docket-q-45fd62d5fb152bd0, A):
  - `uptime`: `11:52:04 up 1 day, 20:51, load average: 13.02, 10.64, 9.65` (re-checked at 11:52:10: 12.56).
  - Refused before the launch line. The refused command was the sandbox setup that recreates the config and
    starts my own sway. Exact command and refusal:

        S=/tmp/s8y-sway; mkdir -p $S/run $S/config/docket $S/data $S/state $S/cache $S/home && chmod 700 $S/run && printf "repos = ['$S/demo']\n" > $S/config/docket/config.toml && cat $S/config/docket/config.toml; cat $S/sway.conf 2>/dev/null | head -2; cd $S && (env -i PATH=... sway -c $S/sway.conf > $S/sway.log 2>&1 &); sleep 4; ls $S/run

        BLOCKED: Owner action or unclear target: ask the owner through a docket question.

  - The sandbox config was missing at this point (`/tmp/s8y-sway/config/docket/` absent), so `docket ui` could not
    have started without it. I did not reshape the command to get past the guard.
- Cleanup: no sway of mine is running (0 matches for `s8y-sway/sway.conf`). Nothing else of mine is running.

## Not done
- Befores at the integration tip, afters at head: not captured.
- Hover captures of the Finished card and a timeline row, rest and hovered: not captured.
- `Captured: <tip SHA> <head SHA>` line: omitted, since no captures exist.
- Earlier round: the first round-3 launch of `docket ui` was accepted, then exited with "No docket config", because
  the config write had been refused in the earlier blocked command. Log: `/tmp/s8y-sway/ui.log`.

## Review
- No code changed this round beyond the merge. Standards and Spec as in report.md: fmt and clippy clean, bounds
  tests cover the six row kinds (Board Finished card, list rows, timeline rows, reader header, PR cards, top-bar chips).
- Risk: none new from the merge; the merged tip is contained in HEAD.

## Commits
- 5dfd1650 merge of origin/feat/docket-dnc.37.3-split-desk (tip d84186e2).

## Final gate
`timeout 3600 .../closeout.py gate docket-s8y --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` (no outer flock, per coordinator)
Result: `check_gate docket-s8y: ok`, `gates fix/docket-s8y-hover-reflow: ok`, EXIT 0, at 5dfd1650.

## Try it
No preview: native window. No terminals or child sessions were started.
