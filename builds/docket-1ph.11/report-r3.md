# docket-1ph.11: recapture on current main

Captured: 679b574191c8939b34a607dca786712578865c73 c14cfbe4cc515e948df58979869fe902ab12bd1b

## Evidence

Replaced the 12 PNGs and refreshed [the six-key manifest](evidence/manifest.json). Before came from a build of the pinned main tree; After came from the merge commit. The existing `.pi/chat-evidence.py` used the same synthetic Atlas fixture, fake launcher, private headless Sway, 1198×800 dark and 658×800 light. The existing crop script used the same rectangles, writing to staging before replacement. No owner window was opened or driven. All 12 Sway and Docket PIDs exited, and all six launcher logs were empty.

The four supported card crops and both supported top-bar crops matched Before pixel for pixel: the chat action remains, and no notice appears. Unsupported After shows one notice under the top bar and no chat action on the pictured cards.

## Changed pixels versus the accepted round

ImageMagick `magick compare -metric AE` returned 0 with exit 0 for all 12 comparisons. There are no differing pixels to explain. Main did not change any of the six After crops or their Before counterparts. The owner's pick is unchanged.

| Change | After AE | Before AE |
| --- | ---: | ---: |
| `pull-1198-dark` | 0 | 0 |
| `question-1198-dark` | 0 | 0 |
| `pull-658-light` | 0 | 0 |
| `question-658-light` | 0 | 0 |
| `notice-1198-dark` | 0 | 0 |
| `notice-658-light` | 0 | 0 |

## Merge conflict resolution

Kept main's daily warning loop and stamp handling in `crates/docket-cli/src/consumer_contract.rs`. Inside `warning`, only the launcher uses `LauncherDeclaration::read` to get its version; the guard hook still uses `declared`. The only handwritten changes this round resolved the two conflicts. The merge commit has the requested title: `chore(docket-1ph.11): merge main into feat/docket-1ph.11-chat-support`.

- **Before, feature parent:** `ready_go_accepts_only_the_named_launcher_additions` and `ready_go_warns_each_behind_consumer_once_without_changing_stdout`.
- **Before, main parent:** `ready_go_warns_each_behind_consumer_once_without_changing_stdout`, `ready_go_warns_again_on_the_next_local_day`, `ready_go_still_warns_if_the_stamp_cannot_be_written`, and unit test `a_new_declared_problem_warns_immediately_even_on_the_same_day`.
- **After, merged head:** all those test names remain. `ready_go_accepts_only_the_named_launcher_additions` now uses main's shared fixture setup and also asserts the unknown-field warning does not repeat on the same day.

With `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 /usr/sbin/mise exec --`:

- `cargo test -p docket-cli --no-default-features --locked --test contract`: 6 passed, 0 failed.
- `cargo clippy -p docket-cli --no-default-features --all-targets --locked`: passed with `CARGO_BUILD_WARNINGS=deny`.
- `cargo fmt --all --check`: passed.
- `cargo test -p docket-cli --no-default-features --locked --bin docket a_new_declared_problem_warns_immediately_even_on_the_same_day`: 1 passed, 0 failed.
- `cargo build -p docket-cli --locked`: passed for both revisions, using a Git archive of main inside the worktree for the Before build.

## Review notes

- **Standards:** Reviewed from the brief base `3357f7ebe29c6ac73166ee125180968cb61484cd`, separating main's changes from the feature diff against the second parent. The resolution uses the existing reader and main's daily-warning structure. No Critical or Important findings. The staged check against the first parent flagged an inherited Markdown hard break at `builds/docket-p9m.19.15/report.md:29`; the feature diff passes `git diff --check HEAD^2...HEAD`.
- **Spec:** All six accepted visual changes were recaptured with no pixel drift. No window code was changed by the conflict resolution. Supported controls and the no-launch boundary were checked in the synthetic windows; live chat focus and transient retry were not re-exercised this round (see [round 2](report-r2.md)).
- **Risk:** The CLI integration tests cover the two declaration shapes, unknown-field rejection, warning once per day, and unwritable stamps. The unit test covers changed declared versions on the same day. Real Skills installation and macOS rendering were not checked. Skills still needs to write `{"version":1,"executable":"/absolute/path/to/coordinator-start","issue_chat":true}` to `~/.config/docket/consumer-contract/launcher.json`; see the `LauncherDeclaration` docs in `crates/docket-core/src/consumer_contract.rs` for `docket-nwi.47`.

`docket check` in the main checkout returned valid with no errors and 28 warnings. The full publish gate was not run, as directed for this round. Nothing was pushed. No interactive test sessions were started; command terminals `t77v` and `t77z` exited 0.

## Try it

In the build worktree, run:

```sh
python3 .pi/chat-evidence.py .pi/r3/docket-after .pi/r3/try-old 658 unsupported
python3 .pi/chat-evidence.py .pi/r3/docket-after .pi/r3/try-supported 658 supported
```

Open `pull.png` and `question.png` in each output folder. `try-old` shows the notice and hides the chat action; `try-supported` shows the action and no notice. The script seeds the fake Atlas repo and declaration and closes Sway when it exits. Native window only: no preview unit, URL, database, browser walkthrough, or video.
