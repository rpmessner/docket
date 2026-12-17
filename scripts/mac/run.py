"""Owner-only Mac checks. Run via the two shell commands from the checkout root."""

from contextlib import contextmanager
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time

from checks import TRAVEL, control_result, gesture, swipe_result
from swipe_detail import judge
from swipe_pair import summarize


class Failed(Exception):
    pass


@contextmanager
def window(root, name, trace=False):
    home = root / name
    home.mkdir(mode=0o700)
    config = home / 'config/docket'
    config.mkdir(parents=True)
    (config / 'config.toml').write_text(f"repos = ['{root}/demo']\nnotifications = false\n")
    env = dict(HOME=str(home), PATH='/usr/bin:/bin', XDG_RUNTIME_DIR=str(home),
               XDG_CONFIG_HOME=str(home / 'config'), XDG_DATA_HOME=str(home / 'data'),
               XDG_STATE_HOME=str(home / 'state'), XDG_CACHE_HOME=str(home / 'cache'))
    if trace:
        env['DOCKET_TRACE_GESTURES'] = '1'
    if trace == 'pair':
        env['DOCKET_TRACE_PAIR'] = '1'
    command = [str(Path('target/debug/docket').resolve()), 'ui']
    log = home / 'window.log'
    with log.open('wb') as output:
        process = subprocess.Popen(command, cwd=home, env=env, stdout=subprocess.DEVNULL,
                                   stderr=output, stdin=subprocess.DEVNULL)
        try:
            def ui(*args):
                if process.poll() is not None:
                    raise Failed('closed')
                data = subprocess.check_output(command + list(args), cwd=home, env=env,
                                               stderr=subprocess.PIPE, timeout=10)
                if args == ('events',):
                    return data
                state = json.loads(data)
                if state['pid'] != process.pid:
                    raise Failed('pid')
                return state

            yield process.pid, ui, log
        finally:
            if process.poll() is None:
                process.terminate()
                try:
                    process.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    process.kill()
                    process.wait()


def control(root):
    with window(root, 'A') as (a, first, _), window(root, 'B') as (b, second, _):
        input('2. Wait for both windows to load. Leave them open and press Return here. ')
        print('3. Watch Graph open in one window at a time. Do not click.')
        for name, pids, target, peer in [('A', (a, b), first, second), ('B', (b, a), second, first)]:
            before = target('state'), peer('state')
            reply = target('send', 'graph')
            time.sleep(1)
            after = target('state'), peer('state')
            result = control_result(pids, before, reply, after, target('events'))
            print(name, result)
            if result != 'ok':
                raise Failed(f'{name}-{result}')


def swipes(root):
    step = 1

    def prompt(instruction):
        nonlocal step
        step += 1
        return input(f'{step}. {instruction} ')

    prompt('In System Settings > Trackpad > More Gestures, note Swipe between pages, '
           'then set it to two fingers. Press Return here.')
    with window(root, 'A', trace=True) as (_, ui, log):
        prompt('Select demo, then click Board, Timeline and List in order. Press Return here.')
        if 'docket gesture: enabled' not in log.read_text(errors='replace'):
            raise Failed('trace')
        print('Focus the window for each attempt. Swipe beside the tabs, away from scrolling content.')
        print('Wait for motion to stop, then switch back to this terminal to press Return.')
        results = {}

        def attempt(name, instruction):
            time.sleep(2)  # Let momentum from the preceding attempt end.
            before = ui('state')
            with log.open('rb') as stream:
                stream.seek(0, os.SEEK_END)
                prompt(f'{instruction}, then press Return.')
                after = ui('state')
                lines = stream.read().decode(errors='replace').splitlines()
            result = swipe_result(name, lines, before, after)
            results[name] = result
            delta = after['history_position'] - before['history_position']
            print(f'{name} {result}: {gesture(lines)}, {before["tickets"]} -> {after["tickets"]}, history {delta:+d}')

        for name, (direction, _, _, _) in TRAVEL.items():
            attempt(name, f'Swipe {direction.lower()} with two fingers now')
        ui('send', 'list')
        attempt('cancel', 'Start Back, reverse and lift')
        prompt('Open Graph and choose an epic to see its nodes. Press Return.')
        attempt('graph', 'Pan horizontally over the graph with momentum')
        if prompt('Is there a scrolling project strip? Type y if so, otherwise press Return.') == 'y':
            attempt('strip', 'Pan horizontally over the project strip')
        ui('send', 'list')
        try:
            prompt('Turn Swipe between pages off. Press Return.')
            attempt('off', 'Swipe back beside the tabs with two fingers')
        finally:
            print('Restore Swipe between pages to its original setting.')
        prompt('Try Command-[ and Command-], then mouse side buttons if available. '
               'Check selection and scroll return. Press Return here.')
        prompt('Go Back, click a different tab and try Forward: the old branch should be gone. '
               'Do not submit actions. Press Return here.')
        # Keep the six core attempts together for dictation. Extra probes report live.
        for name in (*TRAVEL, 'cancel'):
            print(name, results[name])
        for name, result in results.items():
            if result != 'ok':
                raise Failed(f'{name}-{result}')


def capture(ui, log, instruction):
    before = ui('state')
    with log.open('rb') as stream:
        stream.seek(0, os.SEEK_END)
        input(f'{instruction}. Wait, then press Return here. ')
        after = ui('state')
        lines = stream.read().decode(errors='replace').splitlines()
    return lines, before, after


def swipe_pair(root):
    rows = []
    failures = []
    input('Note Swipe between pages in System Settings > Trackpad > More Gestures. '
          'Set it to two fingers, then press Return here. ')
    try:
        with window(root, 'A', trace='pair') as (_, ui, log):
            input('Select demo, click Board then List. Wait for it to load. Press Return here. ')
            if 'docket gesture: enabled' not in log.read_text(errors='replace'):
                raise Failed('trace')
            print('Focus the window for each attempt. Use two fingers over empty space beside '
                  'the tabs. Do this once per prompt. Wait two seconds after lifting. '
                  'No navigation expected.')
            for name, instruction in [('back', 'Swipe Back briskly once'),
                                      ('reverse', 'In the same spot start Back, reverse before lifting')]:
                row, error = summarize(*capture(ui, log, instruction))
                rows.append(f'{name} {row}')
                if error:
                    failures.append(f'{name}-{error}')
    finally:
        print('Restore the original Swipe between pages setting.')
    print('Send the next two lines even on FAIL. PASS means both traces completed.')
    print(' | '.join(rows))
    if failures:
        raise Failed(failures[0])


def swipe_detail(root):
    rows = []
    failures = []
    input('Note Swipe between pages in System Settings > Trackpad > More Gestures. '
          'Set it to two fingers, then press Return here. ')
    try:
        with window(root, 'A', trace=True) as (_, ui, log):
            input('Select demo, click Board then List. Wait for it to load. Press Return here. ')
            if 'docket gesture: enabled' not in log.read_text(errors='replace'):
                raise Failed('trace')
            print('For each prompt, focus the window without clicking a tab. Use two fingers. '
                  'Wait for motion to stop before returning here. No navigation expected.')

            def sample(name, instruction, back_sign=None):
                row, error, sign = judge(name, *capture(ui, log, instruction), back_sign)
                rows.append(row)
                if error:
                    failures.append(f'{name}-{error}')
                return sign

            back = sample('back', 'Swipe Back briskly beside the tabs, over empty space')
            sample('forward', 'Swipe Forward in the same spot', back)
            sample('reverse', 'Start Back there, reverse direction before lifting')
            input('Open Graph and choose an epic with visible nodes. Press Return here. ')
            sample('graph', 'Flick horizontally over the nodes to pan with momentum')
            input('Click List, turn Swipe between pages off, then press Return here. ')
            sample('off', 'Swipe Back beside the tabs over empty space', back)
    finally:
        print('Restore the original Swipe between pages setting.')
    print('Send these six lines (PASS means usable trace, not working navigation):')
    print(*rows, sep='\n')
    if failures:
        raise Failed(failures[0])


def interrupted(signum, frame):
    raise KeyboardInterrupt


def main():
    signal.signal(signal.SIGHUP, interrupted)
    signal.signal(signal.SIGTERM, interrupted)
    stage = 'build'
    try:
        print('1. Building docket…', flush=True)
        subprocess.run(['cargo', 'build', '--locked', '-p', 'docket-cli', '--target-dir', 'target'],
                       check=True)
        if os.uname().sysname != 'Darwin':
            print('The window check requires macOS.')
            raise Failed('macOS')
        stage = 'setup'
        with tempfile.TemporaryDirectory(dir='/tmp', prefix='docket-') as directory:
            root = Path(directory).resolve()
            subprocess.run(['git', 'clone', '-q', '--local', '--no-hardlinks', '.', root / 'demo'],
                           env=dict(HOME=str(root), PATH='/usr/bin:/bin'), check=True)
            stage = 'window'
            if sys.argv[1] == 'control':
                control(root)
            elif sys.argv[1] == 'pair':
                swipe_pair(root)
            elif sys.argv[1] == 'detail':
                swipe_detail(root)
            else:
                swipes(root)
    except Failed as error:
        return f'RESULT: FAIL {error}'
    except (KeyboardInterrupt, EOFError):
        return 'RESULT: FAIL stopped'
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError):
        return f'RESULT: FAIL {stage}'
    print('RESULT: PASS')


if __name__ == '__main__':
    failure = main()
    if failure:
        print(failure)
        sys.exit(1)
