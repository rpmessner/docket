# One epic on Home

`684d7be1` builds option B. Click an epic to filter Home's lanes and Landed list. The filter includes nested tickets and still names outside blockers. Sub-epics use the same work rows and ⋯ menu as Home.

Captured: 897845bc03c92c1e1641c92449d2e0a975935fc4 684d7be196b4033523b460468da2d8139a0ce0cc

[Picture manifest](evidence/manifest.json): [busy](evidence/after-busy.png), [idle](evidence/after-idle.png), [empty](evidence/after-empty.png), [return](evidence/after-return.png). Both sides use normal dev builds in private Sway with the same fictional Harbor checkout, Herdr stub, and forge stub. Extras show Graph, a sub-epic, and the 780 px dark layout.

**Verified.** The full `scripts/gate.sh` passed with `nice -n 19`, `CARGO_BUILD_JOBS=3`, and `RUST_TEST_THREADS=3`. `docket check` passed with existing warnings. The Home input tests cover nested blockers, the shared menu, and the All projects round trip. In Sway, Home and Esc restored the scrolled page pixel-for-pixel. Graph and back restored the expanded blocker group. The fake launcher received Harbor and `--scope hbr-20`; no real coordinator or scratch window remains.

**Try it.** With this build open, run `docket ui send home`. Scroll to an epic and open it. Expand a blocker or open a sub-epic. Click Graph and then Home to return to the filter. Press Esc or click the Home link to return to the original scroll position.

Graph still omits empty epics, so it opens another diagram from an empty filter. Switching back restores the empty filter. No Graph behavior changed.
