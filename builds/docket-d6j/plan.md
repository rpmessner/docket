# Project settings, part one: the tickets

Spec: `docs/specs/project-settings.md` (approved 2026-12-25). Design pack: `docs/specs/project-settings.design.md`.

Part one is the settings screen with approvals and stages. Checks, notices and cleanup come next, then releases, undo and branches. Each later part gets its own breakdown when the one before it works.

These 13 tickets go under a new epic, in Backlog. Nothing starts until you approve the epic.

## What you can use, and when

- **After ticket 4:** you can change a project's settings from the command line, with a preview and history. No project follows them yet.
- **After ticket 8:** the settings screen works on a scratch project.
- **After ticket 13:** your real projects move over, one at a time, when you confirm each.

## Groundwork: nothing changes for any project

1. **One place that answers "what applies here, and why"** (docket)
   - Waits for: nothing.
   - Delivers: today's types answered through one set of rules that every tool can ask. Recorded pull requests get the same answers as before, saved as the baseline for every later ticket.
2. **The guards protect settings before any exist** (dotfiles)
   - Waits for: nothing.
   - Delivers: agents are refused when they try to write settings, local exceptions or a build's saved rules, in every tool the guards cover. The merge guard also learns the new "allowed by settings" answer.
3. **Changing the code that decides approvals always needs your Approve** (skills)
   - Waits for: `sk-cmw`, which is being built now.
   - Delivers: docket's verdict, close-out, the stage log and the hook list join the protected files. The runner is rebuilt in the same change, so it doesn't stop.

## Settings that work

4. **Change settings from the command line** (docket)
   - Waits for: 1, 2.
   - Delivers: templates, changes, a preview split into stricter and looser, history, going back, and the last good copy when settings can't be read. Works on this machine only.
5. **Builds follow the approval setting** (docket and close-out in skills, as two linked pull requests)
   - Waits for: 3, 4.
   - Delivers: Always, Only for risky changes, and Never, with the risk checklist. Each build keeps the rules it started with, and the stricter side wins at merge.
6. **Builds follow the stage settings** (skills)
   - Waits for: 5.
   - Delivers: design, review and try it can be always, only for risky changes, or never. Skipped stages say so in the ticket's history. Try it leaves a recording.
7. **Starting work and design picks follow the settings** (docket and skills)
   - Waits for: 5.
   - Delivers: approve every ticket, or let bugs and chores start alone. The agent can pick a design and show you afterwards.

## The screen (pictures for you to pick from first)

8. **The settings screen** (docket)
   - Waits for: 4, 5.
   - Delivers: the path, each step's settings, "What will happen", and preview and save. Wide and narrow, light and dark. Checks, releases and notices show what happens today, without controls.
9. **History and trouble on the screen** (docket)
   - Waits for: 8.
   - Delivers: history and going back, settings that can't be read, settings changed on another machine, and what a changed template would do.
10. **Stricter or looser for one ticket** (docket)
    - Waits for: 5, 8.
    - Delivers: anyone can make one ticket stricter, only you can make it looser, and the ticket shows both.
11. **Your own steps** (docket and skills)
    - Waits for: 6, 8.
    - Delivers: add a command before the pull request or after the merge, with a time limit, and see what happens when it fails.

## Moving over

12. **Settings reach your other machines** (docket)
    - Waits for: 4.
    - Delivers: saves go to a private repository, with small exceptions per machine and a clear answer when two machines disagree. You create the empty private repository when this ticket asks.
13. **Move projects over** (docket and foreman)
    - Waits for: 5, 6, 7, 8.
    - Delivers: before and after for each project, switched only when you confirm. New projects start from Production. The runner leaves projects with changed stages to the coordinator, and the type button goes away once every project has moved.

## Order

Tickets 1 and 2 can start at once, side by side. The longest chain is 1, 4, 5, 8, then 9, 10, 11 or 13. Ticket 12 can run any time after 4, and moving over does not wait for it.

## Coverage

| Spec's acceptance check | Ticket |
| --- | --- |
| 1. Same answers before and after moving | 1, 13 |
| 2. Agents refused | 2, 12 |
| 3. Stricter now, looser later | 5 |
| 4. Skipped review says so | 6 |
| 5. Risky changes wait | 5 |
| 6. Settings that can't be read | 4, 5, 9 |
| 11. The build does what the screen said | 8, 13 |
| 7, 10 | part two |
| 8, 9 | part three |
