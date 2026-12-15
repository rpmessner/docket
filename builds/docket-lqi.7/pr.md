## Summary

docket on macOS can now open ticket documents, evidence files and folders safely: the same "never read outside the project folder" rule Linux already had. Before this, every such read on a Mac was refused as unsupported and the window showed a startup warning. Nothing changes on Linux.

```text
crates/docket-platform/src/protected_reads.rs      (macOS)
  open the project folder once and hold it
  for each path part:  refuse absolute paths and ".."; openat(part, no-follow, nonblocking)
  intermediate parts must be folders; the last must be a regular file
  no fallback to opening by full path name

Linux keeps openat2. The "protected reads are unavailable on macOS" startup warning is removed.
```

## Evidence

Nothing to try on this desktop; the result is the hosted Mac job (run 49450523428, this head, which contains the headless fixtures from pull request 169).

| Suite on macos-15 | After pull request 169 | This branch |
| --- | --- | --- |
| Window, offscreen | 302 pass, 30 fail | **314 pass, 21 fail** |
| Platform | 12 pass | 16 pass: all `protected_reads` tests pass on Darwin (symlink escape, FIFO, parent paths, nested reads) |
| Core | 95 pass | 101 pass |
| CLI without the window | 7 fail | 7 fail (unchanged; docket-lqi.22) |

- The one Platform failure is the flaky idle-cost test from file watching (docket-lqi.22), not this slice.
- Linux: `scripts/gate.sh` exits 0 at this head.

**Not verified:**
- Opening a document and an evidence folder by hand in the window on work_mac. That is the owner check for this slice once work_mac has a build with it.
- The guarantee covers what docket reads; it does not cover what an external app does after docket asks it to open a file.

## Merge Danger

**Door:** two-way

**Blast Radius:** small

macOS file reads in the window and CLI go from refused to allowed-beneath-the-project-folder; Linux unchanged.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
