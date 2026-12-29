# docket-1ph.4 — Recapture against the new publish base

No product or branch change in this round. The worktree remains clean at `53c7e9335d7597de38e2dd7f20153052a9c42b32`; I did not merge `main` or push. In the main checkout’s `builds/docket-1ph.4/pr.md`, I replaced only the existing Captured line:

```text
Captured: 6ee38e4a65850acb191ccfe78d667acd3f6b8841 53c7e9335d7597de38e2dd7f20153052a9c42b32
```

## Evidence

The exact base binary (`6ee38e4a`) refuses `help inbox` as an unknown command, so there is no Before screen. All seven Before cells remain the approved `new` sentinel; `evidence/manifest.json` was not changed.

Rebuilt After at `53c7e933` and reran the same fixture capture in private Foot/Sway: 40×36 dark and 60×36 light, same crops and shared-states layout. I used `magick compare -metric AE OLD NEW null:` before overwriting each After file named in the manifest:

| Row | Different pixels |
| --- | ---: |
| queue | 0 |
| queue-wide | 0 |
| partial | 0 |
| pr-detail | 0 |
| owner-refusal | 0 |
| desktop-handoff | 0 |
| shared-states | 0 |

No pixel differences to explain. The After paths remain `~/dev/utils/phoneinbox/.pi/design/docket-1ph.4/<row>/after.png`.

I assembled the draft with all seven manifest rows, `new` for each Before, and same-repo commit-shaped placeholder After URLs (the publisher supplies the actual asset pin). This checks the local body contract, not remote image fetching. From the ticket checkout I ran `docket pull check-body <assembled-draft> 6ee38e4a65850acb191ccfe78d667acd3f6b8841 53c7e9335d7597de38e2dd7f20153052a9c42b32 docket-1ph.4 --json` using `.pi/r3-base-target/debug/docket`, built from an archive of the exact new base inside the worktree. Exit 0:

```json
{"version":1,"complete":true,"gaps":[]}
```

The previously installed `docket` rejected all seven `new` cells as `Before: missing`. Publication must use the #504-or-newer executable. The pinned verifier also ran `docket check --json`: `valid: true`, zero errors, 22 warnings. No gate ran in this evidence-only round, per the brief; publish owns its gate.

## Try it

From `~/dev/utils/phoneinbox`, run `python3 -B .pi/try-inbox.py --40` in a terminal or a Herdr terminal. It seeds fictional records and a fake forge, without a database. Down, Enter opens the design question full screen; Esc should return to the same highlighted question. No preview unit, browser URL, walkthrough JSON or recording applies.

## Review notes

- **Standards:** Review against `ee9052dd` found no new source diff since the prior reviewed head: the committed delta from `0777e384` is build documents and a ticket only. This round added no product edits or commits.
- **Spec and UX:** All seven rows retain their layout pixel-for-pixel; the base genuinely has no inbox. The assembled body passes the new-screen rule.
- **Risk:** No new persistence, wire, public API, shared configuration or concurrency change. Remote asset URLs and the native handset were not verified in this round.

No remaining build work; the coordinator owns installation, publication and its gate. Scratch terminals `t61m`, `t61p` and `t61q` exited; no scratch compositor or Docket window remains.
