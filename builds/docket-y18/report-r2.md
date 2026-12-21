# docket-y18: integration refresh

The branch still refuses exact repeats of answered questions and offers **Always give this answer** for local text and choice questions. This round merged the integration updates without rebasing or changing those rules. Nothing was pushed. The worktree is clean.

## Merges and conflict resolution

| Integration tip | Merge commit | Resolution |
| --- | --- | --- |
| `3abd2c9b` | `3f04868c1613815a6ed555fe9cfd123ef7485dcd` | The sole conflict was in `crates/docket-window/src/input_tests/card_titles/responses.rs`. Kept `docket_platform::Appearance` for integration’s secondary-action render tests and `std::io::Write as _` for the Always fixture. Used the shared `Appearance` import in both. |
| `88e64ddc` | `ecd839a8b74527bc74c83fe3b29f009789add19a` | Clean merge; kept the integration changes to typed pull verdicts. |
| `c22fcdb2` | `450e7d61ad1c49d73b5c15e14f593ac742bf8dd8` | Clean merge; kept the Needs you tab and docket-only records changes. |

The first gate attempt timed out waiting for a slot. The second caught an unnecessary `Theme` qualification after the import resolution. Follow-up `e879e90ab6b47b4dd52eec92ff4c9377336cbe07` removed it; focused warnings-as-errors Clippy passed. I canceled the next attempt while it was still queued when the tip moved to `c22fcdb2`.

## Evidence

Captured: c22fcdb2ff331906118d90556d1d5f88254671a4 450e7d61ad1c49d73b5c15e14f593ac742bf8dd8

The [manifest](evidence/manifest.json) points to the refreshed [1198 dark](evidence/1198-dark-after.png) and [658 light](evidence/658-light-after.png) after captures. Both show the new Needs you tab and the checkbox alongside **Send answer**, without overlap or clipping. The light capture also shows integration’s separated secondary buttons. The before images are the original launch-base captures, so the tab and secondary-button changes in the comparison are from integration, not from this ticket. All screenshots use made-up data. The six focused native tests passed, including mouse and keyboard submission, choice picks, and local and remote secondary-action styling.

## Review

- **Standards: Ready.** Fixed the qualification warning introduced by the import merge. Question state changes still go through the existing machine; Always is answer metadata. `git diff c22fcdb2...HEAD --check` passed.
- **Spec: Ready.** The merged workspace gate passed the CLI exact-repeat, no-new-record, standing precedence, near-match, withdrawal, reopen, and confirm cases. Both native suites survived the conflict resolution. No new product decision was needed.
- **Risk: Ready with the existing downgrade caveat.** Replay rejects Always on confirm acceptance, and the paired projection omits Always while retaining the stored revision. The workspace gate passed both checks and the existing-file round trip. The full merge verifier passed against the local hooks and Pi guard. An older local binary still cannot read a record that saved Always. Live paired-device behavior and downgrading were not tested.

## Try it

In `~/dev/utils/repeatask`, run the native test. It seeds a scratch repository and checks the checkbox and saved answer at both widths; no devserve preview, browser walkthrough, or video applies to this native app.

```sh
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib input_tests::card_titles::responses
```

## Final gate

`check_gate docket-y18: ok` and `gates feat/docket-y18-repeat-questions: ok`. [Gate receipt](gates.json) records exit 0 for each command at `450e7d61ad1c49d73b5c15e14f593ac742bf8dd8`. `docket check` in the main checkout reported `valid: true`, zero errors, and unrelated ticket and work-branch warnings.

```sh
cd ~/dev/utils/docket
timeout 6000 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-y18 --gate-timeout 5400 \
  --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh' \
  --gate 'python3 -B -m unittest discover -s .agents/skills/verify-merge' \
  --gate 'timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec -- python3 .agents/skills/verify-merge/verify-merge.py ~/dev/dotfiles/agents/claude-hooks ~/dev/utils/skills/pi/house-guard/index.ts'
```

No remaining build work. No test agents or desktop windows were launched; the captures were offscreen. Finished command terminals: `t4f4`, `t4hb`, `t4hz`, `t4j1`, `t4j3`, `t4jk`, `t4jp`.
