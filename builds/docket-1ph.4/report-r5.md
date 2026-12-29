# docket-1ph.4 — Captures at `dedd7c9a`

Rebuilt the locked CLI at `dedd7c9a55a8073d0d5a5320777a058c6f14ca1c`. The same fictional records rendered in private Foot/Sway at 40×36 dark and 60×36 light, with the same crops and shared-states collage. Build and capture terminal `t6kn` exited 0.

`magick compare -metric AE OLD NEW null:` returned:

| Manifest row | Different pixels |
| --- | ---: |
| queue | 0 |
| queue-wide | 0 |
| partial | 0 |
| pr-detail | 0 |
| owner-refusal | 0 |
| desktop-handoff | 0 |
| shared-states | 0 |

Replaced only the seven After images named in the manifest and checked that the installed copies match the new captures byte-for-byte. The manifest and its `new` Before cells are unchanged. In `builds/docket-1ph.4/pr.md` I changed only:

```text
Captured: 29730edbf4c0191cd17c404208c147a63857b16d dedd7c9a55a8073d0d5a5320777a058c6f14ca1c
```

The rebuilt `docket pull check-body` checked the assembled seven-row draft against those exact SHAs and exited 0: `{"version":1,"complete":true,"gaps":[]}`. As in round 4, After URLs had a placeholder image commit for this offline body check; publication supplies the real asset pin.

## Try it

From `~/dev/utils/phoneinbox`, run `python3 -B .pi/try-inbox.py --40` in a terminal or in Herdr. The fixture uses temporary records and a fake forge, no database. Down then Enter opens the pictured question full-screen, and Esc returns to its highlighted row. No browser preview, walkthrough or recording applies.

## Review notes

- **Standards:** `git diff --check 3131ee0c..dedd7c9a` passed; no inbox or terminal adapter source changed between capture heads. No source changes or commits in this round.
- **Spec and UX:** No pixels changed in any of the seven rows. Native handset controls were not retested.
- **Risk:** No new API, persistence or concurrency work in this round. The local body check does not fetch remote images.

No merge, push, or full gate run. Publication and its gate remain with the coordinator.
