# Brief: docket-p9m.23

## This build
- Ticket: docket-p9m.23
- Coordinator: Herdr terminal t5cg
- Worktree: ~/dev/utils/docket-worktrees/docket-p9m.23-sendback-build on fix/docket-p9m.23-sendback
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-p9m.23-sendback-build
- Base: 7db0b7b17d5e899adfb210d94a813d7c285d6ae9
- Report: ~/dev/utils/docket/builds/docket-p9m.23/report-r3.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
Send back on a pull request card works when the card is out of date. The window refreshes the card by itself and keeps what you typed, instead of failing with "Request not saved. Send-back changed. Refresh pull requests." on every press. A card already sent back at this head says so in the picked **Requirements row** form. Who sent it back, when, and why sit below the requirement chips, before the Pictures list. Send back is gone from that card, and "Already sent back / Needs new commit" sits beside the disabled **Approve on Local**.


## This round
Coordinator review of report-r2 (head 3abe5baa): accepted except one finding.

- **Receipt blocker line.** The automatic receipt shows the raw recorded blocker: `harbour-1.1/Departure board Before: Too tall: 9509 pixels. Limit: 8192.`. The picked mockup (`docket-q-e1c65acdc7af0807`, Requirements row, automatic-1198-dark) reads `Before picture is 9,509 px tall. Limit: 8,192 px.`. The Not ready panel right below already shows `Too tall: 9,509 pixels. Limit: 8,192.`, so one card shows the same fact in two number formats, and with the ticket/change prefix.
  - Render the receipt's blockers in the window's existing wording and number format. Drop the `ticket/change` prefix when the card has one change, and keep the change name when there are several. Use structured fields if the record has them. If it records only text, reuse the same formatter the requirement panel uses, and don't parse free text loosely.
  - If neither is possible without a record format change, stop and tell me rather than changing the format.
  - Leave the conflict receipt (`Conflicts with main`) as it is.
- Recapture the four pairs at the new head. Update `evidence/manifest.json` and the `Captured:` line, and keep a test that pins the receipt text.

Report as `report-r3.md`. Rerun the same final gate.

## Read first
- `AGENTS.md`; `docket show docket-p9m.23` in `~/dev/utils/docket`, including Details (the Mac incident and the two possible causes).
- The design round: `builds/docket-p9m.23/report.md` and `builds/docket-p9m.23/evidence/design-pack.md`, and the picked option's pictures in `docket question show docket-q-e1c65acdc7af0807 --json` (`design_options["Requirements row"]`). Match them.
- `crates/docket-core/src/pull/sent_back.rs` (`Attempt::publish`: it refuses when the record on disk is not the caller's `previous`, or when that record was already delivered). The window's pull card and its Send back path in `crates/docket-window`.


## Tickets
docket-p9m.23

## Skills
- `tdd` with window input tests and a send-back record on disk:
  - A record that differs from the card's (another writer saved one): pressing Send back refreshes the card, keeps the typed text and then sends.
  - A record already delivered at this head: the card shows the Requirements-row receipt, has no Send back, and puts the reason beside the disabled Approve.
  - Pressing twice never repeats the same error with nothing changed.
  - The CLI path refuses a stale record exactly as today.
  - An ordinary card is unchanged.
- Say which of the two causes the Mac card most likely hit.
- `ui-patterns` for the wording; `verify-before-claiming`.


## Decisions already made
- The owner picked **Requirements row** (docket-q-e1c65acdc7af0807). No header change.
- The core refusal rules in `Attempt::publish` and the CLI behaviour do not change. The window reloads its copy and explains, rather than retrying blindly.
- Typed text is never lost on a failed or refreshed send.
- No new tab bar or panel.


## Scope and boundaries
- `crates/docket-window` pull card and send-back paths and their tests. Change `crates/docket-core/src/pull/` only if the window needs a read it lacks, and say why. No protected files: lint tables, `guard/`, `scripts/`, `clippy.toml`, `deny.toml`, `rustfmt.toml`, `crates/docket-platform/tests/boundary.rs`.
- Stay in this worktree and branch. Never push or open a pull request. Questions to the coordinator with hc send.
- The machine is loaded and the owner is using it: prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`.
- Siblings on the pull request screens:
  - docket-p9m.22 (open pull requests docket cannot approve, building).
  - docket-jh1 (Send back reaches the right coordinator, publishing).

  Merge `origin/main` locally before the final gate; never push.


## Browser checks
None.


## Design
docket-p9m.23 docket-q-e1c65acdc7af0807 2440f38e645571c3718d54cb8f16200ca137771d34b518675e548c7221c009f9 Requirements row

## Done when
- The new tests pass and failed before the change.
- Before/after captures for every picked change (`automatic-1198-dark`, `owner-1198-dark`, `automatic-658-light`, `owner-658-light`). Take them in a private headless Sway with the design round's made-up fixtures, never the owner's window, and crop to the card. Write `builds/docket-p9m.23/evidence/manifest.json` per the `pr` skill, with change keys `docket-p9m.23/<change>`.
- Final gate from the main checkout's root: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-p9m.23 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report sent as `[docket-p9m.23 report] PATH`, with a `## Review notes` section.
- After the final commit, record the listed gates for the paths you touched: `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-p9m.23 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-p9m.23-sendback-build. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
