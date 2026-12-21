# docket-tzs: new-machine setup spec

Committed `1613bd57df2ba5bc25fb72f142a18a117df31617` and `28752204fc0c0c02797f2975100d720336037fa7` (owner addition 04cdffbb65f8), followed by `e450312619fb9ea85de7aece442715a41a3513f2` (owner decisions) on `spec/docket-tzs-bootstrap`. Paired updates: `dd4d312bcadaf067b006f36032d6a0f5c25f68a6` atop coordinator publication `3e807c86` without a local race. Regate the new head. My commits change only `docs/specs/bootstrap.md`. The spec separates getting a working window from listing local projects. It includes a role matrix, setup and repair flow, operation-specific window states and the README-only my_mac trial. No install, remote access, child terminals, ticket changes or publication.

## Owner decisions

The coordinator confirmed all eight accepted in docket-q-3569b000cf910f25. Checked numbering and wording against the consolidated answer.

1. Build locally at the desktop's published integration SHA rather than distribute signed releases yet.
2. Use one README checkout script. Have the dotfiles task delegate to it.
3. Check external dependencies by role. Keep the launcher and skills on the project home, not on viewer-only machines.
4. Pair viewer to home first. Authorize reverse access separately for two-way sends.
5. Poll the verified desktop install receipt and automatically build that exact SHA locally.
6. The owner enrolls work_mac once locally. No desktop agent writes.
7. Relaunch open windows with drafts preserved, report failures to the desktop and show both versions on the far tab.
8. Remove only verified installer outputs. Unlink separately. Ask first on personal machines. The owner drives work_mac.

### Paired updates (f960114c3a07)

Owner accepted all four in docket-q-a1219f68ee32ddfe:

1. Declare tested skills and dotfiles revisions per role. Verify the full set including effective launcher prompts and skills before switching. Restore the whole prior generation on failure.
2. No unrelated changes follow.
3. On work_mac check owner-reviewed merged fork equivalents locally. Report “Waiting for fork” until available, then activate automatically.
4. Only docket tasks and prerequisite checks. Never edit hooks or relink shell/config. Hold and report “Waiting for hook update” on guard incompatibility.

## Review notes

Reviewed against `8231333585d7a0eda8b82ee639f8e8f96e7611d2` in this session. No Critical or Important findings to fix or carry forward.

- Standards: spec only, no build files, private machine details or changes to other repos. All six relative link targets exist.
- Spec: all seven Touches rows covered. Checked source and task behavior, M17, one-home rule, final e7x restrictions, jm4/hp6 notes and fk5 final retry rather than the mockup alternative.
- Risk: verified my latest commit changes only the spec. Skills confirmed staged scripts still reference live rules today. Dotfiles confirmed live guard symlinks and exact JSON checks. Added negative acceptance checks for both, including rollback and unchanged shared links. No persistence, wire, shared config or launch changes now. Future tests must cover interrupted installs, existing unmanaged binaries, legacy launchers, stale far responses and separate consent for reverse trust. Reviewed the revised trigger against the desktop install/relaunch order. Added versioned status handling and distinguished automatic repair from manual recovery. No live updater exists yet; acceptance includes offline and superseded updates, revocation, rollback and delayed reporting.

## Follow-up tickets to file after approval

- Docket coordinator: role declarations, whole-set activation and rollback, README and managed cross-platform install/update/remove; build identity and compatibility diagnostics (design review for window changes); post-install receipt and local updater; rollback, status and far-tab version display; joint fresh-account and automatic rollout trial. Keep actual pairing under docket-jm4 and checkout delisting under docket-hp6.
- Dotfiles coordinator: delegate `docket:install` with existing mise, override and skip behavior; isolate tasks and verify guard compatibility, platform prerequisite and user-level scheduler instructions independently of Claude hook setup.
- Skills coordinator: isolated prompt and skill resolution, side-effect-free launcher readiness/capability contract and reproducible install/link/update instructions for home and fork users.

## Final checks

`git diff 8231333585d7a0eda8b82ee639f8e8f96e7611d2...HEAD --check`: exit 0, no output. Clean worktree. Latest commit scope: spec only. “6 link targets and 4 paired decisions checked”. Coordinator change documents remain untouched.

Main checkout `docket check`: valid true, errors [], warnings: docket-8i6 all four children closed; docket-lqi.14, docket-q2i, docket-tn7 and docket-v2q.1 through docket-v2q.5 claimed with nothing running. Commit hook also passed with unrelated ticket warnings. No product gates or live trials for this spec-only brief. Both decision rounds are settled. Implementation, enrollment and empirical platform checks remain separate work.
