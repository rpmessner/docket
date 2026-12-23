# Fitted pull request cards and Copy icon

## Changed

Pull request cards keep their 12 px padding and end after their content. Copy number stays in the header and appears on hover or focus. On a card with a Pictures button, the header measures its actual laid-out width, including inside a stacked card. It keeps the text button if the width (rounded down), less the natural widths of the project/type label and Pictures (rounded up) and two 8 px gaps, can hold the Copy number button and its internal gap. Otherwise it uses the icon to the left of Pictures. The ticket number text can truncate before the text button gives way. There is no window-width breakpoint. Cards without Pictures keep their existing Copy number layout.

The icon is a named, focusable button. Enter and Space copy the ticket number without opening the card. Hover shows the **Copy number** tooltip. The Pictures right inset remains 16 px, including at the minimum pane width.

## Evidence

Captured: 55b1b39a69c76835d2183edd9acc6d1a406de80d 10d59bd59b83702df18c3aab0135f60ded26cb5a

[Manifest](evidence/manifest.json) indexes the native card/header crops. The fixture used made-up projects, a stub forge, and private headless Sway. The approved fixture card was approved only in scratch data. No tabs or footer appear in the crops.

Visual change: docket-xg4.35/personal-1198-dark: Waiting and sent-back cards are each 29 px shorter. The Personal label and chips stay where they were; Copy number appears in the header.

Visual change: docket-xg4.35/personal-658-light: The gate chip stays on the branch row and the review chip wraps as before. Both cards lose the 29 px empty band.

Visual change: docket-xg4.35/minimum-pane: On the approved card with Loading 2 pictures…, the focusable icon appears left of Pictures. The project text truncates sooner. The card is 246 px tall instead of 275 px.

Visual change: docket-xg4.35/copy-tooltip: Hovering the icon shows Copy number without changing card height. After only.

### Differences from the picked pictures

None. `magick compare -metric AE` against the published picks: `personal-1198-dark` **0**, `personal-658-light` **0**, `minimum-pane` **0**, `copy-tooltip` **0** differing pixels. The three Before crops also match their published counterparts exactly.

## Review notes

- **Standards: ready.** Reviewed the ticket diff against pinned main and the brief base; the ticket diff passes `git diff --check`. The full brief-base diff includes unrelated Markdown whitespace from integration merges. An earlier gate caught the private measurement element ID `screenshots-probe` in the vocabulary scan; `10d59bd5` renames it to `pictures-probe`. The targeted scan passed and the fresh captures did not change. No lint exceptions.
- **Spec: ready at the captured commits.** Baseline reproduced the Pictures inset regression at a 90% split (5.5 px vs 16 px); the test passed on pinned main and now passes on this branch. The two new render tests went red before the icon and green after. All 45 PR-button tests passed in focused runs, including the seven Fitted tests. They cover switching back to text after growing the pane, focus, Enter and Space clipboard delivery, and clearance beside Pictures. The final workspace gate also passed. No live forge or macOS window check was run.
- **Risk: not required.** The ticket diff does not change persistence, wire formats, public APIs, shared configuration, or concurrency.

## Try it

After relaunching the native build, open **Pull requests** and drag the split to make that pane as narrow as it goes. Hover a ticket-linked card with Pictures or tab to Copy number. The icon sits just left of Pictures; Enter or Space copies the ticket number. Widen the pane to see the text control return. No browser preview, database, seed, walkthrough, or recording applies. No scratch window remains. Finishing-round command terminals: `t605`, `t60h`, `t60j`, `t60n`, `t60q`, `t610`, `t611`, `t639`, `t649`, `t64c`, `t64d`; all exited.

## Final gate and handoff

Branch `feat/docket-xg4.35-pr-card-fitted` is clean at `10d59bd59b83702df18c3aab0135f60ded26cb5a`. This round adds `ff99f339` (responsive Copy icon) and `10d59bd5` (probe ID). No push or install by the build.

```sh
cd ~/dev/utils/docket
timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.35 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Recorded command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` (exit 0). Output: `check_gate docket-xg4.35: ok` and `gates feat/docket-xg4.35-pr-card-fitted: ok`. The coordinator increased only the limits to allow for slot contention. The first attempt was deliberately stopped before it got a slot (`gate-fail-4.log`); the next attempt failed only the vocabulary scan (`gate-fail-5.log`). `docket check` was valid with no errors.

The gate receipt records the tested head above and cached `origin/main` `29730edb` as its tracking ref. Main advanced during the round; the tested branch and native comparisons are still based on the merged `55b1b39a`. No later main merge or capture was attempted without a coordinator merge round. Publication and any recapture required at a newer base remain with the coordinator.
