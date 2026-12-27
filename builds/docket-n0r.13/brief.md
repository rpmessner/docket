# Brief: docket-n0r.13

## This build
- Ticket: docket-n0r.13
- Coordinator: Herdr terminal t805
- Worktree: ~/dev/utils/docket-worktrees/docket-n0r.13-install-setting on feat/docket-n0r.13-install-setting
- Main checkout (ticket repo): ~/dev/utils/docket
- Build name (launch owner): docket-n0r.13-install-setting
- Base: ba5498a30834db773d2bd0acc1049355d15c9e12
- Report: ~/dev/utils/docket/builds/docket-n0r.13/report.md
- Test-session model: openai-codex/gpt-6.2-sol

## Goal
docket-n0r.13: add an `install` project setting (always, risky, never; decision 12 of the settings spec) and a `Stage::Install` row in `docket repo rules <ticket> --json`, so skills' close-out (sk-04s.12) can skip an install the settings turn off.


## Read first
- `AGENTS.md`; `docket show docket-n0r.13` (checklist) in `~/dev/utils/docket`.
- Spec `docs/specs/project-settings.md` decision 12; the settings model in docket-core (`settings`, templates, preview direction, history) and `rules::answer` with its existing stages (try_it is the closest pattern).
- skills `sk-04s.12` (`docket show sk-04s.12` in `~/dev/utils/skills`): what close-out reads (answer.stages[] with stage "install", applies, why.value).


## Tickets
docket-n0r.13

## Skills
- `tdd`: each template's install value; `install=never` previews as looser; repo rules gives stage install applies false for never, false for risky with a non-risky change, true for risky with a risky change, true for always; `settings show` and `settings change install=…`; the contract lists the stage if stages are declared there.
- `verify-before-claiming`, `code-review` (Risk: wire format of settings and rules).


## Decisions already made
- A second copy for a "before" comparison is built outside the worktree (under `/var/tmp/<build name>/` or the build's scratch folder), never under its `.pi/`.
- Values: always, risky, never. "never" is looser than "risky", which is looser than "always".
- Decided like try_it: from the setting and the change's risks.
- The settings screen's install row is out of scope (the screen shows "Install: Written in the project's instructions" today); say in the report what the screen would need.
- Additive only on the wire: existing settings files without `install` read as the template's value.


## Scope and boundaries
- docket-core (settings, rules), docket-cli (settings show/change, repo rules), the contract. Not the window, not skills.
- Stay in this worktree and branch; never push. Prefix cargo with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3`. Temp files under `/var/tmp`. Write files with the edit tool only (no heredocs or `sed -i`).
- Running siblings: docket-n0r.6 and docket-n0r.7 (design rounds), docket-n0r.15 (model defaults), docket-n0r.14 (publishing; touches rules facts in pull show).


## Browser checks
None.


## Design
None: nothing a user sees changes.


## Done when
- The tests above pass and every checklist item holds.
- Final gate, recorded from the main checkout: `cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.13 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'`.
- Report with what changed, test names, the exact JSON row skills will read, and `## Review notes`. Send `[docket-n0r.13 report] PATH`.
- After the final commit, record the listed gates for the paths you touched: `(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-n0r.13 --gate '<command>')`. Repeat `--gate` in order, one per command, no secrets. It runs in ~/dev/utils/docket-worktrees/docket-n0r.13-install-setting. Report the exact command list and passing HEAD. If a gate fails, fix it and repeat at the new HEAD.
