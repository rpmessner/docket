"""Install Docket with Cargo after checking its local consumers."""
import argparse
import subprocess
import sys

from consumer_contract import ROOT, add_override, check_manual


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--no-default-features', action='store_true', help='install just the CLI')
    add_override(parser)
    args = parser.parse_args()
    try:
        check_manual(args.accept_behind)
        command = ['cargo', 'install', '--path', 'crates/docket-cli', '--locked']
        if args.no_default_features:
            command.append('--no-default-features')
        return subprocess.run(command, cwd=ROOT).returncode
    except (OSError, ValueError) as error:
        sys.exit(str(error))


if __name__ == '__main__':
    sys.exit(main())
