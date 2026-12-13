# Review: docket-dnc.20 (coordinator)

Gate re-run on 2fa514b: passes. No protected file changed; no lint exceptions. New crate `docket-wire` (serde types only). `gpui_platform` gains `test-support` and `image` (png only) is added for the headless render: 39 new lock entries, all passing `cargo deny`.

Tried against the installed window on Ryan's real config: `state`, `send graph`, `send board`, `shot` and `events` all worked; the graph picture matched the screen layout. Log and lock files are mode 0600 under ~/.local/state/docket.

Standards, Spec, Risk: no Critical or Important findings open. Residual, as the build reported: any process of the same user can drive the window; requests run on the UI thread; history beyond two 4 MiB files expires.

Open: the last acceptance box (reading back a real session of Ryan's).
