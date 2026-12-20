# docket-3gh: Map work in Work approvals

Local **Work approvals** now puts approved work with a named map under **Map**, between **In hand** and **Stuck · nobody on it**. The ticket title and map name are visible even when the row is collapsed. In the three-ticket fixture, **Approved** stays at 3 and **Stuck** drops from 2 to 1. The chevron opens the existing withdrawal controls.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 1a52ad317ad9305767490274a4e5aea28dbb7f0d

- [Evidence manifest](evidence/manifest.json): native GPUI before and after at 1198×820 and 658×820, both themes. ImageMagick's `AE` metric found zero differing pixels between each after ledger content area and its approved Map section picture. The paired captures use the current integration tip's top bar and footer, which differ from the older mockups.
- [Compact after, 578×820](evidence/compact-dark-after.png): the same two-line Map row remains visible below the compact breakpoint. This is outside the four approved PR rows.
- Red: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked named_map_work_has_its_own_approval_group` failed on the tip with `named map work is rendered under Stuck`.
- Green: `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked input_tests::ledger` passed all 9 tests. The regression checks section order, the title and map name, the counts, and both controls behind the chevron. It clicks **Remove Go** and reloads the scratch repo to confirm Go is gone.

## Review notes

- **Standards: ready.** The first gate found `ledger` over Clippy's line limit. The follow-up commit shares the heading-and-rows pattern across the three simple groups without changing display or adding a lint suppression. No open Critical or Important findings.
- **Spec: ready.** The four approved ledger crops match. Section choice does not depend on width. Core accounting, slot precedence, and the existing withdrawal handlers stay unchanged. Far, missing map information, and the tab restructure are outside this change. The regression clicks Remove Go, not Move to Backlog or the inherited-Go path.
- **Risk: not triggered.** No persistence, wire format, public API, shared configuration, or concurrency change.
- **UX critique.** Hierarchy and density match the picked pictures: Map has its own count and only Stuck uses warning color. The title and muted 12 px map name align without clipping in the captured rows. The chevron shows that the row expands; the map name is not a separate link. The pre-existing footer still truncates at narrow widths. No footer change or separate brand review.

## Final gate

Commits: `b5e64a7ed9bcd6deb06ca20e09ff74b483e1180f`, `1a52ad317ad9305767490274a4e5aea28dbb7f0d`. Passing HEAD: `1a52ad317ad9305767490274a4e5aea28dbb7f0d`. The worktree is clean and includes the cached integration tip named above.

```sh
cd ~/dev/utils/docket
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-3gh --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-3gh: ok
gates feat/docket-3gh-map-ledger: ok
```

[Gates receipt](gates.json) records exit 0 on that HEAD. `docket check` returned `valid: true` with unrelated repo warnings. No implementation work remains. No scratch window or compositor is running. Herdr terminals for retire: `t3rp`, `t3rt`, `t3rw`, `t3rx`, `t3ry`, `t3s1`, `t3s2`, `t3s3`, `t3s7`, `t3s8`, `t3sd`.

## Try it

After the coordinator installs and relaunches this build, open **Decisions → Work approvals** in a local project with approved research under a named map. Check that **Map** names the map below the ticket title and the ticket is absent from **Stuck**. Narrow the window and check that the ticket stays under **Map**. Open its chevron to see the existing controls without changing approval.

This is a native window. The brief requires no browser preview, URL, database, walkthrough JSON, or video. The headless captures above use the fictional Canal District repo.
