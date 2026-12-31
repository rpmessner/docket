"""Install Docket with Cargo after checking its local consumers."""
import argparse
from pathlib import Path
import subprocess
import sys

from consumer_contract import ROOT, add_override, check_manual
from enrollment import retire_automatic_updates, update_root
from managed import managed_update_link


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--no-default-features', action='store_true', help='install just the CLI')
    add_override(parser)
    args = parser.parse_args()
    try:
        check_manual(args.accept_behind)
        retire_automatic_updates(platform='linux')
        command = ['cargo', 'install', '--path', 'crates/docket-cli', '--locked']
        cargo_root = Path.home() / '.cargo'
        cli = cargo_root / 'bin/docket'
        if cli.is_symlink():
            if not managed_update_link(cli, update_root(), 'bin/docket'):
                raise ValueError(f'Refusing to replace linked {cli}')
            command.extend(['--root', cargo_root, '--force'])
        if args.no_default_features:
            command.append('--no-default-features')
        return subprocess.run(command, cwd=ROOT).returncode
    except (OSError, ValueError) as error:
        sys.exit(str(error))


if __name__ == '__main__':
    sys.exit(main())
