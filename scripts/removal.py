"""Preview fixed destinations, then revoke and recheck under the install lock."""
from contextlib import contextmanager
import os
from pathlib import Path
import shutil
import subprocess
import sys

from enrollment import consent_lock, grant, identity, locked_install, read, revoke, validate
from mac.install import install_lock
from managed import inventory, links, manifest, menu_path, original_identity


@contextmanager
def closed_window():
    # Same directory lock as docket_platform::launcher::claim.
    runtime = os.getenv('XDG_RUNTIME_DIR')
    if runtime is None and sys.platform == 'darwin':
        runtime = subprocess.check_output(['/usr/bin/getconf', 'DARWIN_USER_TEMP_DIR'], text=True).strip()
    if not runtime or not Path(runtime).is_absolute():
        raise ValueError('Cannot check for a running window: set XDG_RUNTIME_DIR')
    with install_lock(Path(runtime) / 'docket'):
        yield


def matching_build(folder, receipt):
    path = folder / 'receipt.json'
    return identity(path) == receipt and inventory(folder) == read(path)['files']


def preview(root):
    validate(root)
    data = manifest(root)
    remove, keep = [], []

    def check(path, matches):
        if path.parent.resolve() != path.parent:
            keep.append(path)
            return
        if not path.exists() and not path.is_symlink():
            return
        try:
            ok = matches()
        except (OSError, ValueError, KeyError, TypeError):
            ok = False
        (remove if ok else keep).append(path)

    plan = data['bindings']
    if plan:
        for name, path in links().items():
            target = root / 'current' / name
            check(path, lambda: plan['links'].get(str(path)) == str(target) and path.readlink() == target)
            if name in plan['previous']:
                backup = root / 'previous' / name
                check(backup, lambda: original_identity(backup) == plan['previous'][name])
        menu = plan['menu']
        if menu and menu['created']:
            path = menu_path()
            if menu['path'] != str(path):
                raise ValueError('Restore the original XDG_DATA_HOME before removing the menu')
            check(path, lambda: identity(path) == menu['identity'])
    current = root / 'current'
    check(current, lambda: data['current'] in data['builds'] and os.readlink(current) == data['current'])
    for name, receipt in data['builds'].items():
        folder = root / name
        check(folder, lambda: not folder.is_symlink() and matching_build(folder, receipt))
    pending = root / 'pending.json'
    if pending.is_symlink():
        raise ValueError('redirected activation journal')
    if pending.exists():
        txn = read(pending)
        if not txn['on_disk'] or txn['next'] != data['current']:
            raise ValueError('Recover interrupted activation before removal')
        remove.append(pending)
    for extra in ('receipt-state.json', 'schedule-status.json', 'schedule.out.log', 'schedule.err.log'):
        extra_path = root / extra
        if extra_path.is_symlink():
            keep.append(extra_path)
        elif extra_path.is_file():
            remove.append(extra_path)
    if (root / 'install.json').exists() and not keep:
        remove.append(root / 'install.json')
    return remove, keep


def remove_install(root, confirm):
    if not root.exists():
        return 0
    remove, keep = preview(root)
    print('Quit docket first. Removal cancels automatic updates and the local schedule.')
    for path in remove:
        print(f'Remove: {path}')
    for path in keep:
        print(f'Keep for review: {path}')
    if not confirm('remove'):
        return 1
    # Leave the status file for the confirmed removal plan and its recheck.
    revoke(root, clear_status=False)
    if not remove:
        return int(bool(keep))
    try:
        with locked_install(), consent_lock(root), closed_window():
            if grant(root) or preview(root) != (remove, keep):
                raise ValueError('Install changed; review removal again')
            for path in remove:
                if path.is_symlink() or path.is_file():
                    path.unlink()
                else:
                    shutil.rmtree(path)
            for path in (root / 'previous/bin', root / 'previous'):
                if (path.parent.resolve() == path.parent and not path.is_symlink() and path.is_dir()
                        and not any(path.iterdir()) and any(path in item.parents for item in remove)):
                    path.rmdir()
    except BlockingIOError as error:
        raise ValueError('Updates revoked. Quit docket and retry removal after the install stops.') from error
    return int(bool(keep))
