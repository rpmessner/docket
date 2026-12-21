# docket-xg4.46: Review pictures of a new screen

The CLI and window accept lowercase plain-text `new` in the Before cell only if the selected design has no Before picture for that change. A shared Before filed on another option still counts. An empty cell, a marker in place of a required picture, and a missing After still fail. The design-question filing rules and 16-picture limit are unchanged.

Design: docket-xg4.46 docket-q-c32a04d47c0ea57e b6ed6b5b56b9d09562e1487061236302518864576d843a680ffc85eb77807c3c New label

Visual change: docket-xg4.46/mixed-list: The new screen appears beside the existing comparison, with New in its Before slot and Open picture for its After.
Visual change: docket-xg4.46/all-new-list: An all-new pull request lists every change and opens each After without asking for a Before.

## Evidence

Captured: 55b1b39a69c76835d2183edd9acc6d1a406de80d 1ba2dc9c87c6024d89dd7a63b7df842d349c10de

- [Evidence manifest](evidence/manifest.json), [mixed list](evidence/mixed-list/) and [all-new list](evidence/all-new-list/). Native captures use a fictional Relay project and a private headless Sway session. Both final After crops differ by **zero pixels** from the owner's picked row crops. The mixed Before also matches its picked crop; it uses the old browser on `55b1b39a` with just the validator fix so the Change list can open. The all-new Before is the actual blocked PR card on unmodified `55b1b39a`. It has no named Change list to capture.
- This PR has a real Before in both evidence rows so it can be reviewed with the current release. I assembled the table offline from the final manifest and pin. Both the `55b1b39a` and final CLIs returned `{"version":1,"complete":true,"gaps":[]}`. Replay: `python3 .pi/xg446/check-self.py 55b1b39a69c76835d2183edd9acc6d1a406de80d 1ba2dc9c87c6024d89dd7a63b7df842d349c10de .pi/xg446/docket-main-55b1 .pi/xg446/docket-final`.
- [Design pack](evidence/design-pack.md). The picked option is **New label** for `mixed-list` and `all-new-list`. Supporting open-picture captures are in each final evidence folder.

### Phone inbox replay

From the build worktree, I ran `python3 .pi/xg446/check-phone.py .pi/xg446/docket-main-55b1` and then `python3 .pi/xg446/check-phone.py .pi/xg446/docket-final`. It reads the real `builds/docket-1ph.4/pr.md` from the main checkout, inserts the seven rows from its `evidence/manifest.json` under Evidence just as closeout does, and runs the chosen binary from the main checkout:

```sh
docket pull check-body "$assembled_draft" b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 0777e3843d931305e426896f29ee8d20790efbbf docket-1ph.4 --json
```

The raw draft has no table yet. The replay uses the draft's capture-head SHA as a stand-in for the unpublished `pr-assets` pin; it checks that the manifest's real PNG paths exist but does not fetch or publish anything. Old CLI: exit 1, exactly seven `Before: missing` gaps. Final CLI: exit 0, `{"version":1,"complete":true,"gaps":[]}`. Actual phone PR publication is still for the coordinator.

### Unmatched picture keys still open as singles

I ran both native binaries against a body with four real images in its table and two row keys that don't match the approved design. Both show **View 4 pictures** and open the ordinary viewer at **1 of 4**, with “No complete Before / After rows. Showing single pictures.” Approval remains blocked. Before and after: [old card](evidence/unmatched/docket-main-55b1-card.png), [old viewer](evidence/unmatched/docket-main-55b1-viewer.png), [new card](evidence/unmatched/docket-final-card.png), [new viewer](evidence/unmatched/docket-final-viewer.png). The old visual-system test's injected `Review` could say “View 2 changes” because its captures didn't match its sole change key. The actual checker always emits a capture and its resolved change with the same key. The test now seeds two matching keys and keeps its original button and border assertions. A separate window test covers the real mismatch and opens its first picture.

## Review notes

- **Standards:** Checked the brief's base `4b438090` and separated the upstream merge diffs by reviewing the ticket's own commits against `55b1b39a`. The change uses the existing gallery and approval state machines; it adds no state transition, config change, or lint exception. No open Critical or Important findings.
- **Spec:** The CLI regression went red with only `test-1/badge: Before: missing`, then green. The shared-before and missing-After refusals pass. The window row tests cover all-new, mixed, and repeated capture widths. The existing visual style test went red on the unrealistic fixture and passes with the matching keys; the new unmatched case also passes. Both picked lists and the open picture were checked natively.
- **Risk:** Approval still reopens every real required capture under the locks. The mixed-window regression opens the new After and the existing pair, then corrupts only the new After. All three capture reads are observed and no approval receipt is written. No receipt, merge rule, JSON schema, or persisted record changed. No live GitHub PR was opened, published, or merged.

## Try it

No preview unit, URL, database, or browser recording: this is a native window. The fixture script seeds its own scratch repo and fake forge, then closes the private compositor. In the worktree:

```sh
python3 .pi/xg446/capture.py .pi/xg446/docket-final .pi/xg446/try-mixed.png --mixed --open-list 1100 284 --open-picture 1100 432 --crop '0,143 1198x520' --picture-crop '0,58 1198x816' --picture-output .pi/xg446/try-mixed-open.png
```

Open the two PNGs. The list shows Run schedule with both pictures and Run details with New and one picture. The second capture opens only Run details' After. No child agents were started and no scratch window or compositor remains.

## Final gate

Product commits `abf52bba` and `d2a34e72`; test follow-up `1ba2dc9c`. Clean HEAD `1ba2dc9c87c6024d89dd7a63b7df842d349c10de` on `55b1b39a69c76835d2183edd9acc6d1a406de80d`. `docket check` returned valid, no errors, 22 existing warnings.

Final gate `t5z1` exited **0**: `check_gate docket-xg4.46: ok` and `gates fix/docket-xg4.46-new-screen-before: ok`. [Gate record](gates.json): all three commands passed against the clean HEAD above; the policy replay took about 9 minutes 11 seconds. On the earlier run `t5x3`, the workspace gate and Python unit tests passed but the external replay reached the Node/Pi cases and timed out at 600 seconds (exit 124, no mismatch reported). Because of machine load, the coordinator raised only that replay's timeout to 1,800 seconds for the final run.

`t5nh` and `t5r4` timed out in the slot queue without starting a check. `t5q5` and `t5sy` were stopped on superseded heads. On `ba5aa498`, `t5vr` failed only the visual-system fixture; focused terminals `t5ws` and `t5wz` passed the corrected fixture, the real mismatch regression, and the locked approval test. Initial RED was `t5jx`; focused core, CLI, and window runs were `t5k0`, `t5k9`, `t5m8`, `t5mk`, and `t5nd`. All of these terminals have exited.

Gate commands in order, recorded by `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xg4.46 --gate-timeout 3300` from `~/dev/utils/docket`, with one `--gate` per line:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh
python3 -B -m unittest discover -s .agents/skills/verify-merge
timeout 1800 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 PATH="$HOME/.local/share/mise/installs/shfmt/3.14.1:$PATH" /usr/sbin/mise exec -- python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"
```
