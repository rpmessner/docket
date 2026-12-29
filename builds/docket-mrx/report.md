# docket-mrx design round: name what each coordinator button starts

Written by the coordinator (t5cg), not the build. The coordinator stopped the build terminal (t686) after it sent its pictures and wrote `evidence/design-pack.md`, before it sent its report. Everything below comes from the build's `[docket-mrx images]` message, its design pack and the pictures.

## Options

- **Direct (the build's recommendation):** the repo coordinator and chat button stays first, and when an initiative is selected a separate named initiative button sits beside it ("Focus Atlas release coordinator").
- **Disclosure:** the same repo button stays first. The selected initiative gets a named control with a chevron that reveals its Start or Focus above the row.

In both options the labels say what each button starts or focuses: "Start repo coordinator + chat" and "Start Atlas release coordinator". The repo button stays in place whatever is selected. A standalone ticket shows no initiative control and no placeholder.

The build recommends Direct because both actions and both destinations are visible before the first click. Direct also fits on the Condense row at 658 px and needs no third row with Wrap. Disclosure saves room for long titles, but it costs a click and hides whether the initiative can start or focus.

## Cause, from the design pack

`view.rs::footer` checks `initiative_line` first. A selected initiative ticket therefore replaces `connection_controls`, and **Focus** changes target (and whether it includes chat) with the same label. Source: `view.rs`, `connection.rs` and `connection/initiative.rs` at `29730edb`.

## Pictures

Native captures in private headless Sway with made-up data. They are in `~/dev/utils/docket-mrx-coord-controls/.pi/design/docket-mrx/`, published to pr-assets at 0c650c07 and filed as docket-q-5c879ce69e6dc946.

| Change | What it shows |
| --- | --- |
| both-live-1198-dark | Both coordinators live |
| both-absent-1198-dark | Both absent |
| repo-absent-658-light | Repo coordinator absent |
| initiative-absent-658-light | Initiative coordinator absent; today the stalled chip overlaps Start |
| repo-only-658-light | A standalone ticket |

The design pack also gives the in-progress and success wording for the later build.

## Images

Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/both-live-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/both-live-1198-dark/direct.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/both-live-1198-dark/disclosure.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/both-absent-1198-dark/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/both-absent-1198-dark/direct.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/both-absent-1198-dark/disclosure.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/repo-absent-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/repo-absent-658-light/direct.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/repo-absent-658-light/disclosure.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/initiative-absent-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/initiative-absent-658-light/direct.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/initiative-absent-658-light/disclosure.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/repo-only-658-light/before.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/repo-only-658-light/direct.png?raw=true
Image: https://github.com/rpmessner/docket/blob/0c650c07976305ab1fc31185b15f63179fa037bc/docket-mrx/repo-only-658-light/disclosure.png?raw=true
