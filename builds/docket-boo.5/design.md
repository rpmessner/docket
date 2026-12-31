# Home lanes: pick cards or a ledger

Both options keep the chosen layout B: Stuck first, then Building, Finishing up, On deck and Blocked. They keep the Board tab, List, Graph, Timeline, Backlog and Decisions in place for this round. The pictures use the native Docket window and three made-up projects: Atlas, Inkwell and Voyager.

## A. Four equal lanes with ticket cards

Scan project and ticket number first, then title and reason. Each card has its own border. All four lanes get the same width. Blocked uses the same weight for every group, with explicit counts such as `3 held`.

## B. A title-first ledger with more room for Blocked

Scan titles and queue places first. Rules separate the ticket rows. Blocked gets a wider lane at 1600 px, and a shaded `Waiting for you` group separates your decisions from outside waits. The cause links and count disclosures are still separate controls.

## Before and after

| Change | Current Board | A | B |
| --- | --- | --- | --- |
| `docket-boo.5/lane-order` · Put all projects in the same lanes and lift Stuck above them. Show five tickets in each busy work lane before `Show 1 more`. | [Board](design/before-board.png) | [Cards](design/a-busy.png) | [Ledger](design/b-busy.png) |
| `docket-boo.5/card-detail` · Show whole ticket numbers, known facts and a terminal button only on rows marked live. Drop redundant project labels in a single project. | [Atlas on the Board](design/before-atlas.png) | [Atlas cards](design/a-atlas.png) | [Atlas ledger](design/b-atlas.png) |
| `docket-boo.5/start-order` · Put `Starting` first, then machine-wide places. Atlas keeps places 1 and 4 rather than renumbering. Show the approval link and leave places out until the order is known. | [Board](design/before-board.png) | [Busy](design/a-busy.png), [order pending](design/a-order.png) | [Busy](design/b-busy.png), [order pending](design/b-order.png) |
| `docket-boo.5/blocked-causes` · Group by cause, put your decisions first, and open the affected tickets under the count. A cause that is itself Stuck says so. | [Board](design/before-board.png) | [Cause opened](design/a-expanded.png) | [Cause opened](design/b-expanded.png) |
| `docket-boo.5/responsive-lanes` · Put Blocked below On deck at 1130 px and stack the lanes as rows at 700 px. The PNGs stay 1600 px wide so the window sizes compare directly. | [1130 px](design/before-normal.png), [700 px](design/before-narrow.png) | [1130 px](design/a-normal.png), [700 px](design/a-narrow.png) | [1130 px](design/b-normal.png), [700 px](design/b-narrow.png) |
| `docket-boo.5/empty-lanes` · Hide Stuck when empty. Say why On deck is empty and link to approvals when there are any. | No Home counterpart; [Board reference](design/before-board.png) | [Quiet](design/a-quiet.png), [nothing blocked](design/a-clear.png) | [Quiet](design/b-quiet.png), [nothing blocked](design/b-clear.png) |
| `docket-boo.5/read-states` · Show a first-read skeleton, a no-tickets message or a warning above the lanes. The content and warning placement are shared. | No Home counterpart; [Board reference](design/before-board.png) | Same messages and placement as B | [First read](design/state-first-read.png), [no tickets](design/state-no-tickets.png), [Herdr unavailable](design/state-herdr.png), [GitHub unavailable](design/state-github.png), [one project unreadable](design/state-project.png) |

## Recommendation

Pick **B**. It puts queue places beside titles rather than inside project metadata. In the busy picture it fits the same five rows in less vertical space. The shaded `Waiting for you` group makes it easier to tell what you can act on without reading every blocker. A is better if you usually look for a project or ticket number before the title. If you pick B, keep A's explicit `N held` labels: a bare number beside a chevron is easy to mistake for a rank.

## What you can check now

Open the two busy pictures first. Then compare the normal-width pictures: both show the Blocked count before scrolling, but the causes continue below the fold. The narrow pictures show the single-column layout; they need scrolling to reach later lanes.

These are design probes, not the Home feature. The old Board and the prototypes use the same invented ticket names. The Home reasons, ranks and failure cases are fixture values, not reads from live services. In B I clicked `Show 1 more` and the blocker count in the private Sway session; the [result](design/b-expanded-and-more.png) shows both lists open. Exact Decision targets, terminal launching, Copy number, keyboard coverage and live data are not verified. The shell footer is unchanged, so its counts in the simulated outage and empty states are not Home counts. The final dark-theme comparison is for the implementation round.
