# docket-btb — Ready for coordinator review

Branch `fix/docket-btb-coordinator-scope`, clean. No push or PR. Base `bd3f80f2b2c76a95c2d6cd44fd67234c6b3fa3b5`.

## Reproduction

Used four configured scratch Git repos, top-level `coordinator = 't1'`, a fifth unlisted repo, isolated XDG config and a recording hc first on PATH. After the hook refused compound setup, used separate literal paths as directed. The brief’s `accept --owner` returns usage (2); the accepted syntax here is `docket question answer <id> --owner --accept`.

- Before: exit 0, `delivered: true`. Recorder: `send --json --if idle t1 [docket question map-q-d1eb0e30729f7d47] answered. Run: docket question show map-q-d1eb0e30729f7d47`.
- After: exit 0, `status: answered`, `answer: accept`, `delivered: false`. Stderr once: `not a configured repo: no notice sent`. Both after runs added zero sends. `/tmp/btb.5fm4HJnPc/calls` contains only the pre-fix send plus read queries. No scratch window opened or left running.

## Changes and review against base

- Standards: `Route::NotConfigured` in the existing resolver, no new flags, lint exceptions or protected-file edits. No findings.
- Spec: canonical Git common directories gate all choices, including labels, independent agents, per-repo and global addresses. The shared answer path checks scope before the direct asker too. The CLI still saves and reports delivery separately. README and decision 22c updated. No findings.
- Risk: the direct-asker regression test failed before the fix (`true` vs `false`). Configured main and linked CLI sends passed through a `~/alias` symlink; core confirmed order for linked checkouts. Existing tests for live coordinator priority, ambiguity, offline Herdr, direct replies, Go, pulls and triage passed. A recording window test covered unlisted ready, merged, closed and triage wakes. No findings. Live owner sessions deliberately excluded; all delivery checks used stand-ins.

## Verification

`docket check`: valid, no errors; existing stale Go mark on closed docket-b1n left alone. `git diff --check` clean. `scripts/gate.sh` exit 0. Full log `/tmp/btb.5fm4HJnPc/final-gate`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
...
text guard ok (258 tests, 0 expectations)
..........
----------------------------------------------------------------------
Ran 10 tests in 0.276s

OK
```

## Commits

- `643ae90467088bbfa8bfcc40e8c6d40fa882e51d` ticket
- `0b65575b72713f0dc1dbf227c999b381e1dfee76` resolver, delivery and tests
- `9009236b19d475a18580b9340da8f10a22c5d809` README and spec
