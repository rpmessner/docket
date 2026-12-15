## Design (before code)
- Keep bare IDs in blocked_by on the waiting ticket only. Local IDs resolve locally. For a different prefix require a unique configured owner. Ambiguity is an error; never choose the first matching foreign prefix. Prefixes must stay unique across machines. Older builds parse the list but reject the checkout with missing blocker.
- Resolve in core at snapshot time, sharing configured target lookup with holds. Load foreign snapshots without recursive resolution or nested blocking locks. Keep local graph membership separate; check walks reachable edges across snapshots. Derive JSON repo metadata, never persist it. Reuse the window's configured checkout refresh and existing ready diff.

| Reachability | Target | Blocks | check |
|---|---|---|---|
| readable unique | closed | no | OK |
| readable unique | any nonclosed | yes | OK |
| readable unique | missing | yes | missing ID |
| unavailable | unknown | yes | unconfigured, unreadable or ambiguous |

Baseline: isolated config with /tmp/sjo/{alpha,beta}, aa-vhl and bb-h89. From alpha `docket dep add aa-vhl bb-h89` exited 2: `/tmp/sjo/alpha/tickets/aa-vhl.md: missing blocker: bb-h89`.

## Evidence

- Red: the core load and CLI add tests both failed with missing blocker. Green: `cargo test -p docket-core -p docket-cli --no-default-features --test foreign --locked`. Covers open, closed, offline, missing ID, duplicate prefix even with a closed target, unreadable ticket, rejected cycle addition, manually planted cycle checked from either repo, unchanged target and all six JSON commands. Final binary on a PTY: show and tree both print `Blocked by: beta · bb-h89`.
- Probe isolation issue: `script -qec` started the default shell, which reset XDG_CONFIG_HOME to the owner's config for read-only show/tree and a diagnostic check on scratch alpha. This unintentionally allowed those commands to consult real configuration. No owner action or write to those repos. Repeated with SHELL=/bin/sh and a config guard. Use that guard for PTY probes.
- `cargo test -p docket-window --locked foreign_blocker` clicks Go → blocked aa-1 → Waiting on bb-1 and verifies checkout beta and selected bb-1 at 658 and 1198. Native workspace 15 silent, private XDG dirs: [658](evidence/658.png), [1198](evidence/1198.png). Both show the repo and target. Scratch PIDs 4190723 and 52946 closed; ps and Hyprland runtime check found no scratch window.
- Scratch alpha aa-vhl had Go but no ready entry while beta bb-h89 was open. With the window running, CLI close in beta produced `pickup: unclaimed` in alpha and exactly one `send --json --if working t99 [docket] ready: aa-vhl` in `/tmp/sjo/hc.log` after settling. No new trigger needed. Reopened beta after closing the first window.
- Merged 44937cd before gate. First gate exposed a local missing-ID diagnostic regression; restored local prefix validation. Final `scripts/gate.sh` exit 0 (`/tmp/sjo/final-gate`):

```
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 6 crates)
text guard ok (380 tests, 0 expectations)
Ran 10 tests in 0.254s
OK
```

`docket check` valid, pre-existing stale Go warning docket-b1n. No cleanup of real marks.

## Review against 16f5d3d

- Standards: checked first-parent changes separately from pbu/lpu. No protected configuration, wake or pickup edits of my own. Shared resolver, one closed-status predicate, no new lifecycle. Existing navigation events handle the repo switch. No new dependency or lint exception.
- Spec: edge only on the waiting ticket; show/tree, board, Go, reader, checks and readiness use derived metadata. No ticket or skills edits beyond the supplied ticket. No publication.
- Risk: bare IDs assume stable prefix ownership. An older build refuses the waiting checkout; a new build with no configured target keeps it readable and blocked. Reads are per-repo snapshots, not a cross-repo transaction. Concurrent edits can create a cycle; check detects it. Foreign lookups read configured snapshots, so large configurations may cost more. A busy foreign write lock fails closed until refresh.

Commits: 342e2d6 ticket; 6e29035 core and CLI; 727e8da integration merge; 2d26106 shared lookup and cycle validation; e56b1af window and click test; cd2e36d docs.

Tickets skill wording: “Run `docket dep add WAITING BLOCKER` in the waiting checkout. BLOCKER can be in another configured repo with a unique prefix. Only a readable closed target clears the edge. Run `docket check` for unresolved IDs or cycles; `docket dep rm WAITING BLOCKER` works offline.”

## Try it

The two scratch repos remain in /tmp/sjo. In a subshell:

```sh
(
export PATH=/tmp/sjo/bin:/home/rpmessner/dev/utils/docket-crossdep/target/debug:/usr/bin XDG_CONFIG_HOME=/tmp/sjo/config
cd /tmp/sjo/alpha || exit 1
docket show aa-vhl
docket ready --go --json  # []
(cd /tmp/sjo/beta && docket close bb-h89 --reason complete)
docket ready --go --json  # aa-vhl, foreign_blockers.bb-h89.status = closed
(cd /tmp/sjo/beta && docket reopen bb-h89)
docket check
)
```
