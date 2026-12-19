# docket-bak · GPUI Kit feasibility

[Findings and sources](findings.md) · [Comparison](design.html) · [Measurements](measurements.txt) · [Gate summary](gate.txt)

**Recommendation: keep Docket’s GPUI controls and compose them like Herdr with Omarchy roles and licensed Lucide icons.** Installed notices identify vendored Base/FPS 0.11.0, GPUI Pre 0.3.14 and a modified shell from 1ccf011. The menu, tabs and rows are Herdr mod compositions, not interchangeable stock Component widgets. Exact vendor patches and a separate public distribution of those widgets could not be established.

## Verified

- Linux GPUI Kit 1.0.0 shared Docket’s GPUI 0.3.0. `spike_cards` passed (1 passed, 0 failed) with Omarchy primary assertion, kit initialization, assets, Root and headless renderer. Six PNGs at 658×480 and 1198×480, including simulated right-click menus. Inspected renders and validated all local page links and PNG dimensions. No preview server, installed window, desktop capture or live approval action.
- Fresh-target test build +37.134 s, +81.7 MiB unstripped / +27.1 MiB stripped. Not release CLI measurements. Full trees, lock delta and licenses in `tree.txt`, `linux.txt`, `mac.txt`, `licenses.tsv`. Scratch deny failed as documented in `deny.txt` (6) and `base-deny.txt` (2). No exceptions added.
- Native macOS not verified: both cross-checks stopped at Apple-only shader generation; the umbrella kit changes runtime shader features. The fixture does not verify live menu commands, approval, light mode, or unmodified snapshot replay. Native checks and owner approval of any dependencies are prerequisites for adoption, not changes in this spike.

## Review against 3bbaae8da83b1e88b735d56c8f210853e1b0a8bd

- Standards: empty tracked diff and commit range. Reviewed the scratch diff (`spike.patch`) separately; test-only call sites gated, no protected edits kept. No open production findings.
- Spec: fixed clipped split-view controls and restored comparable metadata in the fixture; rerendered and checked both widths. Unknowns documented above. No remaining spike changes requested.
- Risk: no production persistence, wire, public API or concurrency changes. The dependency and Mac risks block treating the scratch integration as mergeable. No behavior port implied.

## Gate and handoff

Ran the seven `scripts/gate.sh` commands in order on the unchanged worktree under nice 19, four jobs, using `cargo deny --locked --offline check` instead of fetching advisories per network restriction. Exit 0: fmt, clippy, workspace tests passed; `advisories ok, bans ok, licenses ok, sources ok`; `lint floor ok (68 entries, 6 crates)`; `text guard ok (588 tests, 0 expectations)`; Python `Ran 10 tests … OK`. Main checkout `docket check`: valid, no errors, 32 warnings. Ticket claimed, left in progress for coordinator.

Branch `spike/docket-bak-herdr-kit` remains at the base above. No commits, push, PR, merge or install. `git status --porcelain` shows only the pre-existing `?? tickets/docket-bak.md`. Scratch copies under ignored `target/bak` and `target/foundation` are disposable. No Herdr terminals or scratch desktop windows started. Owner decision routed by coordinator; no further build work pending.
