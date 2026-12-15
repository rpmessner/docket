## Summary

Tickets: docket-khr

Design: docket-khr docket-q-465fce1aa82f4c1a 10ed870992f07d0223e09e20d063d26516f977940a29d14dab07332108d3eef3 Inline

Visual change: docket-khr/open-658: narrow: a plus button after the machines (shown with no other machine, with two, and with the row open). The row opens under the strip with Name and SSH address on one line, Cancel and Add, and the desk moves down.

Visual change: docket-khr/open-1198: the same, wide.

Visual change: docket-khr/result-658: narrow: checking (amber), could not connect (red, both entries kept, Add ready to retry), and connected (green notice, the new machine in the strip, selection unchanged).

Visual change: docket-khr/result-1198: the same, wide.

A plus button after the list of machines adds another machine from the window, in the layout you picked ("Inline"). You asked: "we should have like a plus button to add a new remote machine in the ui next to the list of remotes".

```text
press +                      row opens under the strip, Name focused
type name and SSH address    Add enabled when both are filled
Add (or Enter)               docket asks Herdr: hc machine add --name NAME ADDRESS
                             no terminal attached, nothing installed there, 20 s limit
then read Herdr's list again
  NAME is connected          green notice, machine appears, selection stays put
  anything else              red line with Herdr's reason, entries kept, retry
```

Herdr owns the list of machines; docket keeps no second list and never asks for or stores a password or key. This is the only thing docket writes to Herdr. Docket never removes a machine: if Herdr keeps an entry after a failed add, the strip shows it as Herdr reports it (for example, needs login) and the red line says it is listed but not connected and what to do. Without Herdr there is no plus button and Local works as before.

## Try it

After this is installed: press + after the machines. Name gets focus; Tab moves to SSH address, Cancel, Add; Escape closes the row. Only when you actually want another machine: type its name and address and press Enter. Expect "Checking connection…", then either a green notice and a new button in the strip, or a red reason with your entries kept.

## Evidence

Captured: eeeefc11849af2fe92570869cc8eb4d13b2c4b0b 1fe61bcd38dfab212a2b3658c137d05eb8bf3c7f

Offscreen renders of the top of the window with made-up machines and projects. "Before" is the same data on the code before this change; each picture stacks three states.

| Change | Before | After |
| --- | --- | --- |
| docket-khr/open-658 | ![before](https://github.com/rpmessner/docket/blob/daad8bc905341e634e516821c40091e3badac75b/docket-khr/open-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/daad8bc905341e634e516821c40091e3badac75b/docket-khr/open-658/built-after.png?raw=true) |
| docket-khr/open-1198 | ![before](https://github.com/rpmessner/docket/blob/daad8bc905341e634e516821c40091e3badac75b/docket-khr/open-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/daad8bc905341e634e516821c40091e3badac75b/docket-khr/open-1198/built-after.png?raw=true) |
| docket-khr/result-658 | ![before](https://github.com/rpmessner/docket/blob/daad8bc905341e634e516821c40091e3badac75b/docket-khr/result-658/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/daad8bc905341e634e516821c40091e3badac75b/docket-khr/result-658/built-after.png?raw=true) |
| docket-khr/result-1198 | ![before](https://github.com/rpmessner/docket/blob/daad8bc905341e634e516821c40091e3badac75b/docket-khr/result-1198/built-before.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/daad8bc905341e634e516821c40091e3badac75b/docket-khr/result-1198/built-after.png?raw=true) |

- The form is a five-state table (closed, editing, checking, failed, added); a test checks every state and event pair.
- Tests with a fake Herdr cover: connected; a different name connected; needs login; Herdr missing; refusal with and without an entry left behind; a duplicate name; a timeout; a late reply after the row was closed and reopened (it cannot submit or overwrite the new draft); keyboard order; and that project buttons are never cut in half when the plus button takes room in a narrow window.
- `scripts/gate.sh` exited 0 at the code of this head (the last commit adds only the briefs, reports and ticket record).

**Different from the picture you picked:** native text and spacing differ slightly; after a failure the Name field takes focus again; the success notice sits in its own short row above the desk.

**Not verified:** nothing was tried against your real Herdr. What Herdr prints and whether it keeps an entry on a failed add were not observed; docket was written to be correct either way by reading Herdr's list after every attempt. Your first real add is the trial. Not tried in your real window. The pictures were rendered before the last merge of the integration branch and not re-rendered.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

The machine strip at the top of the window. A real add changes Herdr's machine list, and docket offers no way to remove a machine (that stays `hc machine rm`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)
