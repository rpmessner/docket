# docket-8xg.3 design report

Open [design.md](design.md) and compare [A](design/A-board.png) with [B](design/B-board.png). I recommend B: both blocker names are visible on the First card while the Review desk is open. Then compare [B's pause warning](design/B-pause-warning.png) and [the result](design/B-paused.png). The warning names Open the east pier; the result shows Resume on its First card.

Built upstream main (`82dc6e79`) and both previews with `cargo build -p docket-cli --locked`. Captured 39 linked PNGs in headless Sway with fictional Harbor and Beacon tickets, an isolated Herdr fixture socket, and no live forge access. Checked every PNG's dimensions and reviewed both layouts at three sizes in both themes. Confirmed the pause warning and result in A and B, Undo in A, Resume in B, and the count tooltips in both. `docket check` returned valid with no errors. The capture processes are closed.

This is for a design choice only. Real Home reasons, action destinations, full keyboard behavior, and the 150-ticket timing check remain for the build. The preview code is on the local throwaway branch `proto/docket-8xg.3-design` at `2080ba81`. Nothing was pushed or committed to main.
