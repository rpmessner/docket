# docket-p9m.22 design round

I recommend **B. Separate groups**. Keep the two approval cards first and show the other open pull requests below. No approval rule changes, and no product change was published.

## Options and counts

- **Before:** The two approvable pull requests are visible, and the two GitHub-only pull requests are absent. The header shows **2 waiting**. This recreates the current decision-only membership with native Docket cards and no Review desk chrome.
- **A. One list:** Show all four cards oldest first, with a reason and **Open on GitHub** in the action row instead of Approve on the two GitHub-only cards. The header shows **2 waiting · 4 open on GitHub**. The GitHub-only cards do not count toward Needs you.
- **B. Separate groups:** Keep the approval cards together and show compact cards below in the existing **Other target branches** and **Managed on GitHub** sections. The header also shows **2 waiting · 4 open on GitHub**. The GitHub-only cards do not count toward Needs you.

Both options show the title and the branch pointing to its actual target. One row says "Not opened by docket." The other says "Targets main, not the work branch (work/atlas)." Neither shows Approve. B makes the divide between Docket and GitHub clearer, but an inline **Record** button would blur that distinction. Keep recording out of this list and out of this build.

## Why #416 was missing

The Pull requests route the owner uses is a decision-only list. `view/needs_you/rows.rs::decisions` calls `pulls.rs::Feed::ledger_pulls`, which filters on `cache.waiting(pull)`. `pulls/decision.rs::Pull::waiting` excludes both `Unrecorded` and `OtherTarget`. At the pinned base, `pulls/view.rs::grouped_pull_cards` and `combined_pulls` already render those scopes, but this route does not call either of those lists. Given the ticket's `unrecorded` result for #416, that route omits it even if GitHub supplied the row. I did not query the live repo to verify the window's cache at the time of the incident. In the existing grouping, an unrecorded row targeting `main` is classified `Unrecorded` first, so the displayed reason should not hide the actual target.

`Store::allows_pull` is approval preflight, not the decision-list filter. It and the `Rules::is_epic_close` exception stay unchanged. A follow-up can reuse the cached rows, scope and section presentation. The new work is to give the owner's Pull requests route a listing that does not use `waiting` as its inclusion rule while keeping `waiting` for the Needs you count. Leave the general decision queue alone.

## Coordinator process recommendation

**Refuse bare coordinator PR creation outside `closeout.py publish` for Docket-managed work.** Send the coordinator through publish, which checks the intended base and records the publish step against the URL and head. `Store` separately recognizes a ticket-named branch or an explicitly recorded URL. Automatically recording every out-of-band PR would grant that recognition without the publish route and would not fix a wrong target. Keep human-created or deliberately GitHub-managed PRs visible without Approve. If a human wants to adopt one, use the existing explicit record path and the normal target checks. This round implements neither the refusal nor recording.

## UX critique

| Lens | A. One list | B. Separate groups |
|---|---|---|
| Hierarchy | Minor: the second approval falls below an informational card. The filled Approve and outlined GitHub button distinguish the actions, but you still have to scan past #82. If approvals should come first, pick B rather than claiming oldest-first and moving only some cards. | Pass: the filled Approve buttons are together. The labels announce why the next rows look different. |
| Composition | Minor at 1198: the title and reason are far apart. Keep the reason beside its link in the action row, but cap the note's blank span by left-aligning it in the row if wider test data makes it hard to associate. At 658 the pair holds together. | Pass: the title, branch and reason sit on the same left edge. A divider and group label separate the cards by purpose without another tab (law of proximity). |
| Typography | Pass for the fixture: the 13 px titles and smaller metadata match the ordinary cards. The requirement chip wraps whole at 658. | Pass: both reasons fit, and the sections use the existing list typography. |
| Color | Pass for new controls and text. Muted reason text on the card measures 6.91:1 dark and 5.90:1 light. | Pass: the same reason colors, 6.98:1 dark and 6.73:1 light for link text on the card. The outlined link edge measures 3.02:1 dark and 3.22:1 light. Words and button shapes distinguish actions without relying on hue. |
| Information density | Minor: the full card shape reserves the approval-card rhythm for rows with nothing to approve. That buys one easy-to-scan list, but adds height ahead of #83. | Minor: the GitHub groups may be below the fold on a longer queue. Keep **4 open on GitHub** in the header and use compact cards; verify a longer list in the product round. |
| Affordance | Pass at rest: the GitHub-only cards have one clear secondary button and no disabled Approve. | Pass at rest: each compact row has its own labeled GitHub button, not a hover-only action or a clickable heading. |

I aligned the count row height so the first card does not move between Before, A, and B. Brand lens skipped: no mood, voice, or token brief. Keyboard focus, live clicks, longer lists, macOS, and real remotes were not part of the capture round.

## Evidence

Design pack: `builds/docket-p9m.22/evidence/design-pack.md` in the main checkout. Capture folder: `~/dev/utils/docket-p9m.22-open-prs/.pi/design/docket-p9m.22`. Local `inline.png` maps to published `one-list.png`; local `grouped.png` maps to `separate-groups.png`.

1198 dark, Before (1198 × 431).
Image: https://github.com/rpmessner/docket/blob/0a8d7ad61d4393c280fc921116e71f6c8bbbdb5b/docket-p9m.22/list-1198-dark/before.png?raw=true

1198 dark, A. One list (1198 × 727).
Image: https://github.com/rpmessner/docket/blob/0a8d7ad61d4393c280fc921116e71f6c8bbbdb5b/docket-p9m.22/list-1198-dark/one-list.png?raw=true

1198 dark, B. Separate groups (1198 × 709).
Image: https://github.com/rpmessner/docket/blob/0a8d7ad61d4393c280fc921116e71f6c8bbbdb5b/docket-p9m.22/list-1198-dark/separate-groups.png?raw=true

658 light, Before (658 × 457).
Image: https://github.com/rpmessner/docket/blob/0a8d7ad61d4393c280fc921116e71f6c8bbbdb5b/docket-p9m.22/list-658-light/before.png?raw=true

658 light, A. One list (658 × 753).
Image: https://github.com/rpmessner/docket/blob/0a8d7ad61d4393c280fc921116e71f6c8bbbdb5b/docket-p9m.22/list-658-light/one-list.png?raw=true

658 light, B. Separate groups (658 × 735).
Image: https://github.com/rpmessner/docket/blob/0a8d7ad61d4393c280fc921116e71f6c8bbbdb5b/docket-p9m.22/list-658-light/separate-groups.png?raw=true

Private headless Sway rendered the actual GPUI components with no owner config or repos. I inspected all six final images at full size and compared SHA-256 digests with the six blobs at the pinned `pr-assets` commit. All six were byte-identical. No scratch windows or Sway process remain. The owner desktop was not used. Capture/build terminals `t64z`, `t657`, `t659`, `t65b`, `t65d`, and `t65g` all exited. No test agents ran.

## Review against 29730edbf4c0

- **Standards:** No Critical or Important findings. Fixed the compiler's redundant `Render` import warning before the final capture. The throwaway module reuses existing cards, controls and theme colors. It adds no lint exception or state transition.
- **Spec:** No Critical or Important findings. Four rows in each option, exactly two with Approve, two GitHub links for the new rows, two viewport/theme states and a two-card Before in each. No Review desk, tabs or Record action in the pictures. Declined to judge live click behavior for the static design round.
- **Risk:** No persistence, wire format, public API, shared config or concurrency changes. The prototype launch is gated on `DOCKET_P9M22_PICTURES` and uses an in-memory `Shell` with no model, checkout or journal. The capture helper uses a disposable home and its own Sway and Wayland sockets. It stops only the processes it launches.

## Commit and verification

Throwaway HEAD: `3d0c78265fc54fd7568873631b8d6e0c09f5d184`. The final source was built and captured with these commands before the commit; the indexed changes matched the captured code:

```sh
nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build -p docket-cli --locked --offline
python3 crates/docket-window/src/pulls/view/open_prs_prototype_capture.py
/usr/sbin/mise exec -- cargo fmt --all --check
git diff --check 29730edbf4c0191cd17c404208c147a63857b16d...HEAD
```

Build and capture exited 0. Format and diff checks reported no errors. `docket check` in the main checkout returned `valid: true` with unrelated existing ticket warnings. No `closeout.py gate` or product tests were run: the design brief explicitly says no gate, and the branch is for retirement, not publication.

Remaining work: the owner picks the layout. A later product build can implement the chosen list and test against a controlled forge fixture. No preview or Try it for a mockups-only round.
