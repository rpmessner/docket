# docket-dnc.32 — owner role

Branch `refactor/docket-dnc.32-owner-role`, clean, not pushed. Both commit hooks reported valid.

- `41d8a86647ce7a873c828f6a2fa0c2d8333b86c8` — `Role::Owner`, `Option<Role>` for caller assertions, `OwnerOnly`, `--owner` for go, build-limit, answer and reopen. Help, skill, output, AGENTS and both specs now use the role. Go marks serialize the role. Added compatibility and reappearance tests.
- `2d3a5be2112e0fe15ffbd2ed371c58486f24bb84` — optional top-level `owner_name` in the window config. Defaults to the owner / Owner for absent or blank values. Only waiting cards, the go control and the build-limit indicator use it.

## Review against 218dccf4b159bd9d0b4c4b9202ad5aca85a19f1b

Standards: `git diff --check` clean. No changes to protected files or history. Existing question transition table retained, refusal renamed. No separate protected text guard needed: `tests/read.rs` runs the Python contract under the workspace gate.

Spec: only four case-insensitive grep hits in the requested scope. `crates/docket-cli/src/args.rs:136` recognizes the hidden flag only for commands advertising `--owner`; `crates/docket-core/src/codec.rs:164` accepts the old actor; `crates/docket-cli/tests/commands.py:65,84` supply the old flag and ticket fixture. The test allows each exact fragment once, not the whole files.

Risk: role remains an assertion, not authentication. Upgrade old strict readers before writing new go marks: old binaries do not know `by: owner`. New readers normalize in memory and only persist on that ticket's next write. No bulk migration. CLI alias warns once on stderr, not stdout; option values such as literal answer text are not translated. Rust callers of the old boolean APIs must pass an optional role.

## Verification

- Red first: next-write test saw old `by` retained; alias test saw empty stderr; reappearance test caught `docs/specs/docket.design.md`. All green after changes. First scratch answer test sent answer/reopen notices back to this build terminal via inherited HC_TERMINAL_ID. The fixture now removes it and excludes hc from PATH. No real question or mark changed.
- Installed `docket check` valid here. New binary `check` valid here and read-only in docket main, skills, dotfiles and music/form-engine.
- Initial verbose build label wrapped the footer and broke pointer tests. Shortened it and verified all 97 window tests. Replaced disallowed fixture write with the existing file fixture pattern. Final `scripts/gate.sh` exit 0 including workspace tests, clippy, deny and guards. Tail:

```text
advisories ok, bans ok, licenses ok, sources ok
…
test tests::platform_names_stay_in_platform ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
text guard ok (206 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.229s

OK
```

Silent workspace 15, isolated scratch repo/runtime, stub hc for the window. Verified UI PID and repo before driving. Inspected `evidence/{before,after,named}-{question,go-limits}.png` (named uses Alex). Window PIDs 3254668, 3272555 and 3295712 closed. Hyprland client and `/proc` recheck: no docket client with `/tmp/dnc32.E2d7Xlfc/run`; only pre-existing PID 3240267 on workspace 11 with normal runtime.

## Outside callers (read-only)

No literal `--ryan` calls in either tree, including hooks. Paths with personal approval/decision language to review:

- `~/dev/utils/skills/skills/dispatch/SKILL.md:113,141-142`, `~/dev/utils/skills/skills/foreman/SKILL.md:100`, `~/dev/utils/skills/skills/flow/SKILL.md:53`, `~/dev/utils/skills/README.md:18` (coordinator and PR approval instructions).
- `~/dev/dotfiles/agents/README.md:14-25` (Docket merge hook enablement), `~/dev/dotfiles/docs/specs/herdr-workspace.md:98` (answers). `~/dev/dotfiles/AGENTS.md:3,53,69-71` mentions both, but the personal reference describes the dotfiles, not a Docket role. No edits suggested there. Historical tickets and build reports excluded from update suggestions.
