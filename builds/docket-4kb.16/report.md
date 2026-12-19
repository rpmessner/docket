# docket-4kb.16 — Rail mockups only

I recommend **regrouped** for Questions and Answered. It puts “Recommended” on the matching choice, separates Send from the two quieter actions, and distinguishes the recorded answer from the suggestion. For design review, **straight** shows all three options at once even in a narrow split. **Regrouped** aligns Pick with the full preview column and trades one visible option for larger previews and a named pager in that split. The 658 window gives Decisions the full width, so all three fit in both versions.

Prototype only: 25c6e3cdac70e3a070c90488e9f86cf6419573bb, based on 3bc6d6b97ec2b226d39d84adce152c8cbb89ff7c. Do not merge. No live windows or terminals started. No Try it. Owner pick and product implementation remain.

## Evidence

Source: `~/dev/utils/docket-kitquestions/.pi/design/docket-4kb.16/`. Both options cover all four changes below. Questions shows choice and text together; Answered is the second file per option, as agreed with t1fx. All 12 images matched the bytes in pr-assets a305b4cfca12498613435655aad60ebd2dec7fe8. Four today-<width>.png baselines stay local.

### straight

question-658 — waiting, answered

Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/question-658/straight.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/question-658/straight-answered.png?raw=true

question-1198 — waiting, answered

Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/question-1198/straight.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/question-1198/straight-answered.png?raw=true

design-review-658, design-review-1198 — Wind and Waves

Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/design-review-658/straight.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/design-review-1198/straight.png?raw=true

### regrouped

question-658 — waiting, answered

Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/question-658/regrouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/question-658/regrouped-answered.png?raw=true

question-1198 — waiting, answered

Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/question-1198/regrouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/question-1198/regrouped-answered.png?raw=true

design-review-658, design-review-1198 — Wind and Waves

Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/design-review-658/regrouped.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a305b4cfca12498613435655aad60ebd2dec7fe8/docket-4kb.16/design-review-1198/regrouped.png?raw=true

## Measurements and UX review

Real GPUI Shell::shot at 1× with synthetic questions, scratch kit fixture (30 tasks, six epics, docket-dnc.37.17) and test charts. Inspected all 16 unique PNGs at native size. Fixed a partial Board row at the footer by choosing whole-row viewport heights, not cropping. No overlaps, glyph cuts or spill seen; the compact title retains its two-line ellipsis. Pixel check: sampled last card edge at width − 100 against the 32 px footer; scanned rightmost 15 px below y=190 for stray ink (none). Clear pixels below card, straight / regrouped:

| Window | Waiting | Answered | Design |
|---|---:|---:|---:|
|658|61 / 92|61 / 53|60 / 48|
|1198|73 / 125|122 / 114|114 / 62|

Hierarchy/density (2): long recommendation was truncated. Straight wraps it; regrouped avoids repeating it when it matches a choice. Composition/affordance (2): same-weight actions competed. Regrouped uses the law of proximity: 2 px inside the quiet group, Send separate. Recognition (1): paging hides Area in the narrow split; count and Next option expose the remaining choice. Straight avoids this trade-off. Typography and semantic colour: no further visible issues in the pictured states; links underlined, recommendation labelled, actions that write records keep words. No brand guide lens (no mood, voice or tokens file). Static captures do not prove focus, recovery or keyboard behaviour.

## Standards

Reviewed eight window source/fixture files against the base. Fixed disallowed Cell and fs::write, long functions and lint warnings. No protected changes or new state transitions. No open blocking finding for mockups. Keep fixture-only modes and seeded draft out of the product.

## Spec

Both variants and widths present. Shared Before and After are simultaneous columns, not a mutually exclusive switch. Design pictures show expanded review, not the enlarged viewer. No new actions. No open mockup blocker. Remote review, retry/resend, multi-select, enlarged viewer and keyboard/tooltip interactions are not separately pictured or certified for production.

## Risk

No persistence, wire, public API or shared configuration change. Mode is test-thread local. Existing tests exercise the default rendering, not production adoption of either option. Recheck input and failure paths on the chosen build. Data/state/flow diagrams skipped: no table, event or workflow change.

## Verification

- `cargo test -p docket-window --locked rail_windows -- --ignored --test-threads=1`: 3 passed, 0 failed; generated 16 PNGs.
- `cargo test -p docket-window --locked -- input_tests::design questions:: answered::`: 22 passed, 0 failed, 3 capture tests ignored (run separately above).
- `CARGO_BUILD_WARNINGS=deny cargo clippy -p docket-window --all-targets --locked`: passed. `git diff --check` clean. Main checkout `docket check`: valid, no errors; unrelated docket-4bo.13 claimed warning.
- Full gate not run: coordinator t1fx explicitly waived it for this mockup round after pinning the images.
