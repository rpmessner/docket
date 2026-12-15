"""Run dispatch's real design checks without starting a terminal or publishing."""
import argparse
from contextlib import chdir
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile
from types import SimpleNamespace


def docket(*args):
    return json.loads(subprocess.check_output(['docket', *args, '--json']))


def refused(case, expected, check, *args):
    try:
        check(*args)
    except ValueError as error:
        if expected not in str(error):
            raise
        print(f'{case}: {error}')
    else:
        raise AssertionError(f'{case}: unexpectedly allowed')


def exercise(scripts):
    launch = runpy.run_path(str(scripts / 'launch.py'))
    closeout = runpy.run_path(str(scripts / 'closeout.py'))
    check = launch['check_approval']
    docket('init', '--prefix', 'test')
    ticket = docket('new', 'Badge', '--labels', 'design')['id']
    other = docket('new', 'Other badge', '--labels', 'design')['id']
    plain = docket('new', 'Internal')['id']
    image = f'https://github.com/demo/alpha/blob/{"a" * 40}/{ticket}/badge/a.png?raw=true'
    options = {'Blue': {'badge': [image]}, 'Neither': {}}
    question = docket('question', 'new', '--ticket', ticket, '--kind', 'design', '--title', 'Design',
                      '--ask', 'badge', '--option', 'Blue', '--option', 'Neither', '--evidence', image,
                      '--recommendation', 'Blue', '--design-options', json.dumps(options))['id']
    proposal = docket('question', 'show', question)['proposal']
    line = f'{ticket} {question} {proposal} Blue'
    design = launch['brief_design'](f'## Design\n{line}\n')
    refused('launch without pick', 'no matching current approval', check, design, [ticket])
    docket('question', 'answer', question, '--owner', '--pick', 'Blue')
    approved = check(design, [ticket])
    if approved[ticket]['id'] != question:
        raise AssertionError('wrong approved question')
    print(f'launch allowed: {line}')
    refused('launch wrong ticket', 'no matching current approval', check,
            [f'{other} {question} {proposal} Blue'], [other])
    if check(['None: nothing a user sees changes.'], [plain]) != {}:
        raise AssertionError('unexpected approval for unmarked work')
    print(f'launch unmarked allowed: {plain}')

    build = SimpleNamespace(design=design, tickets=[ticket])
    approvals = closeout['publication_design'](build)
    for summary, missing in [('', 'Tickets:'), (f'Tickets: {ticket}', 'Design:'),
                             (f'Tickets: {ticket}\nDesign: {line}', 'Visual change:')]:
        body = f"## Summary\n{summary}\n## Evidence\n## Merge Danger\n{closeout['FOOTER']}"
        build.template = list(closeout['template_lines'](body))
        refused(f'publish missing {missing.rstrip(":")}', missing, closeout['check_captures'], build, approvals)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('scripts', type=Path, help='skills/dispatch/scripts directory')
    args = parser.parse_args()
    scripts = args.scripts.resolve(strict=True)
    binary = Path(__file__).resolve().parents[3] / 'target/debug/docket'
    git = shutil.which('git')
    if not git or not binary.is_file():
        parser.error('need git and a local cargo build -p docket-cli --no-default-features --locked')
    sys.dont_write_bytecode = True
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        tools = root / 'bin'
        tools.mkdir()
        (tools / 'git').symlink_to(git)
        (tools / 'docket').symlink_to(binary)
        os.environ.clear()
        os.environ.update(HOME=str(root), PATH=str(tools), GIT_CONFIG_NOSYSTEM='1', TMPDIR=str(root))
        for key in ('CONFIG_HOME', 'DATA_HOME', 'STATE_HOME', 'CACHE_HOME', 'RUNTIME_DIR'):
            os.environ[f'XDG_{key}'] = str(root / key)
        repo = root / 'repo'
        repo.mkdir()
        config = root / 'CONFIG_HOME/docket/config.toml'
        config.parent.mkdir(parents=True)
        config.write_text(f'repos = [{json.dumps(str(repo))}]\n')
        with chdir(repo):
            subprocess.run(['git', 'init', '-q'], check=True)
            subprocess.run(['git', 'remote', 'add', 'origin', 'git@github.com:demo/alpha.git'], check=True)
            exercise(scripts)


if __name__ == '__main__':
    main()
