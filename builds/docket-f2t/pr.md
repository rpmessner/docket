## Summary

Tickets: docket-f2t
Design: None: nothing a user sees changes.

A new command copies foreman's project registry into docket's, so a machine can stop depending on foreman before docket-m5x removes the fallback.

```text
docket registry adopt
  foreman.toml        -> projects.toml        (copied, or skipped if it exists)
  foreman.local.toml  -> projects.local.toml  (copied, or skipped if it exists)
  neither source      -> says so, exits 0
```

It never parses, edits or removes foreman's files, and never overwrites a docket file.

## Try it

`docket registry adopt` on this machine: it reports both files skipped, because docket's registry already exists.

## Evidence

- **Before:** the CLI test failed with `unknown command 'registry'`.
  **After:** 18 tests pass, covering both sources, only the shared one, neither, an existing destination (left byte-for-byte) and help.
- Mutation: letting it overwrite fails the test (`# from Foreman` replaced `# already in Docket`).
- A pseudo-terminal run printed `Copied foreman.toml to projects.toml.`; a rerun reported both skips. Source bytes, CRLF line endings and a dangling destination link were left untouched.
- Gate `nice -n 19 env CARGO_BUILD_JOBS=3 RUST_TEST_THREADS=3 scripts/gate.sh` exit 0 at c57b8e8e on base 7eb28887.

## Merge Danger

**Door:** two-way

**Blast Radius:** CLI

A new command only. Merge before docket-m5x (#431), which removes the fallback reader this command replaces.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
