# Model defaults on the new Projects menu

Merged cached `origin/main` at `ba5498a30834db773d2bd0acc1049355d15c9e12` into the work branch. The merge commit is `419c072f0e2678851212de6044e5deee006618fd`. The **This machine · Model defaults** entry is above the filter on the new 440 px Projects menu. It opens the machine page, not a project's settings. The page, store, CLI, and launcher contract are unchanged from round 2.

## Evidence

Captured: ba5498a30834db773d2bd0acc1049355d15c9e12 419c072f0e2678851212de6044e5deee006618fd

`~/dev/utils/docket/builds/docket-n0r.15/evidence/manifest.json` points to `before-r3-entry-1600.png` and `after-r3-entry-1600.png`. I captured both native builds at 1600×670 in the same light theme, with the same three projects and settings summaries. Both crops are 1600×425. The before shows the merged menu without the machine row. I removed the separate baseline source and target after capture.

Against the picked `entry-1600` mockup at `f67f2906ef16cfc5426a6acec4f284798143fd9c`, the button, width, row position above the filter, two-line project rows, and shortcut hints match. Differences are confined to the animated Building indicator, the rendering of the This machine label, and small text alignment differences in the real project rows. The real menu says **Starts from Production** for harbor-maps; the mockup adds **· Nothing changed**. The merged project menu owns that copy. The machine row is visually separate from the project rows, and the default action does not compete with their hover tools.

I replayed the other seven page captures with the merged build. All seven afters are pixel-identical to round 2, so their before and after files in the manifest are unchanged. The new replay still exercised an actual read-only save failure, draft retention, and a successful retry.

- 54 Projects input tests passed. The new `model_defaults_opens_from_the_entry_above_the_projects_filter` checks placement, click, and Back. `tab_and_enter_open_model_defaults_without_selecting_a_project` checks keyboard access and Escape. Existing Settings, filtering, ordering, pinning, and parking tests passed.
- Workspace Clippy with warnings denied, the platform boundary test, and the text guard passed. The installed guard still refuses non-isolated writes with either owner flag, allows isolated test writes, and leaves show readable. Logs: `/var/tmp/docket-n0r.15-model-build/r3-check.log`, `r3-preflight.log`, `r3-native.log`, and `r3-guard.log`.

## Skills handoff

Use `docket model-defaults show --json` v1, not the raw file at `<docket data>/settings/model-defaults/choices.json`. `next.builds.model.id` is for ordinary unpinned builds. `next.coordinators.model.id` is for new project and global coordinators. Use `next.owner_chat.model.id` or `next.issue_chat.model.id` for the two chat paths. `next.*.model: null` means no permitted fallback; keep the existing wait or refusal. The `saved` fields are preferences, not resolved launch IDs. Keep explicit pins, complex and stuck-review policy, and running-session behavior. Real startup remains the linked skills check (`sk-04s.15`).

## Try it

This is a standalone native window, so there is no browser, HTTP URL, preview unit, database, or browser walkthrough JSON. Launch a disposable preview with `python3 /var/tmp/docket-n0r.15-model-build/preview.py --case everyday`. The script seeds the projects and prints the temporary data directory. Click **Projects → Model defaults**, or open Projects and press **Tab**, then **Enter**. Expect the same three choices, separate from per-project Settings. Close the window to remove the preview data.

The native recording command was:

```sh
python3 /var/tmp/docket-n0r.15-model-build/capture.py after /var/tmp/docket-n0r.15-model-build/docket /var/tmp/docket-n0r.15-model-build/r3-check --exclude entry --video /var/tmp/docket-n0r.15-model-build/r3-check/model-defaults-native-r3.webm
```

It exited 0. The 12-second recording at 800×670 is `~/dev/utils/docket/builds/docket-n0r.15/evidence/model-defaults-native-r3.webm`. No child Pi sessions were started.

## Review notes

- Standards: kept the new menu's rendering, drag state machine, and project shortcuts. The machine entry's keyboard handling runs separately. No Critical or Important findings.
- Spec: compared the branch against the brief base and isolated the round's changes against the merged base. The entry now matches the selected menu and keeps project settings separate. No other pictured state changed. Live launcher adoption and screen-reader behavior were not checked this round.
- Risk: the merge did not touch the feature's store, owner write policy, resolver, or JSON. The installed guard passed against the merged binary with disposable data. No open persistence or wire findings.

## Final gate

Terminal `t8n6` exited 0 on `419c072f0e2678851212de6044e5deee006618fd`. The recorded base is `ba5498a30834db773d2bd0acc1049355d15c9e12`.

```sh
cd ~/dev/utils/docket && timeout 7500 python3 ~/.agents/skills/dispatch/scripts/closeout.py gate docket-n0r.15 --gate-timeout 7200 --gate 'nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh'
```

Output: `check_gate docket-n0r.15: ok` and `gates feat/docket-n0r.15-model-defaults: ok`. The full gate took 1,058 seconds, including 212 seconds waiting for a slot. All steps passed. Record: `~/dev/utils/docket/builds/docket-n0r.15/gates.json`. Log: `/var/tmp/docket-n0r.15-model-build/r3-gate.log`. `docket check` returned valid with no errors. The worktree is clean and no scratch windows remain.
