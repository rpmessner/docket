## Summary

Work that is built and waiting for the owner to try it now says so, with the thing to try. Before, such a ticket sat in Approved as "building" or "claimed, nothing running" with no ask on screen, and a hold with no one to wait for could keep a ticket quiet for ever.

```text
ticket approved, no working build
  hold waits on owner        was: building / claimed, nothing running
                             now: waiting_on_you + the instruction ("What to do. What to expect.")
                                  Board: Blocked, "Waiting on you"
                                  Go > Approved and the ticket reader: instruction + Done / Cannot do / Add result
  hold with no wait target   was: held, for ever
                             now: stalled after one hour, with the hold's reason
  hold waits on a ticket     unchanged
  open question or step      still wins; a working build still wins over all
```

- The coordinator hands off a trial with the existing `docket hold ID --waits-on owner --reason '…'`; the step it creates is the only request. No new command, status or file format.
- The follow-up text on a step is labelled "Agent's next step", apart from what the owner is asked to do.
- Resolving the step from Approved or the reader updates the Board at once (it was stale until reload).
- Spec 33/33a/39, the coordinator close-out doc and the README updated.

## Try it

After the coordinator installs this: the next time a build is ready for you to try, its ticket shows under Go → Approved as "waiting on you" with one or two sentences saying what to open and what you should see, and Done / Cannot do right there. The same appears when you open the ticket.

## Evidence

- **Before:** a claimed ticket with an owner hold and no terminal returned `building` from the CLI and the window; the Board showed Ready and "claimed, nothing running".
  **After:** `ready --go --json` and `ui state` return `waiting_on_you` with the instruction; the Board counts it under Blocked.
- Fake clock: a hold with no wait target is accounted at 60 minutes and stalled one second later; blocked dependants follow it.
- Rendered tests: inline controls, Done from Approved, Cannot do from the reader, at 658 and 1198.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data. The first row is a scratch window; the rest are offscreen captures.

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/4afdfc7ff2968f7a47ff8e20af7309c5f00da524/docket-fow/before.png?raw=true) Ready, "claimed, nothing running" | ![after](https://github.com/rpmessner/docket/blob/4afdfc7ff2968f7a47ff8e20af7309c5f00da524/docket-fow/after.png?raw=true) Blocked, "Waiting on you", the trial and its buttons in the reader |
| ![before](https://github.com/rpmessner/docket/blob/4afdfc7ff2968f7a47ff8e20af7309c5f00da524/docket-fow/before-trial-go-658.png?raw=true) Approved without the ask | ![after](https://github.com/rpmessner/docket/blob/4afdfc7ff2968f7a47ff8e20af7309c5f00da524/docket-fow/steps-final-trial-go-658.png?raw=true) narrow |
| new | ![after](https://github.com/rpmessner/docket/blob/4afdfc7ff2968f7a47ff8e20af7309c5f00da524/docket-fow/steps-final-trial-go-1198.png?raw=true) Go → Approved: instruction, then Done / Cannot do |
| new | ![after](https://github.com/rpmessner/docket/blob/4afdfc7ff2968f7a47ff8e20af7309c5f00da524/docket-fow/steps-final-trial-ticket-1198.png?raw=true) the ticket reader |

**Not verified:**
- Nothing ran against the real Herdr; the cases use fake snapshots.
- Existing holds written as prose are not converted; the coordinator re-files each as an owner wait.
- The skills repo's Stop hook reads `stalled --json`; no new values are added, but more holds will now report as stalled. Not tested there.
- "Agent's next step: Resume test-6" is still boilerplate the owner does not need; left for the wording pass in docket-akf.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

In every repo, a hold older than an hour with nothing to wait for turns into a stalled ticket, so coordinators that were quiet will be told to act on it. Tickets waiting on the owner move from Ready or Building to Blocked on the Board.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
