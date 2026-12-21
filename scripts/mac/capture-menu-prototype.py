"""Throwaway docket-e8q capture. Run on macOS: python3 scripts/mac/capture-menu-prototype.py"""

import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

SOURCE = Path(__file__).resolve().parents[2]
MENUS = ('docket-menu', 'edit-menu', 'window-menu')


def fixture(root, docket, env):
    repos = []
    for name, titles in (
        ('orchard', ('Sketch the spring planting plan', 'Check the greenhouse inventory')),
        ('waypost', ('Proofread the trail map', 'Replace the north trail sign')),
    ):
        repo = root / name
        repo.mkdir()
        repos.append(str(repo))
        subprocess.run(['/usr/bin/git', 'init', '-q', '--initial-branch=main', '--template='],
                       cwd=repo, env=env, check=True)
        subprocess.run([docket, 'init', '--prefix', name], cwd=repo, env=env, check=True)
        for title in titles:
            subprocess.run([docket, 'new', title, '--type', 'chore', '--body',
                            f'## For you\n{title}.\n\n## How to check\nRead the draft.\n\n'
                            '## Visual change\nNo'], cwd=repo, env=env, check=True)
    config = root / 'config/docket'
    config.mkdir(parents=True)
    (config / 'config.toml').write_text(f'repos = {json.dumps(repos)}\nnotifications = false\n')


def scratch_env(root):
    return dict(HOME=str(root), PATH='/usr/bin:/bin', TMPDIR=str(root),
                XDG_RUNTIME_DIR=str(root), XDG_CONFIG_HOME=str(root / 'config'),
                XDG_DATA_HOME=str(root / 'data'), XDG_STATE_HOME=str(root / 'state'),
                XDG_CACHE_HOME=str(root / 'cache'), GIT_CONFIG_NOSYSTEM='1',
                GIT_CONFIG_GLOBAL='/dev/null')


def capture(root, docket, helper, slug, image):
    runtime = root / slug
    runtime.mkdir(mode=0o700)
    env = dict(scratch_env(root), XDG_RUNTIME_DIR=str(runtime))
    with subprocess.Popen([docket, 'ui'], cwd=root, env=env, stdin=subprocess.DEVNULL) as app:
        try:
            control = dict(env, DOCKET_WINDOW_PID=str(app.pid))
            deadline = time.monotonic() + 20
            while app.poll() is None and time.monotonic() < deadline:
                reply = subprocess.run([docket, 'ui', 'send', 'repo', 'orchard'],
                                       cwd=root, env=control, capture_output=True, timeout=4)
                if reply.returncode == 0 and json.loads(reply.stdout)['pid'] == app.pid:
                    break
                time.sleep(.2)
            else:
                raise RuntimeError('The scratch window did not load Orchard.')
            subprocess.run([docket, 'ui', 'send', 'backlog'], cwd=root, env=control,
                           check=True, timeout=5, stdout=subprocess.DEVNULL)
            subprocess.run([helper, str(app.pid), docket, slug, image], cwd=root, env=env,
                           check=True, timeout=25)
        finally:
            if app.poll() is None:
                app.terminate()
                try:
                    app.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    app.kill()
                    app.wait()


def appearance(helper):
    style = subprocess.check_output([helper, '--preflight'], text=True, timeout=10).strip()
    if style not in ('light', 'dark'):
        raise RuntimeError('Could not determine the current macOS appearance.')
    return style


def capture_manifest(root, docket, helper, output, style):
    rows = [(slug, output / slug / f'standard-{style}.png') for slug in MENUS]
    if any(path.exists() for _, path in rows):
        raise RuntimeError(f'Move the old {style} captures out of {output} before rerunning.')
    for slug, path in rows:
        if appearance(helper) != style:
            raise RuntimeError(f'macOS appearance changed before {slug}; earlier captures kept.')
        draft = root / f'{slug}.png'
        capture(root, docket, helper, slug, draft)
        if appearance(helper) != style:
            raise RuntimeError(f'macOS appearance changed during {slug}; earlier captures kept.')
        content = draft.read_bytes()
        if not content.startswith(b'\x89PNG\r\n\x1a\n'):
            raise RuntimeError(f'{slug} did not produce a PNG.')
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as image:
            image.write(content)
        print(path, flush=True)


def interrupted(_number, _frame):
    raise KeyboardInterrupt


def main():
    if sys.platform != 'darwin':
        raise SystemExit('Run this capture on macOS 14.2 or later.')
    for sig in (signal.SIGHUP, signal.SIGTERM):
        signal.signal(sig, interrupted)
    # Unlike the window, Cargo needs the caller's toolchain and dependency cache.
    target = SOURCE / 'target/menu-bar-prototype'
    output = SOURCE / '.pi/design/docket-e8q'
    with tempfile.TemporaryDirectory(dir='/tmp', prefix='menu-') as directory:
        root = Path(directory).resolve()
        helper = root / 'capture-menu'
        subprocess.run(['/usr/bin/xcrun', 'swiftc', '-swift-version', '5', '-parse-as-library',
                        SOURCE / 'scripts/mac/capture-menu-prototype.swift', '-o', helper], check=True)
        appearance(helper)
        jobs = str(max(1, (os.cpu_count() or 1) // 4))
        subprocess.run(['nice', '-n', '19', 'cargo', 'build', '--locked', '-p', 'docket-cli',
                        '--jobs', jobs, '--target-dir', target], cwd=SOURCE, check=True)
        docket = target / 'debug/docket'
        style = appearance(helper)
        fixture(root, docket, scratch_env(root))
        capture_manifest(root, docket, helper, output, style)


if __name__ == '__main__':
    try:
        main()
    except (KeyboardInterrupt, OSError, RuntimeError, subprocess.SubprocessError, ValueError) as error:
        raise SystemExit(f'Capture stopped: {error or "interrupted"}') from None
