# docket-n0r.10: Screenshot recapture

Captured: d25465185f52fc12290bf797e4a39fc583af0895 2782b63a50ee5efe4329efe218e5b92af664031f

Built both commits with `cargo build -p docket-cli --locked`. Recaptured all six pairs in private headless Sway using the previous 1200×1010 output, crops, light theme, and made-up projects. Replaced the twelve PNGs in [evidence](evidence/), keeping their filenames and leaving `manifest.json` byte-for-byte unchanged.

Compared each new PNG against the previous round with ImageMagick's absolute error metric (`-metric AE -fuzz 0%`). No differences:

| Frame | Before: changed pixels | After: changed pixels |
| --- | ---: | ---: |
| `not-moved-1600` | 0 | 0 |
| `before-after-1600` | 0 | 0 |
| `difference-1600` | 0 | 0 |
| `unreadable-type-1600` | 0 | 0 |
| `moved-return-1600` | 0 | 0 |
| `moved-last-1600` | 0 | 0 |

The fetched base is newer than the head's main parent; the difference does not touch Cargo files or crates. No code changed, nothing was pushed, and no scratch windows remain. The full test gate was outside this recapture.
