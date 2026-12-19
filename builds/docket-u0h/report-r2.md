# docket-u0h report (round 2): PARTIAL

Status: partial. First slice of product code committed. Most of the brief is not built yet. No gate run, no walkthrough, no screenshots, no Accept/Send back path.

Branch: feat/docket-u0h-results-tab (worktree ~/dev/utils/resultstab). Base 5cf1ebd3. Commit: 8fc6f3b2 `feat(docket-u0h): review question kind guards follow-up work`. Not pushed, no PR. Integration tip not moved yet; will merge `FETCH_HEAD` of feat/docket-dnc.37.3-split-desk only when told.

## Summary

Approved decisions applied: no new ticket status; the waiting state derives from an open review question naming the ticket (like holds); research marker is planned as label `wayfinder:research`, not yet wired; follow-up link reuses `discovered_from`; no `cites` in ticket files; drafts under the git common dir (not built yet).

Built in this slice:
- `docket-core`: `Kind::Review` (serde `review`). `question::review::waiting_review` (open review question for a ticket: Open, SetAside or NeedsEvidence) and `review::refusal` wording from `cli-refusal.txt`. Unit tests pass.
- `docket-cli`: `docket new --discovered-from X` refused (exit 2, nothing written) while X waits. `docket question new --ticket X` refused for every kind except review while X waits. `--kind review` is not parseable from the CLI, so agents cannot create a review question yet.
- `docket-window`: two exhaustive matches map `Review` to the choice behaviour as a placeholder. No new UI.

## Evidence

- `cargo build --workspace --locked`: passes.
- `cargo test -p docket-core --locked`: all suites pass (149 + others).
- `cargo test -p docket-cli --locked --test review`: 3/3 pass. Refusals exit 2 and leave ticket and question directories unchanged. Control: `new --discovered-from` succeeds when no review is open.
- Not run yet: full `scripts/gate.sh`, `cargo test --workspace`, clippy.

## Review notes

Standards: heredoc writes were blocked by the shell guard; files were written with the file tool. Guard check is not under a lock: a concurrent review write could race with a `new`. Open.
Spec: the refusal wording for `question new` uses the cli-refusal second-line text. `doc path` and `start` are not guarded yet. Open.
Risk: `Questions::open` failure (no docket.toml) is treated as "no review" rather than an error, so repos without questions behave as before. Intended; noted.
Not verified: window behaviour with a real review question (none can be created yet).

## Remaining work (in order)

1. Guard `docket doc path brief|design` for child `X.<n>` while parent X waits, and refuse starting a child build (`docket start`) while the parent waits (spec §2.3, §2.4).
2. Mark research with label `wayfinder:research` and refuse `Close` of a research ticket except via review (spec §1). Coordinate the label name with the coordinator before wiring if it changes semantics.
3. Review question creation: a `docket review report <id> --note <path>` verb (build close-out). Creates question kind `review`, asked_by the build terminal, status Open. Records the note path in `evidence`. This touches question records and owner roles: run `verify-merge`.
4. Review answer: owner-only `Accept` (with next: none, file, discuss, park) and `Send back` (requires at least one comment). Agents refused. Guard: every reported note readable on main. `verify-merge` required.
5. Comments: draft storage under `<git common dir>/docket/review/<id>/`, published only with the answer. Citation fields go in the review answer or note, not ticket files.
6. Accept notice through docket's existing notice route (not a direct `hc send`); docket must work without Herdr.
7. Window: Results tab in Decisions (count shown while a review waits or just finished), note readable in place, section comments, Send back with N comments, split Accept button, unreadable-note error state, done/receipt states, per the approved pictures and copy table. Replace the placeholder mapping in `answered.rs` and `questions/cards.rs`.
8. Tests: window seam (Results tab, comments, Send back, Accept split); CLI for steps 1–4; core TABLE for any new question transitions.
9. `ux-critique` on seven `Request::Shot` captures with made-up data; `builds/docket-u0h/evidence/manifest.json` with seven before/after entries. Before = integration tip without this change.
10. Walkthrough JSON at `builds/docket-u0h/walkthrough.json`, preview via `DEVSERVE_OWNER=try-it-docket-u0h devserve up`, `walkthrough record`. Leave preview running for close-out.
11. Final gate: `flock ... closeout.py gate docket-u0h --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` from the main checkout, then per-path gate recording, then this report's final version.

## Skills list for the skills coordinator (not edited here)

- dispatch research close-out: stop at review (`docket review report`) instead of closing the ticket.
- proposals cite note sections as `note#anchor` in the review answer or the note; do not write `cites` into ticket files this round.
- `derived_from` is not used; follow-up links use `discovered_from`.

## Try it

Not available yet: no user-visible behaviour change is reachable from this slice. No preview server started. No walkthrough recorded.

## Hc sessions

No child or scratch terminals started. Nothing to kill.
