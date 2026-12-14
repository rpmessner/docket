# docket-ir2 — design

Use an XDG data file `docket/requests.json` beside pull approvals. A snapshot includes canonical main checkout, prefix, ticket count and requester (a claim, not authentication). Watch its directory independently of config. Never stat, canonicalize, resolve Git, register watches or load anything at the proposed path on discovery or preview. Only the owner clicking Add on the displayed snapshot authorizes validating that checkout and appending it to `repos` via an atomic TOML edit. No CLI, UI send or startup replay of Add. Config alone determines membership; manual config always wins. Recheck the snapshot under lock before deciding.

|State|Request|Withdraw|Owner Add|Owner Decline|
|---|---|---|---|---|
|Withdrawn (also absent)|Requested|–|–|–|
|Requested|–|Withdrawn|Added (write config first)|Declined|
|Declined|–|–|–|–|
|Added|–|–|–|–|

Decline suppresses repeats. A manually added repo can be used regardless of request state. An interrupted Add cannot grant access based on the request record alone.

## Result and placement

Built on `feat/docket-ir2-onboard-repo`; clean working tree. No publication or owner action in a real repo.

At 658 and 1198 I compared [two placements](/tmp/ir2-comparison.png). Putting Review before the current title moved the title and made the request look like the active context. Chose the beginning of the scrollable repo switcher instead. Entry point, eye flow, weight and emphasis pass at both widths: the filled button stays selected, the outline groups the request with repos without claiming selection, and the panel puts the path and effect above the single filled Add action. Not now dismisses without deciding. The initial empty state now points to `docket repo request` too.

| Width | Pending | Detail | Added |
|---|---|---|---|
|658|[pending](captures/watch-request-658-pending.png)|[detail](captures/watch-request-658-detail.png)|[added](captures/watch-request-658-added.png)|
|1198|[pending](captures/watch-request-1198-pending.png)|[detail](captures/watch-request-1198-detail.png)|[added](captures/watch-request-1198-added.png)|

## Review against 5aa1ac3c8ddcdd617575dfb928bc3506a788f770

- **Standards:** state-machine-skeleton put the sole AppendRepo effect on Requested + Add. TABLE tests cover 16 pairs. Shared the existing build-limit config lock, symlink refusal, TOML editor, source recheck and synced tempfile replacement. No protected or lint changes. No changes to check's document rules.
- **Spec:** `init --adopt` reads a locked local snapshot and publishes only a new docket.toml. CLI tests cover no IDs, mixed prefixes, byte preservation, setup guidance, request/withdraw, and warnings on hold, step create, question new and notices. Existing legacy commands still work; unrelated ticket parse errors retain their diagnostics. README, spec and `--skill` updated.
- **Risk:** CLI dispatch reaches only `submit`, whose only events are Request and Withdraw. `repo add` fails. The only production caller of `onboarding::decide` is the GPUI click listener in `view/requests.rs`; no wire or `ui send` action routes there. This is an application boundary, not protection against arbitrary programs running as the same Unix user. Records are not credentials. Invalid JSON, nonregular files, oversized data, duplicate paths, control characters, traversal and bad prefixes fail closed. A syntactically valid invented path may be displayed but is never passed to checkout loading by discovery. Forged Added is ignored. Tests cover hostile records and replacing a real pending request between review and click. Add validates main checkout, prefix and count; changes require withdraw/request. Decline suppresses repeats; manual config still works. Limitations: path validation currently requires printable ASCII; a malformed shared file blocks the request list, not configured repos. Config and request publication are separate; if the latter fails after Add, the config wins.

## Verification

Rendered GPUI scratch windows used actual mouse down/up through the repo's headless Session harness, with separate temporary XDG config/data/runtime/state and a recording hc stub. No desktop pointer or native Hyprland window was needed. Only the unrelated normal-runtime docket client remained. Tests assert watcher readiness then run the existing read/install path on the same shell, not a restart. The existing config parent watch already handles atomic replacements; added the independent request directory watch. Verified initial config creation, Decline, preserving a comment and notifications, and selecting the newly added repo. No general reload redesign. Three onboarding window tests passed; six final captures above.

`scripts/gate.sh` exited 0. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
test tests::platform_names_stay_in_platform ... ok
text guard ok (388 tests, 0 expectations)
Ran 10 tests in 0.275s
OK
```

`docket check`: valid, no errors, existing stale Go warning on closed docket-b1n untouched. `git diff --check` clean. Commit hooks passed.

- f035709583732c676bf701b2fdc2d27066d7ea7e ticket
- 07beefbb27b338a8a8252649fecb02dadf996672 adoption, request store and warnings
- 6fdf227b2ce1efbc7606a9edcf955216c4e21e65 window review and rendered tests
- b59f1cd363c1f8da3309fb6f8a98ab1d002b78e help, spec, first-run and substitution test

## Try it

From the branch checkout, `cargo test -p docket-window onboarding --locked` runs the three isolated scenarios. To inspect fresh shots, set `DOCKET_WATCH_SHOTS` to a new empty absolute output directory for that command. Expect Review beta beside selected alpha, the path and decision panel, then a normal beta button. For an owner-approved checkout use this branch's binary for both `docket ui` and CLI. From the main checkout with existing tickets but no config: `docket init --adopt`, `docket check`, then `docket repo request`. Click Review and check the path before Add; the new button should appear without restarting.

**Suggested tickets skill wording:** With owner permission, use `docket init --adopt` for existing tickets without docket.toml, or `docket init --prefix app` for a new repo. Run `docket check`, then `docket repo request`. The owner reviews the path and clicks Add or Decline. Never edit owner config or file a question to request access. `docket repo withdraw` retracts a pending request.
