# docket-khr — Add a machine from the strip

**Herdr owns the machine list and the add operation.** Docket should collect a name and SSH address, ask Herdr to add the machine, then refresh the directory. It should not keep a second list or collect passwords or keys.

## What exists today

- `crates/docket-window/src/machines/transport.rs:17–47`: `directory()` reads `hc machine ls --json` with a two-second deadline and validates the returned routes. Each has a name, identity (id and optional session) and state.
- `crates/docket-window/src/machines.rs:355–370,496–510`: `discover` reads in the background. `observe` updates routes or marks them unavailable. Local still works without Herdr. `machines/view.rs:137–222` draws Local separately and puts remote buttons in a 240 px horizontal scroller, selected first.
- `hc --skill` (Other machines and files) and `hc machine add --help`: today the owner adds an SSH target through `hc machine add --name NAME TARGET`. Herdr can report `needs_login`; that's not connected. Don't install anything or launch a login prompt. `README.md:23–38,463–477` separates checkout setup and remote coordinator prerequisites from connecting a machine. A connection alone doesn't prove Docket can load projects.

## Options and evidence

Static offscreen mockups, not running GPUI. Header crops use the default theme, Geist and bundled Lucide assets (`theme.rs:51–109,179–188`, `view.rs:59–88,398–402`). Numbered captions are outside the proposed UI. Fitts's law: a 30 × 28 px button surrounds the 12 px plus and sits just after the scroller, not inside it.

Folder: `/home/rpmessner/dev/utils/docket-addmachine-round/.pi/design/docket-khr/`. Both options cover the same four changes. `open-658` and `open-1198` show Local only, three machines, then the empty form. `result-658` and `result-1198` show checking, no reply with both entries preserved, then success after retry. The new machine appears without changing the current selection.

### Popover → open-658, result-658, open-1198, result-1198

A 332 px panel anchored to the plus. Recommended: it keeps the desk in place and the two fields close to the button. It covers part of the desk while open.

Image: https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-khr/open-658/popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-khr/result-658/popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-khr/open-1198/popover.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-khr/result-1198/popover.png?raw=true

### Inline → open-658, result-658, open-1198, result-1198

A 100 px row opens under the strip. Both fields and actions stay on one line at either width. It moves the desk down rather than covering it.

Image: https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-khr/open-658/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-khr/result-658/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-khr/open-1198/inline.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ee49b98d92e77b684a9b8aaeef78c91e2f7b484e/docket-khr/result-1198/inline.png?raw=true

## Review and final gate

- **Standards:** No tracked diff or prototype commits against `86b7fa1461e1aaced386c443807f9809827cf7df`; reviewed the ignored renders directly. Fixed low outline contrast (1.61:1 against surface → 3.51:1 with a 48% foreground blend). No open findings.
- **Spec:** Fixed ambiguous empty fields with explicit example prefixes. No remaining hierarchy, composition, typography, density, affordance or recovery issues in the pictured states. Status uses words and icons as well as theme colours. No brand guide present. Add stays disabled for partial input and during checking. No open mockup findings.
- **Risk:** No persistence, protocol, API, shared config or concurrency changes. For the real build, verify Herdr's failure and cancellation semantics in isolation before relying on `add`: help doesn't guarantee a failed check leaves no entry. Require a bounded noninteractive check, no registration on failure, and a matching `connected` route before confirming success. No actual connection attempted.
- **Evidence:** Inspected both options at both widths. `magick identify`: 8 PNGs at requested widths; 8 distinct SHA-256 hashes. Byte comparison against coordinator's `pr-assets` commit `ee49b98d92e77b684a9b8aaeef78c91e2f7b484e`: 8/8 match. `docket check`: valid, 0 errors, 9 unrelated warnings. Clean worktree. No product tests or Rust gate per design-only brief. No terminals, windows or previews started.

Remaining: owner picks a placement before implementation. Ticket left open.
