# docket-euh.1: Screenshot recapture

Captured: d25465185f52fc12290bf797e4a39fc583af0895 98d69e58fe3014b6073069f03c3a2e9885162ded

Built both commits and recaptured all 16 PNGs in `evidence/manifest.json`. The capture used private headless Sway, the original harbour fixture and crops, and 1× rendering at 1600 px light or 800 px dark, as named in the manifest. The filenames and manifest are unchanged.

| Plate | Before vs. old: pixels changed | After vs. old: pixels changed |
| --- | ---: | ---: |
| List, 1600 light | 0 | 0 |
| Graph, 1600 light | 0 | 0 |
| Backlog, 1600 light | 0 | 0 |
| Review, 1600 light | 0 | 0 |
| Settings, 1600 light | 0 | 0 |
| Results, 1600 light | 0 | 0 |
| List, 800 dark | 0 | 0 |
| Greyscale details | 0 | 0 |

ImageMagick `compare -fuzz 0 -metric AE` returned zero for every new PNG against its old counterpart. The first replay showed `Age 16d` instead of `Age 15d` on the four List images because a day had elapsed. I moved the example tickets’ creation date forward one day in the scratch fixture and replayed both sides. No pixel differences remain.

No code changed. No capture process or scratch window remains. Nothing was pushed.
