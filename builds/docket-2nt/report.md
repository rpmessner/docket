# docket-2nt — Work approvals design round

I recommend **Approved tab**. The Approved count stays visible even with a long queue, and you can reach yesterday’s approvals without scrolling past today’s decisions. **Below the queue** keeps both groups in one list but puts the disclosure after the last pending decision.

Static, offscreen mockups, not product captures. Source folder: `/home/rpmessner/dev/utils/docket-unapprove-round/.pi/design/docket-2nt/`. Coordinator pin on `pr-assets`: `d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260`. No prototype commit, product edits, windows or scratch terminals.

## UI and evidence

Each change has both options, in this order: **Below the queue** → `below.png` (expand Approved, actions under the title); **Approved tab** → `tabs.png` (switch from Awaiting approval, actions beside the title at 1198 and below at 658). Widths refer to the pictured pane. Each project has its own Work approvals view, as in `view/panes.rs`.

### queue658 — Transit, first visit
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/queue658/below.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/queue658/tabs.png?raw=true

### queue1198 — Transit, first visit
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/queue1198/below.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/queue1198/tabs.png?raw=true

### approved658 — Ready, building, held, design choice and owner step
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/approved658/below.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/approved658/tabs.png?raw=true

### approved1198 — Same actions at full width
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/approved1198/below.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/approved1198/tabs.png?raw=true

### undo658 — After moving transit-2rk to Backlog, seven approvals become six
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/undo658/below.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/undo658/tabs.png?raw=true

### undo1198 — Receipt and Undo at full width
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/undo1198/below.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/undo1198/tabs.png?raw=true

### studio658 — Second project, four pending and seven approved
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/studio658/below.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/studio658/tabs.png?raw=true

### studio1198 — Second project at full width
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/studio1198/below.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d2e0e1a94d4c8560a05f8fb148bed5d7a13dc260/docket-2nt/studio1198/tabs.png?raw=true

## Standards

No tracked diff against ac369711bf5d6f4cc193fd97e8a1815656ed47bd, so reviewed the rendered artifacts instead. Used the default theme, bundled Geist and SVGs, 32 px actions, 18 px pills and the pending design callout from 21daccf. Fixed a held reason running into its title by giving it a separate line. Corrected tint values to match integer theme blends. No open critical or important visual findings.

## Spec

Both options keep decisions first. Approved work has persistent Remove Go and Move to Backlog buttons. Building rows keep them disabled with a visible reason. The receipt names the ticket and both effects, with Undo. No hover required. Existing Backlog confirmation, loading, error and empty handling are outside these pictured changes. No new data schema or domain transitions proposed. Static pictures do not verify owner authorization, persistence or Undo behavior.

## Risk

No persistence, wire, API, shared configuration or concurrency changes. The disclosure can be missed below a long list; the tab costs one switch and hides pending details while browsing approved work. No change to Timeline or agent commands.

## Gate and remaining work

16 distinct PNGs decoded, eight per option, all widths match their folders. Reviewed the rendered set; coordinator accepted the images. `docket check`: valid, 0 errors, 9 warnings on final check. All 16 report links match the pinned Git blobs byte for byte. No Rust gate or product tests per the mockup-only brief. Owner pick and real build remain; leave the ticket open.
