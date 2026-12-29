# Review: docket-n0r.2

Coordinator t805, 2026-12-25. `report.md`, head `a41e18c6`. Accepted.

- `docket settings show|history|change|preview|save|discard|restore|rule-copy`; every changing command except `rule-copy` needs `--owner` and is in `owner_commands`. Nothing follows settings yet (`follows_settings: false`, `effects.enforced: false`); no verdict, stage or `rules::answer` input changed; `settings_allowed` not added.
- Format version 1, append-only versions with no-clobber create, temp+rename elsewhere; unknown format or template version is unreadable, never guessed.
- Paths all under `$XDG_DATA_HOME/docket` or `$XDG_CONFIG_HOME/docket`, as agreed with the dotfiles guard; `docket guard paths --json` gains `settings` with four paths.
- Contract: `settings` added to `guard_paths_keys` and to the version 1 snapshot without a bump. Accepted: dot-rqr already accepts `settings` at version 1, so no consumer must update; the version tracks consumer updates.
- The five ticket checks each have tests; How to check shown in a temporary HOME.
- Follow-ups recorded: open pull request source, stricter-of-copy merge and unreadable restore on docket-n0r.3; a command to add custom steps on docket-n0r.8; dispatch calling `rule-copy` at build start is skills work (sk-04s).
- Gates: gate.sh ok at a41e18c6. Publish reruns it.
