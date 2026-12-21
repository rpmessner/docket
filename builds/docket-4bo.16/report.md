# docket-4bo.16 — far Work approvals design round

I recommend **same-marked**. It keeps the local controls where you know them and says “Actions apply to studio_mac only.” You can check the destination before changing a global limit, and the receipt still names it after approval. The extra line costs 37 px including spacing. **same** saves that space and relies on the existing machine switch and strip. No compact option: the real controls fit at 658 and 1198. Jakob’s law guided the choice to keep the local rows, footer and Timeline actions instead of introducing another layout.

Mockups only. Throwaway commit `f5de85da57a9f51a31535b609ae348890d8dbf46` against `75fe1c4d00e4e142cb0870549e49fe04338ab02a`. Do not merge. No ticket, protocol, approval rule, store or desktop changes. No child terminals, native windows, remote connection or owner trial.

## UI and evidence order

Folder: `~/dev/utils/docket-fargoround/.pi/design/docket-4bo.16/`. For all six changes, `same.png` = local controls, `same-marked.png` = same controls plus persistent destination and machine-named receipts. `today.png` only in the two Go folders, reference only, not an option. The coordinator approved this 14-file set. The wider far-tab redesign belongs to docket-21m.

### far-go-658 — today, same, same-marked

Today shows read-only cards. The proposals show five New rows with Expand, 20 approved, one approved row open for removal, and Undo after approving four. The fixture uses five open ready tickets for today and the limits view, five new deferred proposals for the proposed Go view: today’s work projection does not include the new deferred rows.

Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-go-658/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-go-658/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-go-658/same-marked.png?raw=true

### far-go-1198 — today, same, same-marked

Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-go-1198/today.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-go-1198/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-go-1198/same-marked.png?raw=true

### far-limits-658 — same, same-marked

Today the far tab has no build-limit footer or menu. Both proposals show 3 running, global 10, repo 3/6 and the open limit control. Approve all ready is visible above the first proposal.

Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-limits-658/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-limits-658/same-marked.png?raw=true

### far-limits-1198 — same, same-marked

Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-limits-1198/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-limits-1198/same-marked.png?raw=true

### far-triage-658 — same, same-marked

Today the far Timeline shows read-only ticket cards and short tracks, without triage. The proposals show the local Timeline rows with the 41-day idle claim first, its controls exposed and a stale-claim count in place of Read only.

Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-triage-658/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-triage-658/same-marked.png?raw=true

### far-triage-1198 — same, same-marked

Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-triage-1198/same.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d94e10ab703c399dabc618ebf2abd11cf00b27f5/docket-4bo.16/far-triage-1198/same-marked.png?raw=true

## Controls

“Yes” means feasible in the proposed slice under `docs/specs/remote.md` R11–13b, not that this prototype implements a remote write. Today `remote::work` is a summary; the real build needs reviewed far proposals, grants, build evidence, capacity, triage state and versions. Never use the local checkout as a fallback.

| Local control | Far? | Basis or reason |
|---|---|---|
| Project picker, Work approvals count, Refresh/Retry | Yes | Use the selected machine and project. Include new proposals in its count. Choose a project before acting. |
| Expand/collapse new proposals, approved rows and waiting groups | Yes | Local disclosure of the far snapshot. |
| Read ticket, copy number, open question, step, options or PR | Yes | Navigate within the same machine; copy here. Viewing a PR is not approving it. |
| Approve, Approve separately, reader approval menu | Yes | `mark_go` checks eligibility, inheritance and any reopen together. |
| Approve epic + count | Yes | `batch_go` with epic scope, excluding kept/ineligible work; refuse changed membership. |
| Keep in Backlog | No | A kept decision on an already deferred ticket is not parking. Disabled with one shared line: “Keep in Backlog is not available from another machine yet.” |
| Approve all ready, preview IDs, Confirm, Cancel | Yes | Preview locally, submit exact reviewed set on Confirm; Cancel sends nothing. All or none. |
| Undo batch or triage | Yes | Only eligible receipts from this window on this machine; compare bytes and mark times before restoring. No generic undo for unrelated writes. |
| Remove Go | Yes | `clear_go` checks direct/inherited grants and descendants. Lock during a build or when build state is unknown. |
| Move to Backlog, optional reason, Bring back | Yes | `park_ticket` / `bring_back` with the same far child, approval and build guards. |
| Running count, stalled indicator, Set build limit | Yes | Far build evidence and limits only. Unknown is not zero. |
| Global − / + / Clear | Yes | `set_limit` on that machine, project null. Zero pauses, Clear unsets. |
| Repo − / + / Clear | Yes | Same check against the selected repo’s prior setting under lock. |
| Timeline hover/focus tools, Still wanted | Yes | Same icon targets and keyboard path; `still_wanted` saves the note there. |
| Close as stale, Confirm close, Cancel, Dismiss | Yes | `close_stale` only after confirmation and recheck. Cancel/Dismiss are local. |
| Coordinator choose, start, focus, resume, fresh | Yes | Existing far coordinator controls stay above the list; Focus opens the far terminal here. |
| Finished-epic close and owner-request Undo | No in this slice | No R11 finished-epic or owner-request reversal operation. Stale close and batch Undo are not substitutes. |
| Pull approval, machine setup, whole-project parking | No | Pull approval stays local to that machine; setup and project parking are outside R11/R14. |

**Adding far Keep:** add a versioned owner `act` for the existing kept decision, recheck deferred status and prior decision there, return a deduplicated receipt and define safe Keep Undo before enabling it.

## Data, state and flows

Data: skipped — this picture round changes no table or column. State: skipped — no new state table or event in the prototype. Flows: no machine changes to diagram. The following is proposed behavior for the real build, not exercised writes.

- Empty: “Nothing is waiting for your approval.” Loading: “Reading studio_mac…” Keep the last complete view with age on partial failure, disable affected writes and offer Retry. Offline: “Not connected to studio_mac. Retry.” Refresh before enabling actions.
- On submit use the existing busy button in place (“Approving…”, “Saving…” or “Undoing…”). Do not change counts before confirmation. Success: “Approved 4” or “Approved 4 on studio_mac”, with Undo. On changed data: “The selection changed. Review it again.” Refusal shows the far reason inline.
- A lost reply is “Sent, not confirmed”, not failure. Match store, request ID and reviewed version on refresh. Reconcile duplicates with the original. Only offer Send again after verified absence and unchanged inputs, never resend automatically. A failed notice does not undo a saved approval: “Approved 4 on studio_mac. Couldn’t notify the coordinator.” If delivery is uncertain, say so and do not repeat it.
- **Desktop alert:** the open docket window on the machine you sit at posts it locally, using studio_mac’s notification settings and the usual seen/visible-screen suppression. Proposed title `docket · studio_mac · docket`, body `5 new tickets need your decision in Work approvals` (one: `docket-dnc.37.17 needs your decision in Work approvals`). This adapts `alerts.rs`, not a desktop popup on the far Mac. The window tracks ready intervals and pull outcomes per machine; after consecutive complete reads, far docket rechecks readiness or merge/closure and route and delivers the coordinator notice there through bounded `remote notify` without owner authority. Baseline once, deduplicate by interval, destination and subject, never retry uncertain delivery.

## Review notes and verification

**Standards — ready for pictures only.** Reviewed the eight-file diff against 75fe1c4. Existing GPUI controls, theme and bundled icons; no new dependency, protected file, approval logic or lint exemption. Mock receipt, counts and fixture mode are test data, not product wiring. No critical or important finding open.

**Spec — ready for the owner’s pick.** Fixed wide split-pane sizing, missing stale row, misleading enabled Keep and bottom-edge glyph clipping. The fixture uses `studio_mac`, two projects, 31 tickets across six epics, `docket-dnc.37.17`, a 160-character title and 90-character epic. No compact option needed. Full product acceptance, live action delivery and owner trial are deliberately deferred.

**Risk — isolated.** Only scratch repos receive generated marks. The ignored fixture runs headless and does not dispatch far actions. Three focused checks passed: `ordinary_window_tests_cannot_contact_herdr`, `far_ticket_views`, `approved_work_uses_one_build_reading`. Do not port local write handlers or the no-op Undo callback. The future integration risk is confusing local and far authority after switching or losing a reply; verify with disposable stores before release.

**UX critique.** Composition/density (major, fixed): the wide window had used a split-pane breakpoint and hidden approved titles; use the actual full pane width. Typography (major, fixed): chose viewport heights at complete row boundaries. Hierarchy/affordance (major, fixed): show the idle claim first with tools exposed, one shared Keep explanation and disabled buttons. The local status uses intentional ellipsis (“claimed…”); the strip gives the full stale count. Colour: no new issue, identity tint paired with machine text and state colours with labels. Brand lens skipped: no mood, voice or tokens document. Heuristic 5, error prevention (2/4): `same` relies on the switch for destination; `same-marked` addresses this before and after the action. No other visual blocker found.

**Measured check.** Inspected all 14 final PNGs at full resolution. Verified 14 distinct hashes and exact widths. GPUI bounds for 64 visible controls across the 12 proposals were inside the window and disjoint: minimum separation 10 px for the sampled Go controls, 6 px for limit controls and 4 px for the 32×32 triage tools. The 324 px menu ends 6 px inside the right edge and 8 px above the 44 px footer. Only the requested menu is open. No mid-glyph cut, overlap or overflow seen, including both reference windows. Heights vary to end at row boundaries.

**Final checks.** Normal `Request::Shot` with `capture_motion` set and restored, scale 1. `cargo test --locked -p docket-window --lib far_go_round -- --ignored --nocapture`: 1 passed, 0 failed. Focused regression checks: 3 passed, 0 failed. `git diff --check` clean. Main-checkout `docket check`: valid, no errors, existing tracker warnings. All 14 files matched the coordinator’s pinned Git blobs byte for byte. No full product gate, native window, remote writes or desktop alerts tested; design round only. Remaining work: owner choice, then a separate implementation from the base.
