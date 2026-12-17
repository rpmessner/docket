"""Owner-only launch check; install for real, exercise only a private checkout."""
import json
from pathlib import Path
import signal
import socket
import subprocess
import sys
import tempfile
import time

from checks import visit
from install import APP, CARGO_ROOT, IDENTIFIER, command, install
from run import Failed, interrupted

CLI = CARGO_ROOT / 'bin/docket'


def retained(before, after, front, count):
    return (before['pid'] == after['pid'] == front and count == 1
            and before['machine'] == after['machine'] and visit(before) == visit(after))


def wait_for(code, check, seconds=15):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        result = check()
        if result:
            return result
        time.sleep(.15)
    raise Failed(code)


def refusal(root, env, state):
    # A responder whose PID cannot correspond to a running Darwin app.
    runtime = root / 'refusal'
    folder = runtime / 'docket'
    runtime.mkdir(mode=0o700)
    folder.mkdir(mode=0o700)
    with socket.socket(socket.AF_UNIX) as server:
        server.bind(str(folder / '999999.sock'))
        server.listen(1)
        server.settimeout(10)
        with subprocess.Popen([CLI, 'ui'], env=dict(env, XDG_RUNTIME_DIR=str(runtime)),
                              cwd=root, stdout=subprocess.PIPE) as process:
            try:
                with server.accept()[0] as peer:
                    peer.settimeout(5)
                    if peer.makefile('rb').readline(100) != b'"state"\n':
                        raise Failed('request')
                    peer.sendall(json.dumps({'state': dict(state, pid=999999)}).encode() + b'\n')
                output = process.communicate(timeout=10)[0]
                if process.returncode or output.strip() != b'A docket window is already open.':
                    raise Failed('refusal')
            finally:
                if process.poll() is None:
                    process.terminate()


def background_pid(pid, observation):
    if observation == 'gone':
        raise Failed('not-background gone')
    front, visible = map(int, observation.split())
    if front not in (pid, -1) and visible == 1:
        return front
    app = {pid: 'docket', -1: 'none'}.get(front, 'other')
    raise Failed(f'not-background front={app} visible={visible}')


def exercise(root, probe):
    env = dict(HOME=str(root), PATH='/usr/bin:/bin', XDG_RUNTIME_DIR=str(root),
               XDG_CONFIG_HOME=str(root / 'config'), XDG_DATA_HOME=str(root / 'data'),
               XDG_STATE_HOME=str(root / 'state'), XDG_CACHE_HOME=str(root / 'cache'))
    subprocess.run(['/usr/bin/git', 'clone', '-q', '--local', '--no-hardlinks', '.', root / 'demo'],
                   env=env, check=True)
    config = root / 'config/docket'
    config.mkdir(parents=True)
    (config / 'config.toml').write_text(f"repos = ['{root}/demo']\nnotifications = false\n")
    # LaunchServices, as from Finder, but with no access to the live control socket.
    launch = ['/usr/bin/open', '-n']
    for key, value in env.items():
        launch.extend(['--env', f'{key}={value}'])
    launch.append(APP)

    def ui(*args):
        return subprocess.check_output([CLI, 'ui', *args], cwd=root, env=env,
                                       stderr=subprocess.PIPE, timeout=12).strip()

    def ready():
        try:
            return json.loads(ui('state'))
        except subprocess.CalledProcessError:
            return None

    def observe(pid):
        return command(probe, 'observe', str(pid))

    def quit(pid):
        state = ready()
        if state and state['pid'] == pid and observe(pid) != 'gone':
            command(probe, 'quit', str(pid))
        wait_for('quit', lambda: observe(pid) == 'gone')

    print('Racing the CLI and LaunchServices…', flush=True)
    with subprocess.Popen([CLI, 'ui'], cwd=root, env=env) as shell:
        try:
            subprocess.run(launch, check=True, timeout=15)
            pid = wait_for('race', ready)['pid']
            try:
                wait_for('race-focus', lambda: observe(pid) == f'{pid} 1')
                if pid != shell.pid and shell.wait(timeout=10) != 0:
                    raise Failed('cli-exit')
                expected = '0' if pid == shell.pid else '1'
                wait_for('duplicate', lambda: command(probe, 'running', IDENTIFIER) == expected)
                if ready()['pid'] != pid:
                    raise Failed('race-pid')
            finally:
                quit(pid)
        finally:
            if shell.poll() is None:
                shell.terminate()

    print('Starting Docket. When Graph appears, click back into this terminal.', flush=True)
    subprocess.run(launch, check=True, timeout=15)
    pid = wait_for('cold', ready)['pid']
    try:
        wait_for('bundle', lambda: command(probe, 'running', IDENTIFIER) == '1')
        before = json.loads(ui('send', 'graph'))
        if before['pid'] != pid or before['machine'] != 'Local' or before['tickets'] != 'Graph':
            raise Failed('setup')
        input('Keep one Docket window visible. Click back into this terminal and press Return. '
              'When Docket comes forward, minimize it with its yellow button, '
              'wait two seconds and click its Dock icon. ')
        background = background_pid(pid, observe(pid))
        if ui('--machine', 'other') != b'Choose the machine in the open docket window.':
            raise Failed('machine')
        if observe(pid) != f'{background} 1' or ui():
            raise Failed('focus')
        wait_for('front', lambda: observe(pid) == f'{pid} 1')
        wait_for('minimize', lambda: observe(pid).endswith(' 0'), 60)
        wait_for('reopen', lambda: observe(pid) == f'{pid} 1', 60)
        if not retained(before, ready(), *map(int, observe(pid).split())):
            raise Failed('session')
        refusal(root, env, before)
    finally:
        quit(pid)
    with subprocess.Popen([CLI, 'ui'], cwd=root, env=env) as shell:
        try:
            after = wait_for('restart', ready)
            if after['pid'] != shell.pid or shell.pid == pid or after['machine'] != 'Local':
                raise Failed('restart-pid')
            wait_for('restart-focus', lambda: observe(shell.pid) == f'{shell.pid} 1')
            quit(shell.pid)
        finally:
            if shell.poll() is None:
                shell.terminate()


def main():
    signal.signal(signal.SIGHUP, interrupted)
    signal.signal(signal.SIGTERM, interrupted)
    stage = 'setup'
    try:
        if sys.platform != 'darwin':
            raise Failed('macOS')
        with tempfile.TemporaryDirectory(dir='/tmp', prefix='launch-') as directory:
            root = Path(directory).resolve()
            probe = root / 'probe'
            command('/usr/bin/xcrun', 'swiftc', 'scripts/mac/launch-probe.swift', '-o', probe)
            if command(probe, 'running', IDENTIFIER) != '0':
                raise Failed('quit-Docket-first')
            print('Keep this terminal and Docket on the same desktop, neither in full screen. '
                  'When Graph appears, click back into this terminal before pressing Return.', flush=True)
            for stage in ('install', 'reinstall-1', 'reinstall-2'):
                print(install(APP, CARGO_ROOT), flush=True)
            stage = 'launch'
            exercise(root, probe)
    except Failed as error:
        return f'FAIL {error}'
    except (KeyboardInterrupt, EOFError):
        return 'FAIL stopped'
    except (OSError, subprocess.SubprocessError, ValueError, KeyError, TypeError, OverflowError):
        return f'FAIL {stage}'
    return 'PASS'


if __name__ == '__main__':
    result = main()
    print('RESULT:', result)
    sys.exit(int(result != 'PASS'))
