#!/usr/bin/env python3
"""Capture docket-el0 on macOS. Use --command-tab for the optional attended check."""

import argparse
import json
import os
from pathlib import Path
import plistlib
import shutil
import signal
import subprocess
import sys
import tempfile
import time
import uuid

SOURCE = Path(__file__).resolve().parents[2]
EVIDENCE = Path('builds/docket-el0/evidence')
STATES = ((3, 'dock-badge-3'), (120, 'dock-badge-99-plus'), (0, 'dock-badge-cleared'))
SWITCHER = 'command-tab-3'
PROJECTS = ('orchard', 'waypost')
PNG = b'\x89PNG\r\n\x1a\n'


def scratch_env(root):
    root.mkdir(mode=0o700)
    root.chmod(0o700)
    return dict(HOME=str(root), PATH='/usr/bin:/bin', TMPDIR=str(root),
                XDG_RUNTIME_DIR=str(root), XDG_CONFIG_HOME=str(root / 'config'),
                XDG_DATA_HOME=str(root / 'data'), XDG_STATE_HOME=str(root / 'state'),
                XDG_CACHE_HOME=str(root / 'cache'), GIT_CONFIG_NOSYSTEM='1',
                GIT_CONFIG_GLOBAL='/dev/null')


def invoke(args, root, env):
    result = subprocess.run(args, cwd=root, env=env, timeout=8, capture_output=True)
    if result.returncode != 0:
        raise RuntimeError(result.stderr.decode(errors='replace').strip() or
                           f'Scratch command exited {result.returncode}: {args[1:3]}')
    return result.stdout


def fixture(root, docket, env):
    repos = []
    template = (SOURCE / 'crates/docket-core/tests/fixtures/complete.ticket').read_text()
    for name in PROJECTS:
        repo = root / name
        repo.mkdir()
        invoke(['/usr/bin/git', 'init', '-q', '--initial-branch=main', '--template='], repo, env)
        invoke([docket, 'init', '--prefix', name], repo, env)
        (repo / 'tickets' / f'{name}-1.md').write_text(template.replace('test-1', f'{name}-1'))
        invoke([docket, 'close', f'{name}-1', '--reason', 'Scratch evidence fixture'], repo, env)
        repos.append(repo)
    config = root / 'config/docket'
    config.mkdir(parents=True)
    (config / 'config.toml').write_text(
        f'repos = {json.dumps(list(map(str, repos)))}\nnotifications = false\n')
    return repos


def set_count(repos, docket, env, cards, count):
    while len(cards) > count:
        repo, question = cards.pop()
        invoke([docket, 'question', 'answer', question, '--owner', 'accept'], repo, env)
    while len(cards) < count:
        repo = repos[len(cards) % len(repos)]
        payload = invoke([docket, 'question', 'new', '--json', '--ticket', f'{repo.name}-1',
                          '--title', f'Approve draft {len(cards) + 1}?', '--kind', 'confirm',
                          '--ask', 'Is this scratch draft ready?', '--recommendation', 'Yes',
                          '--evidence', f'{repo.name}-1'], repo, env)
        cards.append((repo, json.loads(payload)['id']))


def wait_for_count(root, repos, docket, control, app, cards):
    expected = {str(repo): sum(card_repo == repo for card_repo, _ in cards) for repo in repos}
    deadline = time.monotonic() + 20
    while app.poll() is None and time.monotonic() < deadline:
        try:
            state = json.loads(subprocess.check_output(
                [docket, 'ui', 'state'], cwd=root, env=control, timeout=2,
                stderr=subprocess.DEVNULL))
        except (subprocess.CalledProcessError, subprocess.TimeoutExpired):
            time.sleep(.2)
            continue
        if state['pid'] != app.pid:
            raise RuntimeError('The control socket did not identify the scratch process.')
        if state['waiting_by_repo'] == expected and not any(state['go_by_repo'].values()):
            return
        time.sleep(.2)
    raise RuntimeError(f'The scratch window did not observe {sum(expected.values())} waiting questions.')


def bundle(root, binary):
    token = uuid.uuid4().hex[:10]
    name = f'Docket Badge Fixture {token}'
    app = root / f'{name}.app'
    executable = app / 'Contents/MacOS/docket'
    executable.parent.mkdir(parents=True)
    shutil.copy2(binary, executable)
    resources = app / 'Contents/Resources'
    resources.mkdir()
    shutil.copy2(SOURCE / 'scripts/mac/Docket.icns', resources)
    with (app / 'Contents/Info.plist').open('wb') as plist:
        plistlib.dump(dict(CFBundleIdentifier=f'org.docket.capture.{token}',
                           CFBundleName=name, CFBundleDisplayName=name,
                           CFBundleExecutable='docket', CFBundlePackageType='APPL',
                           CFBundleIconFile='Docket.icns'), plist)
    return name, executable


def run_helper(helper, *args, env=None, timeout=12):
    return subprocess.run([helper, *args], env=env, check=True, timeout=timeout,
                          text=True, stdout=subprocess.PIPE).stdout.strip()


def capture(root, binary, helper, command_tab):
    env = scratch_env(root)
    name, docket = bundle(root, binary)
    repos = fixture(root, docket, env)
    original = run_helper(helper, '--front', env=env)
    switcher = 'Command-Tab not checked. Run with --command-tab for the attended check.'
    with subprocess.Popen([docket, 'ui'], cwd=root, env=env, stdin=subprocess.DEVNULL,
                          stdout=subprocess.DEVNULL) as app:
        try:
            control = dict(env, DOCKET_WINDOW_PID=str(app.pid))
            # A scratch launch can take focus. Return it before seeding records.
            wait_for_count(root, repos, docket, control, app, [])
            run_helper(helper, '--restore', original, str(app.pid), env=env)
            cards = []
            for count, key in STATES:
                set_count(repos, docket, env, cards, count)
                wait_for_count(root, repos, docket, control, app, cards)
                run_helper(helper, 'dock', str(app.pid), docket, name, original,
                           root / f'{key}.png', env=env)
                if key == 'dock-badge-3' and command_tab:
                    print(f'Hold Command-Tab and highlight {name} when its window comes forward. '
                          'Keep Command held until the capture finishes.', flush=True)
                    switcher = run_helper(helper, 'switcher', str(app.pid), docket, name, original,
                                          root / f'{SWITCHER}.png', env=env, timeout=22)
        finally:
            if app.poll() is None:
                app.terminate()
                try:
                    app.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    app.kill()
                    app.wait()
    return switcher


def manifest_rows(output, keys):
    return [dict(change=f'docket-el0/{key}',
                 before=str(output / 'compare' / key / 'before.png'),
                 after=str(output / 'compare' / key / 'after.png')) for key in keys]


def publish(output, before, after, switcher):
    keys = [key for _, key in STATES] + ([SWITCHER] if switcher else [])
    rows = manifest_rows(output, keys)
    images = []
    for key, row in zip(keys, rows):
        for revision, root in (('before', before), ('after', after)):
            path = Path(row[revision])
            png = (root / f'{key}.png').read_bytes()
            if not png.startswith(PNG) or path.exists():
                raise RuntimeError(f'Cannot publish {path}. Remove any old capture before retrying.')
            images.append((path, png))
    for path, png in images:
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as image:
            image.write(png)
    manifest = output / 'manifest.json'
    manifest.write_text(json.dumps(rows, indent=2) + '\n')


def build(source, target, sha):
    jobs = str(max(1, (os.cpu_count() or 1) // 4))
    subprocess.run(['nice', '-n', '19', 'cargo', 'build', '--locked', '-p', 'docket-cli',
                    '--jobs', jobs, '--target-dir', target], cwd=source, check=True,
                   env=dict(os.environ, DOCKET_SOURCE_SHA=sha))
    return target / 'debug/docket'


def capture_revisions(source, baseline):
    def revision(ref):
        return subprocess.check_output(['git', 'rev-parse', '--verify', '--end-of-options',
                                        f'{ref}^{{commit}}'], cwd=source, text=True).strip()

    base, head = revision(baseline), revision('HEAD')
    subprocess.run(['git', 'merge-base', '--is-ancestor', base, head], cwd=source, check=True)
    if base == head:
        raise RuntimeError('The baseline and capture head must be different commits.')
    return base, head


def interrupted(_number, _frame):
    raise KeyboardInterrupt


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--baseline', required=True, help='pinned integration commit for the before capture')
    parser.add_argument('--command-tab', action='store_true', help='attempt the attended switcher crop')
    parser.add_argument('--output', type=Path, default=SOURCE / EVIDENCE)
    args = parser.parse_args()
    if sys.platform != 'darwin':
        raise SystemExit('Run this capture on macOS 14.2 or later.')
    if args.command_tab and not sys.stdin.isatty():
        raise SystemExit('--command-tab needs a person at the Mac keyboard.')
    for sig in (signal.SIGHUP, signal.SIGTERM):
        signal.signal(sig, interrupted)
    output = args.output.resolve()
    baseline, head = capture_revisions(SOURCE, args.baseline)
    with tempfile.TemporaryDirectory(dir='/tmp', prefix='dock-badge-') as directory:
        root = Path(directory).resolve()
        helper = root / 'capture-dock'
        subprocess.run(['/usr/bin/xcrun', 'swiftc', '-swift-version', '5', '-parse-as-library',
                        SOURCE / 'scripts/mac/capture-dock-badge.swift', '-o', helper], check=True)
        style = run_helper(helper, '--preflight')
        before_source = root / 'source-before'
        before_source.mkdir()
        archive = root / 'before.tar'
        subprocess.run(['git', 'archive', '-o', archive, baseline], cwd=SOURCE, check=True)
        subprocess.run(['/usr/bin/tar', '-xf', archive], cwd=before_source, check=True)
        target = SOURCE / 'target/dock-badge-capture'
        before = build(before_source, target / 'before', baseline)
        after = build(SOURCE, target / 'after', head)
        if run_helper(helper, '--preflight') != style:
            raise RuntimeError('macOS appearance changed before capture.')
        before_note = capture(root / 'before', before, helper, args.command_tab)
        after_note = capture(root / 'after', after, helper, args.command_tab)
        if run_helper(helper, '--preflight') != style:
            raise RuntimeError('macOS appearance changed during capture.')
        include_switcher = False
        if before_note == after_note == 'captured':
            print(f'Inspect only the two private {SWITCHER}.png crops under {root}.', flush=True)
            answer = input('Badge 3 in the after crop only? [yes/no/unknown] ').strip().lower()
            include_switcher = answer == 'yes'
            if include_switcher:
                after_note = 'Badge 3 visible in the switcher after crop only.'
            elif answer == 'no':
                after_note = 'The switcher comparison did not show badge 3 in the after crop only.'
            else:
                after_note = 'Badge visibility in the switcher is unknown.'
        publish(output, root / 'before', root / 'after', include_switcher)
        note = f'Appearance: {style}\nBaseline: {baseline}\nHead: {head}\nCommand-Tab: {after_note}\n'
        if before_note != 'captured' and args.command_tab:
            note += f'Command-Tab baseline: {before_note}\n'
        (output / 'capture-notes.txt').write_text(note)
        print(note, end='')
        print(output / 'manifest.json')


if __name__ == '__main__':
    try:
        main()
    except (EOFError, KeyboardInterrupt, OSError, RuntimeError, subprocess.SubprocessError,
            ValueError) as error:
        raise SystemExit(f'Capture stopped: {error or "interrupted"}') from None
