## Summary

Tickets: docket-1cb
Design: docket-1cb docket-q-b88ebea87bc48928 cfdf7cd5e528393a6ffed0dae7e00411cc5b85b04d76c6a66f9994dbf7427f94 Checklist on the card
Visual change: docket-1cb/one: Name the change missing a Before picture and show which other checks passed.
Visual change: docket-1cb/all: Show all missing lines and picture pairs, disable Approve and offer Send back for a fix.
Visual change: docket-1cb/ready: Show the completed checklist, pair count, screenshot viewer entry and available Approve action.

Design approval slice 5, the rule that would have stopped the badge change that lost its colours: a pull request for a design change cannot be approved until it shows what you picked and a Before and After picture for every change in that pick. The card shows the checklist you chose.

```text
pull request card, for work marked as a design change
  checks      Tickets line · Design line matching your current pick · Captured line
              per change in the picked option: a Visual change line, a Before picture, an After picture
  anything missing   "Not ready: N items missing", each named in red; Approve unavailable
                     Send back for a fix sends the coordinator the exact list
  all present        the checklist in green, the pairs one click away, Approve available
  at the click       the body is checked again; if it changed since it was drawn, the click is refused and the card redraws
  ordinary pull requests   unchanged, byte for byte
```

**One protected file changed, with my authorization:** `crates/docket-core/Cargo.toml` gains the Markdown parser the window already uses (no new package), so the same check can run from the command line later.

**Effect on pull requests already open:** once this is installed, the open design pull requests (175, 181, 182, 185, 186) are held to it. I wrote their descriptions to this format; if one shows "Not ready", Send back and I will fix the description.

## Try it

After this is installed, open Pull requests: each design pull request shows its checklist. On one that is complete, View screenshots and Approve work as today. Nothing ordinary changes.

## Evidence

Captured: 8dc1f5a891573b469f60122a7c6f22e3a9124c68 7d24ad8f96a89e62731dcffeb216e3767e7a2958

Change | Before | After
--- | --- | ---
docket-1cb/one | ![one 658 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/one/one-658-before.png?raw=true) | ![one 658 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/one/one-658-after.png?raw=true)
docket-1cb/one | ![one 1198 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/one/one-1198-before.png?raw=true) | ![one 1198 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/one/one-1198-after.png?raw=true)
docket-1cb/all | ![all 658 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/all/all-658-before.png?raw=true) | ![all 658 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/all/all-658-after.png?raw=true)
docket-1cb/all | ![all 1198 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/all/all-1198-before.png?raw=true) | ![all 1198 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/all/all-1198-after.png?raw=true)
docket-1cb/ready | ![ready 658 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/ready/ready-658-before.png?raw=true) | ![ready 658 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/ready/ready-658-after.png?raw=true)
docket-1cb/ready | ![ready 1198 before](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/ready/ready-1198-before.png?raw=true) | ![ready 1198 after](https://github.com/rpmessner/docket/blob/ad39cba5c495d258f71e1d8350ac0bc80b69eb56/docket-1cb/ready/ready-1198-after.png?raw=true)


- A replay of pull request 158 (the badge change) on a made-up marked branch reports all nine gaps even though it carried some pictures.
- One test per rejection in the spec; a stale response, a changed body and two marked tickets on one pull request are covered; this pull request's own description passes its own check.
- `scripts/gate.sh` exits 0 at this head.

**Not verified:** pictures and pull request text came from fixtures, not live GitHub. Drawn in the current colours; to be rechecked in the Herdr look after 182.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every design pull request's Approve button in every repo docket watches. `docket pull sent-back --json` gains an optional `design_gaps` list.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
