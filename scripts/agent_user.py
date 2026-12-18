"""Desktop Linux agent-user separation: state check, setup, and undo."""
from __future__ import annotations

from dataclasses import dataclass
import grp
import json
import os
from pathlib import Path
import pwd
import re
import shlex
import shutil
import stat
import subprocess
import sys
import tempfile
from typing import Protocol


STATE_TODAY = 'Today'
STATE_DUAL = 'Dual'
STATE_SEPARATED = 'Separated'

DEFAULT_AGENT_USER = 'agent'
DEFAULT_GROUP = 'docket-agent'
DEFAULT_SHARED_DIR = Path('/srv/docket-work')
DEFAULT_MANIFEST = Path('/var/lib/docket-agent-user/manifest.json')
DEFAULT_CARGO_DENY_VERSION = '0.22.3'
DEFAULT_NODE_VERSION = 'lts'

FORBIDDEN_SHARED_ROOTS = frozenset({
    Path('/'), Path('/home'), Path('/etc'), Path('/usr'), Path('/var'),
    Path('/srv'), Path('/tmp'), Path('/root'), Path('/bin'), Path('/sbin'),
    Path('/lib'), Path('/opt'),
})


@dataclass(frozen=True)
class SetupConfig:
    owner_user: str
    agent_user: str
    agent_home: Path
    group: str
    shared_dir: Path
    data_dir: Path
    config_dir: Path
    manifest: Path
    repos: tuple[Path, ...] = ()
    node_version: str = DEFAULT_NODE_VERSION
    cargo_deny_version: str = DEFAULT_CARGO_DENY_VERSION


@dataclass(frozen=True)
class CommandAction:
    argv: tuple[str, ...]

    def format_lines(self) -> list[str]:
        return [shlex.join(self.argv)]


@dataclass(frozen=True)
class WriteFileAction:
    path: Path
    content: str
    mode: int
    owner: str
    group: str

    def format_lines(self) -> list[str]:
        header = (
            f'# write {self.path} (owner={self.owner}:{self.group}, mode={self.mode:04o})'
        )
        body = [f'#   {line}' for line in self.content.splitlines()]
        return [header, *body]


@dataclass(frozen=True)
class RemoveFileAction:
    path: Path

    def format_lines(self) -> list[str]:
        return [shlex.join(('rm', '-f', '--', str(self.path)))]


@dataclass(frozen=True)
class RmdirAction:
    path: Path

    def format_lines(self) -> list[str]:
        return [shlex.join(('rmdir', '--', str(self.path)))]


@dataclass(frozen=True)
class NoteAction:
    message: str

    def format_lines(self) -> list[str]:
        return [f'# {self.message}']


Action = CommandAction | WriteFileAction | RemoveFileAction | RmdirAction | NoteAction


class CommandRunner(Protocol):
    def run(self, argv: tuple[str, ...]) -> None: ...
    def write_file(self, path: Path, content: str, mode: int, owner: str, group: str) -> None: ...
    def remove_file(self, path: Path) -> None: ...
    def rmdir(self, path: Path) -> None: ...


class LiveRunner:
    def run(self, argv: tuple[str, ...]) -> None:
        subprocess.run(argv, check=True)

    def write_file(self, path: Path, content: str, mode: int, owner: str, group: str) -> None:
        if path.is_symlink():
            raise ValueError(f'refusing to overwrite symlink: {path}')
        if path.parent.is_symlink():
            raise ValueError(f'refusing to write under symlink parent: {path.parent}')
        uid = pwd.getpwnam(owner).pw_uid
        gid = grp.getgrnam(group).gr_gid
        fd, tmp_name = tempfile.mkstemp(prefix=f'.{path.name}.', dir=path.parent)
        try:
            with os.fdopen(fd, 'w', encoding='utf-8') as handle:
                handle.write(content)
                handle.flush()
                os.fsync(handle.fileno())
            os.chmod(tmp_name, mode)
            os.chown(tmp_name, uid, gid)
            os.replace(tmp_name, path)
        except Exception:
            try:
                os.unlink(tmp_name)
            except OSError:
                pass
            raise

    def remove_file(self, path: Path) -> None:
        if path.exists() or path.is_symlink():
            path.unlink()

    def rmdir(self, path: Path) -> None:
        path.rmdir()


@dataclass(frozen=True)
class PasswdEntry:
    name: str
    uid: int
    gid: int
    home: Path


@dataclass(frozen=True)
class GroupEntry:
    name: str
    gid: int
    members: tuple[str, ...]


@dataclass(frozen=True)
class ProcessInfo:
    pid: int
    uid: int
    comm: str


@dataclass(frozen=True)
class CheckConfig:
    owner_user: str
    agent_user: str
    group: str
    shared_dir: Path
    data_dir: Path
    config_dir: Path
    repos: tuple[Path, ...] = ()


@dataclass(frozen=True)
class StateReport:
    state: str
    user_ready: bool
    owner_records_owner_only: bool
    owner_agent_processes: tuple[str, ...]
    agent_user_processes: tuple[str, ...]
    reasons: tuple[str, ...]

    def to_dict(self) -> dict[str, object]:
        return {
            'state': self.state,
            'user_ready': self.user_ready,
            'owner_records_owner_only': self.owner_records_owner_only,
            'owner_agent_processes': list(self.owner_agent_processes),
            'agent_user_processes': list(self.agent_user_processes),
            'reasons': list(self.reasons),
        }


class System(Protocol):
    @property
    def platform(self) -> str: ...
    def geteuid(self) -> int: ...
    def passwd(self, name: str) -> PasswdEntry | None: ...
    def group(self, name: str) -> GroupEntry | None: ...
    def groups_for_user(self, name: str) -> tuple[str, ...]: ...
    def processes(self) -> list[ProcessInfo]: ...
    def getfacl(self, path: Path) -> str | None: ...
    def which(self, name: str) -> str | None: ...
    def lstat(self, path: Path) -> os.stat_result: ...


class PlatformError(ValueError):
    """Raised when invoked on an unsupported OS (e.g. macOS)."""


POSIX_NAME_RE = re.compile(r'^[a-z_][a-z0-9_-]{0,31}$')


def validate_posix_name(name: str, label: str) -> str:
    if not POSIX_NAME_RE.fullmatch(name):
        raise ValueError(f'invalid {label}: {name!r}')
    return name


def parse_getent_passwd(line: str) -> PasswdEntry:
    parts = line.rstrip('\r\n').split(':')
    if len(parts) < 7:
        raise ValueError(f'malformed getent passwd entry: {line!r}')
    return PasswdEntry(
        name=parts[0],
        uid=int(parts[2]),
        gid=int(parts[3]),
        home=Path(parts[5]),
    )


def parse_getent_group(line: str) -> GroupEntry:
    parts = line.rstrip('\r\n').split(':')
    if len(parts) < 4:
        raise ValueError(f'malformed getent group entry: {line!r}')
    members = tuple(m for m in parts[3].split(',') if m)
    return GroupEntry(
        name=parts[0],
        gid=int(parts[2]),
        members=members,
    )


class LiveSystem:
    @property
    def platform(self) -> str:
        return sys.platform

    def geteuid(self) -> int:
        return os.geteuid()

    def passwd(self, name: str) -> PasswdEntry | None:
        proc = subprocess.run(
            ['getent', 'passwd', '--', name],
            text=True,
            capture_output=True,
            timeout=5,
            check=False,
        )
        if proc.returncode == 2 or not proc.stdout.strip():
            return None
        if proc.returncode != 0:
            raise RuntimeError(f'getent passwd failed ({proc.returncode}): {proc.stderr.strip()}')
        return parse_getent_passwd(proc.stdout.splitlines()[0])

    def group(self, name: str) -> GroupEntry | None:
        proc = subprocess.run(
            ['getent', 'group', '--', name],
            text=True,
            capture_output=True,
            timeout=5,
            check=False,
        )
        if proc.returncode == 2 or not proc.stdout.strip():
            return None
        if proc.returncode != 0:
            raise RuntimeError(f'getent group failed ({proc.returncode}): {proc.stderr.strip()}')
        return parse_getent_group(proc.stdout.splitlines()[0])

    def groups_for_user(self, name: str) -> tuple[str, ...]:
        proc = subprocess.run(
            ['id', '-Gn', '--', name],
            text=True,
            capture_output=True,
            timeout=5,
            check=False,
        )
        if proc.returncode != 0:
            return ()
        return tuple(sorted(set(proc.stdout.split())))

    def processes(self) -> list[ProcessInfo]:
        found: list[ProcessInfo] = []
        proc_root = Path('/proc')
        if not proc_root.is_dir():
            return found
        for entry in proc_root.iterdir():
            if not entry.name.isdigit():
                continue
            pid = int(entry.name)
            try:
                comm = (entry / 'comm').read_text(encoding='utf-8', errors='replace').strip()
                status_text = (entry / 'status').read_text(encoding='utf-8', errors='replace')
            except OSError:
                continue
            uid = None
            for line in status_text.splitlines():
                if line.startswith('Uid:'):
                    fields = line.split()
                    if len(fields) >= 2 and fields[1].isdigit():
                        uid = int(fields[1])
                    break
            if uid is not None and comm:
                found.append(ProcessInfo(pid=pid, uid=uid, comm=comm))
        return found

    def getfacl(self, path: Path) -> str | None:
        exe = self.which('getfacl')
        if not exe:
            return None
        proc = subprocess.run(
            [exe, '-p', '--', str(path)],
            text=True,
            capture_output=True,
            timeout=5,
            check=False,
        )
        if proc.returncode != 0:
            return None
        return proc.stdout

    def which(self, name: str) -> str | None:
        return shutil.which(name)

    def lstat(self, path: Path) -> os.stat_result:
        return os.lstat(path)


def resolve_owner_user(explicit: str | None, *, system: System) -> str:
    if explicit:
        owner = validate_posix_name(explicit, 'owner user')
    else:
        sudo_user = os.environ.get('SUDO_USER', '').strip()
        if sudo_user and sudo_user != 'root':
            owner = validate_posix_name(sudo_user, 'owner user')
        else:
            owner = validate_posix_name(pwd.getpwuid(os.getuid()).pw_name, 'owner user')
    if owner == 'root':
        raise ValueError('owner user must not be root; pass --owner USER')
    return owner


def query_guard_paths(
    owner: PasswdEntry,
    *,
    docket_bin: str | None = None,
    system: System,
) -> dict[str, object] | None:
    candidate = docket_bin or system.which('docket')
    if not candidate:
        home_bin = owner.home / '.cargo' / 'bin' / 'docket'
        if home_bin.is_file() and os.access(home_bin, os.X_OK):
            candidate = str(home_bin)
    if not candidate:
        return None
    if system.geteuid() == 0:
        runuser = system.which('runuser')
        if not runuser:
            return None
        cmd = [
            'env', '-C', '/', runuser, '-u', owner.name, '--',
            'env', '-C', str(owner.home), f'HOME={owner.home}',
            candidate, 'guard', 'paths', '--json',
        ]
    else:
        cmd = [candidate, 'guard', 'paths', '--json']
    try:
        proc = subprocess.run(cmd, text=True, capture_output=True, timeout=10, check=False)
    except OSError:
        return None
    if proc.returncode != 0:
        return None
    try:
        data = json.loads(proc.stdout)
    except json.JSONDecodeError:
        return None
    return data if isinstance(data, dict) else None


def resolve_owner_paths(
    owner: PasswdEntry,
    *,
    data_dir: Path | None = None,
    config_dir: Path | None = None,
    docket_bin: str | None = None,
    system: System,
) -> tuple[Path, Path]:
    guard = None if (data_dir is not None and config_dir is not None) else query_guard_paths(
        owner, docket_bin=docket_bin, system=system
    )
    resolved_data = data_dir
    if resolved_data is None:
        if guard and isinstance(guard.get('data_root'), str):
            resolved_data = Path(guard['data_root'])
        else:
            xdg_data = os.environ.get('XDG_DATA_HOME', '') if system.geteuid() != 0 else ''
            if xdg_data and Path(xdg_data).is_absolute():
                resolved_data = Path(xdg_data) / 'docket'
            else:
                resolved_data = owner.home / '.local' / 'share' / 'docket'
    resolved_config = config_dir
    if resolved_config is None:
        if guard and isinstance(guard.get('config'), str):
            resolved_config = Path(guard['config']).parent
        else:
            xdg_config = os.environ.get('XDG_CONFIG_HOME', '') if system.geteuid() != 0 else ''
            if xdg_config and Path(xdg_config).is_absolute():
                resolved_config = Path(xdg_config) / 'docket'
            else:
                resolved_config = owner.home / '.config' / 'docket'
    return resolved_data, resolved_config


def format_state_report(report: StateReport) -> str:
    lines = [
        f'State: {report.state}',
        f'User ready: {"yes" if report.user_ready else "no"}',
        f'Owner records owner-only: {"yes" if report.owner_records_owner_only else "no"}',
        'Owner agent processes: '
        + (', '.join(report.owner_agent_processes) if report.owner_agent_processes else 'none'),
        'Agent user processes: '
        + (', '.join(report.agent_user_processes) if report.agent_user_processes else 'none'),
    ]
    if report.reasons:
        lines.append('Findings:')
        for reason in report.reasons:
            lines.append(f'  - {reason}')
    return '\n'.join(lines)


AGENT_PROCESS_NAMES = frozenset({'herdr-core', 'pi', 'claude', 'agy', 'codex', 'opencode'})
FORBIDDEN_AGENT_GROUPS = frozenset({
    'wheel', 'sudo', 'root', 'adm', 'input', 'uinput', 'tss', 'video', 'render', 'docker',
})


def _path_is_within(path: Path, parent: Path) -> bool:
    try:
        path.relative_to(parent)
        return True
    except ValueError:
        return False


def _acl_grants_access(acl_text: str | None, *, agent_user: str, group: str, write_only: bool) -> list[str]:
    """Return offending extended or default POSIX ACL entries granting access.

    Base mode entries (``group::...``, ``other::...``) are already checked via ``st_mode``,
    so only named user/group entries and ``default:`` entries are reported here.
    """
    if not acl_text:
        return []
    leaks: list[str] = []
    for raw in acl_text.splitlines():
        line = raw.strip()
        if not line or line.startswith('#'):
            continue
        effective = line.split('#', 1)[0].strip()
        parts = effective.split(':')
        if len(parts) < 3:
            continue
        is_default = parts[0] == 'default'
        if is_default:
            parts = parts[1:]
            if len(parts) < 3:
                continue
        tag, qualifier, perms = parts[0], parts[1], parts[2]
        if tag == 'mask':
            continue
        if is_default:
            relevant = (
                (tag == 'user' and qualifier == agent_user)
                or (tag == 'group' and qualifier in ('', group))
                or tag == 'other'
            )
        else:
            relevant = (
                (tag == 'user' and qualifier == agent_user)
                or (tag == 'group' and qualifier == group)
            )
        if not relevant:
            continue
        bad = ('w' in perms) if write_only else any(ch in perms for ch in ('r', 'w', 'x'))
        if bad:
            leaks.append(effective)
    return leaks


def _parse_recursive_getfacl(acl_output: str | None) -> dict[Path, str]:
    """Split ``getfacl -R -p`` output into a mapping of Path -> per-entry ACL block."""
    if not acl_output:
        return {}
    result: dict[Path, str] = {}
    current_path: Path | None = None
    buf: list[str] = []
    for line in acl_output.splitlines():
        if line.startswith('# file: '):
            if current_path is not None:
                result[current_path] = '\n'.join(buf)
            raw_path = line[len('# file: '):].strip()
            current_path = Path(raw_path)
            buf = [line]
        elif current_path is not None:
            buf.append(line)
    if current_path is not None:
        result[current_path] = '\n'.join(buf)
    return result


def _get_tree_acls(root: Path, system: System) -> dict[Path, str]:
    if isinstance(system, LiveSystem):
        exe = system.which('getfacl')
        if not exe:
            return {}
        proc = subprocess.run(
            [exe, '-R', '-p', '-P', '--', str(root)],
            text=True,
            capture_output=True,
            timeout=15,
            check=False,
        )
        if proc.returncode != 0:
            return {}
        return _parse_recursive_getfacl(proc.stdout)
    return {}


def _check_strict_owner_tree(
    root: Path,
    owner_uid: int,
    label: str,
    reasons: list[str],
    *,
    system: System,
    agent_user: str,
    group: str,
) -> bool:
    if not root.exists() and not root.is_symlink():
        reasons.append(f'{label} missing: {root}')
        return False
    if root.is_symlink():
        reasons.append(f'{label} must not be a symlink: {root}')
        return False
    st = system.lstat(root)
    if not stat.S_ISDIR(st.st_mode):
        reasons.append(f'{label} must be a directory: {root}')
        return False
    ok = True
    tree_acls = _get_tree_acls(root, system)

    def inspect_entry(entry: Path) -> None:
        nonlocal ok
        if entry.is_symlink():
            reasons.append(f'{label} contains symlink: {entry}')
            ok = False
            return
        est = system.lstat(entry)
        if est.st_uid != owner_uid:
            reasons.append(f'{label} owned by uid {est.st_uid}, expected {owner_uid}: {entry}')
            ok = False
        if est.st_mode & 0o077:
            reasons.append(
                f'{label} permissions {oct(est.st_mode & 0o777)} allow group/other access: {entry}'
            )
            ok = False
        acl_text = tree_acls.get(entry) if tree_acls else system.getfacl(entry)
        leaks = _acl_grants_access(
            acl_text, agent_user=agent_user, group=group, write_only=False
        )
        if leaks:
            reasons.append(f'{label} ACL grants access ({", ".join(leaks)}): {entry}')
            ok = False

    inspect_entry(root)
    for dirpath, dirnames, filenames in os.walk(root, followlinks=False):
        base = Path(dirpath)
        for name in sorted(dirnames) + sorted(filenames):
            inspect_entry(base / name)
    return ok


def _check_readonly_owner_tree(
    root: Path,
    owner_uid: int,
    label: str,
    reasons: list[str],
    *,
    system: System,
    agent_user: str,
    group: str,
) -> bool:
    """Owner-writable, never writable by group/other, never accessible by other."""
    if root.is_symlink():
        reasons.append(f'{label} must not be a symlink: {root}')
        return False
    st = system.lstat(root)
    ok = True
    tree_acls = _get_tree_acls(root, system) if stat.S_ISDIR(st.st_mode) else {}

    def inspect_entry(entry: Path) -> None:
        nonlocal ok
        if entry.is_symlink():
            reasons.append(f'{label} contains symlink: {entry}')
            ok = False
            return
        est = system.lstat(entry)
        if est.st_uid != owner_uid:
            reasons.append(f'{label} owned by uid {est.st_uid}, expected {owner_uid}: {entry}')
            ok = False
        if est.st_mode & 0o2027:
            reasons.append(
                f'{label} permissions {oct(est.st_mode & 0o7777)} allow group write/setgid or other access: {entry}'
            )
            ok = False
        acl_text = tree_acls.get(entry) if tree_acls else system.getfacl(entry)
        leaks = _acl_grants_access(
            acl_text, agent_user=agent_user, group=group, write_only=True
        )
        if leaks:
            reasons.append(f'{label} ACL grants write ({", ".join(leaks)}): {entry}')
            ok = False

    inspect_entry(root)
    if stat.S_ISDIR(st.st_mode):
        for dirpath, dirnames, filenames in os.walk(root, followlinks=False):
            base = Path(dirpath)
            for name in sorted(dirnames) + sorted(filenames):
                inspect_entry(base / name)
    return ok


def _git_common_dir(repo: Path) -> Path | None:
    dot_git = repo / '.git'
    if dot_git.is_dir() and not dot_git.is_symlink():
        return dot_git
    if dot_git.is_file() and not dot_git.is_symlink():
        text = dot_git.read_text(encoding='utf-8').strip()
        if text.startswith('gitdir:'):
            raw = text.split(':', 1)[1].strip()
            gitdir = Path(raw)
            if not gitdir.is_absolute():
                gitdir = (repo / gitdir).resolve()
            commondir = gitdir / 'commondir'
            if commondir.is_file():
                rel = commondir.read_text(encoding='utf-8').strip()
                common = Path(rel)
                if not common.is_absolute():
                    common = (gitdir / common).resolve()
                return common
            return gitdir
    return None


def discover_repos(shared_dir: Path, extra_repos: tuple[Path, ...] = ()) -> tuple[Path, ...]:
    found: list[Path] = []
    seen: set[Path] = set()
    if shared_dir.is_dir() and not shared_dir.is_symlink():
        for dirpath, dirnames, filenames in os.walk(shared_dir, followlinks=False):
            base = Path(dirpath)
            if '.git' in dirnames or '.git' in filenames:
                resolved = base.resolve()
                if resolved not in seen:
                    seen.add(resolved)
                    found.append(resolved)
                dirnames[:] = []
    for repo in extra_repos:
        resolved = repo.resolve()
        if resolved not in seen:
            seen.add(resolved)
            found.append(resolved)
    return tuple(sorted(found))


def _check_shared_dir(
    shared_dir: Path,
    shared_gid: int,
    owner_home: Path,
    agent_home: Path,
    reasons: list[str],
    *,
    system: System,
) -> bool:
    if not shared_dir.exists() and not shared_dir.is_symlink():
        reasons.append(f'shared_dir missing: {shared_dir}')
        return False
    if shared_dir.is_symlink():
        reasons.append(f'shared_dir must not be a symlink: {shared_dir}')
        return False
    ok = True
    if _path_is_within(shared_dir, owner_home):
        reasons.append(f'shared_dir must not be inside owner home: {shared_dir}')
        ok = False
    if _path_is_within(shared_dir, agent_home):
        reasons.append(f'shared_dir must not be inside agent home: {shared_dir}')
        ok = False
    st = system.lstat(shared_dir)
    if not stat.S_ISDIR(st.st_mode):
        reasons.append(f'shared_dir must be a directory: {shared_dir}')
        return False
    if st.st_gid != shared_gid:
        reasons.append(f'shared_dir group gid {st.st_gid}, expected {shared_gid}: {shared_dir}')
        ok = False
    if (st.st_mode & 0o060) != 0o060:
        reasons.append(f'shared_dir missing group rw permissions: {shared_dir}')
        ok = False
    if not (st.st_mode & stat.S_ISGID):
        reasons.append(f'shared_dir missing setgid bit: {shared_dir}')
        ok = False
    if st.st_mode & 0o002:
        reasons.append(f'shared_dir must not be world-writable: {shared_dir}')
        ok = False
    return ok


def _check_non_writable_ancestors(
    path: Path,
    stop_at: Path,
    owner_uid: int,
    label: str,
    reasons: list[str],
    *,
    system: System,
    agent_user: str,
    group: str,
) -> bool:
    """Verify stop_at and any intermediate dirs up to path are owned by owner and not group/other writable."""
    ok = True
    ancestors: list[Path] = []
    if _path_is_within(path, stop_at):
        cur = path.parent
        while True:
            ancestors.append(cur)
            if cur == stop_at or cur.parent == cur:
                break
            cur = cur.parent
    else:
        ancestors.append(stop_at)
    for anc in ancestors:
        if not anc.exists() or anc.is_symlink():
            reasons.append(f'{label} ancestor missing or symlink: {anc}')
            ok = False
            continue
        st = system.lstat(anc)
        if st.st_uid != owner_uid:
            reasons.append(f'{label} ancestor owned by uid {st.st_uid}, expected {owner_uid}: {anc}')
            ok = False
        if st.st_mode & 0o022:
            reasons.append(
                f'{label} ancestor permissions {oct(st.st_mode & 0o777)} allow group/other write: {anc}'
            )
            ok = False
        leaks = _acl_grants_access(
            system.getfacl(anc), agent_user=agent_user, group=group, write_only=True
        )
        if leaks:
            reasons.append(f'{label} ancestor ACL grants write ({", ".join(leaks)}): {anc}')
            ok = False
    return ok


def check_state(config: CheckConfig, *, system: System | None = None) -> StateReport:
    if system is None:
        system = LiveSystem()
    if system.platform != 'linux':
        raise PlatformError(f'desktop Linux only; unsupported platform: {system.platform}')

    reasons: list[str] = []
    owner = system.passwd(config.owner_user)
    if owner is None:
        reasons.append(f'owner user not found: {config.owner_user}')
        return StateReport(
            state=STATE_TODAY,
            user_ready=False,
            owner_records_owner_only=False,
            owner_agent_processes=(),
            agent_user_processes=(),
            reasons=tuple(reasons),
        )

    agent = system.passwd(config.agent_user)
    grp = system.group(config.group)
    user_ready = True

    if agent is None:
        reasons.append(f'agent user not found: {config.agent_user}')
        user_ready = False
    else:
        if agent.uid == owner.uid:
            reasons.append(f'agent user {config.agent_user} shares uid {owner.uid} with owner')
            user_ready = False
        if agent.home == owner.home:
            reasons.append(f'agent home matches owner home: {agent.home}')
            user_ready = False
        elif not agent.home.exists() or agent.home.is_symlink():
            reasons.append(f'agent home missing or symlink: {agent.home}')
            user_ready = False
        else:
            ast = system.lstat(agent.home)
            if not stat.S_ISDIR(ast.st_mode) or ast.st_uid != agent.uid or (ast.st_mode & 0o077):
                reasons.append(f'agent home must be 0700 owned by {config.agent_user}: {agent.home}')
                user_ready = False
        agent_groups = set(system.groups_for_user(config.agent_user))
        owner_primary_group = next(
            (g for g in system.groups_for_user(config.owner_user)
             if (ge := system.group(g)) is not None and ge.gid == owner.gid),
            None,
        )
        forbidden = set(FORBIDDEN_AGENT_GROUPS)
        if owner_primary_group and owner_primary_group != config.group:
            forbidden.add(owner_primary_group)
        bad_groups = sorted(agent_groups & forbidden)
        if bad_groups:
            reasons.append(
                f'agent user {config.agent_user} belongs to forbidden group(s): {", ".join(bad_groups)}'
            )
            user_ready = False

    if grp is None:
        reasons.append(f'shared group not found: {config.group}')
        user_ready = False
    else:
        owner_in_group = config.group in system.groups_for_user(config.owner_user)
        agent_in_group = agent is not None and config.group in system.groups_for_user(config.agent_user)
        if not owner_in_group:
            reasons.append(f'owner {config.owner_user} not in group {config.group}')
            user_ready = False
        if agent is not None and not agent_in_group:
            reasons.append(f'agent {config.agent_user} not in group {config.group}')
            user_ready = False
        if agent is not None:
            if not _check_shared_dir(
                config.shared_dir, grp.gid, owner.home, agent.home, reasons, system=system
            ):
                user_ready = False

    owner_records_ok = True
    if not _check_non_writable_ancestors(
        config.data_dir,
        owner.home,
        owner.uid,
        'owner_home',
        reasons,
        system=system,
        agent_user=config.agent_user,
        group=config.group,
    ):
        owner_records_ok = False
    if not _check_non_writable_ancestors(
        config.config_dir,
        owner.home,
        owner.uid,
        'owner_home',
        reasons,
        system=system,
        agent_user=config.agent_user,
        group=config.group,
    ):
        owner_records_ok = False
    if not _check_strict_owner_tree(
        config.data_dir,
        owner.uid,
        'data_dir',
        reasons,
        system=system,
        agent_user=config.agent_user,
        group=config.group,
    ):
        owner_records_ok = False
    if not _check_strict_owner_tree(
        config.config_dir,
        owner.uid,
        'config_dir',
        reasons,
        system=system,
        agent_user=config.agent_user,
        group=config.group,
    ):
        owner_records_ok = False

    seen_common: set[Path] = set()
    for repo in discover_repos(config.shared_dir, config.repos):
        common = _git_common_dir(repo)
        if common is not None:
            common_resolved = common.resolve()
            if common_resolved not in seen_common:
                seen_common.add(common_resolved)
                git_docket = common_resolved / 'docket'
                if not git_docket.exists() and not git_docket.is_symlink():
                    reasons.append(f'git_common/docket missing: {git_docket}')
                    owner_records_ok = False
                elif not _check_readonly_owner_tree(
                    git_docket,
                    owner.uid,
                    'git_common/docket',
                    reasons,
                    system=system,
                    agent_user=config.agent_user,
                    group=config.group,
                ):
                    owner_records_ok = False
        for legacy_name in ('questions', 'steps'):
            legacy = repo / legacy_name
            if legacy.exists() or legacy.is_symlink():
                if not _check_readonly_owner_tree(
                    legacy,
                    owner.uid,
                    f'checkout/{legacy_name}',
                    reasons,
                    system=system,
                    agent_user=config.agent_user,
                    group=config.group,
                ):
                    owner_records_ok = False

    procs = system.processes()
    owner_procs = tuple(
        f'{p.comm}({p.pid})' for p in procs if p.uid == owner.uid and p.comm in AGENT_PROCESS_NAMES
    )
    agent_procs = tuple(
        f'{p.comm}({p.pid})'
        for p in procs
        if agent is not None and p.uid == agent.uid and p.comm in AGENT_PROCESS_NAMES
    )

    if not user_ready or not owner_records_ok:
        state = STATE_TODAY
    elif agent_procs and not owner_procs:
        state = STATE_SEPARATED
    else:
        state = STATE_DUAL

    return StateReport(
        state=state,
        user_ready=user_ready,
        owner_records_owner_only=owner_records_ok,
        owner_agent_processes=owner_procs,
        agent_user_processes=agent_procs,
        reasons=tuple(reasons),
    )


def _require_tool(system: System, name: str, *, preferred: tuple[str, ...] = ()) -> str:
    for candidate in preferred:
        if Path(candidate).is_file() and os.access(candidate, os.X_OK):
            return candidate
    found = system.which(name)
    if not found:
        raise ValueError(f'required tool not found on PATH: {name}')
    return found


def _primary_group_name(user: PasswdEntry, system: System) -> str:
    for group_name in system.groups_for_user(user.name):
        grp_entry = system.group(group_name)
        if grp_entry is not None and grp_entry.gid == user.gid:
            return group_name
    return user.name


def _read_manifest(path: Path) -> dict[str, object] | None:
    if path.is_symlink():
        raise ValueError(f'refusing symlink manifest: {path}')
    if not path.exists():
        return None
    try:
        data = json.loads(path.read_text(encoding='utf-8'))
    except (OSError, json.JSONDecodeError) as error:
        raise ValueError(f'invalid manifest {path}: {error}') from error
    if not isinstance(data, dict) or data.get('version') != 1:
        raise ValueError(f'unsupported manifest format: {path}')
    return data


def _validate_setup_config(config: SetupConfig, owner: PasswdEntry, system: System) -> None:
    validate_posix_name(config.owner_user, 'owner user')
    validate_posix_name(config.agent_user, 'agent user')
    validate_posix_name(config.group, 'group')
    if config.owner_user == 'root':
        raise ValueError('owner user must not be root')
    if config.owner_user == config.agent_user:
        raise ValueError('agent user must differ from owner user')
    for label, path in (
        ('agent_home', config.agent_home),
        ('shared_dir', config.shared_dir),
        ('data_dir', config.data_dir),
        ('config_dir', config.config_dir),
        ('manifest', config.manifest),
    ):
        if not path.is_absolute():
            raise ValueError(f'{label} must be an absolute path: {path}')
        if path.is_symlink():
            raise ValueError(f'{label} must not be a symlink: {path}')
    if config.agent_home in FORBIDDEN_SHARED_ROOTS or _path_is_within(config.agent_home, owner.home):
        raise ValueError(f'unsafe agent_home: {config.agent_home}')
    if (
        config.shared_dir in FORBIDDEN_SHARED_ROOTS
        or _path_is_within(config.shared_dir, owner.home)
        or _path_is_within(config.shared_dir, config.agent_home)
    ):
        raise ValueError(
            f'shared_dir must live outside owner/agent homes and system roots: {config.shared_dir}'
        )
    if config.shared_dir.exists() and not config.shared_dir.is_dir():
        raise ValueError(f'shared_dir exists and is not a directory: {config.shared_dir}')
    existing_agent = system.passwd(config.agent_user)
    if existing_agent is not None:
        if existing_agent.uid == owner.uid:
            raise ValueError(f'existing agent user {config.agent_user} shares uid with owner')
        if existing_agent.home != config.agent_home:
            raise ValueError(
                f'existing agent user {config.agent_user} has home {existing_agent.home}, '
                f'expected {config.agent_home}; pass --agent-home {existing_agent.home}'
            )
        owner_primary = _primary_group_name(owner, system)
        forbidden = set(FORBIDDEN_AGENT_GROUPS)
        if owner_primary != config.group:
            forbidden.add(owner_primary)
        bad = sorted(set(system.groups_for_user(config.agent_user)) & forbidden)
        if bad:
            raise ValueError(
                f'existing agent user {config.agent_user} is in forbidden group(s): {", ".join(bad)}'
            )


def _mise_config_content(shared_dir: Path, node_version: str) -> str:
    return (
        '# Managed by docket scripts/agent-user-setup\n'
        '[settings]\n'
        f'trusted_config_paths = [{json.dumps(str(shared_dir))}]\n'
        '\n'
        '[tools]\n'
        'rust = "stable"\n'
        f'node = {json.dumps(node_version)}\n'
    )


def _agent_profile_content() -> str:
    return (
        '# Managed by docket scripts/agent-user-setup\n'
        'umask 002\n'
        'export RUSTUP_HOME="$HOME/.rustup"\n'
        'export CARGO_HOME="$HOME/.cargo"\n'
        'export MISE_DATA_DIR="$HOME/.local/share/mise"\n'
        'export MISE_CONFIG_DIR="$HOME/.config/mise"\n'
        'export PATH="$HOME/.local/share/mise/shims:$HOME/.cargo/bin:$HOME/.local/bin:$PATH"\n'
    )


def _agent_bashrc_content() -> str:
    return (
        '# Managed by docket scripts/agent-user-setup\n'
        '[ -f "$HOME/.profile" ] && . "$HOME/.profile"\n'
    )


def _as_agent(agent_user: str, agent_home: Path, *cmd: str, env_vars: tuple[str, ...] = ()) -> CommandAction:
    return CommandAction((
        'env', '-C', '/',
        'runuser', '-u', agent_user, '--',
        'env', '-C', str(agent_home), *env_vars, *cmd,
    ))


def plan_setup(
    config: SetupConfig,
    *,
    system: System | None = None,
) -> tuple[list[Action], dict[str, object]]:
    if system is None:
        system = LiveSystem()
    if system.platform != 'linux':
        raise PlatformError(f'desktop Linux only; unsupported platform: {system.platform}')

    owner = system.passwd(config.owner_user)
    if owner is None:
        raise ValueError(f'owner user not found: {config.owner_user}')
    _validate_setup_config(config, owner, system)

    mise_bin = _require_tool(system, 'mise', preferred=('/usr/sbin/mise', '/usr/bin/mise'))
    for tool in ('groupadd', 'useradd', 'gpasswd', 'runuser', 'git', 'setfacl'):
        _require_tool(system, tool)

    prior = _read_manifest(config.manifest)
    owner_primary = _primary_group_name(owner, system)
    existing_group = system.group(config.group)
    existing_agent = system.passwd(config.agent_user)
    agent_primary = (
        _primary_group_name(existing_agent, system) if existing_agent is not None else config.agent_user
    )

    actions: list[Action] = []

    created_group = bool(prior and prior.get('created_group')) or (existing_group is None)
    if existing_group is None:
        actions.append(CommandAction(('groupadd', '--system', config.group)))

    owner_in_group = config.group in system.groups_for_user(config.owner_user)
    added_owner_to_group = bool(prior and prior.get('added_owner_to_group')) or (not owner_in_group)
    if not owner_in_group:
        actions.append(CommandAction(('gpasswd', '-a', config.owner_user, config.group)))

    created_user = bool(prior and prior.get('created_user')) or (existing_agent is None)
    added_agent_to_group = bool(prior and prior.get('added_agent_to_group'))
    if existing_agent is None:
        actions.append(
            CommandAction((
                'useradd',
                '--system',
                '--create-home',
                '--home-dir', str(config.agent_home),
                '--user-group',
                '--groups', config.group,
                '--shell', '/bin/bash',
                '--comment', 'Docket build agent',
                config.agent_user,
            ))
        )
    else:
        if config.group not in system.groups_for_user(config.agent_user):
            added_agent_to_group = True
            actions.append(CommandAction(('gpasswd', '-a', config.agent_user, config.group)))
        if not config.agent_home.exists():
            actions.append(
                CommandAction((
                    'install', '-d', '-m', '0700',
                    '-o', config.agent_user, '-g', agent_primary,
                    str(config.agent_home),
                ))
            )

    actions.append(CommandAction(('chown', f'{config.agent_user}:{agent_primary}', str(config.agent_home))))
    actions.append(CommandAction(('chmod', '0700', str(config.agent_home))))
    actions.append(CommandAction(('setfacl', '-b', str(config.agent_home))))

    # Agent home toolchains (mise, rustup, cargo, cargo-deny, node)
    local_bin = config.agent_home / '.local' / 'bin'
    mise_cfg_dir = config.agent_home / '.config' / 'mise'
    mise_data_dir = config.agent_home / '.local' / 'share' / 'mise'
    mise_cfg_file = mise_cfg_dir / 'config.toml'
    profile_file = config.agent_home / '.profile'
    bashrc_file = config.agent_home / '.bashrc'
    gitconfig_file = config.agent_home / '.gitconfig'
    mise_link = local_bin / 'mise'

    actions.append(
        _as_agent(
            config.agent_user,
            config.agent_home,
            'install', '-d', '-m', '0700',
            str(local_bin), str(mise_cfg_dir), str(mise_data_dir),
        )
    )
    actions.append(
        _as_agent(
            config.agent_user,
            config.agent_home,
            'ln', '-sfn', mise_bin, str(mise_link),
        )
    )
    actions.append(
        WriteFileAction(
            path=mise_cfg_file,
            content=_mise_config_content(config.shared_dir, config.node_version),
            mode=0o600,
            owner=config.agent_user,
            group=agent_primary,
        )
    )
    actions.append(
        WriteFileAction(
            path=profile_file,
            content=_agent_profile_content(),
            mode=0o600,
            owner=config.agent_user,
            group=agent_primary,
        )
    )
    actions.append(
        WriteFileAction(
            path=bashrc_file,
            content=_agent_bashrc_content(),
            mode=0o600,
            owner=config.agent_user,
            group=agent_primary,
        )
    )

    safe_pattern = f'{config.shared_dir}/*'
    actions.append(
        _as_agent(
            config.agent_user,
            config.agent_home,
            'git', 'config', '--file', str(gitconfig_file),
            '--fixed-value', '--replace-all', 'safe.directory', safe_pattern, safe_pattern,
            env_vars=(f'HOME={config.agent_home}',),
        )
    )
    for extra_repo in config.repos:
        resolved_extra = str(extra_repo.resolve())
        if not _path_is_within(Path(resolved_extra), config.shared_dir):
            actions.append(
                _as_agent(
                    config.agent_user,
                    config.agent_home,
                    'git', 'config', '--file', str(gitconfig_file),
                    '--fixed-value', '--replace-all', 'safe.directory',
                    resolved_extra, resolved_extra,
                    env_vars=(f'HOME={config.agent_home}',),
                )
            )

    agent_env = (
        f'HOME={config.agent_home}',
        f'RUSTUP_HOME={config.agent_home / ".rustup"}',
        f'CARGO_HOME={config.agent_home / ".cargo"}',
        f'MISE_DATA_DIR={mise_data_dir}',
        f'MISE_CONFIG_DIR={mise_cfg_dir}',
        f'MISE_CACHE_DIR={config.agent_home / ".cache" / "mise"}',
        f'MISE_STATE_DIR={config.agent_home / ".local" / "state" / "mise"}',
        f'PATH={mise_data_dir / "shims"}:{config.agent_home / ".cargo" / "bin"}:{local_bin}:/usr/local/bin:/usr/bin:/bin',
    )
    actions.append(
        _as_agent(
            config.agent_user, config.agent_home,
            mise_bin, 'install', '--yes',
            env_vars=agent_env,
        )
    )
    actions.append(
        _as_agent(
            config.agent_user, config.agent_home,
            mise_bin, 'exec', '--',
            'rustup', 'component', 'add', 'rustfmt', 'clippy',
            env_vars=agent_env,
        )
    )
    actions.append(
        _as_agent(
            config.agent_user, config.agent_home,
            mise_bin, 'exec', '--',
            'cargo', 'install', 'cargo-deny',
            '--version', config.cargo_deny_version, '--locked',
            env_vars=agent_env,
        )
    )

    # Shared checkout root
    created_shared_dir = bool(prior and prior.get('created_shared_dir')) or (not config.shared_dir.exists())
    if not config.shared_dir.exists():
        actions.append(
            CommandAction((
                'install', '-d', '-m', '2770',
                '-o', config.owner_user, '-g', config.group,
                str(config.shared_dir),
            ))
        )
    else:
        actions.append(CommandAction(('chown', f'{config.owner_user}:{config.group}', str(config.shared_dir))))
        actions.append(CommandAction(('chmod', '2770', str(config.shared_dir))))
    actions.append(
        CommandAction((
            'setfacl', '-m',
            f'u:{config.owner_user}:rwx,g:{config.group}:rwx,m::rwx,o::---',
            str(config.shared_dir),
        ))
    )
    actions.append(
        CommandAction((
            'setfacl', '-d', '-m',
            f'u:{config.owner_user}:rwX,g:{config.group}:rwX,m::rwx,o::---',
            str(config.shared_dir),
        ))
    )

    # Shared repos + owner-only .git/docket protection
    repos = discover_repos(config.shared_dir, config.repos)
    seen_common: set[Path] = set()
    for repo in repos:
        actions.append(CommandAction(('git', '-C', str(repo), 'config', 'core.sharedRepository', 'group')))
        actions.append(CommandAction(('chgrp', '-R', config.group, str(repo))))
        actions.append(CommandAction(('chmod', '-R', 'g+rwX,o-rwx', str(repo))))
        actions.append(CommandAction(('find', str(repo), '-type', 'd', '-exec', 'chmod', 'g+s', '{}', '+')))
        actions.append(
            CommandAction((
                'setfacl', '-R', '-m',
                f'g:{config.group}:rwX,m::rwx,o::---',
                str(repo),
            ))
        )
        actions.append(
            CommandAction((
                'find', str(repo), '-type', 'd', '-exec',
                'setfacl', '-d', '-m',
                f'u:{config.owner_user}:rwX,g:{config.group}:rwX,m::rwx,o::---',
                '{}', '+',
            ))
        )
        common = _git_common_dir(repo)
        if common is not None:
            common_resolved = common.resolve()
            if common_resolved not in seen_common:
                seen_common.add(common_resolved)
                if not _path_is_within(common_resolved, repo):
                    actions.append(CommandAction(('chgrp', '-R', config.group, str(common_resolved))))
                    actions.append(CommandAction(('chmod', '-R', 'g+rwX,o-rwx', str(common_resolved))))
                    actions.append(
                        CommandAction(('find', str(common_resolved), '-type', 'd', '-exec', 'chmod', 'g+s', '{}', '+'))
                    )
                    actions.append(
                        CommandAction((
                            'setfacl', '-R', '-m',
                            f'g:{config.group}:rwX,m::rwx,o::---',
                            str(common_resolved),
                        ))
                    )
                    actions.append(
                        CommandAction((
                            'find', str(common_resolved), '-type', 'd', '-exec',
                            'setfacl', '-d', '-m',
                            f'u:{config.owner_user}:rwX,g:{config.group}:rwX,m::rwx,o::---',
                            '{}', '+',
                        ))
                    )
                git_docket = common_resolved / 'docket'
                if not git_docket.exists():
                    actions.append(
                        CommandAction((
                            'install', '-d', '-m', '0750',
                            '-o', config.owner_user, '-g', config.group,
                            str(git_docket),
                        ))
                    )
                actions.append(
                    CommandAction(('chown', '-R', f'{config.owner_user}:{config.group}', str(git_docket)))
                )
                actions.append(CommandAction(('setfacl', '-R', '-b', str(git_docket))))
                actions.append(CommandAction(('chmod', '-R', 'u+rwX,g-w,g-s,o-rwx', str(git_docket))))
                actions.append(CommandAction(('chmod', '0750', str(git_docket))))
        for legacy_name in ('questions', 'steps'):
            legacy = repo / legacy_name
            if legacy.exists() and not legacy.is_symlink():
                actions.append(
                    CommandAction(('chown', '-R', f'{config.owner_user}:{config.group}', str(legacy)))
                )
                actions.append(CommandAction(('setfacl', '-R', '-b', str(legacy))))
                actions.append(CommandAction(('chmod', '-R', 'u+rwX,g-w,g-s,o-rwx', str(legacy))))

    # Owner-only docket data and config directories
    for owner_dir in (config.data_dir, config.config_dir):
        if not owner_dir.exists():
            actions.append(
                CommandAction((
                    'install', '-d', '-m', '0700',
                    '-o', config.owner_user, '-g', owner_primary,
                    str(owner_dir),
                ))
            )
        actions.append(CommandAction(('chown', '-R', f'{config.owner_user}:{owner_primary}', str(owner_dir))))
        actions.append(CommandAction(('setfacl', '-R', '-b', str(owner_dir))))
        actions.append(CommandAction(('chmod', '-R', 'go-rwx', str(owner_dir))))
        actions.append(CommandAction(('chmod', '0700', str(owner_dir))))

    prior_files = list(prior.get('created_files', ())) if prior and isinstance(prior.get('created_files'), list) else []
    managed_files = sorted({
        *prior_files,
        str(mise_link),
        str(mise_cfg_file),
        str(profile_file),
        str(bashrc_file),
        str(gitconfig_file),
    })
    prior_repos = list(prior.get('configured_repos', ())) if prior and isinstance(prior.get('configured_repos'), list) else []
    configured_repos = sorted({*prior_repos, *(str(r) for r in repos)})

    manifest_data: dict[str, object] = {
        'version': 1,
        'owner_user': config.owner_user,
        'owner_primary_group': owner_primary,
        'agent_user': config.agent_user,
        'agent_home': str(config.agent_home),
        'group': config.group,
        'shared_dir': str(config.shared_dir),
        'data_dir': str(config.data_dir),
        'config_dir': str(config.config_dir),
        'created_group': created_group,
        'added_owner_to_group': added_owner_to_group,
        'created_user': created_user,
        'added_agent_to_group': added_agent_to_group,
        'created_shared_dir': created_shared_dir,
        'created_files': managed_files,
        'configured_repos': configured_repos,
    }
    actions.append(
        CommandAction(('install', '-d', '-m', '0755', '-o', 'root', '-g', 'root', str(config.manifest.parent)))
    )
    actions.append(
        WriteFileAction(
            path=config.manifest,
            content=json.dumps(manifest_data, indent=2, sort_keys=True) + '\n',
            mode=0o644,
            owner='root',
            group='root',
        )
    )
    return actions, manifest_data


def _execute_actions(actions: list[Action], *, apply: bool, runner: CommandRunner) -> list[str]:
    output_lines: list[str] = []
    for action in actions:
        output_lines.extend(action.format_lines())
        if not apply:
            continue
        if isinstance(action, CommandAction):
            runner.run(action.argv)
        elif isinstance(action, WriteFileAction):
            runner.write_file(action.path, action.content, action.mode, action.owner, action.group)
        elif isinstance(action, RemoveFileAction):
            runner.remove_file(action.path)
        elif isinstance(action, RmdirAction):
            runner.rmdir(action.path)
    return output_lines


def run_setup(
    config: SetupConfig,
    *,
    apply: bool = False,
    system: System | None = None,
    runner: CommandRunner | None = None,
) -> list[str]:
    if system is None:
        system = LiveSystem()
    if system.platform != 'linux':
        raise PlatformError(f'desktop Linux only; unsupported platform: {system.platform}')
    if apply and system.geteuid() != 0:
        raise PermissionError('setup --apply requires root (run with sudo)')
    if runner is None:
        runner = LiveRunner()
    actions, _ = plan_setup(config, system=system)
    header = '# Applying setup' if apply else '# Dry-run (no changes made; pass --apply with sudo to execute)'
    return [header, *_execute_actions(actions, apply=apply, runner=runner)]


def _manifest_bool(manifest: dict[str, object], key: str) -> bool:
    val = manifest.get(key)
    if not isinstance(val, bool):
        raise ValueError(f'manifest field {key!r} must be a boolean')
    return val


def _manifest_str(manifest: dict[str, object], key: str) -> str:
    val = manifest.get(key)
    if not isinstance(val, str) or not val:
        raise ValueError(f'manifest field {key!r} must be a non-empty string')
    return val


def _manifest_str_list(manifest: dict[str, object], key: str) -> list[str]:
    val = manifest.get(key)
    if not isinstance(val, list) or not all(isinstance(item, str) for item in val):
        raise ValueError(f'manifest field {key!r} must be a list of strings')
    return val


def plan_undo(
    manifest_path: Path,
    *,
    system: System | None = None,
) -> list[Action]:
    if system is None:
        system = LiveSystem()
    if system.platform != 'linux':
        raise PlatformError(f'desktop Linux only; unsupported platform: {system.platform}')

    manifest = _read_manifest(manifest_path)
    if manifest is None:
        raise ValueError(f'setup manifest not found: {manifest_path}')

    owner_user = validate_posix_name(_manifest_str(manifest, 'owner_user'), 'owner_user')
    owner_primary = validate_posix_name(_manifest_str(manifest, 'owner_primary_group'), 'owner_primary_group')
    agent_user = validate_posix_name(_manifest_str(manifest, 'agent_user'), 'agent_user')
    group = validate_posix_name(_manifest_str(manifest, 'group'), 'group')
    agent_home = Path(_manifest_str(manifest, 'agent_home'))
    shared_dir = Path(_manifest_str(manifest, 'shared_dir'))
    data_dir = Path(_manifest_str(manifest, 'data_dir'))
    config_dir = Path(_manifest_str(manifest, 'config_dir'))
    for label, path in (
        ('agent_home', agent_home),
        ('shared_dir', shared_dir),
        ('data_dir', data_dir),
        ('config_dir', config_dir),
    ):
        if not path.is_absolute() or path.is_symlink() or path in FORBIDDEN_SHARED_ROOTS:
            raise ValueError(f'unsafe {label} in manifest: {path}')

    created_group = _manifest_bool(manifest, 'created_group')
    added_owner_to_group = _manifest_bool(manifest, 'added_owner_to_group')
    created_user = _manifest_bool(manifest, 'created_user')
    added_agent_to_group = _manifest_bool(manifest, 'added_agent_to_group')
    created_shared_dir = _manifest_bool(manifest, 'created_shared_dir')
    created_files = [Path(p) for p in _manifest_str_list(manifest, 'created_files')]
    configured_repos = [Path(p) for p in _manifest_str_list(manifest, 'configured_repos')]

    existing_agent = system.passwd(agent_user)
    if existing_agent is not None:
        live_agent_procs = [p for p in system.processes() if p.uid == existing_agent.uid]
        if live_agent_procs:
            summary = ', '.join(f'{p.comm}({p.pid})' for p in live_agent_procs[:5])
            raise ValueError(
                f'refusing undo while {agent_user} has running processes: {summary}'
            )

    actions: list[Action] = []

    if created_user:
        if existing_agent is not None:
            actions.append(CommandAction(('userdel', '--remove', agent_user)))
    else:
        for managed in created_files:
            if managed.is_absolute() and _path_is_within(managed, agent_home):
                if managed.exists() or managed.is_symlink():
                    actions.append(RemoveFileAction(managed))
        if added_agent_to_group and existing_agent is not None:
            if group in system.groups_for_user(agent_user):
                actions.append(CommandAction(('gpasswd', '-d', agent_user, group)))

    if created_group:
        seen_common: set[Path] = set()
        for repo in configured_repos:
            if not repo.is_absolute() or repo.is_symlink() or not repo.is_dir():
                continue
            actions.append(CommandAction(('setfacl', '-R', '-x', f'g:{group}', str(repo))))
            actions.append(
                CommandAction(('find', str(repo), '-type', 'd', '-exec', 'setfacl', '-x', f'd:g:{group}', '{}', '+'))
            )
            actions.append(CommandAction(('chgrp', '-R', owner_primary, str(repo))))
            common = _git_common_dir(repo)
            if common is not None:
                common_resolved = common.resolve()
                if common_resolved not in seen_common:
                    seen_common.add(common_resolved)
                    git_docket = common_resolved / 'docket'
                    if git_docket.exists() and not git_docket.is_symlink():
                        actions.append(CommandAction(('chgrp', '-R', owner_primary, str(git_docket))))
                        actions.append(CommandAction(('chmod', '-R', 'go-w,o-rwx', str(git_docket))))
        if shared_dir.exists() and not shared_dir.is_symlink() and shared_dir.is_dir():
            actions.append(CommandAction(('setfacl', '-x', f'g:{group}', str(shared_dir))))
            actions.append(CommandAction(('setfacl', '-x', f'd:g:{group}', str(shared_dir))))
            actions.append(CommandAction(('chgrp', owner_primary, str(shared_dir))))
            actions.append(CommandAction(('chmod', 'g-s', str(shared_dir))))

    if created_shared_dir and shared_dir.exists() and not shared_dir.is_symlink() and shared_dir.is_dir():
        if any(shared_dir.iterdir()):
            actions.append(NoteAction(f'keeping non-empty shared directory {shared_dir}'))
        else:
            actions.append(RmdirAction(shared_dir))

    if added_owner_to_group and group in system.groups_for_user(owner_user):
        actions.append(CommandAction(('gpasswd', '-d', owner_user, group)))

    existing_group = system.group(group)
    if created_group and existing_group is not None:
        other_members = sorted(m for m in existing_group.members if m not in (owner_user, agent_user))
        if other_members:
            actions.append(
                NoteAction(f'keeping group {group}: other members present ({", ".join(other_members)})')
            )
        else:
            actions.append(CommandAction(('groupdel', group)))

    actions.append(
        NoteAction(
            f'preserving owner-only permissions on owner records ({data_dir}, {config_dir})'
        )
    )

    actions.append(RemoveFileAction(manifest_path))
    if manifest_path.parent.is_dir() and not manifest_path.parent.is_symlink():
        siblings = [p.name for p in manifest_path.parent.iterdir() if p.name != manifest_path.name]
        if not siblings:
            actions.append(RmdirAction(manifest_path.parent))

    return actions


def run_undo(
    manifest_path: Path,
    *,
    apply: bool = False,
    system: System | None = None,
    runner: CommandRunner | None = None,
) -> list[str]:
    if system is None:
        system = LiveSystem()
    if system.platform != 'linux':
        raise PlatformError(f'desktop Linux only; unsupported platform: {system.platform}')
    if apply and system.geteuid() != 0:
        raise PermissionError('undo --apply requires root (run with sudo)')
    if runner is None:
        runner = LiveRunner()
    actions = plan_undo(manifest_path, system=system)
    header = '# Applying undo' if apply else '# Dry-run (no changes made; pass --apply with sudo to execute)'
    return [header, *_execute_actions(actions, apply=apply, runner=runner)]
