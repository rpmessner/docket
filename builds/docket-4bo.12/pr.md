## Summary

Tickets: docket-4bo.12
Design: docket-4bo.12 docket-q-94cc5192724603a6 924b941314714ca814fa4fc325e17bc7f0209541a2bb5825b41afc6f61269704 Read-only card, pictures on demand
Visual change: docket-4bo.12/narrow: at 658 wide a work_mac pull request card shows the reviewed version, conflict status, changed files and a Load image control.
Visual change: docket-4bo.12/wide: the same details in the full-width card at 1198 wide.
Visual change: docket-4bo.12/load-picture: the picture appears in the card after Load image is clicked.
Visual change: docket-4bo.12/older-docket: a row from a work_mac running an older docket shows Approval unknown where it used to show Approved.

Remote slice 4, as you decided it ("C now, build B later"): from this desktop you can read a work_mac pull request and send it back for a fix. Approve stays on work_mac.

```text
work_mac pull request card, seen from here
  reads        title, branch, reviewed version, conflicts, changed files       from work_mac, never from this machine's GitHub
  pictures     Load image asks work_mac for one picture when you want it        nothing is fetched on refresh
  approval     "Not approved on work_mac" / "Approved on work_mac" / "Approval unknown on work_mac"
               read from work_mac's own approval record; a row from an older docket is unknown, never a yes
  Send back for a fix   sends the request to work_mac's coordinator; a repeat click does not send twice; Retry resends a failed notice
  Approve      not offered here; an approve request from another machine is refused
```

The paired, signed-click version (option B) is its own ticket, docket-vbl, for later.

## Try it

Needs docket at this version on both machines, so not yet. After the integration branch reaches main again and work_mac is updated: pick work_mac in the machine strip, open Pull requests, click a pull request's Load image, and Send back one that has conflicts. I will file that as a step when it is possible.

## Evidence

Captured: 8dc1f5a891573b469f60122a7c6f22e3a9124c68 88690dc8212e9eeb4a42d5842a3edea90fd05c65 (offscreen renders, made-up project; the blue rectangle is the picture fixture).

| Change | Before | After |
| --- | --- | --- |
| docket-4bo.12/narrow | ![before](https://github.com/rpmessner/docket/blob/f2ed435b0b94574afafc79ddc0f7833e5ec549d3/docket-4bo.12/narrow/narrow-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f2ed435b0b94574afafc79ddc0f7833e5ec549d3/docket-4bo.12/narrow/narrow-after.png?raw=true) |
| docket-4bo.12/wide | ![before](https://github.com/rpmessner/docket/blob/f2ed435b0b94574afafc79ddc0f7833e5ec549d3/docket-4bo.12/wide/wide-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f2ed435b0b94574afafc79ddc0f7833e5ec549d3/docket-4bo.12/wide/wide-after.png?raw=true) |
| docket-4bo.12/load-picture | ![before](https://github.com/rpmessner/docket/blob/f2ed435b0b94574afafc79ddc0f7833e5ec549d3/docket-4bo.12/load-picture/load-picture-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f2ed435b0b94574afafc79ddc0f7833e5ec549d3/docket-4bo.12/load-picture/load-picture-after.png?raw=true) |
| docket-4bo.12/older-docket | ![before](https://github.com/rpmessner/docket/blob/f2ed435b0b94574afafc79ddc0f7833e5ec549d3/docket-4bo.12/older-docket/older-docket-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/f2ed435b0b94574afafc79ddc0f7833e5ec549d3/docket-4bo.12/older-docket/older-docket-after.png?raw=true) |

- Window test: selects work_mac, loads a picture only after the click, shows Send back on a conflict and no Approve, survives a disconnect and a restart without sending twice.
- Command-line tests with controlled fixtures and a fake GitHub: both kinds of store, old-format data, a stale version, an invalid record, a current approval, picture success and refusals, a changed version, refusal of approve, duplicate Send back, notice retry.
- `scripts/gate.sh` exits 0 at this head.

**Not verified:** nothing here has talked to a real second machine. That is your trial (docket-4bo.13), which needs this build on work_mac.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The far machine views and the remote command paths. No approval is written by any new path; the merge checks are untouched.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
