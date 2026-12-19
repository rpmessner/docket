# docket-3v5: List approval placement

I recommend **A, Approval after the epic**. At 658 px it keeps the title width and shortens the epic first. B makes approvals easier to scan vertically but takes 198 px plus a 12 px gap from every title, even without approval.

## Cause

At b6527d180fd1ad76ffb6688e7f2aba1f57caf905 under `crates/docket-window/src/`, `list/view.rs:292,363–396` centers a text stack in each 44 px `uniform_list` row. After the title and ID/epic, it adds `go_marker` unless waiting. `drawer.rs:150–161` makes a separate bold line from `go.rs:56–71`. Truncation limits width, not the stack height. The third line spills onto the next title.

The other machine's Work approvals list does not have this fault. `machines/view.rs:926–934,958,1027–1038` adds “Approved via” to a content-sized, non-shrinking card in a stack, not a fixed-height row. Source inspection only.

## UI evidence

Offscreen Chromium captures of a throwaway HTML layout prototype, not native GPUI screenshots. Each picture shows the current layout first, then the proposal. Both use bundled Geist, the default theme, 12 fictional tickets, one selection and all four states. Approval uses semibold foreground rather than muted metadata or state colours. Direct approval says “Approved”; inherited approval includes its source. No note otherwise. Empty, loading and error views are outside the populated row change.

Folder: `~/dev/utils/docket-listrows-round/.pi/design/docket-3v5/`

### A: Approval after the epic

Change: narrow (658 px)
Image: https://github.com/rpmessner/docket/blob/9ab9f2b491de0bd7edfff056f62d1f6bbf66a3ae/docket-3v5/narrow/inline-658.png?raw=true

Change: wide (1198 px)
Image: https://github.com/rpmessner/docket/blob/9ab9f2b491de0bd7edfff056f62d1f6bbf66a3ae/docket-3v5/wide/inline-1198.png?raw=true

### B: Approval beside the state

Change: narrow (658 px)
Image: https://github.com/rpmessner/docket/blob/9ab9f2b491de0bd7edfff056f62d1f6bbf66a3ae/docket-3v5/narrow/chip-658.png?raw=true

Change: wide (1198 px)
Image: https://github.com/rpmessner/docket/blob/9ab9f2b491de0bd7edfff056f62d1f6bbf66a3ae/docket-3v5/wide/chip-1198.png?raw=true

## Standards

No tracked diff or commits against the base, so no product code to review. Reviewed the ignored prototype and PNGs directly. Fixed a missing Building mark and inconsistent priority alignment before capture. No open standards findings.

## Spec

The prototype reproduced a 55 px stack in a 44 px row. All four DOM checks passed after excluding the headless scrollbar: 44 px rows, 37 px proposed text stacks, approval clear of state. Visual review confirmed title ellipses and readable notes. Minor density tradeoff in B as noted above. No critical or important findings.

## Risk

No persistence, wire, API, shared configuration or concurrency changes. Data and state diagrams skipped: no table, column, state or event changes. Flows skipped because both are unchanged.

## Final checks and remaining work

`magick identify`: two 658×1136 and two 1198×1136 PNGs. Current panels matched pixel hashes within each width. `git show` and `cmp` matched all four files byte for byte to the coordinator's pinned commit. `docket check`: valid, no errors; unrelated claimed but idle warnings for docket-4bo.13, docket-lqi.9 and docket-lqi.16. No product build, Rust gate or product tests by design. No scratch terminals. Owner choice, native implementation and GPUI verification remain for the real build.
