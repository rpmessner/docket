# docket-1ph.4 — Read-only phone inbox

`docket inbox` opens the local Needs you queue in a terminal. It groups Questions, Your steps and Pull requests; Enter opens a full-screen detail and Esc returns to the same selected item. The details offer no mutation: ordinary items explain that owner access is required, and pictured questions hand off to desktop. Pull details show the URL, full head and review references.

The inbox reads the existing configured local stores and pull policy. It retains confirmed rows on a partial read, invalidates changed detail on refresh, and emits OSC 7501 without repeating the same status. It does not change the desktop window, Herdr, owner records or merge rules. Run it only in terminals whose viewers already have read access to the records.

Design: docket-1ph.4 docket-q-97cc477d9f3e4d5b b6e42ae0d526ac02188d7a667fa1e5493bd5121d3781822334e941cd17037780 Full-screen detail

## Try it

From a terminal, try the merged build with fictional records and no live GitHub reads:

```sh
cd ~/dev/utils/phoneinbox
python3 -B .pi/try-inbox.py --40
```

Or start that command in a Herdr terminal to try it on the phone. You should see four rows. Arrow down once and press Enter: only the pictured question should be on screen, with “Review in Docket on desktop.” Press Esc and check that the same question is still highlighted. Open the step to see “Owner access required,” or the PR to see its full head. Press `r` to refresh or Ctrl+C to exit. The script seeds and removes a temporary Git checkout and fake forge response. No devserve unit, URL, database, browser walkthrough or recording applies to this terminal-only brief. No test terminal is left running.

## Evidence

- Six controlled PTY scenarios passed: queue/detail at 40 and 60 columns, group eligibility and identity on Esc, approved versus unreadable PR receipts, stale detail and partial-to-complete status, compose paste plus Enter with no navigation or record change, and 13-row Unicode detail scrolling. `cargo test --locked -p docket-cli --no-default-features --bin docket --test inbox --test registry` passed; that includes three pure inbox transition tests and the command router regression. The existing CLI pull and receipt regressions and the two boundary tests also passed. A scratch fixture changed a pinned picture from undecodable to readable and confirmed the PR appeared only for the readable evidence.
- Herdr terminal `t5bg`, running the final merged binary on fixture data: opened the design detail at 40 columns, detached and reattached at 60, then Esc returned to the design row. `hc get` reported `app=docket-inbox`, `blocked` and then `idle` after the detached periodic read (~60 seconds); `hc read` showed “Nothing needs you” and “All three groups checked.” Ctrl+C exited 0.
- Final Foot/Sway captures use fictional stores at 40×36 dark and 60×36 light. Rendered frames were checked visually and against expected text; the full head was also checked from the PTY bytes. No before image: this is a new screen.

Captured: b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034 0777e3843d931305e426896f29ee8d20790efbbf

Captures root: `~/dev/utils/phoneinbox/.pi/design/docket-1ph.4/`. Approved mapping, in evidence order:

| Change | File |
| --- | --- |
| `queue` | `queue/after.png` |
| `queue-wide` | `queue-wide/after.png` |
| `partial` | `partial/after.png` |
| `pr-detail` | `pr-detail/after.png` |
| `owner-refusal` | `owner-refusal/after.png` |
| `desktop-handoff` | `desktop-handoff/after.png` |
| `shared-states` | `shared-states/after.png` (loading, complete-empty, total failure, partial with none confirmed; originals in sibling folders) |

### Final gate

From `~/dev/utils/docket`:

```sh
timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-1ph.4 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

The only recorded `--gate` command is `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. Terminal `t5bd` exited 0:

```text
check_gate docket-1ph.4: ok
gates feat/docket-1ph.4-phone-inbox: ok
```

`gates.json` pins base `b6c30477891ab8c4b84c2d69c0cd3ee0dfb21034`, head `0777e3843d931305e426896f29ee8d20790efbbf`, command exit 0. `docket check --json` in the ticket checkout returned `valid: true`, zero errors and 17 existing warnings. `git diff --check` passed and the worktree is clean.

## Review notes

- **Standards — Ready.** Reviewed against the brief's base `ee9052dd` and checked the feature-only diff against the final integration tip `b6c30477`. The first full test run found missing coverage in the CLI catalog route test; the next found the GitHub command in the wrong layer. The platform tripwire also found raw terminal calls in CLI. Fixed the catalog coverage, moved the image command to the forge and the raw descriptor code to `docket-platform`, and reran both boundary tests and the complete gate. The CLI state machine remains separate from platform input and rendering. No open Critical or Important findings.
- **Spec — Ready.** Fixture PTYs cover read-only rows, full-screen details, refresh invalidation, focus retention and incomplete-source status. The UX review found the list and its groups easy to scan (proximity separates group labels and rows). The inverse band and caret make focus legible in light and dark (figure-ground), though it is stronger than the mockup tint. Monospace indentation and balanced head wrapping read clearly at 40 columns. The pinned footer and full-screen view separate controls from detail; no fake touch or write affordance. No brand-token comparison was applicable. No open Critical or Important findings.
- **Risk — Ready.** The load-bearing fact is that the command cannot execute an owner write: the running app accepted compose-like bracketed input without navigation, left the fixture record byte-identical, and rendered control bytes as inert text. The shared verdict helper is a read-only extraction; the ordinary CLI receipt tests and the workspace gate passed unchanged. Forge and OS I/O remain in their existing owners. An unavailable image fetch can yield a partial phone read rather than using a desktop-cached copy; it never weakens eligibility. No open Critical or Important findings.

Not verified: native handset controls, phone notifications, a live forge account or a live desktop/phone side-by-side. The evidence is from fictional stores and a real local Herdr PTY. This build does not prove an owner-only write environment or enable any writes. No remaining in-scope build work.

Product commits: `3f38cde7`, `bfc47547`, `d82296a8`; local integration merges `134a5fef`, `0777e384`. Nothing pushed, no PR opened. Scratch terminals `t577`, `t57j`, `t57m`, `t57s`, `t587`, `t58b`, `t58d`, `t58j`, `t58k`, `t58m`, `t58t`, `t59c`, `t59f`, `t5b4`, `t5b8`, `t5b9`, `t5bd`, `t5bf` and `t5bg` exited. No Pi child sessions or live scratch windows remain.
