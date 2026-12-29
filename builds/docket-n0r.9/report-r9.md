# docket-n0r.9: Settings recapture

Captured: d25465185f52fc12290bf797e4a39fc583af0895 4b4ff26a03a0a10317c02b962ed3ee4d004e59e9

I rebuilt `docket-cli` with `cargo build -p docket-cli --locked` at both commits. I recaptured all 11 PNGs in the [manifest](evidence/manifest.json) in private headless Sway with the original `music-app`, `studio`, and `laptop` fixtures. I kept the original 1600×640 light and 800×640 dark settings.

| Capture | Before vs. previous before | After vs. previous after |
| --- | --- | --- |
| `synced-1600` | Byte-identical | Byte-identical |
| `here-only-1600` | Byte-identical | Byte-identical |
| `disagree-1600` | Byte-identical | Byte-identical |
| `here-only-800` | Byte-identical | Byte-identical |
| `disagree-800` | Byte-identical | Byte-identical |
| `sync-failed-1600` | No before image | Byte-identical |

No image differences. I replaced only the manifest-listed PNGs, keeping their names and the manifest unchanged. No source changes, no push, and no scratch windows remain.
