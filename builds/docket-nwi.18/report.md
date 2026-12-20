# Builds menu design round: docket-nwi.18

**Recommend Allocation.** It puts Guaranteed and Shared on one line in the usual case, keeps the existing steppers, and makes “all slots busy” and “2 lent” easier to spot. Ledger is the quieter option: two stacked breakdown rows and a footer that reads as one line.

Mockups only. Pack: [evidence/design-pack.md](evidence/design-pack.md). Native PNGs: `~/dev/utils/buildsmenu/.pi/design/docket-nwi.18/`. The coordinator published only the images. Throwaway prototype commit `e2ac44f7b9a8efc55695aa5bc3d49d6e8e51e7ab` is local to the design branch; do not merge it.

## Options and changes

Change order for both options: `full` (all slots busy), `lent` (two slots lent), `panel` (open at Total 8), `crowded` (four projects share three slots), `error` (inline save error with the panel open), `far` (Workshop's own numbers).

### Ledger (`ledger`)

Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/full/ledger.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/lent/ledger.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/panel/ledger.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/crowded/ledger.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/error/ledger.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/far/ledger.png?raw=true

### Allocation (`allocation`)

Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/full/allocation.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/lent/allocation.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/panel/allocation.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/crowded/allocation.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/error/allocation.png?raw=true
Image: https://github.com/rpmessner/docket/blob/d23fbfada26787bc9b6c9166aa8db7ad2ec8f760/docket-nwi.18/far/allocation.png?raw=true

### Identical in both

- Normal footer: `6 running · 1 granted · 3 waiting` and `Builds: 8`.
- Unset title: `Set build limit`.
- Loading: `Running: unknown · Approved work waits for Herdr`.

All three pairs were pixel-identical in scratch. The error line is also unchanged; those pictures are paired because the layout above the error differs.

## UX critique

- **Ledger:** The indented rows scan well vertically, and the divider separates them from the repo controls. The tradeoff is a taller popover and less emphasis on full or lent status when scanning the footer.
- **Allocation:** A recessed strip groups the two read-only numbers without looking like a button. The stronger footer phrase uses weight as well as colour. The normal project list fits at the pictured width. Stack the breakdown rather than shrink its type when names are longer or the panel is narrower.
- **Crowded names:** `Guaranteed: 3` without names is intentional in both mockups. With four projects sharing three slots, showing three names can imply the fourth is excluded; listing all four directly after “Guaranteed: 3” can imply four guarantees. The muted `Shared: 0 · 4 projects share 3 slots` explains the exception. The normal panel still lists all three names. Confirm this exception in the design pick.
- **Copy suggestion only:** Consider `2 slots lent` if `2 lent` is unclear. The pictures keep the ticket's wording.

## Evidence and review

- `timeout 600 nice -n 19 env CARGO_BUILD_JOBS=3 /usr/sbin/mise exec -- cargo build --locked -p docket-cli` and `timeout 180 python3 .pi/menu-capture/capture.py` both exited 0. GPUI rendered at 1198×760 in headless Sway with scratch data; real pointer clicks opened the menu and selected Workshop / atlas. Workshop's existing remote snapshot supplied total 5 and running 3. Its new counts and breakdown were fixture values.
- Inspected all 12 published pictures. Verified their Git blob IDs match the local PNGs at the pinned `pr-assets` commit. Confirmed the scratch window and compositor PIDs exited. No child agent sessions; labelled command terminals (all exited): `t32y`, `t332`, `t337`, `t339`, `t33c`, `t33f`.
- **Standards:** Compared prototype against `793ad20291e89ba9098e58b966c2a83f140f1ef5`. No open Critical or Important findings. The existing menu machine is unchanged. Format and diff checks passed. `docket check` reported no errors, with unrelated repo warnings.
- **Spec:** All pictured states inspected; the three shared states held out of the question by instruction. The crowded name omission above is a mockup choice, not a spec change. No open Critical or Important findings.
- **Risk and limits:** No product build, persistence, wire format or shared config change. The mock's limit controls do not save, and the error is injected to show its placement. Real limit writes, narrower windows, and light mode were not verified. Final product gate skipped per coordinator direction for the design round.

Remaining: owner picks a layout before implementation. No Try it for this round.
