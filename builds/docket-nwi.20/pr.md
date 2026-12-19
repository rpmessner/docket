## Summary

Tickets: docket-nwi.20
Design: None: nothing a user sees changes.

At Go, docket asks Jev two Choice questions about an opted-in project's ticket: which model it needs and what size it is. Docket stores the answer beside the Go mark, and ranking reads only what is stored. It asks again only if the title or body changes before the ticket starts.

```text
after Go / update / new / triage / check / remote act   (never on capacity or other reads)
  jev::refresh(root, settings, scorer)
    for each open, Go, not-started, non-epic ticket whose text hash has no score
      one POST /v1/systemone {model: jev-1.16.0, questions: {model, size}}  # 5 s total, no retries
      store <git common dir>/docket/jev/<id>  {score, override}
    stop at the first failure       # Go itself never fails
size(record) = override, else pick with confidence ≥ 0.55, else medium on the default builder
```

- **Opt-in:** only through machine settings (`~/.config/docket/config.toml`):

  ```toml
  [jev]
  projects = ["docket"]                # ticket prefixes allowed to send ticket text
  key_file = "<path to your TypeSafe key file>"   # a file holding only the key
  ```

  With no table, an empty list, or a missing or empty key file, docket sends nothing and every ticket ranks medium.
- **Key handling:** the key reaches curl only on stdin. It never appears in argv, logs, records or output.
- **Overrides:** `docket score <id> [--size|--model --reason | --clear]` shows a score or overrides it. An override wins and keeps the score beside it.
- **Capacity:** `docket capacity --json` gains an optional `scores` map.
- **Model pin:** the pinned `jev-1.16.0` is TypeSafe's first long-supported release, with a guaranteed 24 months (nwi.2). A reply naming any other model is rejected.

## Evidence

- **Core acceptance:** 11 tests with the fake scorer:
  - no opt-in or no key means no request and medium;
  - one request at Go, none on repeat, one after a body edit, none after start;
  - an override wins and survives a rescore;
  - Jev being down keeps Go and ranks the ticket medium;
  - records outlive close.

  Five deliberate breaks to the code each failed exactly one test.
- **CLI end-to-end:** the real binary runs with a recording `curl` on PATH, and nothing reaches TypeSafe.
  - The key appears only in curl's stdin.
  - With a curl that sleeps 30 s, `go` returns in about 5 s with Go saved.
- **Not verified:**
  - No live TypeSafe call was made; that's the owner's step after install. The reply shape follows the SDK 0.6.0 types.
  - The window's Go hooks weren't run end to end, because the guard refuses a scripted owner Go. They share the `after_write` path the CLI tests cover.
- **Gate:** the full gate is recorded with closeout.

## Merge Danger

**Door:** two-way

**Blast Radius:** opt-in only

- **Nothing changes until you opt in:** with no `[jev]` table, nothing is sent.
- **The first opt-in scores the backlog:** the next trigger sends one request per approved open ticket.
- **Possible delay at Go:** a CLI Go can wait up to about 12 s in the worst case, a 7 s lock wait plus a 5 s request. The window never waits.
- **Not yet used for ranking:** no command reads the score into ranking yet. That wiring lands with the nwi slice that ranks on read.

🤖 Generated with [Claude Code](https://claude.com/claude-code)
