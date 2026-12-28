# docket-n0r.10: Screenshot recapture

Captured: d25465185f52fc12290bf797e4a39fc583af0895 374d73f790782c0b804142f4dfbdcaa6586c29dd

Built both commits with `cargo build -p docket-cli --locked`. Recaptured all six pairs in private headless Sway with the same 1200×1010 output, crops, light theme, and made-up projects. Replaced the twelve PNGs in [evidence](evidence/) under their original filenames. `manifest.json` is unchanged byte for byte.

ImageMagick `compare -metric AE -fuzz 0%` found no differences from the previous round:

| Frame | Before: changed pixels | After: changed pixels |
| --- | ---: | ---: |
| `not-moved-1600` | 0 | 0 |
| `before-after-1600` | 0 | 0 |
| `difference-1600` | 0 | 0 |
| `unreadable-type-1600` | 0 | 0 |
| `moved-return-1600` | 0 | 0 |
| `moved-last-1600` | 0 | 0 |

The base is the head's second parent. The merge did not touch the application sources or Cargo manifests. No code was changed or pushed, and all capture processes exited. The full test gate was outside this recapture.
