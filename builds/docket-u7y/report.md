# docket-u7y · Shared Before mockups

I recommend **Grid**. It shows which picture changes before you open the viewer. **Focus** gives each preview more room at 658, but you have to switch tabs to see another option. Both keep previewing separate from picking one proposal.

Static HTML/SVG mockups, not product captures. Folder: `~/dev/utils/docket-designround/.pi/design/docket-u7y/`. Local prerequisite merge: `1181540d37eaa67b01a6e0c94213e081f6c97b79`. The throwaway renderer and captures stayed under `.pi/design/`. Only the coordinator published PNGs, at `ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44`.

## UI views

In both options, card shows three forecasts and three chart styles. Single shows the frame after switching from Line to Bars. Paired keeps North Pier, date, hours, values, dimensions and rendering path identical across both sides. Missing shows visibility with no Before: the card says “No Before”, Paired is unavailable and the viewer explains why. The other two changes have one shared Before each. Each width has its own change name so the current viewer won't present different widths as a pair.

### Grid

One column per option; the viewer uses thumbnail buttons. Changes: card-658, card-1198, single-658, single-1198, paired-658, paired-1198, missing-658, missing-1198.

Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/card-658/grid.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/card-1198/grid.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/single-658/grid.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/single-1198/grid.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/paired-658/grid.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/paired-1198/grid.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/missing-658/grid.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/missing-1198/grid.png?raw=true

### Focus

Preview tabs change the After column beside a fixed Before. Single has a separate “Show shared Before” button. Changes: card-658, card-1198, single-658, single-1198, paired-658, paired-1198, missing-658, missing-1198.

Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/card-658/focus.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/card-1198/focus.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/single-658/focus.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/single-1198/focus.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/paired-658/focus.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/paired-1198/focus.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/missing-658/focus.png?raw=true
Image: https://github.com/rpmessner/docket/blob/ed4a82ded081e8de5cebc7e055f1e3b8b96c1b44/docket-u7y/missing-1198/focus.png?raw=true

## Review against ac369711bf5d6f4cc193fd97e8a1815656ed47bd

- Standards: no blocking findings. Tracked diff is the required bvh merge only. The mockups use the default theme palette and bundled Geist. No protected file edits.
- Spec: all four views at both widths for both options. Removed redundant size labels from the toolbar and checked wrapped captions. Minor tradeoff: Grid's narrow previews show shapes better than tiny axis labels; open a preview for detail. Focus hides the other Afters until selected. No critical or important findings open.
- Risk: no new persistence, wire, API, shared config or concurrency changes. Matching dimensions alone cannot prove identical data. The real build still needs filing guidance, named sides, legacy compatibility and switch tests after the owner picks. Static frames do not verify interaction or loading and retry behavior.

## Final checks

`nice -n 19 node .pi/design/capture.mjs` completed offscreen without layout overflow. Reviewed the captures. All 16 PNGs distinct, 658×900 or 1198×900, 16/16 byte-identical to the pinned assets. `git diff --check` clean. `docket check`: valid, no errors, 32 warnings. No product build, Rust tests, live preview or scratch terminals in this design round.
