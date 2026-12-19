# docket-4bo.1 — Herdr machine connections

Installed `hc -V`: 0.1.23. `hc machine ls --json` returned `{"machines":[]}`. All measurements are local. Below, `$M` is a configured machine alias, `$R` an absolute repo directory there, `$T` a full terminal identifier from a launch, `$F` a file path. `hc schema` is the installed OpenRPC contract; its result types are not necessarily the CLI serialization.

## 1. Commands, files and streams

- `hc exec --on "$M" --cwd "$R" -- docket check` runs without a terminal. Use separate argv; a single string with shell syntax can become a shell line. `-i` forwards stdin (8 MB raw max); otherwise closed. Default timeout 60 s, maximum 600; process tree ends on completion, timeout or caller loss. Remote cwd defaults to home, including for files. Sources: `hc --skill`, `hc exec --help`, `hc schema` → machine.exec.
- **Explicit `--json` changes exit handling.** Local `hc exec -- sh -c 'printf out; printf err >&2; exit 17'` gave separate stdout/stderr and exit 17 even piped. Adding `--json` gave exit **0**, `code:17`, base64 stdout/stderr, `ms`, `signal:null`, `timed_out:false`, `truncated:false`. With `--timeout 1` and a Python program blocking for 3 s, plain exit 124; JSON exit 0, `timed_out:true`, `signal:15`, `code:null`. Check both layers. ExecResult retains first 8 MB stdout and 1 MB stderr. No incremental output in the pipe probe below.
- `hc file read --on "$M" --cwd "$R" --offset 1 --limit 1 AGENTS.md`: text, 1-based lines, default all up to 8 MB. Local equivalent exited 0, text on stdout, range note on stderr; explicit `--json` returned `{first,last,lines,text}` (`lines` total). Missing local file: exit 3, `not_found`. Sources: `hc file read --help`, local probes.
- `hc file write --on "$M" "$F" < content.txt` replaces whole file, creates parents, follows symlinks, preserves existing mode, swaps atomically for readers. `hc file edit --on "$M" "$F" --old 'before' --new 'after'` accepts repeated pairs, each unique in original, nonoverlapping, all or none (`edit_failed` for ambiguous match). API success `{path,bytes}` (absolute path); expect piped JSON and exit 0, not tested under read-only brief. Sources: `hc --skill`, both subcommand helps, `hc schema` → file.write/edit, FileResult.
- `hc run --on "$M" --cwd "$R" -- PROGRAM ARG` uses a persistent terminal. Foreground normally returns text and child exit (local shell exit 17 confirmed); wait timeout `--timeout S` (configured or 180 s) exits 124 **leaving it running**. `hc run --bg --on "$M" --cwd "$R" --label role=watch -- PROGRAM ARG` returns launch facts including `address` (local piped exit 0), not program success. Children normally die with parent; `--outlive-parent` opts out. Sources: `hc --skill`, `hc run --help`, local probes.
- **Do not rely on piped foreground run as a live byte stream.** `hc --skill` says stream, but piping `hc run --rm --no-notify -- python3 -uc 'import time;print(1);time.sleep(3);print(2)'` into a Python subprocess reader delivered both lines at 3.023 s. A 1 s gap likewise yielded both together at 1.033 s (exec: 1.072 s). `printf probe` via run acquired a newline. `hc attach --observe "$T"` watches without typing/resizing; framed API `terminal.attach` opens a raw terminal stream, not separate stdout/stderr. Loss ends the stream even with keep; reattach after restart. Sources: local probes, `hc attach --help`, `hc schema` → terminal.attach.
- `hc read "$T" --lines 0` is a screen snapshot, positive counts request history; history may be incomplete while working/blocked/error. `hc wait "$T" --output TOKEN --timeout 30` matches **new** plain output after wait starts; status/exit/message/timeout can also end waits. Not a transcript. Local `hc wait "$T" --json` on a finished shell returned exit 0 with `ended:true, reason:"exit", exit_code:17`, plus terminal, children, turn, signal, status. Timeout is `ended:false, reason:"timeout"`. Sources: `hc --skill`, `hc read --help`, `hc wait --help`, WaitResult.
- `hc events --terminal "$T"` or `hc events --label role=watch` follows facts as JSON lines when piped; no `--on`. API events.subscribe starts with matching local and connected remote terminals, then ordered changes, 15 s heartbeat, `missed` plus new snapshot on overrun; ignore events through snapshot `seq`. Not command output. Sources: `hc events --help`, `hc schema` → events.subscribe, SubscribeResult. Live stream termination codes unmeasured.

## 2. Connection and far side

`hc schema` → machine.add checks that hc answers there; Machine records remote core ID, version and optional session (null = default). MachineView tracks a current line; machine.connect dials ahead of the next retry. `hc --skill` describes active lines, core startup and reconnecting to an existing core with its environment intact. `hc connect --help` describes the protocol over stdin/stdout to a selected session. `hc machine --help` says remote terminals survive forgetting the machine. This is a remote Herdr core service, not a new interactive login shell per task.

**Inference:** the local core maintains and reuses a connection across CLI invocations. No explicit guarantee of one physical connection, multiplexing policy or exact remote bootstrap command in these sources. Do not equate spawning a CLI process with dialing again.

## 3. Failure and recovery

- `hc machine ls --json` → MachineView.state distinguishes `connecting`, `connected`, `unreachable`, `needs_login`; nullable `since_ms` is disconnected-since epoch milliseconds, `why` nullable string. On return look for `connected`; `terminal.list` again includes connected terminals. No documented replay of calls or missed work across a disconnect. Sources: `hc schema` → MachineView, ListResult.
- `hc --skill`: failed login retries slowly (interval up to 10 minutes); interactive owner reauthentication can reconnect immediately. No separate password vs code state. Logout protection can be unknown; on affected Linux systems last logout can end programs.
- `hc exec --json --on missing-probe -- /usr/bin/true` and plain equivalent: exit 4, `error.kind:machine_unknown` with message and hint. This is **not** an offline probe. `hc --skill` puts errors on stderr; documented examples: 3 not_found, 7 needs_target, 9 blocked, 10 status_mismatch, 11 finished. `hc schema` machine.exec/file.read list `unavailable`, `machine_unknown`, `needs_update`; RPC `data.kind` is stable, numeric RPC codes shared. No distinct documented mid-call drop vs failed dial vs login CLI codes. Query machine state separately.
- Caller loss ends exec work per machine.exec, but no evidence a broken link immediately signals loss or rolls back changes. `hc --skill` warns failed send may have arrived and failed run registration may follow execution. **Inference:** a lost reply means outcome unknown; refresh before retrying mutations.

## 4. Naming, list and spaces

`hc machine ls --json` observed empty array as above. `hc schema` → MachineListResult/MachineView: each array entry requires strings `name,target,id,host,version,state`; optional `session,why,logout_linger_user` nullable strings, `since_ms` nullable integer, `via,temporary` booleans default false, `keeps_running_after_logout` nullable boolean. `version` last seen; `via` means target is a command. No populated CLI row observed.

`hc --skill`: explicit name or first host label (IP kept whole), shortened to 32 characters, numeric suffix for collision or terminal-like name. `hc machine rename --help`: local rename invalidates old addresses. `id` is the remote core's permanent ID, **not** the alias. `herdr-app --skill`: `herdr-app do space.new --name "remote repo" --machine "$M" --folder "$R"` uses remote folder; tabs/splits stay there. New-space keys/clicks follow focus; scripts omitting machine default local.

## 5. Listing, labels and messaging

Yes. `hc ls --json --label role=watch` lists live matches, `--all` includes finished; repeated labels require all. ListResult orders local then connected machines, with qualified `machine/t7` form in `address`; disconnected machines are listed separately, not waited on. Local CLI with no matches gave `{"hidden_finished":0,"terminals":[]}` (no `machines` key despite API schema). Use explicit machine list for health. `hc label "$T" role=watch` sets; `role=` removes. Sources: `hc ls --help`, `hc label --help`, `hc schema` → terminal.list, ListResult, local probe.

`hc send --if idle --wait --timeout 30 "$T" "message"` pastes and submits, optionally guards status and waits for that turn. SendResult includes `turn`, optional `started,status,wait`; `not_started` is not proof of nondelivery. Blocked programs refuse ordinary send. Draft holds and live-line waiting mean wait timeout is not a proven overall deadline. Sources: `hc send --help`, `hc --skill`, SendResult. No test messages sent to other terminals.

## 6. File change notification

No file watch method in `hc --help` or `hc schema`. `hc events --doc 'prefix*'` covers Herdr documents, not filesystem paths. API doc.set writes version-checked opaque JSON up to 1 MiB and emits a doc event; remote subscription propagation not verified. Terminal events include labels/status/lifecycle, not arbitrary file writes. A far-side watcher would have to detect changes itself.

## 7. Local cost and remote follow-up

Ten sequential fresh CLI processes each, warm running core, Python `perf_counter_ns` around `subprocess.run(capture_output=True)`, milliseconds including process launch and collection. Local baseline only, not a remote latency prediction.

| Local command | Median ms | Samples ms |
|---|---:|---|
| `hc exec -- /usr/bin/true` | 63.98 | 65.79 64.71 63.99 63.16 65.36 63.64 63.97 63.11 63.80 64.24 |
| `hc file read --offset 1 --limit 1 AGENTS.md` | 0.65 | 0.84 0.65 0.57 0.65 0.59 0.53 0.82 0.64 0.59 0.83 |
| `hc run --rm --no-notify -- sh -c 'printf probe'` | 15.59 | 16.61 16.08 15.40 15.46 15.31 16.06 15.55 15.62 15.35 15.76 |

All table calls exited 0. Separate `hc run --rm --no-notify -- /usr/bin/true` returned 1 with an `ended` note, cause unknown; not used as a successful run benchmark. A fast background `--rm` shell was already gone at wait (3); omit auto-removal when inspecting results.

After owner setup, set `$M` and `$R` to the chosen alias and remote docket checkout. Run locally; compare first vs subsequent calls and repeat after reconnection:

```sh
hc machine ls --json
python3 - "$M" "$R" <<'PY'
import statistics, subprocess, sys, time
m, r = sys.argv[1:]
for op, args in [(['exec'], ['--','/usr/bin/true']),
                 (['file','read'], ['--offset','1','--limit','1','AGENTS.md']),
                 (['run'], ['--rm','--no-notify','--','sh','-c','printf probe']),
                 (['exec','--json'], ['--','docket','check'])]:
    times = []
    for _ in range(10):
        start = time.perf_counter_ns()
        p = subprocess.run(['hc',*op,'--on',m,'--cwd',r,*args],capture_output=True)
        times.append(round((time.perf_counter_ns()-start)/1e6,2))
        if p.returncode: print(p.returncode,p.stderr); break
        if '--json' in op:
            import json
            result = json.loads(p.stdout)
            print({k:result.get(k) for k in ('code','timed_out','truncated','ms')})
    print(op,args,times,statistics.median(times))
PY
```

## What this means for docket

- Use `hc exec --json` for bounded remote docket reads and actions; check transport, child result and truncation separately.
- Keep owner records behind the far-side docket CLI, not file writes (`docket show docket-4bo`).
- Batch reads before assuming per-row exec is cheap. File reads are possible for ordinary text.
- Use qualified terminal IDs for coordination; resolve mutable aliases against core identity.
- Terminal events can signal refresh; no built-in repo watch or proven continuous piped run output.
- On reconnect, fetch fresh state before resubmitting an uncertain action. No separate docket login or listener needed for these paths.

## Not known yet

Actual remote latency, connection count/reuse, populated CLI fields, write exit behavior, failure codes during outage/authentication, cancellation timing, remote event gaps and subscription recovery. During a future owner-controlled outage compare `hc machine ls --json`, `hc ls --json`, `hc exec --json --on "$M" -- /usr/bin/true` and `echo $?` immediately after each, before/during/after. For an in-flight read-only test use `hc exec --json --on "$M" -- sh -c 'printf start; sleep 20; printf end'` and separately observe `hc events --terminal "$T"` for a consenting test terminal. No network fault or login was induced here.
