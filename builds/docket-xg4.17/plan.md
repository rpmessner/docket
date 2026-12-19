# All projects pull requests (docket-xg4.17)

## Goal
All projects Pull requests is a full decision queue: every pull request from every listed repo, on the same card as its own repo's screen, with every action available.

## Why
The design critique of 2026-12-17 (F2) found that All projects cards drop Approve, Send back, Chat, the pictures button, branch, ticket links, Refresh, freshness and even the Conflicts badge. A pull request that needs a decision shows no way to make it. The owner wants one place to clear every repo's pull requests. Success: anything the owner can do on one repo's Pull requests screen works from All projects without switching repos.

## Non-goals
- No change to the per-repo Pull requests screen beyond the shared card it already uses.
- No change to merge approval rules: Approve still records approval for the pinned head, per repo.
- No new actions. All projects gains the existing ones; it invents none.
- Failure even if it works: an All projects card that differs from the per-repo card in anything but the repo chip.

## Decisions
1. **Decision queue, not a jump list (owner).** Every action on a repo's Pull requests screen works from All projects: Approve, Send back, Chat about this, the pictures button, ticket links and the right-click menu.
2. **One card (owner).** All projects uses the per-repo card unchanged, plus a repo chip naming the repo (for example "docket").
3. **Status always shows (owner).** Conflicts, Mergeable and check results show on the card in every view.
4. **One Refresh (owner).** All projects has one Refresh that refreshes every listed repo. Beside it, one "read Xs ago" shows the oldest read. A repo whose read failed keeps today's "<repo> · Stale · <reason>" line.
5. **Order (owner).** Pull requests waiting on the owner come first, oldest first, across repos. The rest follow, grouped by repo. Pull requests targeting another branch keep their separate section at the end.
6. **Words (agent call, from docket-xg4.16 decision 5).** A mergeable pull request reads "Mergeable", never "Ready", in All projects as everywhere.
7. **Actions act on the card's own repo (agent call).** Every action from an All projects card runs against that pull request's repo, exactly as from that repo's screen. Approve's confirmation names the repo.

## UI states and copy
- Empty: "Nothing waiting in any project." with the Refresh control.
- Loading a repo for the first time: its cards appear when read; the header count covers repos read so far.
- A repo's read failed: today's stale line, above the cards.
- Header: "N waiting · Oldest first", the count pill only when N is above zero (visual system decision 4).

## Acceptance checks
- A window test with two repos shows the same card, actions and badges for a pull request in All projects as on its repo's screen, plus the repo chip. Baseline: today's All projects card has no actions and no Conflicts badge.
- Approve and Send back from an All projects card record against the right repo, in a two-repo fixture.
- The right-click menu opens on All projects cards.
- One Refresh reads every repo; "read Xs ago" shows the oldest.
- Order: waiting first, oldest first across repos; then grouped by repo.
- From outside the code: the owner picks the pictured All projects screen before it builds.

## Verification plan
Window input tests through real rendering for the card, actions, order and refresh. Before and after captures, with made-up data at 658 and 1198 wide, of All projects Pull requests with two repos, one with conflicts.

## Ask-first boundaries
- Any change to approval or merge rules.
- A new action, or removing one from the per-repo screen.
- Moving pull requests out of the decision pane.

## Left to the builder
How the card is shared between the two screens, and where the repo chip sits. The look of the chip and the header comes to the owner as picture options.
