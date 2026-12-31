"""User-level OS schedule registration for the local updater. No root required.

Linux uses systemd user units (timer, login oneshot, wake/reconnect watcher).
macOS uses a per-user LaunchAgent with RunAtLoad, StartInterval and WatchPaths.
Live service managers are never called when HOME is a scratch directory unless a
test supplies an explicit runner.
"""
import os
from pathlib import Path
import plistlib
import pwd
import stat
import subprocess
import sys
import tempfile

LABEL = 'org.docketapp.docket-updater'
LINUX_UNITS = (
    'docket-updater.service',
    'docket-updater.timer',
    'docket-updater-login.service',
    'docket-updater-watch.service',
)
LINUX_ENABLED = (
    'docket-updater.timer',
    'docket-updater-login.service',
    'docket-updater-watch.service',
)
MARKER = '# managed by docket updater schedule'
POLL_SECONDS = 300


def is_real_home():
    try:
        return Path.home().resolve() == Path(pwd.getpwuid(os.getuid()).pw_dir).resolve()
    except KeyError:
        return False


def _platform(platform):
    return sys.platform if platform is None else platform


def _systemd_dir():
    config = Path(os.getenv('XDG_CONFIG_HOME', ''))
    if not config.is_absolute():
        config = Path.home() / '.config'
    return config / 'systemd/user'


def _launch_agent_path():
    return Path.home() / 'Library/LaunchAgents' / f'{LABEL}.plist'


def job_paths(*, platform=None):
    if _platform(platform) == 'darwin':
        return [_launch_agent_path()]
    directory = _systemd_dir()
    return [directory / name for name in LINUX_UNITS]


def _safe_dir(path):
    path.mkdir(parents=True, exist_ok=True)
    if path.resolve() != path or path.is_symlink():
        raise ValueError(f'redirected schedule directory: {path}')


def _atomic_write_text(path, text):
    if path.is_symlink():
        raise ValueError(f'refusing to overwrite symlink: {path}')
    with tempfile.NamedTemporaryFile(dir=path.parent, mode='w', delete=False) as handle:
        handle.write(text)
        handle.flush()
        os.fsync(handle.fileno())
    os.replace(handle.name, path)


def _atomic_write_bytes(path, data):
    if path.is_symlink():
        raise ValueError(f'refusing to overwrite symlink: {path}')
    with tempfile.NamedTemporaryFile(dir=path.parent, mode='wb', delete=False) as handle:
        handle.write(data)
        handle.flush()
        os.fsync(handle.fileno())
    os.replace(handle.name, path)


def _run_os(argv, runner, *, check=False):
    if runner is not None:
        runner(argv)
    elif is_real_home():
        subprocess.run(argv, check=check, timeout=15 if check else None,
                       stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def _systemd_quote(value):
    text = str(value)
    if any(ch.isspace() or ch in '"\\\'' for ch in text):
        return '"' + text.replace('\\', '\\\\').replace('"', '\\"') + '"'
    return text


def _systemd_exec(python_exe, script, *extra):
    args = (str(part).replace('%', '%%').replace('$', '$$') for part in extra)
    return ' '.join(_systemd_quote(part) for part in (python_exe, script, *args))


def linux_units(python_exe, script, poll_args=()):
    timer_exec = _systemd_exec(python_exe, script, '--trigger', 'timer', *poll_args)
    login_exec = _systemd_exec(python_exe, script, '--trigger', 'login', *poll_args)
    watch_exec = _systemd_exec(python_exe, script, '--watch', *poll_args)
    return {
        'docket-updater.service': (
            f'{MARKER}\n'
            '[Unit]\n'
            'Description=Docket local updater poll\n'
            'After=network-online.target\n'
            'Wants=network-online.target\n\n'
            '[Service]\n'
            'Type=oneshot\n'
            f'ExecStart={timer_exec}\n'
        ),
        'docket-updater.timer': (
            f'{MARKER}\n'
            '[Unit]\n'
            'Description=Poll desktop docket install receipt every five minutes\n\n'
            '[Timer]\n'
            'OnStartupSec=0\n'
            f'OnUnitActiveSec={POLL_SECONDS}s\n'
            'Unit=docket-updater.service\n\n'
            '[Install]\n'
            'WantedBy=timers.target\n'
        ),
        'docket-updater-login.service': (
            f'{MARKER}\n'
            '[Unit]\n'
            'Description=Poll desktop docket install receipt at login\n'
            'After=network-online.target\n'
            'Wants=network-online.target\n\n'
            '[Service]\n'
            'Type=oneshot\n'
            f'ExecStart={login_exec}\n\n'
            '[Install]\n'
            'WantedBy=default.target\n'
        ),
        'docket-updater-watch.service': (
            f'{MARKER}\n'
            '[Unit]\n'
            'Description=Watch wake and reconnect events for docket local updater\n'
            'After=default.target\n\n'
            '[Service]\n'
            'Type=simple\n'
            f'ExecStart={watch_exec}\n'
            'Restart=on-failure\n'
            'RestartSec=30\n\n'
            '[Install]\n'
            'WantedBy=default.target\n'
        ),
    }


def mac_plist(root, python_exe, script, poll_args=()):
    return {
        'Label': LABEL,
        'ProgramArguments': [str(python_exe), str(script), '--trigger', 'timer', *poll_args],
        'RunAtLoad': True,
        'StartInterval': POLL_SECONDS,
        'WatchPaths': ['/Library/Preferences/SystemConfiguration'],
        'LimitLoadToSessionType': 'Aqua',
        'ProcessType': 'Background',
        'StandardOutPath': str(root / 'schedule.out.log'),
        'StandardErrorPath': str(root / 'schedule.err.log'),
    }


def install(root, *, script=None, python_exe=None, platform=None, runner=None):
    from enrollment import registration
    record = registration(root)
    if record is None:
        raise ValueError('cannot install schedule without enrollment grant')
    poll_args = []
    if record.get('hc'):
        poll_args.extend(['--hc', record['hc']])
    if source := record.get('build_source'):
        poll_args.extend(['--source', source['path'], '--fetch-remote', source['remote']])
    script = Path(__file__).resolve().with_name('updater_schedule.py') if script is None else Path(script).resolve()
    python_exe = Path(sys.executable) if python_exe is None else Path(python_exe)
    plat = _platform(platform)
    if plat == 'darwin':
        plist_path = _launch_agent_path()
        _safe_dir(plist_path.parent)
        payload = plistlib.dumps(mac_plist(root, python_exe, script, poll_args))
        if plist_path.is_file() and not plist_path.is_symlink() and plist_path.read_bytes() == payload:
            return [plist_path]
        _atomic_write_bytes(plist_path, payload)
        domain = f'gui/{os.getuid()}'
        _run_os(['launchctl', 'bootout', domain, str(plist_path)], runner)
        _run_os(['launchctl', 'bootstrap', domain, str(plist_path)], runner)
        return [plist_path]
    directory = _systemd_dir()
    _safe_dir(directory)
    written = []
    changed = False
    for name, body in linux_units(python_exe, script, poll_args).items():
        path = directory / name
        if not (path.is_file() and not path.is_symlink() and path.read_text() == body):
            _atomic_write_text(path, body)
            changed = True
        written.append(path)
    if changed:
        _run_os(['systemctl', '--user', 'daemon-reload'], runner)
        _run_os(['systemctl', '--user', 'enable', '--now', *LINUX_ENABLED], runner)
    return written


def _is_managed_file(path, plat, *, check):
    try:
        if not stat.S_ISREG(path.lstat().st_mode):
            return False
        if plat == 'darwin':
            data = plistlib.loads(path.read_bytes())
            return isinstance(data, dict) and data.get('Label') == LABEL
        return path.read_text().startswith(MARKER + '\n')
    except FileNotFoundError:
        return False
    except OSError:
        if check:
            raise
        return False
    except (ValueError, plistlib.InvalidFileException):
        return False


def _bootout(plist_path, runner, *, check):
    domain = f'gui/{os.getuid()}'
    try:
        _run_os(['launchctl', 'bootout', domain, str(plist_path)], runner, check=check)
    except subprocess.CalledProcessError:
        # An agent registered on disk may not be loaded in this session.
        try:
            _run_os(['launchctl', 'print', f'{domain}/{LABEL}'], runner, check=True)
        except subprocess.CalledProcessError as probe:
            if probe.returncode in (3, 113):  # No such process / service.
                return
        raise


def withdraw(*, platform=None, runner=None, check=False):
    plat = _platform(platform)
    paths = job_paths(platform=plat)
    directory = paths[0].parent
    redirected = directory.resolve() != directory
    if redirected and not check:
        return []
    managed = [path for path in paths if _is_managed_file(path, plat, check=check)]
    if not managed:
        return []
    if redirected:
        raise ValueError(f'redirected schedule directory: {directory}')
    if plat == 'darwin':
        _bootout(managed[0], runner, check=check)
    else:
        enabled = [path.name for path in managed if path.name in LINUX_ENABLED]
        if enabled:
            _run_os(['systemctl', '--user', 'disable', '--now', *enabled], runner, check=check)
        if check and directory / 'docket-updater.service' in managed:
            # A previous timer firing may still be writing status with the old code.
            _run_os(['systemctl', '--user', 'stop', 'docket-updater.service'], runner, check=True)
    for path in managed:
        path.unlink(missing_ok=True)
    if plat != 'darwin':
        _run_os(['systemctl', '--user', 'daemon-reload'], runner, check=check)
    return managed
