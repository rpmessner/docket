## Summary

Phone inbox writes: answer a question or finish a step, each through a separate review and send.

```text
Detail --key--> (owner boundary proved?) --no--> "Owner access required", no writer called
   |yes
   +-- a / 1-9 / p  ---------------------------> Review
   +-- t / d / c --> Compose (paste or type) --Enter--> Review   (paste's own Enter is swallowed)
Review --s--> boundary rechecked --> Saving --> one owner_ops call on the record as shown
Review --Esc--> Detail          Saving ignores every key and refresh
Saved / Failed --> Queue + banner ("Answer saved", "...; notice not delivered", "Not saved: ...")
```

Keys: confirm `a`; single choice `1-9`; multi `1-9` mark, `p` review; text alternative `t` (text, choice, multi; never confirm or pictured designs); step `d` Done (result optional), `c` Cannot do (reason required); `s` sends.

Shared lines touched (docket-1ph.6 overlaps):
- `inbox.rs`: the FSM table (3 new states, 6 new events, 2 effects), `View` fields, `settle`, `apply`, the run loop's input match.
- `screen.rs`: `detail()` now takes `&View`; its closing "Owner access required" block; new `State` arms in `draw`.
- `terminal.rs`: `Input` variants and `Keys` mode.
- `data.rs`: `Item::new` visibility and `Item::root()`.
- `docket-core/config.rs`: `Repository::common_dir` made `pub`.
- New: `inbox/write.rs` (intents, key plans, executor), `inbox/scenarios.rs` (tests).

Tickets: docket-1ph.5

## Try it

Uses scratch data only. It needs the `scratch-owner` feature build, which treats checkouts under `DOCKET_INBOX_SCRATCH_OWNER` as the proved owner setup. The default build never does.

```sh
cd ~/dev/utils/docket-worktrees/docket-1ph.5-phone-writes
cargo build -p docket-cli --features scratch-owner
cp target/debug/docket /tmp/docket-scratch
DOCKET_INBOX_SCRATCH_BIN=/tmp/docket-scratch python3 -B crates/docket-cli/tests/inbox_pty.py "$PWD/target/debug/docket"
```

That runs the whole flow in a PTY against a scratch repo and checks the stored records. To drive it yourself, make a scratch repo from the `fixture()`, `question()` and `step()` helpers in `crates/docket-cli/tests/inbox_pty.py`. Point a scratch `XDG_CONFIG_HOME/docket/config.toml` at it, set `DOCKET_INBOX_SCRATCH_OWNER` to its parent, and run `/tmp/docket-scratch inbox`.
- Open a confirm question, press `a`, check the review screen, press `s`: "Answer saved", and the record is answered.
- Open a text question, press `t`, paste text with `s`, `d` or newlines and press Enter (nothing is reviewed), press Enter again (review), then `s`.
- Open the step, press `d`, type a result, Enter, `s`: "Step marked done". Or `c` with a reason for Cannot do.
- The default `docket inbox` (no feature) shows "Owner access required" for every write key and changes nothing.

## Evidence

- Unit scenarios (`inbox/scenarios.rs`, real scratch stores, boundary faked): unproved boundary refuses all keys and calls no writer; review then separate send; confirm, single, multi and text-alternative answers; compose text with action words and newlines submits nothing until confirmed; blank answer or reason refused; step Done with and without a result, and Cannot do; a concurrent desktop answer wins (phone write refused, desktop answer intact); a changed item drops the draft; the boundary lost before send clears the confirmation; an undelivered notice leaves exactly one saved record and says "notice not delivered"; an unknown outcome says "Check the record before trying again"; Saving leaves only on Saved or Failed, ignores refresh and a repeated send.
- Terminal tests: a paste fills the draft and its Enter submits nothing; typed UTF-8 text precedes control keys; pastes are dropped outside compose.
- PTY: the default binary refuses every write key and leaves the record files byte-identical. The scratch-owner build ran confirm, text via paste, and step Done end to end, then "Nothing needs you".
- Final gate: `cd ~/dev/utils/docket && timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.5 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` printed `gates feat/docket-1ph.5-phone-writes: ok`, exit 0. Passing HEAD `157dc9a2`.
- No visual change beyond extending the inbox's existing look, so no captures.

Captured: dff287d4e264a7c65d46cad04648acd7ebeb37ea 157dc9a2

## Merge Danger

**Door:** two-way

**Blast Radius:** inbox only

Writes are reachable only when the owner boundary check proves; today's shared setup stays read-only. The `scratch-owner` Cargo feature is off by default and only the env var `DOCKET_INBOX_SCRATCH_OWNER` activates it, so it must never be enabled in an installed build. `Repository::common_dir` is now public.

## Review notes

- **Standards:** repo clippy floor passes (no `.ok()`, lossy UTF-8, unchecked arithmetic or slicing); the FSM is a table in `docket_fsm::machine!`; the writes call `owner_ops` and rebuild nothing.
- **Spec:** every check in the ticket is covered above. Not covered: delivery to a real recipient (only the unavailable-recipient path), and the boundary against the real `/var/lib/docket-phone` setup. The real boundary is exercised only by its own tests and the PTY refusal.
- **Risk:** The scratch-owner feature is a deliberate compile-time bypass for the try-it. Say if you'd rather drop it and accept fake-boundary tests only. A read that started before a save is dropped when the save finishes, so a stale row cannot reappear. The boundary is checked at prepare and again at send; the check and the write are not atomic, as with the window.
- **Unverified:** the phone walkthrough with Herdr compose, which is for the owner. Sibling docket-1ph.6 will conflict in the shared lines above.
