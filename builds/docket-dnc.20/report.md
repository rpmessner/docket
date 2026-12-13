# docket-dnc.20 — build report

Branch `feat/docket-dnc.20-interaction-log`, clean. No push or PR. Commits:

- `d1cf3b0d86db7efc2d41bcbe1a7f7431a6a3e5f3` window log, commands, PNGs, tests, help
- `0f7a9de97b671a7932e8f3ecd29207d1a0aa05d0` merge main including #27; only launch needs GPUI
- `2fa514b73be82f10f057cf474e707c7800906dd5` gesture cancellation, shot length checks, input and socket tests

Remaining: coordinator reads back Ryan's own session. I used only my builds and closed each by PID. No changes to the installed program. No ticket edits (main brought in the ticket). No protected config changes.

## Interface

`docket ui` opens a window. The four client commands also work in a CLI-only build. Each window process binds `$XDG_RUNTIME_DIR/docket/<pid>.sock` (0600). Stale sockets don't count. Multiple live windows require `DOCKET_WINDOW_PID`; follow pins its server. With none, exit 2 and `no running docket window; start docket ui`.

`docket-wire` has the typed serde contract. One JSON line per direction (16 KiB header limit), one request per connection. Examples: `"state"`, `{"send":"board"}`, `{"send":{"graph":null}}`, `{"send":{"select":"app-1.1"}}`, `"shot"`, `{"events":{"since":0,"cursor":null}}`. Replies: `{"state":...}`, `{"error":"..."}`, `{"shot":byte_count}` then PNG bytes, `{"events":{"inode":n,"offset":n}}` then JSONL to EOF. The caller validates the PNG signature and length and creates a new 0600 file, never sending the path. No ticket writes. See `docket help ui send` and `docket --skill`.

Window log: `$XDG_STATE_HOME/docket/events.jsonl` (default `~/.local/state/docket`), 4 MiB plus one `.1` backup, shared under a rotation lock. `--since` is inclusive Unix milliseconds. `--follow` checks every 250 ms. Filter by `pid` for a single window. Each record has `time,pid,repo,epic,source,kind`. Navigation/gesture add `state,event,next,target,refused`; click has `hit` (null on a miss); scroll `position,delta`; zoom `percent,pan`; drag_end `pan`; resize `size`; frame/reload `ms` above 50 ms (render through paint, not compositor latency). Scroll values are signed logical-pixel offsets; graph pan is in hundredths. No key text. The local history contains repo names and IDs.

## Real Wayland tour

In the build checkout I used isolated state/config/runtime directories under `target/tour`, the actual Wayland socket by absolute name and a config pointing at this checkout. Launched `setsid nohup target/debug/docket ui` in the background. A second build window (1354714) stayed on Dashboard when I sent Questions to 1354712. Without a PID the client listed both and refused to choose. Closed 1354714. Below, `docket` was `target/tour/cli`, the `--no-default-features` binary; `DOCKET_WINDOW_PID=1354712`. `cmp` matched each send reply to the subsequent state. Condensed only constant state fields: pid 1354712, repo docket-eyes, scroll board/drawer/repos/notices/finished all [0,0].

```text
$ docket ui send board; docket ui state
Dashboard  selection=null epic=null zoom=null pan=null size=[668,1317]
$ docket ui shot target/tour/board.png
PNG 668x1317 RGBA
$ docket ui send graph; docket ui state
Graph selection=null epic=docket-dnc zoom=28 pan=[740,47570] size=[677,1326]
$ docket ui send select docket-dnc.8; docket ui state
Graph selection=docket-dnc.8 epic=docket-dnc zoom=28 pan=[740,47570] size=[677,1326]
$ docket ui send zoom in; docket ui state
Graph selection=docket-dnc.8 epic=docket-dnc zoom=38 pan=[-11067,44738] size=[677,1326]
$ docket ui shot target/tour/graph.png
PNG 677x1326 RGBA
$ docket ui send board; docket ui state
Dashboard selection=null epic=null zoom=null pan=null size=[677,1326]
$ docket ui events --since 1797143350275
{"time":1797143350275,"pid":1354712,"source":"send","repo":"docket-eyes","epic":null,"kind":"navigation","state":"Questions","event":"Close","next":"Questions","refused":"NotOnDashboard","target":null}
{"time":1797143350278,"pid":1354712,"source":"send","repo":"docket-eyes","epic":null,"kind":"navigation","state":"Questions","event":"Switch","next":"Questions","refused":null,"target":"docket-eyes"}
{"time":1797143357293,"pid":1354712,"source":"send","repo":"docket-eyes","epic":null,"kind":"navigation","state":"Questions","event":"Home","next":"Dashboard","refused":null,"target":null}
{"time":1797143357673,"pid":1354712,"source":"window","repo":"docket-eyes","epic":null,"kind":"resize","size":[677.0,1326.0]}
{"time":1797143357682,"pid":1354712,"source":"send","repo":"docket-eyes","epic":"docket-dnc","kind":"navigation","state":"Dashboard","event":"ShowGraph","next":"Graph","refused":null,"target":null}
{"time":1797143357700,"pid":1354712,"source":"send","repo":"docket-eyes","epic":"docket-dnc","kind":"navigation","state":"Graph","event":"Toggle","next":"Graph","refused":null,"target":"docket-dnc.8"}
{"time":1797143357708,"pid":1354712,"source":"send","repo":"docket-eyes","epic":"docket-dnc","kind":"navigation","state":"Graph","event":"ZoomIn","next":"Graph","refused":null,"target":null}
{"time":1797143357708,"pid":1354712,"source":"send","repo":"docket-eyes","epic":"docket-dnc","kind":"zoom","percent":38,"pan":[-11067,44738]}
{"time":1797143357969,"pid":1354712,"source":"send","repo":"docket-eyes","epic":null,"kind":"navigation","state":"Graph","event":"Home","next":"Dashboard","refused":null,"target":null}
```

Raw transcript and inspected PNGs are in this worktree's ignored `target/tour/` until cleanup. GPUI 0.3 Wayland lacks direct readback. `shot.rs` uses GPUI's own headless WGPU renderer, same Shell render, model, graph, scroll, size and scale. A local GPU probe (`target/tour/pixel_probe.rs`, not a CI dependency) compared decoded shots against independently captured GPUI frames at 1000×720 for board, graph and zoomed graph: zero differing pixels for each. No desktop capture. This tests the view, not compositor decorations or transient pointer hover.

## Review against 874c8aa0ff29a40f97974451a71e4428cf8cd477

**Standards.** Important: graph reset was assigning Idle outside the machine. Fixed via Cancel and record the interrupted gesture. Core stays free of GUI types. CLI-only tree test excludes GPUI. No lint exceptions.

**Spec.** Important: the original miss test only called the logger. Added GPUI mouse down/up dispatch in a headless window; empty space and the Board button produced [null, Home]. Navigation walks every TABLE pair, refusals included. Added UnixStream pair test for board selection, close, graph, card, zoom, invalid target and state/log. On the live board, .8 hidden under `+10 more` was correctly refused; selecting .20 opened Reading. Follow streamed Home then Pick and Close on build PID 1360629.

**Risk.** Important: EOF could masquerade as a complete screenshot. Added byte count and PNG validation before file creation. Rejected arguments are not copied into history. Live unsupported write action returned `{"error":"invalid window request"}`; state unchanged and no payload in events. Verified 0600 log/socket, two-window isolation, stale-socket no-window exit, rotation/follow test. Residual: same-user clients are trusted, requests are sequential, rendering and log access take time on the UI thread, and history older than the two files expires. No review of Ryan's session or the unrelated main changes.

## Verification

- `docket check`: `{"valid":true,"errors":[]}`. Both commit hooks passed. `git diff --check origin/main...HEAD` clean.
- `cargo test -p docket-cli --no-default-features --locked`: 50 passed. `env -u DISPLAY -u WAYLAND_DISPLAY cargo test --locked -p docket-window control::tests`: 4 passed.
- `scripts/gate.sh` after fixes: exit 0, 93 Rust tests including doctests, zero failures, no warnings. Full output `target/finalgate.log`.

```text
advisories ok, bans ok, licenses ok, sources ok
lint floor ok (68 entries, 5 crates)
text guard ok (91 tests, 0 expectations)
.........
----------------------------------------------------------------------
Ran 9 tests in 0.227s

OK
```
