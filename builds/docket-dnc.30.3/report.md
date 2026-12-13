# docket-dnc.30.3 — Coordinator wakes

Clean `feat/docket-dnc.30.3-wake-ups`, reviewed against `2c39fa6434e0b2ba221190ac45c6fc5ade474cd4`. No push, PR, merge, install or edits to real ticket/question data. Ryan's check remains.

- `32f0c1638e72d08c35d3d38aa92fffdcb47664d4` — share the guarded sender; validate fixed ID-only lines before either delivery path.
- `81cb7688a69f8867678da126732849cc32ff1cb3` — window observation, GitHub state checks, failure log and CLI summary, skill text, tests.

## Behavior and evidence

The first successful read seeds the queue. Subsequent reloads batch newly ready approved IDs per checkout. The snapshot stays separate from drawer edits. Leaving and reentering the queue triggers a new notice. The CLI never sends. On each wake read `docket ready --go --json`, including for work approved with the window shut.

A successful open-list read that drops a previously seen PR runs `gh pr view <validated URL> --json state` once in the same background reader. Only MERGED and CLOSED send. Failed list reads preserve the earlier rows. The repo ID is the GitHub repo segment, not a local directory alias. No title is sent, per t1's correction.

Scratch alpha on silent workspace 15, PID 3077421, with recording hc and stub gh: drawer mark, PR removal confirmed merged, CLI clear then CLI mark. [Recorded argv](evidence/messages.txt):

```text
send --json --if idle t99 [docket] ready: demo-7v2
send --json --if idle t99 [docket] alpha #7 merged
send --json --if idle t99 [docket] ready: demo-7v2
```

- [Before](evidence/go-before.png) — ready, no go mark. [After](evidence/go-after.png) — drawer shows Go · clear. [Full window](evidence/full.png) — marked card and drawer.
- [Listed](evidence/list.png) — #7 waiting. [Removed](evidence/empty.png) — zero after refresh. The stub logged one `pr view` for #7.

Closed the scratch process and checked all remaining docket client PIDs against `/tmp/dnc303.TmjMdVoL/run`; none matched. No real GitHub or coordinator delivery in the check.

## Verification and review

Red: recording hc received nothing for the drawer and merge tests before implementation. Green: headless GPUI tests cover startup silence, inherited batch, drawer mark, dependency removal, repeat reloads, reentry, missing coordinator, failed send, failed list, merged and closed unmerged. Exercised both guarded working and foreground-checked done. Also tested the transition table and rejection of free text and oversized pastes. `docket check`, `git diff --check`, commit hooks and `scripts/gate.sh` passed. Gate tail (exit 0):

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
crates/docket-platform/tests/boundary.rs: OK
test tests::platform_names_stay_in_platform ... ok
text guard ok (183 tests, 0 expectations)
Ran 9 tests in 0.251s
OK
```

**Standards:** No protected changes, new dependencies, service or live-state persistence. Window owns observation; core delivery restricts both forms to validated identifiers. Shared membership FSM; effects outside. **Integration:** replace the single global lookup in `Model::wake_address` (`docket-window/src/wake.rs`) with .30.6's per-repo resolver when combining. Preserve both skill changes. CLI and window should ship together for the new `wake_failed` journal event.

**Spec:** No blocking findings. Best effort, not a replay queue. Missing coordinator, delivery errors, lines over 4096 bytes and failed state checks are logged, not retried. Multiple disappearances are checked sequentially (up to 12 seconds each), so a slow GitHub can delay that checkout's next listing, not UI input. A PR never seen open cannot trigger. To try, keep the window open on a scratch checkout with a configured coordinator, mark a ready task, then refresh twice: expect one ready line; merge a previously listed PR and expect one repo/number line on refresh.
