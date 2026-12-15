# docket-kln · Compare pictured design options

Ready for coordinator review on `feat/docket-kln-design-card`, head `774051d99e4141dff5357391d0ce0377cace93d7`. The follow-up relay approved **A: compare both on the card** (`docket-q-7579f183c0cfe2dc`) and extended the original design-only brief to implementation. No push, PR, merge, install or ticket close. Ticket claimed in main. The pre-existing untracked `tickets/docket-kln.md` remains untouched. No live owner action, window or scratch terminal started. Tests ran offscreen only.

- `6995a30` Borrow ordered changes without serializing. Document exactly one GitHub URL for origin in the built-in skill, including scratch repos.
- `be46f23` Model per-picture loads, retry and stale-result refusal. Exercise linked-worktree verdicts.
- `b4c5d69` Wire the stacked card, design-only slideshow controls and pick guard. Add rendered click tests.
- `774051d` Tighten only the design card spacing to keep reply actions visible at 658.

## Try it

Open [design.html](design.html) for the original static A/B comparison in an approximation of C. All 28 relative PNGs decoded at 2× the labelled width. This is not the live window. The GPUI renders are in [evidence/before](evidence/before/) (the old single state at both widths, captured before card wiring) and [evidence/after](evidence/after/) (14 PNGs, both widths, resting/open/loading/failed/slideshow/answered/superseded). Same synthetic proposal and window dimensions; generated question IDs and timestamps vary. The notice about an unlisted repo in Answered is from the isolated scratch repo. The native app has no preview unit, URL, seed database, browser walkthrough or video.

Re-run from the build checkout with a fresh output directory:

```sh
shots=$(mktemp -d)
DOCKET_DESIGN_SHOTS="$shots" CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib design
```

`View 8 images` opens the slideshow from rest. Switch Peaks → Bars, advance and close: no answer. `Review options` shows both choices, with named changes and clickable images. `Pick Peaks` approves immediately. `Change answer` clears it; Neither and written “yes” do not approve. The old card remains readable without Change answer when replaced. A failed Bars image leaves Peaks available; Retry restores Bars after the fixture recovers. Tests dispatch GPUI pointer input at 658 and 1198. They read `design_approved`, `proposal`, `approved_option` from the linked worktree using `show_with_design`, the same call used by CLI show. No real asset upload or network fetch was tested; `gh` served local PNG fixtures through the shared pull cache/decoder.

### Reuse the approved scratch fixture

In a contract test in `crates/docket-window/src/questions/design/tests.rs` (or a child module), call `let (fixture, id, proposal) = Fixture::approved();` (line 130). Keep `fixture` alive for the entire check. `fixture.dir.path()` is the new scratch checkout containing `test-1`; `fixture.dir.path().join("linked")` is the second reader. The picked option is `Blue`; the contract line is `test-1 {id} {proposal} Blue`. Run a read-only contract checker from the first checkout with temporary HOME and XDG folders; use the linked checkout for `docket question show <id> --json`. The helper creates only scratch data, including the sole GitHub origin, loads stub images and drives the window model; it does not accept an arbitrary repo path. `linked_worktree_tracks_owner_actions_and_replacement` demonstrates use. Dropping the fixture deletes both checkouts. No owner CLI flag needed. This supplies the approval, not Go, a ticket label or launch permissions. Upgrade all strict readers before publishing any real design records (n63 rollout).

## Review against 00fe07caac52172bc8091f0d4cc8638d4731b88c

- **Standards.** Fixed discarded errors and the accessor's missing must-use annotation. The image FSM covers 12 state/event pairs with Fetch outside step. No new dependencies, guard edits or exemptions. No open Important/Critical findings.
- **Spec.** Fixed cropped previews and a clipped bottom action row in initial renders. The law of proximity kept option actions with their own images. The affordance check found that previews needed an enlargement cue; the open card includes it. Only explicit before/after filename suffixes get those headings; arbitrary images retain change and evidence order. No open Important/Critical findings for this slice. Full Herdr styling belongs to jei, not this branch.
- **Risk.** The loader uses per-request Arc identity, including same-URL reopens; completions route to their original inbox and don't open a modal on another checkout. Picks check the painted question, current loaded option and existing locked store write. Stale completion, unready pick, linked replacement, and all three unchanged resting pull screenshot tests passed. No wire, persistence, merge-policy or dispatch changes. Real GitHub availability and final integrated theme remain unverified. No open Important/Critical findings.

## Integration overlaps

- `crates/docket-core/src/question/design.rs:70–82,289–308` borrowed iterator and unit test; no store read changes. `crates/docket-cli/src/skill.txt:123–124`, `tests/help.rs:155`.
- Under `crates/docket-window/src/`: `pulls.rs:8`, `pulls/images.rs:18,72–76` visibility only for shared cache and count. `viewer.rs:185–201` optional design toolbar/caption. `questions.rs:9,24,60,159,265–273` module, snapshot, load and response checks. `questions/cards.rs:412,484–583,618` design label, layout, evidence, receipt, read-only history and reply callback. `input_tests.rs:12` module declaration. New code in `questions/design.rs`, `questions/design/{view,tests}.rs`, `input_tests/design.rs`. No edits to `answered.rs`, Your steps, pull approval or protected files.
- After jei lands, recheck its shared card frame, metadata and recommendation pills, preview/error colors, choice and toolbar buttons, and wrapping at both widths. This uses the current theme and button helpers; no unmerged code copied. The branch was 13 commits behind its tracking branch at verification. Coordinator should retest after integration.

## Final gate

`CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4 nice -n 19 scripts/gate.sh` exited **0** at 774051d. Full log: `/home/rpmessner/dev/utils/docket-designcard/target/kln/gate.log`. Window 338 passed, 0 failed, 0 ignored. Across gate Rust test result lines: 609 passes including the guard's boundary rerun. CLI fixtures printed missing evidence/recommendation warnings, not compiler warnings. `git diff --check` clean. Main `docket check`: valid, 0 errors, 33 existing warnings.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (613 tests, 0 expectations)
Ran 10 tests in 0.311s
OK
```
