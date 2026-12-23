# Condense footer: recapture on current main

## Summary

Merged `origin/main` without conflicts using the exact requested title, `chore(docket-xg4.42): merge main into feat/docket-xg4.42-footer-condense`. The merge commit is `615ec0cbc2e638a866ffbb1a70e24373faf2e876`. The ticket diff is byte-for-byte identical to the accepted diff. No product edits or push.

Visual change: docket-xg4.42/start-658-dark: Start coordinator and the stalled chip fit alongside the Check-ins icon, `1 running`, and Limit in dark mode.
Visual change: docket-xg4.42/start-658-light: The same one-row Start layout fits in light mode.
Visual change: docket-xg4.42/epic-658-dark: The epic title, coordinator status, Focus, and the stalled chip fit in dark mode.
Visual change: docket-xg4.42/epic-658-light: The same one-row epic layout fits in light mode.
Visual change: docket-xg4.42/epic-900-dark: The stalled chip sits beside Focus instead of covering it.

## Evidence

Captured: 679b574191c8939b34a607dca786712578865c73 615ec0cbc2e638a866ffbb1a70e24373faf2e876

Replaced the ten PNGs and [manifest](evidence/manifest.json) under `evidence/`, keeping all filenames. Both binaries built with `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 … cargo build -p docket-cli --locked`. The unchanged `.pi/capture-footer.py` used private headless Sway, a fictional Atlas repo, and fixture Herdr data. The capture script checked the window's `source_sha` and viewport before cropping. Crops use `+0+747` at 51 px high for Start and `+0+733` at 65 px high for the epic, with no tab bar.

### Pixel differences

`magick compare -metric AE` on the files in `evidence/`:

| Change key | New After vs accepted After | New After vs picked Condense | New Before vs picked Before |
| --- | ---: | ---: | ---: |
| `start-658-dark` | 0 | 0 | 0 |
| `start-658-light` | 0 | 0 | 0 |
| `epic-658-dark` | 0 | 0 | 0 |
| `epic-658-light` | 0 | 0 | 0 |
| `epic-900-dark` | 0 | 0 | 0 |

There are no differing pixels to explain: main changed none of these footer crops. The reference PNGs match the blobs pinned at `26cd26b925423f7c41b7aaaf86a71c0bee5cfc0b`. Each 1198 px control comparison (Start and epic, dark and light) also returned AE 0 between the two freshly built binaries.

## Review notes

- **Standards:** No new findings. Compared `83131006d8cfdb908ba8706aca3f9f0b32d80c18...e3af2e09ce7a2c748e0b8aced269a70985cd621f` with `679b574191c8939b34a607dca786712578865c73...615ec0cbc2e638a866ffbb1a70e24373faf2e876`; the ticket diffs are byte-for-byte identical.
- **Spec:** No open recapture findings. Every requested crop matches the pick. The 900 px crop shows Focus clear of the stalled chip. Round 2's width sweep and keyboard tests were not rerun in this recapture-only round.
- **Risk:** No ticket changes to persistence, wire format, public APIs, shared configuration, or concurrency.
- Both build terminals (`t78d`, `t78j`) and both capture terminals (`t78h`, `t78k`) exited 0. All capture process PIDs exited. No child agents or test sessions. `docket check` returned `valid: true`, no errors, and 29 warnings.
- **Remaining:** Publish owns the final gate per the recapture brief; this round did not run it. The worktree is clean.

## Try it

Open [the 900 px Before](evidence/epic-900-dark-before.png) and [After](evidence/epic-900-dark-after.png). Focus should be fully visible to the left of the stalled chip in After, with all footer controls on one row. No preview unit, URL, database, or browser walkthrough applies to this native recapture. To reproduce the After captures from the build worktree, run `bash .pi/r3/capture-round.sh after .pi/r3/after-docket 615ec0cbc2e638a866ffbb1a70e24373faf2e876`. The script seeds Atlas, captures the footer in private headless Sway, and closes its own processes.
