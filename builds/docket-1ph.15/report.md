# docket-1ph.15 build report

## What changed

Docket still trusts a present `launcher.json`. If it is absent, the window checks the resolved launcher's `--help` off the UI thread. It allows two seconds and caches the answer per resolved executable. There is no notice while the check is pending. A launcher without `--issue` still gets the notice and no **Chat about this** button. Existing chats can still open.

The installer accepts the full launcher declaration (`version`, `issue_chat`, `executable`) and keeps accepting version-only declarations. Invalid declarations still fail. The guard-hook declaration still accepts only `version`.

The approved scope extension was one line in `crates/docket-window/src/lib.rs` to pass the UI context to `Chats::configure` for background scheduling. The banner layout is unchanged.

- Old: "Issue chat unavailable. Update Skills to install a newer coordinator-start, then reopen Docket."
- New: "Issue chat unavailable. Install coordinator-start with --issue support, then reopen Docket."

## Evidence

- Red on the original base: `absent_declaration_uses_launcher_help` returned `None`; `issue_chat_without_declaration` and `hanging_launcher_does_not_hold_up_the_frame_or_show_a_pending_notice` saw the unwanted banner; `test_full_launcher_declaration_allows_a_quiet_install` read `None` instead of version 1.
- Green: `cargo test -p docket-core -p docket-window --lib --locked chat` passed 4 core and 17 window tests. The fallback test starts and focuses the chat through fake Herdr, including exactly one help call for two routes to the same file. The hanging launcher prints `--issue` and then stalls. The first frame has no notice, and after timeout the notice appears without a chat button. The older-launcher and full-declaration tests are passing compatibility checks, not expected reds.
- `PYTHONPATH=scripts python3 -m unittest test_consumer_install` passed all 7 tests. The full declaration goes through the Linux installer with no override or warning. The suite rejects duplicate, badly typed, oversized, and unknown fields.
- The first recorded gate caught the Unix test fixture in the production-only platform scan. The fixture move fixed it and `scripts/guard-text.sh` passed. The second recorded gate encountered the two main-branch window failures in [gate-fail-2.log](gate-fail-2.log). After merging cached `origin/main` at `d1d3a1c422bf105c9dd77117cd6b3c0012752c4c`, which contains #563, both passed in isolation: `pull_card_ends_one_padding_below_its_content` and `send_back_reaches_local_coordinator_when_an_unrelated_terminal_exits`.

## Final gate

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.15 --gate-timeout 3300 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Exact recorded gate command list: `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`.

Exit 0. Output: `check_gate docket-1ph.15: ok` and `gates fix/docket-1ph.15-issue-chat-banner: ok`. [Receipt](gates.json) pins passing HEAD `b026a02c0e8cfc533421ad05abf2c8082b05317b`. Worktree clean.

Commits: `a28f2ae4` installer support, `49b53525` launcher detection and notice, `9ec7fffc` platform test fixture move, `b026a02c` merge of main. Nothing pushed.

## Review notes

- **Standards:** Fixed lint findings without suppressions and moved the Unix fixture out of production sources. No open findings.
- **Spec:** Verified the absent, unsupported, and declared launchers through temporary homes. Scope excludes Skills and the Mac. No open findings.
- **Risk:** A pending probe changes only the launcher capability cache. Tests verify that it cannot enable chat before completion, does not run for a present declaration, and runs only once for aliases. The installer reads the declaration without invoking the executable. No open code findings. The live desktop install and real Herdr click are unverified.

No test-agent sessions or scratch windows started. Test and gate command terminals are `t7fg`, `t7fy`, `t7g1`, `t7g5`, `t7gc`, `t7gm`, `t7gs`, `t7gv`, `t7gx`, `t7j8`, `t7jc`, `t7kh`, `t7km`, and `t7kp`; all exited.

## Try it

After the coordinator installs this build, reopen Docket on the desktop. Open an active ticket and click **Chat about this**. Expect no notice and Herdr to focus the ticket's chat. If a declaration is already installed, leave it in place. The rendered test `input_tests::chat::issue_chat_without_declaration` exercises the missing-file case without touching your configuration.

Native desktop window. No browser preview, seed, or walkthrough applies.
