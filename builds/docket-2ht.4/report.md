# docket-2ht.4 — local updater enrollment

Head `d02dbfca19c0e68fd931b950ebe11793fb17045a` on `feat/docket-2ht.4-enroll`, including integration `4b7b2769d6ce5c3ffbb7db1561d6540d82fead6f`. Enrollment `8a69caf7`, migration `91d10657`, removal `76ff1c15`, ownership checks `81af8216`. Cherry-picked the authorized lint fix `afe326b8` as `d5fc3f92` after clippy failed. Merging #322 brought both grid fixes into the base; no window diff against the new tip. No visual changes, child terminals, real enrollment or live schedule.

## Changes

- `scripts/bootstrap --enroll` asks the local owner at a terminal. `--check` returns nonzero with “Automatic updates not enabled” without a grant. `--revoke` invalidates the worker even if the owner immediately re-enrolls. `--remove` previews, asks, revokes before taking the install lock and removes only unchanged, recorded outputs. A busy install leaves updates revoked and asks for a retry.
- `scripts/enrollment.py` stores a private, versioned registration. The updater checks its token before fetching and under a separate lock at activation. Existing installs stay put until the first verified swap. `scripts/managed.py` checks the reviewed CLI identity, Mac bundle and signature, retains the original pair for rollback and records links, menu and generation receipts. Linux menus name the stable CLI. `scripts/removal.py` checks the same ownership and window locks.

## Evidence and review

- **Standards:** Reviewed against `ac1b6f240e9329a94e3ca6212b2882e5fe418512` and checked the net diff against the merged tip. Reused the updater's Rust transition table, the paired installer lock and the launcher generator. Consolidated repeated backup identity checks. `git diff --check` clean; main-checkout `docket check` valid with an unrelated claim warning.
- **Spec:** Scratch PTYs cover refusal, absent consent despite pairing/install, one-time grant, revoke and re-enroll. The CLI integration fixture exercises cancellation during verification, immediately before swap and at Ready, migration, rollback, collisions, failed builds and removal. A real Linux window-enabled CLI in a scratch home with spaces and `%` generated a stable menu and rolled back to the regular executable. No full installer or polling daemon in this slice.
- **Risk:** Fixed two reproduced gaps: a changed Ready receipt still activated, and an added empty directory was deleted. Receipt hashes and directory modes now participate in verification. Tests also retain changed menus, redirected CLI links and unlisted generations. The Mac fixture checks paired migration and restoration with signing stubbed. No open enrollment-specific critical or important findings from this review.

## Integration and work_mac

`docket-2ht.3` must use `enrollment.grant(update_root())` as the schedule registration, withdraw jobs on absence, and create a fresh worker for a new token. No OS job is installed here. Polling owns desktop authentication and history checks. Window callbacks receive `None` for a restored pre-updater installation. A legacy CLI without `updater identity --json` is refused, not replaced.

Only the owner on work_mac, subject to policy, should try this in a disposable home with a real paired install. Check refusal, enrollment without changing either executable, strict codesign, Finder following both selection and rollback, revoke during a build, then re-enroll and verify confirmed removal preserves edits and leaves no registration. Real launch services, work policy, OS scheduling and fleet rollout were not tested here.

## Final gate

`nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` on the merged head before the desktop reboot: exit 101. The 17 updater checks, managed menu and `far_named_grid` passed. The window suite reported 516 passed, 153 failed across wake, pulls and other tests. The reboot cleared the detailed log; cause unconfirmed. Before syncing, the inherited grid failure was reproduced separately; the remaining deny, lint, guard and Python stages passed separately (12 scripts tests and 29 Mac tests).
