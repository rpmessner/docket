## Changed

- `stalled --json` and `ready --go --json` add `send_back: {question, reviewed}` when the latest research review was sent back. `reviewed` names the build report in the review evidence, or the first reviewed note if no report was named. Both text commands print one line with the question ID.
- `stalled --json` no longer lists a current report as unreported when an answered review for that ticket names the report. A new, unnamed report round is unreported again. Pickup reasons, stale claims, the stalled count, and the window are unchanged.

## Evidence

- RED: `cargo test -p docket-cli --no-default-features --locked --test stalled research_send_back_accounts_for_the_reviewed_report` failed because the stalled row had no `send_back`. After the first fix, putting a note before the report exposed a second failure: `reviewed` named the note, not the report.
- GREEN: `cargo test -p docket-cli --no-default-features --locked --test stalled` passed all 24 tests. The regression runs the real CLI on a scratch repo for both JSON and terminal text. It checks an unchanged `turn_ended`/`stale_claim`, omission of the key before send-back, suppression of `report.md`, and resurfacing of `report-r2.md`. Existing no-send-back JSON snapshots are unchanged.
- `docket check` returned `valid: true` in the ticket checkout, with unrelated ticket warnings. No window or browser check was required.

## Review notes

- Standards: the first gate rejected untyped JSON and direct file-write helpers in the test. Replaced them with typed fixtures and the existing file-writing pattern. No open findings.
- Spec: both CLI row types identify the review and reviewed report; exact report matching preserves the next round. No change to question transitions or to the separate stalled redesign. No open findings.
- Risk: the optional key is omitted, not serialized as `null`, and existing fields are unchanged. The CLI regression and exact JSON snapshots verify this. Suppression requires evidence from an answered review on the same ticket; neither a note-only review nor a previous round hides an unnamed current report. No persistent format changes or open findings.

## Final gate

Implementation commits: `53910d44`, `eebb710f`. Passing HEAD: `49f7729574ed1e6185084fff51077809a9bbc858`, after merging the coordinator's pinned integration tip `7eb28887`.

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-c9s.1 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exit 0. `gates.json` records the command and passing HEAD.

```text
check_gate docket-c9s.1: ok
gates feat/docket-c9s.1-send-back: ok
```

No remaining build work. No preview, window, or agent sessions were started. Command terminals `t3ck`, `t3cm`, `t3ct`, `t3d0`, `t3dq`, and `t3ft` exited.
