# docket-1ph.10: Failed delivery mockups

**Recommendation: Inline priority row.** It names the failure beside the saved answer and puts Resend higher than the dedicated section does. Both options count the failure, put Resend on the item, and keep ordinary waiting items visible.

- **Inline priority row** (`inline.png`) puts a tinted, explicitly labelled failure row above ordinary items.
- **Not delivered section** (`section.png`) groups failures above Questions under a heading and subtotal, with Resend on each item.
- **Shared tooltip** (`shared.png`) keeps the coordinator line and adds “1 answer was not delivered. Choose Resend on the Review desk.”

## Evidence

[Design pack](evidence/design-pack.md) includes the picture index, all `warning_text` branches, and the visual review. Local picture folder: `~/dev/utils/docket-1ph.10-delivery/.pi/design/docket-1ph.10/`.

The capture script saved an answer in a fresh Atlas fixture. The local transport stub refused the coordinator notice with “terminal status changed.” `docket ui state` reported one undelivered answer in every capture. No live Herdr session or owner window was driven. Native captures used private headless Sway and were cropped with ImageMagick. I inspected all crops at both widths. With only the failed answer, before shows 0 and “Nothing is waiting on you”; each mockup shows 1 and Resend. With an ordinary question as well, before shows 1 and each mockup shows 2 without losing the question. Both tooltip comparisons show the `!` and the change in text. No capture process remains.

Evidence order follows the design pack: before, Inline priority row, Not delivered section for each desk change; before and the shared after for each tooltip change. Verified all 16 local PNGs match their blobs at the published `pr-assets` pin.

Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/single-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/single-1198-dark/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/single-1198-dark/section.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/mixed-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/mixed-1198-dark/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/mixed-1198-dark/section.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/single-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/single-658-light/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/single-658-light/section.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/mixed-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/mixed-658-light/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/mixed-658-light/section.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/tooltip-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/tooltip-1198-dark/shared.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/tooltip-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/7a7a8b208ac17692d3ea168b9f22ef0eac143ed5/docket-1ph.10/tooltip-658-light/shared.png?raw=true

## Warning audit

| Current sentence | Replacement or decision |
| --- | --- |
| “Choose Resend in Questions.” | “Choose Resend on the Review desk.” The current route is History → Answered questions → answer → Resend. The Questions queue does not contain saved answers. |
| “Approved work in {name} is unclaimed. Check Go.” or “Check Work approvals.” | “Approved work in {name} is unclaimed. Open Other decisions in Review desk History.” The Go approvals queue is for work still awaiting approval. |
| “An agent session is running … Choose it in Go/Work approvals,” or its plural | When a route exists, name Review desk → History → Other decisions → approved item → Choose a coordinator. Without a reachable approved item, say a coordinator has not been chosen. Do not direct the owner to either former screen. `connection_text` has the stale Work approvals label independently of `warning_text`. |
| “Could not save notices …” | Keep the diagnostic. A storage error is not a saved, retryable delivery item. |
| “Coordinator notices waiting …” | Describe notices as waiting to be sent. Do not describe an in-flight notice as a failure. |
| “Approvals/Go marks … may not have reached the coordinator … Check for an unsent draft, then run docket capacity.” | Preserve “may not have reached.” Name Resend on the Review desk only once the product has a safe Go notice retry. Replace operator instructions in the owner-facing text, not in diagnostic clients. |
| “Could not send approvals/Go marks … Run docket capacity in the coordinator terminal.” | State that the Go notice was not delivered and point to the future Resend action. Today this branch has no direct owner retry button. |
| `{route} for {name}. {waiting}.` | Retain the route status. Speak separately about any failed answer and its Resend action. A waiting Go mark alone is not a failure. No sentence is emitted when no route, model, or waiting work yields a warning. |

`warning_text` can hide a failed answer behind another condition. The desk should read the failed notice state instead of parsing this single message. Pull request approvals from docket-krs use a separate “Approval notice not confirmed” status and “Resend notice” control. Reuse that recovery, with no second approval.

## Review findings

**UX.** Inline is faster to scan in both mixed pictures, and colour is redundant to the failure label. The section aligns with the existing Questions heading and is easier to expand to several failures, but the subtotal repeats the header count in the single case. Both use a filled, 32 px native Resend button immediately beside the item. Warning text is at least 4.99:1 against its depicted background. The full hierarchy, composition, typography, colour, density, and affordance review is in the pack. The hover tooltip is secondary to the permanently visible desk item; keyboard focus and post-send feedback are real-build checks.

**Standards.** Ready for a picture round. The mockup module uses native controls and introduces no workflow state, persisted records, or lint exceptions. The fixture-specific title and button are intentional and must not ship. Production retry design was not reviewed.

**Spec.** Ready for a pictured pick. Two structurally distinct layouts plus shared tooltip, three states, two window widths and themes, 16 cropped images including baselines. Neither layout adds a tab bar. The prototype button is inert by design. Real Resend, keyboard operation, and multi-failure behaviour were not tested.

**Risk.** Not triggered by this visual-only diff. No production persistence, wire format, public API, shared configuration, or concurrency changes.

## Final checks

Throwaway commit `ff3f303536676fd6d9c11a7c3fd2248b09d20446`; do not publish the branch. Native `cargo build -p docket-cli --locked` exited 0 before captures. `docket check` in the ticket checkout reported `valid: true` with existing tracker warnings. No product test gate was run. Closeout recorded these two path checks at that exact HEAD, both exit 0:

```sh
(cd ~/dev/utils/docket && python3 ~/dev/utils/skills/skills/dispatch/scripts/closeout.py gate docket-1ph.10 --gate '/usr/sbin/mise exec -- cargo fmt --all --check' --gate 'git diff --check 29730edbf4c0191cd17c404208c147a63857b16d HEAD')
```

```text
check_gate docket-1ph.10: ok
gates proto/docket-1ph.10-delivery: ok
```

Remaining work: owner picks a pictured option, then build the chosen layout with actual answer, pull approval, and Go notice recovery. No product change was published or merged.
