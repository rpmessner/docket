"""Install a single locked build. Keep both destinations here, not in PATH lookup."""
import argparse
from contextlib import contextmanager
import fcntl
import os
from pathlib import Path
import plistlib
import shutil
import subprocess
import sys
import tempfile

if not __package__:
    # The paired installer also runs as a script beside the standalone launch check.
    sys.path.append(str(Path(__file__).resolve().parents[1]))
from consumer_contract import ROOT, add_override, check_manual
from enrollment import retire_automatic_updates, update_root
from managed import managed_update_link

APP = Path.home() / 'Applications/Docket.app'
CARGO_ROOT = Path.home() / '.cargo'
IDENTIFIER = 'org.docketapp.Docket'


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def check_destination(app, *, updater_root=None):
    if app.is_symlink():
        if updater_root is not None and managed_update_link(app, updater_root, 'Docket.app'):
            return
    else:
        if not app.exists():
            return
        contents = app / 'Contents'
        plist = contents / 'Info.plist'
        if not contents.is_symlink() and not plist.is_symlink() and plist.is_file():
            info = plistlib.loads(plist.read_bytes())
            if info.get('DocketManaged') is True and info.get('CFBundleIdentifier') == IDENTIFIER:
                return
    raise ValueError(f'Refusing to replace unmanaged {app}')


@contextmanager
def install_lock(directory):
    directory.mkdir(parents=True, exist_ok=True)
    fd = os.open(directory, os.O_RDONLY | os.O_NOFOLLOW)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        yield
    finally:
        os.close(fd)


@contextmanager
def installed_cli(cli, run, *, cargo='cargo', updater_root=None):
    # Serialize paired installs and restore the previous executable if signing fails.
    with install_lock(cli.parent), tempfile.TemporaryDirectory(dir=cli.parent) as folder:
        backup = Path(folder) / 'previous'
        if cli.is_symlink():
            if updater_root is None or not managed_update_link(cli, updater_root, 'bin/docket'):
                raise ValueError(f'Refusing to replace linked {cli}')
            backup.symlink_to(cli.readlink())
        elif cli.exists():
            shutil.copy2(cli, backup)
        try:
            # Explicit root: version managers can otherwise redirect the install.
            run(cargo, 'install', '--path', 'crates/docket-cli', '--locked',
                '--root', cli.parent.parent, '--force')
            yield
        except BaseException:
            if backup.is_symlink() or backup.exists():
                backup.replace(cli)
            else:
                cli.unlink(missing_ok=True)
            raise


def revision(run):
    if run('git', 'status', '--porcelain', '--', 'Cargo.toml', 'Cargo.lock', 'crates', 'scripts/mac'):
        raise ValueError('Commit source changes before installing')
    return run('git', 'rev-parse', 'HEAD')


def install(app, cargo_root, run=command, *, accept_behind=()):
    check_manual(accept_behind)
    retire_automatic_updates(platform='darwin')
    return stage_bundle(app, cargo_root, run, Path(__file__).with_name('Docket.icns'), updater_root=update_root())


def stage_bundle(app, cargo_root, run, icon, *, cargo='cargo', updater_root=None):
    """Build a pair at the supplied destinations; the updater passes private staging paths."""
    check_destination(app, updater_root=updater_root)
    cli = cargo_root / 'bin/docket'
    commit = revision(run)
    app.parent.mkdir(parents=True, exist_ok=True)
    with (installed_cli(cli, run, cargo=cargo, updater_root=updater_root),
          tempfile.TemporaryDirectory(dir=app.parent) as folder):
        if revision(run) != commit:
            raise ValueError('Checkout changed during install')
        version = run(cli, '--version')
        stage = Path(folder) / app.name
        contents = stage / 'Contents'
        binary = contents / 'MacOS/Docket'
        binary.parent.mkdir(parents=True)
        shutil.copy2(cli, binary)
        resources = contents / 'Resources'
        resources.mkdir()
        shutil.copyfile(icon, resources / 'Docket.icns')
        number = version.removeprefix('docket ')
        info = dict(CFBundleIdentifier=IDENTIFIER, CFBundleName='Docket', CFBundlePackageType='APPL',
                    CFBundleExecutable='Docket', CFBundleIconFile='Docket.icns',
                    CFBundleShortVersionString=number,
                    CFBundleVersion=number, NSHighResolutionCapable=True,
                    DocketManaged=True, DocketCommit=commit)
        (contents / 'Info.plist').write_bytes(plistlib.dumps(info))
        run('/usr/bin/codesign', '--force', '--sign', '-', stage)
        if run(binary, '--version') != version:
            raise ValueError('Docket versions differ')
        check_destination(app, updater_root=updater_root)
        previous = Path(folder) / 'previous'
        if app.exists() or app.is_symlink():
            app.rename(previous)
        try:
            stage.rename(app)
            os.utime(app)  # Refresh Finder's cached bundle metadata.
            run('/usr/bin/codesign', '--verify', '--strict', app)
        except BaseException:
            if app.exists():
                app.rename(stage)
            if previous.exists() or previous.is_symlink():
                previous.rename(app)
            raise
    return f'{commit}\n{cli}\n{app}'


if __name__ == '__main__':
    if sys.platform != 'darwin':
        sys.exit('Docket.app requires macOS')
    parser = argparse.ArgumentParser(description=__doc__)
    add_override(parser)
    args = parser.parse_args()
    try:
        print(install(APP, CARGO_ROOT, accept_behind=args.accept_behind))
    except (OSError, ValueError) as error:
        sys.exit(str(error))
