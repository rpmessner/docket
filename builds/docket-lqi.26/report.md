# docket-lqi.26 — icon design round

## Summary

Recommend **Ticket D**. It pairs the initial with a ticket punch and stays legible at 16 px. The decision is with the owner in docket-q-6238b231028e7bad. No product changes.

Commit a660a81f1cc9f2ef82dfd91fafcdb0aa8bf3bfc0 on design/docket-lqi.26-icon adds only `builds/docket-lqi.26/render.py`, including original vector artwork. Design pack and six sheets: `~/dev/utils/docket/builds/docket-lqi.26/design/`. Source sheets: `~/dev/utils/docket-appicon/.pi/design/docket-lqi.26/`.

## Evidence

Each pair shows macOS Dock/Finder first, Linux launcher second, on light and dark backgrounds. Inspect at 100%.

Ticket D → stub: punched initial, no perforations below 48 px.

Image: https://github.com/rpmessner/docket/blob/a609d56a3a69d059833b5233b4447d970aacabc1/docket-lqi.26/mac/stub.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a609d56a3a69d059833b5233b4447d970aacabc1/docket-lqi.26/linux/stub.png?raw=true

Card file → index: a drawer of work cards.

Image: https://github.com/rpmessner/docket/blob/a609d56a3a69d059833b5233b4447d970aacabc1/docket-lqi.26/mac/index.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a609d56a3a69d059833b5233b4447d970aacabc1/docket-lqi.26/linux/index.png?raw=true

Branch → fork: a forked path inspired by Docket’s branch glyph.

Image: https://github.com/rpmessner/docket/blob/a609d56a3a69d059833b5233b4447d970aacabc1/docket-lqi.26/mac/fork.png?raw=true
Image: https://github.com/rpmessner/docket/blob/a609d56a3a69d059833b5233b4447d970aacabc1/docket-lqi.26/linux/fork.png?raw=true

## Review notes

- Standards: no findings against 1f3b796e. Standalone Python plus rsvg-convert. No generated binaries in the design branch.
- Spec: fixed the initial omission of neighbors at 512 px. All three options show a 64 px Dock, 512/128/32/16 px Finder and 48/32 px launcher. No open design requirements. Card file risks confusion with a file manager; Branch suggests Git alone.
- Risk: no persistence, wire, public API, shared config or concurrency changes. No scratch terminals. No Linux desktop entry found in the checkout.
- Not verified: macOS iconutil, installation, icon cache, or native rendering. These belong to the product round after selection.

## Final checks

Rendered twice; `diff -r` found no differences. All six sheets matched their pinned pr-assets blobs byte for byte. `--export` for each option produced 8 PNGs and 10 iconset files; all 54 dimensions passed. `git diff --check` clean. Main-checkout `docket check`: valid true, errors [], 12 unrelated warnings. No product gate requested.
