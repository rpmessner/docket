# Work approvals: Origin mockups

**Recommendation: Compact.** It answers who raised the work, where it came from, and when without adding height to the four sample rows. Pick **Labelled** if scanning a list by source matters more than keeping more tickets on screen.

- **Compact** keeps the Origin label and uses one sentence: `Raised by Sam in owner chat · Dec 18`.
- **Labelled** puts the name and date on a `Raised by` line and gives `Source` its own aligned line.

Both options show the same four rows: owner chat, Inbox message, build report from `relay-1.2`, and an older ticket. The older row is unchanged: `Filed Dec 18`. The baseline is the Compact lines work from `docket-c9s.3`, not the version on `main`.

## Proposed ticket record

Add one optional front-matter map, written at creation:

```yaml
provenance:
  raised_by: Nora
  source_kind: build_report
  source_ref: builds/relay-1.2/report.md
  raised_at: '2026-12-16T15:20:00Z'
```

Propose `docket new … --provenance '{"raised_by":"Nora","source_kind":"build_report","source_ref":"builds/relay-1.2/report.md","raised_at":"2026-12-16T15:20:00Z"}'`. The caller supplies the actual raiser and UTC source time, not the filing agent and time. The source reference is an opaque turn ID for `owner_chat`, a message ID for `inbox_message`, a repo-relative path for `build_report`, or a ticket ID for `ticket`. When the caller does not know these facts, omit the map. If supplied but malformed, refuse creation and name the invalid field. Do not store private chat text, message bodies, or machine-local paths. Attribution does not grant Go or permission.

Keep `discovered_from` separate. It still links the ticket that work was discovered from, even if a report from that ticket was the immediate source. An Inbox message’s link to a ticket is not proof the message raised that ticket. If the original source is no longer available, the stored attribution still renders; only optional context like an Inbox subject goes away. Without provenance, keep the existing `Filed` date and any already-recorded context, without guessing who raised it. No backfill.

**Rollout constraint:** The current front-matter codec rejects unknown top-level keys. Update and verify readers (including paired readers and any older writers that round-trip tickets) before enabling the new writer. This was reviewed from source; no record or CLI change was made in this round.

## UX critique

| Lens | Compact | Labelled |
|---|---|---|
| Hierarchy and composition | The title and Approve stay primary; Origin follows Queue on the same grid. No issue at either pictured width. | Source is easier to find. The tighter 17px gap groups the two lines without a new box (law of proximity). Repeated labels still slow the row rhythm. |
| Typography and density | Existing 12px/17px fact sizing. The Inbox prose is the longest line; in implementation, let it wrap under the value without shrinking text or dropping the date. | Easier to scan name and source separately, at the cost of 17px per attributed row. No clipping in the fixtures. |
| Colour and affordance | Static text with no link styling or reliance on colour. Sample foreground and muted contrast are 11.34:1 and 7.37:1 on dark, and 10.89:1 and 6.13:1 on light. | Same colours and affordances. No new action, focus state, or click target. |

Fixed before publication: replaced the real owner name with fictional Sam and made the month/day gap clear in both options. Follow-up for the coordinator, not filed from the build: a prepublication fixture check should flag the configured owner's name in public mockup text (`Raised by the owner` fails, `Raised by Sam` passes). The owner-chat label described a role but the fixture mistakenly used the real owner’s name. No brand token document or multi-step flow applies.

## Evidence

Design pack: `builds/docket-c9s.7/evidence/design-pack.md`. Local images: `.pi/design/docket-c9s.7/` on the throwaway branch.

| Option | Changes |
|---|---|
| Compact | `origin-1198-dark/compact.png`, `origin-658-light/compact.png` |
| Labelled | `origin-1198-dark/labelled.png`, `origin-658-light/labelled.png` |

Image: https://github.com/rpmessner/docket/blob/eacd3284bd216d48474b364b697e2276576c53a3/docket-c9s.7/origin-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/eacd3284bd216d48474b364b697e2276576c53a3/docket-c9s.7/origin-1198-dark/compact.png?raw=true
Image: https://github.com/rpmessner/docket/blob/eacd3284bd216d48474b364b697e2276576c53a3/docket-c9s.7/origin-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/eacd3284bd216d48474b364b697e2276576c53a3/docket-c9s.7/origin-658-light/compact.png?raw=true
Image: https://github.com/rpmessner/docket/blob/eacd3284bd216d48474b364b697e2276576c53a3/docket-c9s.7/origin-1198-dark/labelled.png?raw=true
Image: https://github.com/rpmessner/docket/blob/eacd3284bd216d48474b364b697e2276576c53a3/docket-c9s.7/origin-658-light/labelled.png?raw=true

## Review and verification

- **Standards: ready.** The diff from `f8e36412` adds only `.pi/prototype-origin.py`, a screenshot compositor. No production files, lint exceptions, state transitions, persistence, or concurrency changes.
- **Spec: ready for a pick.** Six PNGs cover all four states for both widths, with matched baselines. Inspected the renders. Pillow pixel comparison confirmed that the old row and row context above Origin are identical across the options. Compact has the baseline height; Labelled adds exactly 17px per attributed row. No product behavior, long-text reflow, or other themes were exercised.
- **Risk:** no code risk axis for the throwaway diff. The proposed reader compatibility and source-retention risks belong in implementation; neither is verified by these images.
- **Checks at `1cb183283941a934bba1363816472b6427d7b5b8`:** `git diff --check f8e364126ac4675e58befc9342632ba623d49a88...HEAD` passed; main-checkout `docket check` returned valid, no errors, 51 advisory warnings. No `closeout.py` gate was listed for this mockups-only round. No product build, preview, scratch window, or test sessions were started.

Remaining: owner selects Compact or Labelled before the record and UI are implemented. Only the PNGs were published, by the coordinator.
