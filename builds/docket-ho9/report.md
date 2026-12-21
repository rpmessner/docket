# docket-ho9: Find a ticket and act on it

Design round only. **Recommend Buttons, numbers shown, Approved on top.** It’s the only set where you can scan for a number and see Move to Backlog immediately after following the step link. The other set saves space at rest but requires revealing the number and opening a menu.

**Today the step link does not open the reader.** `steps.rs:361–424` links the number on both plain and rich steps. `menu/popup.rs:322–330` sends Preview ticket to the same `evidence.rs:308–346` handler. It loads a Markdown evidence page (title, status, priority and body, `evidence.rs:213–253`) into `desk.step_preview`. On narrow layouts it replaces the steps list, on split layouts it occupies the ticket pane (`view/panes.rs:323–334,411–427`). Neither renders approval controls. Both proposals send ticket links to the actual reader. Keep evidence links as previews. Questions need a ticket link too: the current subject is text. Route by project and ID, not by title. `navigation.rs:130,257` refuses bare Pick in Steps and Questions; Work approvals already routes a selection through the ticket finder in `desk.rs:411–417`.

## Where numbers appear today

At `b6527d180fd1ad76ffb6688e7f2aba1f57caf905`. Paths below are relative to `crates/docket-window/src/`; `core/` means `crates/docket-core/src/`. “Yes” means the renderer supplies the number, not that every width can display an arbitrarily long ID. Reader means a direct route from the named item, not a separate lookup.

| Listing | Number and reader route | Source |
|---|---|---|
| Board epic tiles, lane heading, finished summary | No. Tile focuses the epic, heading goes to Graph, finished text is not a link. No epic to number in No epic. | `board.rs:25–74,511–535,580–609`, `overview.rs:387–430`, `core/graph/dashboard.rs:309–334` |
| Board ticket | Usually yes. Metadata tries full, then compact, then ID. A compact slot wait, in-review or turn label can omit it. Card opens reader. | `board.rs:104–132,639–670,706–738`, `core/graph/dashboard.rs:66–94,230–241` |
| List | Yes, second line; parent epic is title only. Row opens ticket, not parent. | `list/view.rs:337–414` |
| Graph | Node and selected heading yes; selecting node opens reader. Epic map tiles, unselected epic heading, Back to and Needs can show just an epic title. Detailed Needs includes blocker ID. These navigate the graph, not the reader. | `graph.rs:529–541,828–833,944–994`, `graph/map.rs:149,270–288`, `graph/map/links.rs:96–111,205–244`, `overview.rs:368` |
| Timeline | Yes; row picks ticket. | `timeline/view.rs:304–363` |
| Backlog | Yes, metadata; title opens reader. Parent epic is plain title only. | `backlog.rs:594–606,638–661` |
| Work approvals: New, awaiting, blocked awaiting | Yes; title opens reader. Parent, closed parent and waiting-on names can omit IDs when titles exist; not links. Batch preview lists IDs. | `go/new.rs:65–92`, `go/view.rs:17–52,594–602,655–674,711–755` |
| Finished epics | Yes, ID and title with finish action, no reader link here. | `go/view.rs:333–350` |
| Approved | Yes, title opens reader. Inherited source includes ID. Blocker names can omit IDs as above. View step opens Steps. | `go/view.rs:457–536`, `go/approved.rs:251` |
| Stalled and separate Blocked rows | Yes, both open reader. Separate Blocked includes blocker label plus available title. | `go/view.rs:65–78,366–444` |
| Your steps | Yes if attached, preview only as above. History shows instruction and outcome without a dedicated ticket number. Embedded trial instructions rely on the containing ticket. | `steps.rs:174–207,339–355,361–424` |
| Questions | Detail shows attached ID or Design for ID unless a pull subject takes precedence. All projects summary omits it. Answered subject can show ID. Summary opens question, not reader. | `questions/cards.rs:289–318,402–439`, `answered.rs:124–134,398` |
| Pull requests | PR number is not ticket ID. Combined and compact summaries have no dedicated ID. Detail shows a plain hint only for an unambiguous match in the first matching source on a readable repo. No ticket reader link. Never guess absent or ambiguous IDs. | `pulls.rs:33–45`, `pulls/view.rs:220–226,334,479,813–823` |
| Reader | Yes, header or Back to ID on documents. Related local tickets show ID and title. | `drawer.rs:166–190,425–449` |
| Other machine | Board, Graph, List, Backlog and reader show IDs; cards open **remote** reader. Work approvals include ID, not a local action link. Step and question cards show attached IDs; remote PR uses read-only PR presentation, no resolved ticket field. No remote Timeline tab. | `machines/view/tickets.rs:15–21,272–277,300–414`, `machines/view/tickets/reader.rs:42–54`, `machines/view.rs:1015–1032`, `machines/view/step_cards.rs:139`, `questions/cards.rs:478–490`, `machines/view/pull_cards.rs:92–96` |

## Where approval and parking actions appear today

Owner actions only. The following are not interchangeable. In particular, the reader does **not** currently use the Approved withdrawal path. See `docs/specs/docket.md:650–655,657–735` (37 concerns coordinator recovery; the approval paragraphs here follow 36).

| Surface | Conditions, locks and Undo | Source |
|---|---|---|
| Reader header and body | Non-document, non-closed: direct Go → Withdraw approval in header; inherited → Approved via ID and Approve separately in body; undecided or Backlog → Approve in header. No Move to Backlog, Approved build-state guard or receipt here. Owner `edit_go` rechecks ticket, grants require proposal, Backlog grant reopens. Clearing reconciles inheritance. | `drawer.rs:132–148,187–200,285–318`, `go.rs:50–74`, `control.rs:465`, `core/repository/store.rs:244–305`, `core/ticket.rs:195` |
| New, needs your decision | Approve only with no proposal gaps. Keep in Backlog remains available. Already deferred, not the legacy Not decided example. Undo via feedback. | `go/new.rs:15–49,75–108`, `go/view.rs:605–640` |
| Awaiting approval incl. blocked/building | Unmarked waiting rows excluding work-bearing epics. Approve if complete, not restricted to ready for a single item. Move to Backlog opens optional reason then Park or cancel, even when approval is missing. Freshly marked row shows Undo then feedback above scroll; park uses separate triage receipt. No Approved build lock on this button. | `core/repository.rs:436–450`, `go/view.rs:186–206,685–709,769–776`, `backlog.rs:275–365,448–507` |
| Approve all ready | Only nonempty ready subset without gaps, preview IDs then Confirm or Cancel. Recheck selection. Undo uses batch receipt. | `go/view.rs:191–200,539–653`, `go.rs:235–296`, `core/repository/write/batch.rs:83–129` |
| Approved disclosure | Starts open. After waiting and stalled, **before** separate Blocked. Includes blocked and stalled, excludes finished epics. Remove Go enabled only for direct approval; may fall back to epic, else park. Inherited shows explanation and disabled Remove Go. Move to Backlog parks even inherited. Both locked for live build or unknown live set. Start refuses busy/locked. Receipt with Undo under disclosure even if collapsed; restoration checks current records and affected builds. No separate withdrawal buttons on Stalled or Blocked summaries. | `go/view.rs:254–274,536`, `go/approved.rs:51–108,139–159,194–254` (`withdrawal_controls`), `go/pickup.rs:142`, `go.rs:78–93,154–180,247–274`, `core/repository/write/withdrawal.rs:31–122,161ff` |
| Backlog | Decided parked rows: Approve directly or Use epic approval when eligible. Incomplete proposal locks grants; clicking asks coordinator instead. A successful change offers Undo. No Move while already parked. | `backlog.rs:129–179,448–507,590–631`, `backlog/notice.rs:72–93,141–177` |
| Timeline | Hover, focus or pick exposes idle controls; Move to Backlog for open tickets, inline reason → Park. Uses triage receipt, not Approved restore. No equivalent live-set lock on Park; live-build check in triage close branch is distinct. Still wanted does not grant approval. | `timeline/triage.rs:304–343`, `backlog.rs:189–250,319–365,520–531`, `core/repository/write/triage.rs:57–112,257–300` |
| Graph | Nonempty unmarked ready subset: This epic, All epics when multiple, or map-wide Approve count. Preview, recheck, batch Undo for eight seconds. | `graph.rs:285–292,586`, `graph/batch.rs:131–177,273–289,328–350`, `core/repository/write/batch.rs:24–55` |
| Other machine / PR | Remote work list and remote reader do not grant local Go. PR Approve is a merge decision, not work approval. | `machines/view.rs:1015–1045`, `machines/view/tickets/reader.rs:42–96`, `pulls/view.rs:908` |

## Design pack

Data: skipped, no table or column change. State: skipped, this round proposes no domain state table or event. Flows: skipped as diagrams because both are skipped. UI: the pictured route is Your steps → ticket number → reader, with an additional Approval click only in the menu set. No new screen. Keep the action on the current project and reuse the appropriate existing locks, reason prompts and receipts. Inherited has no direct mark to remove. Not decided depicts a complete, legacy unmarked ticket. New, parked, closed, unknown-build, incomplete, saving and error cases keep their existing eligibility and feedback (including “Build state unknown” and “Approval not saved”). No new loading, empty or error surfaces. Hide an empty Approved section unless a withdrawal receipt remains.

Offscreen Chromium captures of a throwaway HTML/CSS prototype, **not GPUI screenshots**. Fictional Harbor records. Bundled Geist and Lucide assets, default `theme.rs:54–65,105–109,179–186` colors. Frames juxtapose independent states and cropped listing examples, not a proposed multi-reader layout. Blue selection marks independent hover/focus examples. Numbers apply only where a ticket is known. The sticky jump lands at the first approved row; the top disclosure opens in place.

Folder: `~/dev/utils/docket-findact-round/.pi/design/docket-ho9/`. Pinned by coordinator on `pr-assets` at `ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b`. Each pair below is 658 then 1198.

### Buttons, numbers shown, Approved on top

reader A: Header buttons. Direct, inherited, undecided and building states beside their actions.

Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/reader-658/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/reader-1198/a.png?raw=true

numbers A: Always visible. Muted IDs on the title or metadata line.

Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/numbers-658/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/numbers-1198/a.png?raw=true

approved B: Top disclosure. Collapsed before waiting cards on first visit.

Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/approved-658/b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/approved-1198/b.png?raw=true

### Menu, numbers on hover, Approved stays below

reader B: Approval menu. Closed and open, with all four ticket states.

Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/reader-658/b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/reader-1198/b.png?raw=true

numbers B: Reveal and copy. Hover or select to see the missing number and Copy number.

Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/numbers-658/b.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/numbers-1198/b.png?raw=true

approved A: Sticky jump. Show takes you to the list below waiting cards.

Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/approved-658/a.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ea3387bbbd0787dcd0394f25bcf9d7fbf08adb4b/docket-ho9/approved-1198/a.png?raw=true

## Review and verification

- Standards: base = HEAD, empty three-dot diff, no prototype commits. No tracked code to review. Reviewed ignored captures directly. Fixed low-contrast Approve menu text and made the disclosure visibly outlined at rest. No open standards finding.
- Spec: all twelve requested variants present. Composition and typography: fixed clipped slot text by wrapping the reveal on small cards. Law of proximity: 8 px gaps keep actions beside their state; larger gaps separate examples. Color and hierarchy: state labels accompany color, disabled actions have an explanation. No further visual issues found. Brand lens skipped, no brand guide. Affordance, information density and recognition over recall: severity 3 tradeoff for reader B and numbers B. The menu hides the requested action and hover prevents scanning. These are deliberate comparison options, not equivalent to the ticket’s one-click acceptance check. Choose A/A to satisfy it. No Critical or Important mockup defects left open.
- Risk: no persistence, wire, API, config or concurrency changes. For implementation, do not substitute reader `edit_go` or ordinary triage for receipt-backed Approved withdrawal. Recheck project, stale approvals, live state and Undo on the real paths in a later build. No live behavior claimed.
- Gate: inspected both widths after final render, no unintended horizontal overflow reported. Exact path set, PNG widths and SHA-256 uniqueness: 12/12. `git show <pin>:<path>` matched all 12 captures byte for byte. `git diff --check` clean. Main `docket check`: valid true, errors [], warnings “claimed, nothing running” for docket-4bo.13, docket-lqi.9 and docket-lqi.16. No product build, tests, Rust gate or Try it per design-only brief. No scratch terminals or windows remain; none launched via Herdr.
- Remaining: owner choice, then a separate implementation and verification round. No push, PR, merge or ticket close by this build.
