# docket-vbl · Stage 2 implementation report (Option B signed far approval)

Captured: 20a275bb2f500a0759ac8e7eacf4417d186e349e cca592281660ccbf94c373a4274f232a0a6a775e

## Summary

Implemented Option B signed far pull approval on branch `feat/docket-vbl-signed-far-approval` in `~/dev/utils/docket-signedapproval`, generalized to any one-directional `<approving window> -> <recording machine>` pair (first real use `my_mac -> desktop`), following owner answers to `docket-q-c8de38372ce1b5c7` (`1 yes, 2 yes, 3 yes`) and the owner-approved **Destination** card (`docket-q-474c0375bcb43510`).

Rule 1 deployment gating remains intact and **fail-closed by default** (`DeploymentGate::production_fail_closed()`): production windows show `Setup` (`Pair both windows to approve here. You can still approve on <recording>.`) and `docket pull pair` refuses pairing until OS confinement and non-exportable hardware key providers are verified on both hosts. No push, PR, merge, ticket status edit, or edit to `dotfiles` or `skills` was performed.

## Commits

Base SHA (`loop.md`): `7c5c9450d97f17372f8ccf8cbabefc59e30115af`
Merged integration tip (`origin/feat/docket-dnc.37.3-split-desk`): `20a275bb2f500a0759ac8e7eacf4417d186e349e`
Final HEAD: `cca592281660ccbf94c373a4274f232a0a6a775e`

1. `ef5704b5` — `docs(docket-vbl): generalise signed far approval spec to any paired direction`
2. `134a8a28` — `docs(docket-vbl): record owner answers to docket-q-c8de38372ce1b5c7`
3. `89ef92e7` — `feat(docket-vbl): add signed far approval crypto, state machines, pairing and journal`
4. `18749756` — `feat(docket-vbl): add strict remote v2 receipt and dual v1+v2 reader`
5. `98079344` — `feat(docket-vbl): wire signed approval act path, fix TrustStore lock order and harden tests`
6. `e6b3a638` — `feat(docket-vbl): add pull pair/unpair CLI commands and v2 receipt CLI tests`
7. `f1d67c3e` — `feat(docket-vbl): add Destination far pull approval card and state machine`
8. `1660bbb3` — `chore(docket-vbl): merge origin/feat/docket-dnc.37.3-split-desk (6424850b)` (integrates `Store::provenance_target` with linked-repo `work_branch` checks)
9. `2730b749` — `test(docket-vbl): cover v3 unsupported and malformed v2 in verify-merge`
10. `94a63f65` — `fix(docket-vbl): harden post-check deadline, challenge uniqueness, and receipt header badge`
11. `6750d964` — `test(docket-vbl): add studio Request::Shot capture coverage for Destination states`
12. `caeebc95` — merge `origin/feat/docket-dnc.37.3-split-desk` (`54adad05`)
13. `cca59228` — merge `origin/feat/docket-dnc.37.3-split-desk` (`20a275bb`)

## What changed

### Core protocol, state machines, trust store, journal, and v2 receipts (`docket-core`)
- **Cryptography & canonicalization (`crates/docket-core/src/pull/signed/crypto.rs`)**: Ed25519 signing/verification (`ed25519-dalek`), domain-separated tags (`docket/pair-confirm/v1`, `docket/pair-revoke/v1`, `docket/review-snapshot/v1`, `docket/approve-challenge/v1`, `docket/approve-click/v1`, `docket/approve-receipt/v1`, `docket/approve-status/v1`), deterministic sorted-key canonical JSON, SHA-256 digests, 256-bit nonces, `DeploymentGate` (fail-closed by default), and `KeyProvider` abstraction (`UnavailableKeyProvider` in production, `MemoryKeyProvider` in tests).
- **FSM tables (`approval_machine.rs`, `pairing_machine.rs`)**: Built with `docket_fsm::machine!`, exhaustive state/event coverage including explicit refusals, and `mermaid()` export.
- **Directed pairing & trust store (`pair.rs`)**: Strictly one-directional `Direction::{Approving, Recording}` pairings with two-phase commitment, fingerprint verification, monotonic epochs, `TrustLock<'a>` lock-proof guard preventing recursive locking, and historical verification key retention on revocation so already-saved v2 receipts stay verifiable.
- **Protocol & single-use journal (`protocol.rs`)**: `SignedReview`, 60-second exact-interval `SignedChallenge`, `SignedApproveRequest`, `SignedStatusReply` (verified for attempt binding + query nonce), and file-locked `ApprovalJournal` with duplicate challenge ID/nonce refusal, single-use reservation before publication, monotonic deadline tracking, crash recovery (`recover_uncommitted`), and epoch retirement on unpair.
- **Dual v1+v2 receipt store (`pull/receipt.rs`, `pull/receipt/store.rs`)**: Keeps local v1 unchanged; adds `ReceiptV2` sealed by the recording key and verified on every read against `TrustStore` (`local_role == Direction::Recording`), `ApprovalJournal` committed binding, canonical pull URL/head, and `provenance_target` (`work_branch` enforcement for linked repos). `docket pull show --json` keeps the exact six-key v1 verdict (`version: 1, pull, head, approved, approved_at, reason`). Corrupt or tampered v2 siblings fail the entire pull closed.
- **Far action verification (`remote/actions.rs`, `remote.rs`, `remote/pulls.rs`)**: `Book::act_signed_approve` verifies deployment gate, active directed recording pairing, cryptographic proof, wall-clock + monotonic expiry (including live post-`live_check` `Instant::now().max(context.now_mono) > attempt.deadline`), journal reservation, tracked-checkout-only policy, and atomic `publish_paired_with_trust_lock`. Adds optional `signed_approval_version` on `Overview` and `signed_review` / `approved_from` / `approved_at` on `PullDetails` (omitted when absent).

### CLI & guard inventory (`docket-cli`)
- Added `docket pull pair [--list]` (read-only list works anytime and reports Rule 1 gate status; bare `docket pull pair` fails closed with exit 2 while Rule 1 gate is off) and `docket pull unpair <transcript-id> --epoch N --owner` (revokes pairing while retaining historical verification keys and retiring the epoch in `ApprovalJournal`).
- Exported `"signed-approval"` in `docket guard paths --json` (`data`) and `"pull unpair"` (`owner_commands`).
- Added CLI integration tests covering v2 receipts with mixed v1 siblings, exact 6-key verdict stability across `pull unpair`, corrupt v2 sibling failure, and `docket remote act` refusal of `approve_pull`.

### Window Destination card (`docket-window`)
- Added memory-only `SignedApprovals` tracker (`crates/docket-window/src/machines/signed_approval.rs`) driven by `approval_machine::step`, defaulting to `DeploymentGate::production_fail_closed()`.
- Implemented the owner-approved **Destination** far pull card in `crates/docket-window/src/machines/view/pull_cards.rs`:
  - `Approve on <recording>` (`min_w(px(206.))`, `kit::primary` rest/disabled/busy button with moving and reduced-motion static busy edge, matching local pull card busy styling per `docket-4kb.13`).
  - Upgraded `Send back for a fix` pending state to `kit::secondary(..., Face::Busy("Sending…"))` per `docket-4kb.13`.
  - All 8 states with exact Destination copy: `Setup`, `Ready`, `Busy`, `Unknown` (`Checking…` + `Refresh`, lookup only, never resend), `Stale`, `Expired`, `Unpaired`, and `Receipt` (`Approved from <approving> · <short_head> · <HH:MM> UTC` replacing the button, with synchronized header status badge).
  - Mouse click, keyboard Tab + Enter activation (`.key_context("FarApprove")`), reduced-motion static edge, disconnect -> `Unknown`, receipt replacement, and refusal copy tested at both `658px` and `1198px`.

## Before / After captures

Captured with `Request::Shot` using the 6-epic `studio` fixture (`my_mac` approving onto `desktop`, PR #42, head `a41bc27`, `src/selection.rs +18 −4`), saved under `~/dev/utils/docket/builds/docket-vbl/shots/` (not committed in the worktree):

- **Before** (at `20a275bb2f500a0759ac8e7eacf4417d186e349e`):
  - `builds/docket-vbl/shots/before-pulls-1198.png`
  - `builds/docket-vbl/shots/before-pulls-658.png`
- **After** (at `cca592281660ccbf94c373a4274f232a0a6a775e`):
  - `builds/docket-vbl/shots/after-setup-1198.png`, `after-setup-658.png`
  - `builds/docket-vbl/shots/after-ready-1198.png`, `after-ready-658.png`
  - `builds/docket-vbl/shots/after-busy-1198.png`, `after-busy-658.png`
  - `builds/docket-vbl/shots/after-unknown-1198.png`
  - `builds/docket-vbl/shots/after-stale-1198.png`
  - `builds/docket-vbl/shots/after-expired-1198.png`
  - `builds/docket-vbl/shots/after-unpaired-1198.png`
  - `builds/docket-vbl/shots/after-receipt-1198.png`, `after-receipt-658.png`

All 14 captures were opened and visually inspected: zero clipping or overflow at `658px` and `1198px`, stable `206px` button width across `Approve on desktop` -> `Approving…` -> `Checking…`, inline muted notes for `Ready`/`Busy`, stacked amber notes for `Unknown`/`Stale`/`Expired`/`Unpaired`, and synchronized `Approved on desktop` header badge + `Approved from my_mac · a41bc27 · 14:32 UTC` receipt line.

## External merge guards (`dotfiles` and `skills`) & `verify-merge`

### Exact findings for `dotfiles` and `skills` (read-only audit; neither repo was edited)
- `dotfiles/agents/claude-hooks/merge-approval.py` and `skills/skills/dispatch/scripts/closeout.py` (`require_approval`) do **not** read receipt files directly. Both shell out to `docket pull checkout <url> --json` and `docket pull show <url> --json` and check the exact v1 verdict shape (`version == 1`, `pull == url`, `head == pin`, `approved is True`, `reason == 'owner_approved'`, RFC 3339 UTC `approved_at`). `skills/pi/house-guard/index.ts` delegates directly to `dotfiles`' `docket-owner.py` and `block-dangerous-shell.sh`.
- **Therefore no breaking schema or policy change is required in `dotfiles` or `skills`** to validate v2 receipts once the dual-reader `docket` binary is installed.
- `dotfiles/agents/claude-hooks/docket-owner.py` dynamically queries `docket guard paths --json`, which now exports `"signed-approval"` (`data`) and `"pull unpair"` (`owner_commands`). Empirically verified against our built `docket` binary in a scratch directory:
  1. `block-dangerous-shell.sh` -> `docket-owner.py` blocks (exit 2) shell writes to `$XDG_DATA_HOME/docket/signed-approval/pairings.json`.
  2. `block-dangerous-shell.sh` -> `docket-owner.py` blocks (exit 2) `docket pull unpair 1234 --epoch 1 --owner`.
  3. `docket-owner.py::file_write` blocks (`ValueError`) Edit/Write tool access to `$XDG_DATA_HOME/docket/signed-approval/pairings.json`.
- **Recommended follow-up tickets in external repos** (not edited in this build):
  1. `dotfiles/agents/claude-hooks/docket-owner.py`: add `'signed-approval'` to `MINIMUM['data']` and `'pull unpair'` to `MINIMUM['owner_commands']` so offline fallback protection matches live `docket guard paths --json` if `docket` is unavailable.
  2. `dotfiles/agents/claude-hooks/test_merge_approval.py` and `skills/skills/dispatch/scripts/closeout.py` tests: add v2-receipt compatibility and `signed-approval` path-guard test cases.

### `verify-merge` results
Updated `.agents/skills/verify-merge/verify-merge.py` (`2730b749`) so `unknown` tests `version=3` (`unsupported_version`) and added `v2-missing-fields` (`version=2` with v1-only fields -> `malformed`).
- `python3 -B -m unittest discover -s .agents/skills/verify-merge`: 2/2 OK.
- `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 python3 .agents/skills/verify-merge/verify-merge.py "$HOME/dev/dotfiles/agents/claude-hooks" "$HOME/dev/utils/skills/pi/house-guard/index.ts"`:
  - `docket: 15 receipt cases, 0 mismatches`
  - `Python: switched`, `shell: switched`, `Pi: switched`
  - `racing push: simulated server rejected old pin; guards refused both retries`
  - `441 file sets (3 approve, 202 invalid), 137 command checks (0 conservative denials); 0 discrepancies`

## Code review summary (Standards, Spec, Risk)

Reviewed the full diff against the merged integration tip across all three axes:
- **Standards**: Zero `#[allow]`, zero `#[expect]` (text guard baseline 0), `lint_floor` clean, `cargo deny` clean, `boundary` clean, `commands.py` clean (roles only, no owner first name). Fixed `match_same_arms` in `args.rs`, `wildcard_enum_match_arm` and `too_many_lines` in `pull_cards.rs` / `input_tests/machines.rs`.
- **Spec**: Verified Destination card copy, `206px` width stability, keyboard Tab+Enter activation, reduced-motion static busy edge, one-directional pairing enforcement, historical key retention after unpair, and linked-repo `work_branch` enforcement via `Store::provenance_target`. Fixed header status pill alignment (`pull_for_header`) so `Receipt` immediately flips the header badge to `Approved on <recording>` and `Stale` clears the stale badge (`94a63f65`).
- **Risk**: Fixed two Important findings in `94a63f65`:
  1. `Book::act_signed_approve` post-`live_check` monotonic deadline recheck now compares `Instant::now().max(context.now_mono) > attempt.deadline` instead of reusing pre-`live_check` `context.now_mono`.
  2. `ApprovalJournal::record_issued_challenge` now rejects duplicate challenge IDs or nonces against both live challenges and durable journal entries instead of overwriting.

## Gate & closeout record

Recorded via `(cd "~/dev/utils/docket" && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-vbl --gate "nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh")` under `flock /tmp/claude-1000/s/154433767668/scratchpad/gate.lock`:
- Recorded HEAD: `cca592281660ccbf94c373a4274f232a0a6a775e`
- Gate command: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`
- Result: `check_gate docket-vbl: ok` / `gates feat/docket-vbl-signed-far-approval: ok` (exit 0)
- Note: The first gate attempt hit a transient `ETXTBSY` flake in untouched `docket-platform::checkout::tests::dock_missing_git_has_no_remote_but_brew_git_reads_the_tracked_one` (`gate-fail-1.log`, where `checkout.rs::stub` writes a shell stub without atomic rename). It passed immediately in isolation (`0.00s`) and on the full gate rerun.
- Confirmed zero scratch windows remain (only the owner's `/run/user/1000` window PID `2248536`).

## Remaining work (follow-ups outside this build)

1. **Rule 1 platform isolation & non-exportable hardware key providers**: macOS Secure Enclave / Keychain provider and Linux TPM2 / OS confinement verification probes to flip `DeploymentGate` from fail-closed to verified on eligible host pairs.
2. **In-window pairing & revocation UI**: Deferred per `docket-q-c8de38372ce1b5c7` answer #2 for a separate pictured design round (pairing/revocation currently command-driven via `docket pull pair` / `docket pull unpair`).
3. **Live two-machine owner trial (`my_mac -> desktop`)**: Once Rule 1 providers and dual-reader rollout are in place on both machines, stage dual readers first, verify `dotfiles`/`skills` guards with live v2 receipts, then enable signed approval.
4. **External guard fallback & tests**: Add `'signed-approval'` and `'pull unpair'` to `MINIMUM` in `dotfiles/agents/claude-hooks/docket-owner.py` plus v2 receipt test cases in `dotfiles` and `skills`.
