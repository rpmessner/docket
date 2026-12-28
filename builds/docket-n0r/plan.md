# Pause the tooling work that isn't for you

Nothing being built is stopped: it finishes and merges as usual. The tickets below have not started. They keep their approval, text and links, but cannot start: the code moves wait for fm-0v5.13, and the model and session tickets are held or in Backlog. Owner's answer: docket-q-17473c1bcaec1cde, 2026-12-26. It kept foreman's runner and all of Home going, which the first version of this list paused.

## Paused: 33 tickets

| What | Tickets | Count |
| --- | --- | --- |
| Moving code between repos: foreman | fm-lvf.1 to .5 | 5 |
| Moving code between repos: skills | sk-ax0.1 to .11 | 11 |
| Moving code between repos: docket | docket-q9m.3 to .6 | 4 |
| Moving code between repos: dotfiles | dot-uef.1 to .4 and .6 to .9 | 8 |
| The larger plan for models, sessions and usage | sk-0kq.5, .6, .10, .11 | 4 |
| Complex builds and stuck reviews on Opus and Fable | sk-0kq.16 | 1 |

The 28 code moves come back when docket and dotfiles are on the runner (fm-0v5.13). The other five come back when the owner asks.

## Finishes first, because it is already being built

- Foreman: fm-0v5.36, fm-0v5.37
- Code moves: docket-q9m.1, docket-q9m.2, sk-ax0.12. They add new commands or move a package; the old commands keep working, so stopping after them leaves nothing broken.
- "Tests running" record: sk-xr6.117

## Keeps going

- **form-engine**, all of it. It is already first in your project order.
- **Project settings:** the screen (docket-n0r.5) and moving your projects over (docket-n0r.10), with the skills tickets they need (sk-04s). docket-n0r.6 to .9 and .13 stay approved and follow the screen.
- **Sol as the default for builds:** sk-0kq.14
- **Home**, all of it: docket-boo.
- **Foreman's runner:** fm-0v5.11 to .13. The skills settings work in progress lands first, then the runner is updated once, then skills is tried on it again.
- Bug fixes already approved.

## Added

- docket-n0r.15, "Choose the default model for builds, coordinators and chats", in Backlog. It needs your approval in Work approvals.

## New tooling tickets, from now on

Coordinators file new tooling work in Backlog and don't start it, unless it unblocks foreman, Home, project settings or form-engine, or fixes something that stops the owner's work.

## What you lose while this is paused

- Some code stays in two places until the moves resume.
