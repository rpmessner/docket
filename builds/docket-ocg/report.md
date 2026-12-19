# docket-ocg report: far pull request cards link to GitHub

Status: complete for the code and tests. Walkthrough and devserve preview not run (see Try it).

## What changed

- `crates/docket-window/src/pulls/view.rs`: the local reader's "Open on GitHub ↗" link is now a shared helper, `Shell::github_link(t, id, url, cx)`. `pull_link` calls it with `"host-pull"`, so local output is unchanged. `read_only_pull` (the far card) calls it with `far-host-pull-<url>` and puts the link in the card's header row, on the right, in the slot `pull_block` already has for a header action.
- `crates/docket-window/src/input_tests/machines.rs`:
  - `far_pull_card_opens_github` (new, TDD: red before the change, green after) checks that a far card shows "Open on GitHub ↗" at 658 and 1198 and that pressing it records `https://github.com/demo/alpha/pull/42` through the existing opener seam (`evidence.external`).
  - `far_pull_card_shots` (new, env-gated by `DOCKET_FAR_PULL_SHOTS`) writes whole-window shots for 1198/658 × dark/light.
- No change to the remote snapshot. `remote::Pull.url` is already carried, so no wire format changed and no old-peer concern arises.
- Untouched, per the brief: local pull cards, the Approve flow, the parked signed far-approval code.

## Evidence

- Commits on `feat/docket-ocg-far-pr-link`:
  - `54cb9a1a` feat(window): far pull cards open the pull request on GitHub
  - `0edb2bca` test(window): far pull card shots for design evidence (env-gated)
- Focused tests: `cargo test -p docket-window -- far_ pull right_reader` → 158 passed, 0 failed.
- `cargo fmt --all` clean; `cargo clippy -p docket-window --all-targets --all-features --locked` clean with warnings denied.
- Final gate: passed at HEAD `0edb2bca`. closeout returned `check_gate docket-ocg: ok` and `gates feat/docket-ocg-far-pr-link: ok`.
- Captures (made-up data, whole window, far machine `work_mac`, Pull requests tab):
  - `evidence/shots/offscreen-fixture-far-pull-{1198,658}-{dark,light}-{before,after}.png` (8 files)
  - `evidence/manifest.json` with `Captured: 5cf1ebd3 0edb2bca` (integration tip, head).
  - "before" was produced by swapping in the base `pulls/view.rs` for the same capture test, then restoring it. The working tree was clean afterwards.
- I viewed the after shots at 1198 dark and 658 light. The link sits in the header row, aligned with the source line, in the secondary button style with accent text. Nothing overlaps, and the label does not truncate.

## Review (Standards, Spec, Risk)

- Standards: clean fmt/clippy. The new helper and tests follow the existing pattern in `input_tests/machines.rs`. Open, minor: `github_link` is `pub(crate)` but only the pulls module uses it. Narrowing to a private `fn` is a cosmetic follow-up and I did not change it.
- Spec: "placed and styled as on local cards" is met for style (same helper, same label and colour). Placement is an analogue, not an identical copy. A local card's link is top-left in the reader toolbar, beside Close. A far card has no reader or Close, so the link sits top-right in the card header. Flagged for the coordinator to confirm. Open.
- Risk: `pull_block`'s header-action parameter is named `screenshots`, so it now also carries the link. This is a naming-only issue; the behaviour is right. Open, cosmetic: rename it to something like `action` in a follow-up if you want. No persistence, wire format, public API, config or concurrency change.
- Test harness note: on the far machines view, `state()` returns early from the machines state, so `recorded_open` is not reported there. The new test reads `shell.evidence.recorded` directly. That is a test seam, not a product change. Left as is.

## Remaining work

- Coordinator decision on the link placement (header top-right for far cards versus the local toolbar's top-left).
- Optional follow-ups above (narrow `github_link` visibility; rename the header-action parameter). Not in this ticket.

## Commands and terminals

- No `hc` terminals started by this build. No test sessions. Nothing to `hc kill`.
- No windows left open. The shots were rendered offscreen by the test harness.

## Final gate

Run from `~/dev/utils/docket` (the main checkout root, per closeout's refusal otherwise):

```
flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-ocg --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Result: `check_gate docket-ocg: ok`, `gates feat/docket-ocg-far-pr-link: ok` (exit 0). Passing HEAD: `0edb2bca`. The full gate log is at `/tmp/docket-ocg-gate.log`.

## Try it

- Preview unit: not applicable. The window is a native GPUI app, not a registered web app, so `devserve` does not apply. No preview is running. Nothing to leave up for close-out.
- Walkthrough JSON: not produced. The walkthrough skill targets browser or web flows, and this change is in a native window. Operator decision needed if you want one.
- Screenshots (the required evidence): `evidence/shots/offscreen-fixture-far-pull-{1198,658}-{dark,light}-{before,after}.png`.
- To reproduce the captures: `DOCKET_FAR_PULL_SHOTS=<dir> DOCKET_FAR_PULL_SHOT_SUFFIX=after cargo test -p docket-window --locked far_pull_card_shots`.
