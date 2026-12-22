# Review: docket-nwi.35 (consumer contract v1)

Coordinator t5cg, 2026-12-21. Report: `builds/docket-nwi.35/report.md`, head `4a98dcb98eb8f0d337eebf0a60730d9acb380a7a`.

Accepted.
- **Contract:** `docket contract --json` publishes v1.
- **Installers:** the Linux and paired Mac installers refuse when a consumer is behind, unless `--accept-behind <consumer>` is given, and they still warn.
- **Scheduled updater:** it checks before compiling and again before activating, keeps the running build, and names the consumer.
- **Tests:** they failed first, and drift tests catch an unversioned pickup or key change.
- **Gate:** passed at the head.

Changes protected `scripts/` files, listed in the report. The owner's Approve on the pull request covers them.

Publishing waits: main at 29730edb fails the gate until docket-p9m.19.9 merges. This publishes first after that (owner instruction ea968adfe8e6: urgent).

After merge:
- **Skills (t5c8):** the launcher checks v1 pickups (notably `granted`) and fields, and its installer writes `~/.config/docket/consumer-contract/launcher.json` `{"version":1}`.
- **Dotfiles (t5cb):** the guard hook checks the v1 `guard paths` keys (`projects`, `projects_local`), and its installer writes `guard-hook.json`. Route the Linux `task docket:install` through `python3 scripts/install.py`.
- **Install receipt:** hold it until both declarations are installed on the desktop and the Mac schedulers are updated (rollout steps 3 and 4).
- **docket-e7x.4:** merge main and gate.
- **Follow-up:** a Foreman consumer row when the Foreman runner lands.
