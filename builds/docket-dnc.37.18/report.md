# docket-dnc.37.18 — Step links and results

Branch `feat/docket-dnc.37.18-step-links`, clean, not pushed. `scripts/gate.sh` exited 0. `docket check` valid with the existing stale Go warning on closed docket-b1n.

## What changed

`step create` accepts repeatable `--evidence PATH_OR_ID`. The shared question evidence link and page renderer open the ticket (including owner holds) and documents. `prose::plain` already recognizes paths, so existing instruction files also appear under the instruction, deduplicated. No external launch. At 1198 the document appears beside the row; at 658 it replaces the list until **Back to steps**. Long instructions wrap independently of the top-right ID.

**Done** is still one click. **Add result → Done & send** saves a short paste. Show done, `step show --json` and the guarded coordinator message include it. Existing safety rule: when hc cannot guard the receiving agent (done/error), only a pointer goes out; `step show` has the result. Cannot-do reasons stay out of notices. README and spec updated.

## Rendered comparison and captures

Affordance critique at 658 and 1198: the requested-only prototype (first row designated as requesting a result) hid the field behind a Done button identical to immediate completion on all other rows. Major discoverability problem: the owner couldn't tell if clicking would close the request. Chose always-available **Add result**. One extra secondary action fits both widths; Done stays the only filled action. Minor clarity issues fixed: underlines distinguish links from the focused instruction; **Done & send** says sending also completes the step. The field border and typed lines were visible at both sizes.

Files beside this report, each with `-658.png` and `-1198.png`:
- `requested-only`: alternate prototype before clicking Done.
- `native-links`, `native-ticket`: two explicit files and ticket, then ticket open in the scratch window.
- `steps-final-links`, `steps-final-document`, `steps-final-result`, `steps-final-history`: final rendered test, including a third inferred file, the open guide, two-line field and saved result.

## Verification and review against 16f5d3d

- Standards: existing core transition and delivery machines, shared evidence component, existing editor and document renderer. No lint/config changes or changes to wake implementation or hold retention. The first gate caught the ticket entering dragged instruction text. Kept links outside step selection; the original selection test now passes unchanged.
- Spec: CLI test first failed on unknown `--evidence`; the new rendered test failed before links existed. `cargo test -p docket-window --lib --locked wake::steps::` passed all 6, including explicit and inferred paths, linked ticket, owner hold, result and plain completion. Reproduce captures with `DOCKET_STEP_SHOTS` set to an empty absolute directory and filter `links_and_results`.
- Risk: `cargo test -p docket-cli --no-default-features --locked --test steps evidence_and_result_round_trip` passed. It rejects nonlocal entries, verifies stored evidence and a two-line notice, reads a legacy JSON file with neither field, then completes it. No migration. No real coordinator delivery tested or intended.
- Native GPUI: isolated Git fixture, XDG config/runtime/state/data and recording hc plus gh stub, workspace 15 silent. Temporary fixture driver dispatched pointer move/down/up to that window and used its input handler, without moving the desktop pointer. Opened ticket and document, canceled, sent two lines and completed another row without a result. Read back `done` with `Backup complete\n42 files copied` and `done` with null, plus guarded hc recording. Closed PID 3425534; no docket client with the scratch runtime remained. Driver removed before gate. Final captures also correct a snapshot-only editor height mismatch found during native clicks.

Gate tail (221 window tests passed):
```
test tests::platform_names_stay_in_platform ... ok
text guard ok (367 tests, 0 expectations)
..........
Ran 10 tests in 0.310s
OK
```

## Try it

Two fresh open steps and two completed examples remain in the temporary fixture. The binary there is rebuilt from HEAD without the driver. For the owner to launch manually:

```sh
cd /tmp/docket-steplinks-18/repo
env PATH=/tmp/docket-steplinks-18/bin:/usr/bin XDG_CONFIG_HOME=/tmp/docket-steplinks-18/config XDG_RUNTIME_DIR=/tmp/docket-steplinks-18/run XDG_STATE_HOME=/tmp/docket-steplinks-18/state XDG_DATA_HOME=/tmp/docket-steplinks-18/data WAYLAND_DISPLAY=/run/user/1000/wayland-1 /tmp/docket-steplinks-18/bin/docket ui
```

Your steps → `backup.md` or `app-yhl`. Try **Add result**, paste two lines, **Done & send**, then **Done** on the display request. **Show done** should show the summary only on the first of those two. This uses a recording stand-in, not the real coordinator.

## Tickets skill wording for its coordinator

“Attach each local document or ticket with `docket step create INSTRUCTION --then TEXT [--ticket ID] [--evidence PATH_OR_ID]...`. Ask for the desired summary in the instruction. The owner can choose Add result → Done & send or `docket step done ID --owner --result TEXT`. Read `evidence` and `result` from `docket step show ID --json`; a missing result is null. Results are recorded in Git and shared with the coordinator. Never request secrets.” No skills edited.

## Commits

- `5fd860283ef839677b225e1f81fc2c3e02c48da3` ticket first
- `89d2d1e97888a7eb7d2a0eb47c7adc6afed647eb` record, CLI, delivery and tests
- `3c2b183522decabb4be608d231edc84ec56f97f1` step links, result editor and rendered tests
- `45791bb69eb6826e6ae429240e0a3fb31df668ed` README and spec
