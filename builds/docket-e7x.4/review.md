# Review: docket-e7x.4 + docket-e7x.7 (Mac updater build, alias, downgrade)

Coordinator t5cg, 2026-12-22. Report: `builds/docket-e7x.4/report.md`, head `8b093680885b9e17c2ce651e679aec8561be7fa3`.

Accepted, pending the Mac check.
- **e7x.4:**
  - Enrollment records cargo's absolute path, so the LaunchAgent's default PATH reaches the build.
  - A failed build's command and error go to `schedule.err.log`, with secrets redacted.
  - An alias equal to the pinned desktop's name is refused, at enroll and in `--check`.
- **e7x.7:**
  - Before the first managed Mac generation, a target that does not descend from the installed `DocketCommit` is refused, naming both commits. Unreadable history is refused too (`git merge-base --is-ancestor`, replacement objects off). This also holds after a re-enroll.
  - A hand install reports a local `hand install` status, with one recovery line per enrollment. It adds no remote state and never runs the changed CLI.
- **Tests:** 49 updater, 91 script and 35 Mac-script tests pass, and the regressions failed first. The gate passed at the head.
- **Protected files:** all ten are under `scripts/`, so your Approve on the pull request covers them.
- **Overlap:** docket-e7x.6 also edits `scripts/mac/check.sh`. Whichever publishes second merges the other.

Open before publishing:
- The branch was pushed at 8b093680, and the Mac check was requested from work_mac/t28: `scripts/mac/check.sh` with PASS for updater enrollment and the scheduled check-in, plus the native cargo-under-default-PATH probe.
- After the merge, with your OK: revoke and enroll the Mac again under its own name.
