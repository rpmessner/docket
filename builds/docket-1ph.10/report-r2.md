# docket-1ph.10: Failed delivery on the Review desk

The Review desk pins failed deliveries above ordinary decisions and includes them in **All decisions**. A saved answer, a capped pull approval notice, and a confirmed Go notice failure each offer **Resend** without recording the decision again. A successful answer retry removes its row and clears the project tab’s `!` if no other warning remains. The hover keeps the coordinator line and points to the Review desk.

The coordinator extended the picked design for **uncertain Go delivery**. The desk counts that row, but offers **Open decision**, not Resend. It opens the exact item under **History → Other decisions**. Slot refresh no longer discards a still-current uncertain receipt. An uncertain send remains ineligible for retry.

## Evidence

- [Manifest](evidence/manifest.json): six native before/after pairs from private headless Sway, at 1198 px dark and 658 px light. The Atlas stub refused the answer notice with “terminal status changed.” Single changed from `0` and “Nothing is waiting on you” to `1` and Resend. Mixed changed from `1` to `2`, with the ordinary question still below the priority row. Both tooltip crops retain the coordinator and add the Review desk path. No live Herdr transport, owner window, or browser was used. The recaptures at the final head are pixel-identical to the inspected after crops.
- The extra uncertain pair starts with the same saved Go receipt. The baseline dropped it when the slot read ran. The new build kept `Uncertain` and displayed **Open decision**. The native capture is in the manifest alongside `single-1198-dark`.
- Red evidence: `cargo test -p docket-window --locked failed_answer_is_a_priority_decision -- --nocapture` found one failed notice but failed on `missing Answer not delivered`; the capped approval test found `missing Approval notice not confirmed` on the desk; the `ambiguous_until_claimed` regression failed on `missing Go mark delivery not confirmed` after a slot refresh. The baseline native tooltips also failed a text check for both the coordinator line and the Resend direction; both final tooltips passed it.
- The workspace gate passed with the window tests in place. They check single/mixed counts, answer row and `!` clearing, the real hover, approval resend without a second approval, confirmed Go resend rechecking live readiness, and uncertain Go opening the saved decision without sending. `docket check` in the ticket checkout returned `valid: true`, zero errors, and 46 tracker warnings.

## Review notes

**Standards.** The answer and Ready resend lifecycles use exhaustive `docket_fsm` tables. Pull approval Resend shares the existing card executor. I split the desk renderer and Ready offer guard after Clippy flagged their length. No protected files, lint exceptions, or new dependencies. No open Critical or Important findings.

**Spec.** The picked tint, label, high-priority placement, single action, and tooltip match the six comparisons. The uncertain row is the coordinator-approved extension. History cards remain in place. Actionable warnings name **Resend**, **Open decision**, **Other decisions**, or **Choose a coordinator** only where those routes exist. Pending and storage warnings stay diagnostic; the control-client `WindowState.coordinator_warnings` wording is unchanged. The native check did not separately exercise a screen reader or a keyboard-only retry.

**Risk.** A retry is a notice, not another owner write. Answer retry checks the saved revision; approval retry rechecks the live head and approval provenance; Ready retry rechecks the current mark and live readiness. In the Ready regression, a build starting after render prevents a send, then a retry after it ends succeeds. In the uncertain regression, slot refresh and opening History send nothing. The receipt file format and wire format are unchanged. Answer failures and confirmed legacy Go failures use existing window-local state. A persisted Ready `Waiting` record does not prove a failure after restart, and there is no separate undelivered record to show for a ranked slot grant.

## Try it

With the build installed, open a project with a failed answer notice. Hover the project tab’s `!`, then open **Review desk → All decisions** and select **Resend**. Expect the saved answer to remain in History and the priority row to disappear on successful delivery. An uncertain Go row instead opens its saved item without sending anything.

For a safe replay before installation, run from the build worktree:

```sh
python3 .pi/delivery-capture.py target/debug/docket .pi/delivery-pointer .pi/try-mixed-1198-dark 1198 dark mixed
```

Open `.pi/try-mixed-1198-dark/desk.png` and `tooltip.png`. The script seeds its own Atlas Git checkout and transport stub; expect **All decisions · 2**, the priority row with **Resend**, and the ordinary question underneath. This is a native window check, so there is no preview unit, URL, database, browser recording, or walkthrough JSON. No scratch window or capture process remains.

## Final gate

Feature commit `9265d47efe0251617059bbb3447966a73809f5c2`. Merged the cached `origin/main` at `f8e364126ac4675e58befc9342632ba623d49a88`. Passing clean head: `be587859f71a2d6f5632c62029f464948ccb17ae`.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

```text
check_gate docket-1ph.10: ok
gates feat/docket-1ph.10-failed-delivery: ok
```

`gates.json` records exit 0 for that command at the passing head. The final gate terminal was `t6nh`; capture and focused test terminals have exited. No child agent sessions were started. No remaining build work; publication belongs to the coordinator.
