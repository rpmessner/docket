# docket-5h3 · Advisory checks on pull requests

Static offscreen mockups with fictional data, drawn with Cairo, bundled Geist and the default Docket theme. No product changes or prototype commits. Source: `9babb24f73a3c7a011eb3f41b845677c18737107`. Folder: `/home/rpmessner/dev/utils/docket-advisory-round/.pi/design/docket-5h3/`.

## Options

- **line — Warning line** (recommended): the list already explains that mac does not block approval and links to the run. Costs one extra line.
- **chip — Second chip**: a compact advisory label beside the status. The open card explains the effect on approval and links to the run.

Each change below shows **line first, chip second**. Each PNG pairs the all-projects list row above the open card. At 658 the Decisions tab fills the desk; at 1198 the default split gives Tickets 779 px, the divider 1 px and Decisions 418 px. All-green cards are unchanged: green658 and green1198 remain local only because the options look identical there.

## Evidence

### warn658 — mac failed, approval available
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/warn658/line-warn-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/warn658/chip-warn-658.png?raw=true

### warn1198 — mac failed, approval available
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/warn1198/line-warn-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/warn1198/chip-warn-1198.png?raw=true

### both658 — Linux blocks approval, mac warns
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/both658/line-both-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/both658/chip-both-658.png?raw=true

### both1198 — Linux blocks approval, mac warns
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/both1198/line-both-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/both1198/chip-both-1198.png?raw=true

### running658 — mac running, approval available
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/running658/line-running-658.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/running658/chip-running-658.png?raw=true

### running1198 — mac running, approval available
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/running1198/line-running-1198.png?raw=true
Image: https://github.com/rpmessner/docket/blob/53268a4a2e469d10b464b3a602538f811a114772/docket-5h3/running1198/chip-running-1198.png?raw=true

## Review and checks

- Standards: empty Git diff against the brief base, so no source review. Inspected the artwork instead. Fixed the unthemed GitHub icon and lower crop background. No open findings.
- Spec: clarified which check is advisory in the mixed failure case. Checked the status, stripe, actions, evidence panel, run links and coordinator notice across both widths. No open design findings.
- Risk: no persistence, wire, API, config, concurrency or approval policy changes. The notice depicts successful notification, not proof of delivery.
- Design gate: inspected 16 local PNGs and verified all 12 published images byte-for-byte against the coordinator’s `pr-assets` commit. `docket check`: valid, no errors, unrelated claimed-ticket warnings. No product gate or tests in this mockup round. No scratch terminals or windows.

Remaining: owner picks a design before implementation and live verification. The advisory setting, check classification and coordinator notification are not implemented here.
