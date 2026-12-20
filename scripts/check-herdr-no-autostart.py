#!/usr/bin/env python3
"""Linux smoke test: python3 scripts/check-herdr-no-autostart.py DOCKET HC."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time


def scratch_cores(runtime):
    tag = os.fsencode(f'XDG_RUNTIME_DIR={runtime}')
    pids = []
    for proc in Path('/proc').iterdir():
        if not proc.name.isdecimal():
            continue
        try:
            if ((proc / 'comm').read_text().strip() in ('hc', 'herdr-core')
                    and tag in (proc / 'environ').read_bytes().split(b'\0')):
                pids.append(int(proc.name))
        except (FileNotFoundError, ProcessLookupError, PermissionError):
            continue
    return pids


def check(docket, hc):
    if not hc.is_file() or not os.access(hc, os.X_OK):
        raise ValueError(f'hc must be an executable file: {hc}')
    with tempfile.TemporaryDirectory(prefix='docket-hc-', dir='/tmp') as tmp:
        root = Path(tmp)
        home, runtime, config, state = [root / n for n in ('home', 'run', 'config', 'state')]
        for path in (home, runtime, config, state):
            path.mkdir(mode=0o700)
        (root / 'hc').symlink_to(hc)
        env = dict(HOME=str(home), XDG_RUNTIME_DIR=str(runtime), XDG_CONFIG_HOME=str(config),
                   XDG_STATE_HOME=str(state), XDG_DATA_HOME=str(root / 'data'),
                   XDG_CACHE_HOME=str(root / 'cache'),
                   DBUS_SESSION_BUS_ADDRESS=f'unix:path={root / "no-bus"}',
                   HC_SESSION='docket-smoke', PATH=f'{root}:/usr/bin:/bin', SHELL='/bin/sh')

        def run(*args):
            return subprocess.check_output(args, cwd=root, env=env, text=True, timeout=20)

        assert not scratch_cores(runtime)
        try:
            run('git', 'init', '-q')
            run(docket, 'init', '--prefix', 'smoke')
            (config / 'docket').mkdir()
            (config / 'docket/config.toml').write_text(f'repos = ["{root}"]\n')
            routes = json.loads(run(docket, 'coordinator', '--json'))
            assert not scratch_cores(runtime), 'docket started a scratch herdr-core'
            assert not (state / 'herdr-core/docket-smoke/start.lock').exists(), 'hc attempted startup'
            assert routes[str(root)]['source'] == 'unreachable', routes
            print('Herdr unreachable; no scratch core or startup lock')
        finally:
            pids = scratch_cores(runtime)
            for pid in pids:
                try:
                    os.kill(pid, signal.SIGTERM)
                except ProcessLookupError:
                    pass
            if pids:
                until = time.monotonic() + 5
                while scratch_cores(runtime) and time.monotonic() < until:
                    time.sleep(0.05)
                print(f'Stopped scratch core PIDs: {pids}', file=sys.stderr)
                assert not scratch_cores(runtime), 'scratch cleanup failed'


if __name__ == '__main__':
    if sys.platform != 'linux' or len(sys.argv) != 3:
        sys.exit(__doc__)
    check(*(Path(arg).resolve(strict=True) for arg in sys.argv[1:]))
