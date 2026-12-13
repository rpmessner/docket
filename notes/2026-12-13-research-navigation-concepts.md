# How much of the window should decisions own?

**Try [A](../../builds/docket-dnc.37.1/evidence/concept-a.html), [B](../../builds/docket-dnc.37.1/evidence/concept-b.html) and [C](../../builds/docket-dnc.37.1/evidence/concept-c.html) in adjacent browser tabs.** Start at All projects. Answer Harbor’s first question, approve its first pull request, then check Atlas without changing scope. On Board select **Show Done → +25 more** under Offline maps. Expect all 28 closed tickets, newest first. Use the back button above the list, not the browser’s. In C use **Tickets ▾ → Board** for the all-project board. Reload to start over.

[Observed workflows](workflows.md) favor making decisions across projects. The trace doesn't say whether the owner needs tickets visible while deciding. That's the choice these layouts test.

## Shared behavior

- One scope for the whole window. Search 20 projects, pin favorites, or stay on All projects. The picker lists outstanding questions (Q) and unapproved pulls (PR) by project; global totals remain in the header even inside a quiet project. Keep desktop notifications with repo and title, not another inbox of notification history. No assumed notification click in the counts.
- Board starts with Blocked, Ready, Building. Blocked only isolates delays. Show Done restores a fourth column. Each cell previews up to three; **View all** opens List with project, epic and state applied. The back control restores scope. Progress includes closed tickets even when hidden.
- List covers all 150 tickets, searches title, ID, project or epic, filters state and sorts by priority, title, ID or newest closure. Timeline answers a different question: which **open** work has sat longest? Graph shows blocker → dependent within a project, never links across projects. These are navigation sketches, not replacements for native zoom, layout or Markdown rendering.
- Ticket drawer → Go authorizes, never launches. Builds in the header → global and, in single-project scope, project limits. Questions keep evidence and answers together. PR title opens detail; Approve remains on the row and records assent only. The owner decides; agents build and merge separately. All actions in these files are in-memory simulations. No asynchronous loading, partial fetch, failure, actual notices or delivery; a build must preserve per-repo errors and saved-but-not-delivered receipts, not equate a failed read with zero waiting.
- Dark colors follow `Theme::parse` and the installed Omarchy palette. GPUI approximated with 13px system type, 12px metadata, 19px card lines, 6px corners, 3px stripes, 8px card and 12px column gaps. Light is an illustrative counterpart. **Law of Proximity** (`ux-laws`): 8px between siblings versus 24px between footer families in A; B separates families by pane; C puts the board link beside the project, not beside an approval.

### Counting steps

Count control activations, not reading, scrolling or typing. Start each task afresh at the opening view (today: Board on Harbor; concepts: All projects). Scan means see the **actual PR rows** for Harbor, Atlas and Relay, not just badge totals. Answer means open evidence and accept the first recommendation. Approval means the first Harbor row. Find means focus search, type `map`, open a result. Today lacks that path; a visible Board card still takes one click. Counts are walkthroughs, not measured speed.

## A · [Grouped dock](../../builds/docket-dnc.37.1/evidence/concept-a.html)

Keep the full window for one view and keep both families visible at the bottom. Three pinned shortcuts preserve fast project changes without giving twenty projects a button each.

```text
Scope + first three pins                              Builds
├─ Tickets: Board (default) / List / Graph / Timeline
│  └─ filtered List → ticket → document
└─ Decisions: Questions → evidence / Pull requests → detail
   └─ future: answered history under Questions, not in the dock
```

| Job | Today → A | Walk |
|---|---|---|
| Scan | 3 → 1 | Pull requests; no Atlas or Relay switch |
| Answer | 3 → 3 | Questions → Evidence → Accept |
| Approve | 2 → 2 | Pull requests → Approve |
| Find | unavailable → 3 | List → search → row |

**Rendered affordance critique** · [Board](../../builds/docket-dnc.37.1/evidence/concept-a-board.png) · [Closed](../../builds/docket-dnc.37.1/evidence/concept-a-closed.png). Minor, state visibility: Harbor appears both selected and pinned after drilling down. Suppress the duplicate shortcut and keep the other pin positions fixed. Minor, discoverability: the footer is far from the upper-left project selector; add the family name to the page heading when the footer wraps. Clickability and action clarity pass: View all is underlined and names its count, and the active view has a solid fill.

**Cost:** a non-pinned project takes two clicks instead of one. Switching to Questions hides the board. A seventh peer would put pressure back on the footer; give each view its own local subpages instead.

**Slices:** 1. Ship List and capped-cell links with return. 2. Group the dock and add Board controls. 3. Replace repo buttons with picker and pins. 4. Add All projects to decisions first, then ticket views with explicit project identity.

## B · [Split desk](../../builds/docket-dnc.37.1/evidence/concept-b.html)

Keep a ticket view and a decision queue open at once, with independent navigation and scrolling. Focus tickets hides the decision pane when a graph needs the width.

```text
Shared scope                                         Builds
├─ Ticket pane: Board (default) / List / Graph / Timeline
│  └─ cell → filtered List → drawer
└─ Decision pane: Questions (default) / Pull requests
   └─ evidence / PR detail; future history inside this pane
```

| Job | Today → B | Walk |
|---|---|---|
| Scan | 3 → 1 | Pull requests in right pane |
| Answer | 3 → 2 | Evidence → Accept; queue already visible |
| Approve | 2 → 2 | Pull requests → Approve |
| Find | unavailable → 3 | List → search → row; queue stays visible |

**Rendered affordance critique** · [Board](../../builds/docket-dnc.37.1/evidence/concept-b-board.png) · [Narrow](../../builds/docket-dnc.37.1/evidence/concept-b-narrow.png). Major, state visibility: at 800px two stacked scrolling regions show fragments of both jobs. Below 860px switch to a single pane with a persistent Tickets / Decisions toggle that remembers each position. Minor, action clarity: the selected Questions tab and every Accept button have the same fill; use an underline for pane selection, reserve solid fill for answers. Clickability and discoverability pass: both view sets and Focus tickets are labeled above the content.

**Cost:** the board loses 35% of its width until focused. One scope change refreshes both panes, including a decision the owner may still be reading. A narrow single-pane fallback would lose the free first question.

**Slices:** 1. Give Board the filters and List exit. 2. Offer a docked Questions pane with Focus tickets and narrow fallback. 3. Add Pull requests and preserve each pane’s position. 4. Share the searchable scope picker and combined queues; invalidate stale drawers on scope change.

## C · [Project inbox](../../builds/docket-dnc.37.1/evidence/concept-c.html)

Start with actual decisions grouped by project, not links or totals. Enter ticket work through a project’s board link, global search shortcut or the Tickets menu.

```text
Scope                                                Builds
├─ Inbox (default): project → questions + pulls → evidence / detail
│  ├─ Questions only / Pull requests only → future history
│  └─ Open board → this project
└─ Tickets menu: Board / List / Graph / Timeline → drawer
```

| Job | Today → C | Walk |
|---|---|---|
| Scan | 3 → 0 | Scroll project groups; 1 click for pulls only |
| Answer | 3 → 2 | Evidence → Accept |
| Approve | 2 → 1 | Approve on the inbox row |
| Find | unavailable → 3 | Find a ticket → search → row |

**Rendered affordance critique** · [Inbox](../../builds/docket-dnc.37.1/evidence/concept-c-inbox.png) · [Menu](../../builds/docket-dnc.37.1/evidence/concept-c-menu.png). Major, discoverability: the visible Open board scopes to Harbor; the all-project Board is hidden. Label the former “Harbor board” and expose “All boards” next to Find a ticket in global scope. Minor, action clarity: Accept sits beside evidence while Approve sits at the opposite edge. Right-align both actions and keep evidence beside its prompt. Clickability and state visibility pass: the menu has a chevron, project boundaries and simulated receipts remain visible.

**Cost:** zero clicks can still mean a long scroll. Switching from Board to Graph takes two clicks instead of one. Inbox is a poor landing page on a quiet day; remember the last ticket view as an alternative. Keep distinct answer and approval semantics even in a mixed queue.

**Slices:** 1. Add a per-project mixed inbox using existing cards. 2. Add picker and cross-project groups with focused queue links. 3. Ship searchable List with the home shortcut. 4. Move ticket views into the menu, adding Board filters and filtered List links.

## Decision

| From opening view | Today | A | B | C |
|---|---:|---:|---:|---:|
| Scan / answer / approve / find | 3 / 3 / 2 / — | 1 / 3 / 2 / 3 | 1 / 2 / 2 / 3 | 0 / 2 / 1 / 3 |
| Reach all 28 closed in Harbor’s first epic | — | 2 | 2 | 3 via Harbor board |
| Change to pinned Atlas from Board | 1 | 1 at desktop width | 2 | 2 |
| Best fit | Few projects | Full-width exploration | Compare while deciding | Clear decisions in batches |

**Recommend A with All projects as the initial scope.** It removes the repeated repo changes from a queue scan without taxing Board ↔ Graph or taking permanent width beside Herdr. The 14 Questions ↔ Pull requests transitions make C worth trying: choose it instead if answering and approving in one scroll matters more than direct ticket navigation. Choose B only if seeing a live ticket alongside a question changes the answer. The trace cannot establish that.

Critique used the `ux-critique` affordance lens on headless Chromium renders at 1198×689 and 800×820. All captures sit beside the HTML as `concept-{a,b,c}-<state>.png`. No owner choice is recorded here.
