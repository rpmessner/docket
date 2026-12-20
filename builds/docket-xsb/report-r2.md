# docket-xsb: Separate filled question buttons

**Ask for more evidence** and **Not now** each have a rounded outline, neutral fill, and a 6 px gap in light mode on open question cards. The outline matches **Send answer**. `crates/docket-window/src/questions/cards.rs` reuses the Rail secondary button and the existing theme wash. No new token, copy, or response behavior. Dark and set-aside cards retain the old group.

The build extends the pictured local pick to open remote question cards at the coordinator's direction. Include the remote before/after in the PR so the owner can review that extension.

## Evidence

Captured: 9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc 5dde37c7debccf8c2447e7189a48b4b328bdf12c

Full GPUI captures use a made-up harbour-map question. Paths are relative to `~/dev/utils/xsbedge/target/xsb/`.

| View | Before | After |
| --- | --- | --- |
| Local light, 1198 px | `integration-before/light-1198.png` | `integration-after/light-1198.png` |
| Local light, 658 px | `integration-before/light-658.png` | `integration-after/light-658.png` |
| Remote light, 1198 px | `integration-before/remote-light-1198.png` | `integration-after/remote-light-1198.png` |
| Local dark, 1198 px | `integration-before/dark-1198.png` | `integration-after/dark-1198.png` |
| Local dark, 658 px | `integration-before/dark-658.png` | `integration-after/dark-658.png` |
| Remote dark, 1198 px | `integration-before/remote-dark-1198.png` | `integration-after/remote-dark-1198.png` |

- `bash target/xsb/verify.sh integration-after integration-before` exited 0. The two local light button crops differed from the approved pictures by zero pixels. Both buttons measured 3.22:1 against the card in all three light views. Their edge was `#7c7f8c` against `#e5e7ec`, matching **Send answer**. Each dark frame below the generated question ID differed by zero pixels.
- The before run used the integration tip's unchanged renderer plus the new test fixture. `cargo test -p docket-window --locked --lib secondary_actions_at_rest -- --nocapture` exited 101 with two expected failures. Both light tests found card-like edges and a joined gutter instead of the outline and 6 px gap. No dark assertions failed.
- On the merged HEAD, `cargo test -p docket-window --locked --lib card_titles::responses -- --nocapture` passed all five tests, including the local click and keyboard response checks. `crates/docket-window/src/input_tests/card_titles/responses.rs` pins the painted edges, fill, and gap in all six captures.

## Review notes

- **Standards.** Ready. The ticket changes only the card renderer and its rendered tests. The first gate caught an overlong render function and unchecked pixel arithmetic. The follow-up extracts the secondary group and uses saturating image coordinates. No lint suppressions or shared theme changes.
- **Spec.** Ready. The local button crops match the pick at both widths, and the remote fixture shows the agreed extension. Dark and the lone set-aside action use the old render path. The existing labels, ordering, and reply dispatch stay put. No Critical or Important findings remain.
- **Risk.** Not triggered. No changes to persistence, wire formats, public APIs, shared config, or concurrency.
- **UX.** Both actions read as separate targets without hover. By proximity, the 6 px internal gap keeps the pair distinct from **Chat about this**, which sits 8 px away at 658 px. No label wraps or clips. The fills give the secondary pair more weight than **Send answer**, as in the approved pictures. The recommended choice remains the only blue-filled action. No fix proposed outside the pick.
- **Not verified.** Hover and focus were not compared visually. The remote capture used a fixture, not a paired machine. No macOS capture was taken.

## Final gate

Commits: `d2f9c4cd6bd67d0037f8c629b5483a38d8610315` (rendering and tests), `cbbc0874` (lint fixes), `5dde37c7debccf8c2447e7189a48b4b328bdf12c` (merge of integration tip `9d4c274f6ca2c06c0f2a86c626ce7ad56c5a7cfc`). GitHub SSH fetch returned `Permission denied (publickey)`. The shared tracking ref already matched the coordinator's pinned tip, so I merged that commit directly.

The exact gate command recorded for HEAD `5dde37c7debccf8c2447e7189a48b4b328bdf12c` is `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh`. I ran it with `timeout 3600 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-xsb --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'` from `~/dev/utils/docket`. The two closeout script paths in the brief resolve to the same file. Exit 0, with output `check_gate docket-xsb: ok` and `gates feat/docket-xsb-question-borders: ok`. The receipt is `builds/docket-xsb/gates.json` in the ticket checkout. The first run's lint failures are retained in `builds/docket-xsb/gate-fail-1.log` and are fixed on the passing HEAD. `docket check` found no errors and reported unrelated repository warnings.

The branch is clean. No interactive test sessions, live preview, or scratch desktop windows were started. No product work remains. The coordinator owns publication and approval.

## Try it

In the native Docket window, open **Decisions → Questions** on a project with an open question. In light mode, check that both secondary buttons have their own gray fill and the same outline as **Send answer**. Narrow the window to the Decisions pane, then switch to dark and check that the pair remains joined. On a paired machine tab, the remote open card should show the same light treatment.

For a repeatable fixture without touching any real questions, run this from the build worktree and open `light-1198.png`, `light-658.png`, and `remote-light-1198.png` in the printed directory:

```sh
shots=$(mktemp -d)
timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 DOCKET_QUESTION_ACTION_SHOTS="$shots" /usr/sbin/mise exec -- cargo test -p docket-window --locked --lib secondary_actions_at_rest
printf '%s\n' "$shots"
```

The tests seed temporary repositories themselves. No preview unit, URL, database, walkthrough JSON, or recording applies to the native window. The brief specifies no browser checks.
