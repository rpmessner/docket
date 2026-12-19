## Summary

Tickets: docket-vkc
Design: None: nothing a user sees changes.

Docket can read the TypeSafe (Jev) key from 1Password, so a machine that keeps the key there needs no key file.

```toml
[jev]
projects = ["docket"]
key_ref = "op://<vault>/<item>/<field>"   # instead of key_file; set one, not both
```

```text
after a write in an opted-in repo
  key_ref set → op read --no-newline <ref>     # null stdin; stderr dropped; no account flags
                inside the 5 s Jev budget       # the request gets 5 s minus op's time
  success → kept for the process
  failure → nothing sent, ticket ranks medium, Go succeeds; the next action asks op again
key_ref and key_file both set → settings error, nothing read or sent
```

## Evidence

- **CLI tests** run the real binary with a fake `op` first on PATH and a recording `curl`, with no live 1Password or TypeSafe call. 11 pass, covering:
  - a reference supplies the key with no key file;
  - a failing `op` sends nothing, and no key reaches stdout or stderr;
  - a hanging `op` doesn't hold Go past the deadline;
  - both sources set is refused before `op` runs;
  - no `op` call without the opt-in;
  - a failed read is asked again by a later action, which scores once.
- **Core tests:** 13 pass. The platform `op` and bounded-wait tests: 10 pass.
- **Not verified:** nothing ran against live 1Password. That's your step after install.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** opt-in only

- **Nothing changes until you set `key_ref`.** `key_file` works as before.
- **Unlock prompts:** while 1Password is locked, each scoring action asks `op` once, which may show 1Password's unlock prompt.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
