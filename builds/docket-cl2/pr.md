## Summary

A build whose terminal is open but whose turn has ended no longer counts as building. Before, any live terminal carrying the ticket's label was "building", so a build that finished without its report being accepted sat unnoticed (90 minutes in the dotfiles repo) and the coordinators' Stop hook never fired.

```text
live terminal with the ticket label        was        now (stalled kind / ready pickup)
  native status working                    building   building
  native status done or idle               building   turn_ended     "finished its turn, not closed out"
  native status blocked                    building   build_blocked
  native status error                      building   build_error
  no native status                         building   building (unchanged)
  finished terminal, or scratch=1          counted    ignored
  Herdr unavailable                        no build   unknown
```

- The three new kinds are not accounted: `docket stalled` reports them, they take no build slot, and no second build is dispatched for the ticket. Several terminals for one ticket: working beats error, then blocked, then ended.
- Order for one ticket: a working build; then anything it is properly waiting for (an open question, an owner step or owner hold reads `waiting_on_you`; a hold on a ticket reads `held`; an open pull request on its branch reads `in_review`); only then the stopped-terminal kinds. So a build that reported and waits for the owner's Approve is accounted. One table in spec decision 39.
- `stalled --json` reads pull requests; `ready --go --json` and `capacity` do not (`pulls_checked: false`), so with only a pull request open they still show the stopped kind. The stop decision belongs to `stalled`.
- A `scratch=1` terminal never counts, even with a ticket label (the double counting noted on docket-0dt).
- Go tab and Board show the ended turn instead of Building.

## Try it

After the coordinator installs this: when a build stops without reporting, its ticket moves out of Building; the Go tab lists it under Stalled with "tNN finished its turn, not closed out" and the bottom bar counts it as stalled.

## Evidence

- **Before:** a fake Herdr row `done` for a ticket returned `building`.
  **After:** `build_turns_agree_across_commands` passes 31 combinations (eleven terminal rows, plus five kinds of wait against done, blocked, error and working) through `stalled --json`, `ready --go --json` and `capacity --json` in a scratch repo; a released slot does not redispatch its ticket.
- Gate: `scripts/gate.sh` exits 0 on this branch, which contains the integration tip (re-run by the coordinator).

Made-up data, offscreen captures. The same ticket with a terminal whose turn has ended:

| Before | After |
| --- | --- |
| ![before](https://github.com/rpmessner/docket/blob/6c84e3c47bb4f9cb43e754c9a295534151ede116/docket-cl2/before-watch-go-1198.png?raw=true) Building (1), "building", Builds 1 | ![after](https://github.com/rpmessner/docket/blob/a63280bdfa55056702c9049086238cc00b393474/docket-cl2/r3-watch-go-1198.png?raw=true) Stalled: "t55 finished its turn, not closed out", Builds 0, 1 stalled |
| ![before](https://github.com/rpmessner/docket/blob/6c84e3c47bb4f9cb43e754c9a295534151ede116/docket-cl2/before-watch-board-658.png?raw=true) | ![after](https://github.com/rpmessner/docket/blob/a63280bdfa55056702c9049086238cc00b393474/docket-cl2/r3-watch-board-658.png?raw=true) card reads "turn ended" |
| new | ![review](https://github.com/rpmessner/docket/blob/a63280bdfa55056702c9049086238cc00b393474/docket-cl2/r3-watch-review-1198.png?raw=true) same ticket once its pull request is open: waiting on you, nothing stalled |

**Not verified:**
- Nothing ran against the real Herdr; all cases use fake snapshots.
- The skills repo's Stop hook and dispatch scripts read these values and were not changed or tested here. The skills coordinator has the list.
- The Board card for an ended turn sits in the Ready lane with a green edge, which reads oddly beside "turn ended"; left for the vocabulary pass in docket-akf.

## Merge Danger

**Door:** two-way

**Blast Radius:** medium

Every coordinator's Stop hook and dispatch scripts read `stalled --json` and `ready --go --json`. After install they will see three new values. A ticket whose build has stopped becomes "not accounted" in every repo at once, which is the intent, and may make coordinators that were idle with a stopped build start reporting it.

Merging is safe; installing is not yet. The skills repo's `go-state.py` exits with an error on the new values until its fix (sk-06v, building) merges. The coordinator installs this only after the skills coordinator confirms.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
