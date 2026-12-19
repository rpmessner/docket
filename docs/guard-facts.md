# Read-only guard queries

Use the exact argument order below. Both commands return JSON without opening a window. Neither grants permission. Refuse on command failure, malformed output or unknown values.

## `docket pull checkout URL --json`

`{"checkout":"/work/app","reason":"tracked"}` identifies one canonical checkout in `repos` by the pull URL’s GitHub owner and repository, not by the head branch or current directory. This uses the same configured origins as `pull show`, without contacting GitHub, reading receipts or retiring holds.

Otherwise `checkout` is null. Reasons: `watch_only`, `unconfigured`, `ambiguous`, `wrong_pull` or `unavailable`. A successful exit means the query returned a result, not that a checkout exists. Require `tracked` and an absolute path. Still require the separate, unchanged five-field `pull show URL --json` approval and exact live head pin. Never treat a watch receipt as a merge target.

## `docket guard paths --json`

- `git_common`: paths under the Git common directory, including the build-limit and work-branch files.
- `checkout`: legacy record directories under the main checkout.
- `data`: paths under the absolute `data_root` for the current environment. `config` is the absolute user config file.
- `owner_flags`: owner assertion spellings, including the deprecated alias. Keep checking flags even on unrecognized commands.
- `owner_commands`: space-separated command names that accept an owner flag, including `remote act`. Some have non-owner forms too.
- `owner_ui_send`: action names immediately after `ui send` that act as the owner without a flag.

The inventory describes locations, not which writes to allow. Keep the existing checks for scratch roots, links, shell parsing and isolated window sessions. When testing a guard against these facts, use a trusted environment for the XDG paths. A change to the pinned inventory in `crates/docket-cli/tests/guard.rs` needs a guard review.
