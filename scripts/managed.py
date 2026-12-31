"""Installer-owned outputs. Never use a path supplied by a receipt for writes."""
import json
import os
from pathlib import Path
import plistlib
import re
import subprocess
import sys
import tempfile

from enrollment import identity, read, validate, write


def inventory(folder, *, generation=True):
    files = {}
    for path in folder.rglob('*'):
        if path.is_symlink():
            raise ValueError('linked component')
        if generation and path == folder / 'receipt.json':
            continue
        files[str(path.relative_to(folder))] = [path.stat().st_mode] if path.is_dir() else identity(path)
    return files


def original_identity(path):
    if path.is_symlink():
        raise unmanaged(path)
    return inventory(path, generation=False) if path.is_dir() else identity(path)


def manifest(root):
    path = root / 'install.json'
    if path.is_symlink():
        raise ValueError('redirected manifest')
    if not path.exists():
        return dict(version=1, builds={}, current=None, bindings=None)
    data = read(path)
    if data['version'] != 1 or any(not re.fullmatch('build-[a-f0-9]{32}', name) for name in data['builds']):
        raise ValueError('invalid install manifest')
    return data


def managed_update_link(path, root, component):
    """Only the exact entry points recorded by the legacy updater can be replaced."""
    target = root / 'current' / component
    if path.parent.resolve() != path.parent or not path.is_symlink() or path.readlink() != target:
        return False
    try:
        validate(root)
        bindings = manifest(root)['bindings']
        return bindings is not None and bindings['links'].get(str(path)) == str(target)
    except (OSError, ValueError, KeyError, TypeError, AttributeError):
        return False


def register(folder):
    data = manifest(folder.parent)
    data['builds'] = {name: receipt for name, receipt in data['builds'].items()
                      if (folder.parent / name).exists()}
    data['builds'][folder.name] = identity(folder / 'receipt.json')
    write(folder.parent / 'install.json', data)


def links():
    destinations = {'bin/docket': Path.home() / '.cargo/bin/docket'}
    if sys.platform == 'darwin':
        destinations['Docket.app'] = Path.home() / 'Applications/Docket.app'
    return destinations


def menu_path():
    data = Path(os.getenv('XDG_DATA_HOME', ''))
    if not data.is_absolute():
        data = Path.home() / '.local/share'
    return data / 'applications/docket.desktop'


def unmanaged(path):
    return ValueError(f'Unmanaged install at {path}')


def safe_parent(path):
    if path.parent.resolve() != path.parent:
        raise unmanaged(path)


class LegacyHistoryError(ValueError):
    pass


class HandInstall(ValueError):
    pass


def require_legacy_ancestor(source, installed, target):
    env = {key: value for key, value in os.environ.items() if not key.startswith('GIT_')}
    unreadable = f'Cannot verify update history from installed {installed} to target {target}.'
    try:
        result = subprocess.run(['git', '--no-replace-objects', '-C', source, 'merge-base',
                                 '--is-ancestor', installed, target], env=env,
                                capture_output=True, timeout=10)
    except (OSError, subprocess.SubprocessError) as error:
        raise LegacyHistoryError(unreadable) from error
    if result.returncode == 1:
        raise LegacyHistoryError(f'Target {target} does not descend from installed {installed}.')
    if result.returncode != 0:
        raise LegacyHistoryError(unreadable)


def legacy(root, source, target_revision):
    from mac.install import check_destination

    destinations = links()
    for path in destinations.values():
        safe_parent(path)
        if path.is_symlink():
            raise unmanaged(path)
    cli = destinations['bin/docket']
    app = destinations.get('Docket.app')
    if not any(path.exists() for path in destinations.values()):
        return {}
    if not cli.is_file():
        raise unmanaged(cli)
    cli_identity = identity(cli)
    reviewed = cli_identity == read(root / 'enrollment.json')['cli']
    if not app and not reviewed:
        raise unmanaged(cli)
    previous = {'bin/docket': cli_identity}
    if app:
        try:
            check_destination(app)
            previous['Docket.app'] = original_identity(app)
            info = plistlib.loads((app / 'Contents/Info.plist').read_bytes())
            if (info['CFBundleExecutable'] != 'Docket' or info['DocketCommit'] == '0' * 40
                    or not re.fullmatch('[0-9a-f]{40}', info['DocketCommit'])):
                raise unmanaged(app)
            subprocess.run(['/usr/bin/codesign', '--verify', '--strict', app], check=True, capture_output=True)
        except (OSError, ValueError, KeyError, TypeError, plistlib.InvalidFileException, subprocess.SubprocessError) as error:
            raise unmanaged(app) from error
        if not reviewed:
            binary_identity = previous['Docket.app'].get('Contents/MacOS/Docket')
            if not binary_identity or binary_identity[1:] != cli_identity[1:]:
                raise unmanaged(cli)
            revision = info['DocketCommit']
            guidance = (f'Found a hand install at {revision}. '
                        'Run a normal Docket install to retire automatic updates.')
            try:
                require_legacy_ancestor(source, revision, target_revision)
            except LegacyHistoryError as error:
                raise HandInstall(f'{error} {guidance}') from error
            raise HandInstall(guidance)
        require_legacy_ancestor(source, info['DocketCommit'], target_revision)
    try:
        def probe(binary):
            return json.loads(subprocess.check_output([binary, 'updater', 'identity', '--json'],
                                                       timeout=10, stderr=subprocess.PIPE))
        result = probe(cli)
        if (result != dict(version=1, window=True, build=None, revision=result['revision'])
                or (result['revision'] is not None and not re.fullmatch('[0-9a-f]{40}', result['revision']))):
            raise unmanaged(cli)
        if app and (probe(app / 'Contents/MacOS/Docket') != result
                    or result['revision'] not in (None, info['DocketCommit'])):
            raise unmanaged(app)
    except (OSError, KeyError, TypeError, json.JSONDecodeError, subprocess.SubprocessError) as error:
        raise unmanaged(cli) from error
    return previous


def prepare(root, folder, source, target_revision):
    previous = legacy(root, source, target_revision)
    if (root / 'previous').exists() or (root / 'previous').is_symlink():
        raise unmanaged(root / 'previous')
    plan = dict(previous=previous, links={str(path): str(root / 'current' / name)
                                         for name, path in links().items()}, menu=None)
    content = None
    if sys.platform != 'darwin':
        path = menu_path()
        safe_parent(path)
        with tempfile.TemporaryDirectory(dir=root) as data:
            subprocess.run([folder / 'bin/docket', 'ui', 'install-launcher'], check=True,
                           env=dict(os.environ, XDG_DATA_HOME=data), stdout=subprocess.PIPE)
            staged = Path(data) / 'applications/docket.desktop'
            expected = identity(staged)
            content = staged.read_bytes()
        if path.is_symlink() or (path.exists() and identity(path) != expected):
            raise unmanaged(path)
        plan['menu'] = dict(path=str(path), identity=expected, created=not path.exists())
    return plan, content


def bind(root, plan, content):
    for name, path in links().items():
        safe_parent(path)
        path.parent.mkdir(parents=True, exist_ok=True)
        if name in plan['previous']:
            backup = root / 'previous' / name
            safe_parent(backup)
            backup.parent.mkdir(parents=True, exist_ok=True)
            if (backup.exists() or backup.is_symlink()
                    or original_identity(path) != plan['previous'][name]):
                raise unmanaged(path)
            path.rename(backup)
        path.symlink_to(root / 'current' / name)
    menu = plan['menu']
    if menu and menu['created']:
        path = menu_path()
        path.parent.mkdir(parents=True, exist_ok=True)
        with path.open('xb') as file:
            file.write(content)
            os.fchmod(file.fileno(), menu['identity'][0] & 0o777)


def check_bindings(root, plan):
    for name, path in links().items():
        safe_parent(path)
        target = root / 'current' / name
        if plan['links'].get(str(path)) != str(target) or not path.is_symlink() or path.readlink() != target:
            raise unmanaged(path)
    if plan['menu']:
        path = menu_path()
        safe_parent(path)
        if str(path) != plan['menu']['path'] or identity(path) != plan['menu']['identity']:
            raise unmanaged(path)


def rollback_bindings(root, plan):
    menu = plan['menu']
    if menu and menu['created']:
        path = menu_path()
        safe_parent(path)
        if path.is_symlink() or str(path) != menu['path'] or (path.exists() and identity(path) != menu['identity']):
            raise unmanaged(path)
        path.unlink(missing_ok=True)
    for name, path in links().items():
        safe_parent(path)
        if path.is_symlink() and path.readlink() == root / 'current' / name:
            path.unlink()
        if name in plan['previous']:
            backup = root / 'previous' / name
            safe_parent(backup)
            original = backup if backup.exists() else path
            if original_identity(original) != plan['previous'][name]:
                raise unmanaged(original)
            if original == backup:
                if path.exists() or path.is_symlink():
                    raise unmanaged(path)
                backup.rename(path)
    for directory in (root / 'previous/bin', root / 'previous'):
        if directory.exists():
            directory.rmdir()
