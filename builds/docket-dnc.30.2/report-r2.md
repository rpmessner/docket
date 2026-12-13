# docket-dnc.30.2 — Go integration and approval emphasis

- `b8c6f32d1db07d4911979f1db14edd9cfb6f62bc` normal merge of `a071f6c81896c42855ab28b51eb5b3eda5a964d4` into `31ec3c90bff3e2a842085355fdf06582984a338d`. Resolved catalog help with both command sets, retained both input test groups, combined navigation states/events/effects and refused Go/Ungo on Pulls (`NoTicket`). No other changes outside Pull requests. Go front matter, markers, drawer writes and ready --go come unchanged from the sibling. Decision 22c remains.
- `ce225936ae741d96c652c3c168079aeec9a0caf3` only mergeable, non-draft rows with no failing or pending checks get primary Approve. Other rows show a short reason and an outlined, clickable button. GPUI dispatch now covers approving a draft against an existing confirm. [Five row states](evidence/pulls-r2.png).

## Cross-screen check

Scratch atlas, stub gh/hc, silent workspace 15. `ready --go --json` started empty. Pulls → Board → select atlas-38p → Go wrote `go: {"by":"ryan","at":"2026-12-13T18:31:29.520706067Z"}` and the queue contained only atlas-38p. [Marked card and drawer](evidence/go-r2.png). Returned directly to Pulls, five rows. Ungo there refused `NoTicket`. Timeline → select atlas-38p → Ungo returned the queue to `[]`; Pulls reopened. Confirmed this sequence in `ui events --summary`. Closed PID 2719604 and verified absent from ps and Hyprland; remaining docket PID 2700516 used `/run/user/1000`, not my scratch runtime.

## Verification

`scripts/gate.sh` exit 0, 58 window tests passed. `docket check`, `git diff --check` and commit hooks passed. Verified Go tip is an ancestor of HEAD. Clean branch, no push or install.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (163 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.228s

OK
```

## Try it

Use the scratch launch command in [round one](report.md). Atlas now has five rows. Only #18 has a filled button; #21 is a draft with passing checks and remains clickable. Switch to Board, open atlas-38p, mark go, return to Pull requests, then clear Go from the Timeline drawer.
