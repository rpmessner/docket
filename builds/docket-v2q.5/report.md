# docket-v2q.5 — Visual review on another machine

Captured: 208119542c109f26312bb54967a7b2cca3d544a8 a60439bce246cfb97c642c0e3ef22cdcfb2067fd

PR #305 is ready for coordinator republish from `fix/docket-v2q.5-far-visual-approvals` at `a60439bce246cfb97c642c0e3ef22cdcfb2067fd`. Clean worktree. No push, install, ticket edits, child agents, hc terminals or scratch windows by this build.

## Integration update

- `2d0f6356` merged `origin/feat/docket-dnc.37.3-split-desk` at `7610e467`. Resolved the conflict in `machines/view/pull_cards.rs` by keeping inline markdown previews and the integration branch’s issue chat and Send back row. Corrected the chat receiver in both question and pull cards. Pull approval remains unchanged.
- `92522278` cherry-picked `ab2f89be3cf96f57cb9cd1f51dead0b8432ae295` after the merge. `board_lanes.rs` matches that fix exactly.
- `a0c3e4fc` merged `22dd73b3` cleanly.
- `da1c3e6f` merged `1c1937b2` cleanly.
- `ea40c919` merged `3c004120`. Resolved `machines/view.rs` and `machines/view/pull_cards.rs`, keeping the visual controls and #302’s selectable text. The pull selection test caught an extra space from the Markdown break before an image; fixed that without changing Local. Added a copy assertion to the illustrated step test.
- `a60439bc` merged `20811954` (#306, far Herdr read) cleanly. Recaptured all 36 PNGs with separate Cargo targets for baseline and merged head. Seventeen files changed; republish the existing evidence manifest. The viewer still leaves the Board visible at 1198 and the far strip visible at both widths. Wide comparison spans the pane row only.

## What changed

Far cards use Local’s design grid and picker, rich step content, pull markdown and picture controls, viewer and compare view. A pick goes through the existing reviewed `answer` operation with `Args::Pick`, never through the local question store. Pull Approve remains disabled on the far tab.

The existing image detail request now accepts a question or step ID. The far process checks the configured checkout, store, exact record version, attachment membership and origin before fetching the pinned PNG. The client keeps images in memory per machine and reviewed record, loads visible cards and ignores superseded requests. No change to the wire shape or persisted records.

- `b259f9ff` — image authorization and CLI integration tests.
- `277fb32e` — shared views, transport and rendered tests.
- `916effc5` — scoped grid IDs, image request transitions and stale-reply test.
- `c7b25098` — place the viewer in the decision pane and wide comparisons across the pane row, below the far strip. Recaptured all eight viewer/compare after and Local images at both widths.

## Evidence

`builds/docket-v2q.5/evidence/manifest.json`: 8 changes, 36 PNGs. Offscreen `Request::Shot` with fake machines at 658 and 1198, before from 20811954 with the fixture harness, after and Local from a60439bc. Local is the first extra on each row. Where widths share a row, the remaining extras are the second width’s before, after and Local. For the viewer, comparison and failure rows, the old far card is the before: links were the only view available.

- **grid-658:** shared Before and two named After columns, previews and aligned pick buttons match Local. Far keeps its source and freshness strip.
- **grid-1198:** the narrow decision pane beside the board keeps both options and the same No Before cell as Local. The two boards have different fixture data.
- **step:** the chart, zoom affordance and caption match Local at both widths. The far fixture has one step and retains its own result controls; Local has additional steps.
- **pull:** the chart and caption now appear inline as in Local’s open description. Far retains the reviewed head, file details and read-only approval; Local has its own pull title and actions.
- **viewer:** both open the selected After with option tabs, navigation and zoom. Both keep the machine strip and show the viewer inside Decisions. At 1198 the Board remains visible to the left. At 658 the Tickets/Decisions switch stays above the image. The far status strip and existing footer policy are unchanged.
- **compare-658:** Before above After in the same decision pane as Single, below the far strip, matching Local.
- **compare-1198:** Before and After side by side across both panes, as on Local. Machine, project and far status bars remain visible.
- **failed:** the missing Bars capture shows Local’s placeholder, offline reason and Retry, not a URL. Pictured picks stay unavailable until the retry succeeds.

The rendered tests initially failed on missing design previews and step pictures. Fourteen focused window tests passed after integration, including all six `machines::selection` cases and `far_issue_chat_cards`. Four baseline tests passed in the isolated capture build. Two CLI integration tests passed against scratch checkouts: they fetched only attached, current images, rejected other files and stale versions, and read the approved option back from the far store. The window test separately checked the emitted request and unchanged Local verdict.

## Review notes

Reviewed against the original `82313335` and rechecked the merged changes against `7610e467`, `22dd73b3`, `1c1937b2`, `3c004120` and `20811954` in this session.

- **Standards:** fixed implicit request state in `machines/visual.rs` with the declared demand/reply table and refusal tests. Shared the existing views rather than duplicating renderers. No lint exceptions.
- **Spec:** fixed raw pull markdown, ambiguous preview labels, and a capture that inherited Paired mode. Coordinator review caught the window-level overlay. The regression test failed on `single.top() >= strip.bottom()` before the fix. It now checks the strip boundary, the wide divider and matching narrow bounds. Inspected Single and Paired against Local at both widths. No remaining critical or important finding.
- **Risk:** fixed store binding at pick time, enforced matching origin for attachments, isolated control IDs and checked that a late reply with identical request fields cannot settle another slot. The existing remote act path still owns persistence and freshness checks. Old far binaries cannot serve question/step images; upgrade both ends. Existing image transport limit remains 4 MB. No live two-machine or authenticated GitHub trial.

## Final checks

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exited **0** on the final head. Log: `~/dev/utils/docket-farvisual/.pi/2081-gate.log`.

```text
test result: ok. 663 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
advisories ok, bans ok, licenses ok, sources ok
text guard ok (1110 tests, 0 expectations)
Ran 10 tests ... OK
Ran 29 tests ... OK
```

The existing CLI text-question fixture prints missing evidence and recommendation warnings. `git diff --check` passed. Main checkout `docket check` returned valid, zero errors and six existing tracker warnings. Manifest paths, unique filenames and Local extras verified.

## Try it

After the coordinator installs this build on both machines, open the desktop’s tab from my_mac. In Questions, open a named preview, switch between Single and Paired, close it and pick the intended option on a real waiting design. Confirm the answer on the desktop and no change to Local. Check an illustrated step and a pull description on the same tab. The owner trial remains outstanding.

Native GPUI only. No browser preview unit, owner, URL, preview database, walkthrough, recording or video applies. For a non-mutating UI replay in this worktree: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 cargo test -p docket-window --locked -- far_named_grid far_design_review far_step_pictures far_pull_card`.
