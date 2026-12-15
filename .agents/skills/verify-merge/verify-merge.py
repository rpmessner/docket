"""Check the Rust machine, then compare installed policies. Commands are data only."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[3]
A = 'https://github.com/example/project/pull/42'
B = A + '0'
ID = 'test-q-0000000000000001'
AT = '2026-01-01T00:00:00Z'
HEAD = 'a' * 40
MERGE = f'gh pr merge {A} --match-head-commit {HEAD}'


def record(kind, evidence, status, actions, head=None, **changes):
    answer = actions[-1] if status == 'answered' else None
    header = dict(id=ID, title='Merge?', kind=kind, ticket='test-1', status=status,
                  options=['yes', 'no'], created=AT, answer=answer,
                  answered=AT if answer else None, recommendation='yes', asked_by=None)
    header.update(changes)
    history = [dict(at=AT, action=a) for a in actions]
    if head is not None:
        history[-1]['head'] = head

    def bullets(items):
        return ''.join(f'- {json.dumps(x)}\n' for x in items)

    return (f'---\n{json.dumps(header)}\n---\n\n{A}\n\n## Evidence\n{bullets(evidence)}'
            f'\n## History\n{bullets(history)}')


def accepted(evidence):
    return record('confirm', evidence, 'answered', ['accept'], head=HEAD)


def files():
    for name, head in [('same-head', HEAD), ('moved-head', 'b' * 40), ('legacy', None),
                       ('short-head', HEAD[:7])]:
        yield name, record('confirm', [A], 'answered', ['accept'], head=head, ticket=None, pull=A)
    histories = [
        ('open', []), ('set_aside', ['set_aside']), ('needs_evidence', ['request_evidence']),
        ('withdrawn', ['withdraw']), ('answered', ['accept']),
        ('answered', [{'write': 'accept'}]), ('answered', [{'write': 'no'}]),
        ('answered', [{'pick': ['yes']}]), ('answered', [{'pick': ['yes', 'no']}]),
        ('open', ['accept', 'reopen']), ('withdrawn', ['accept', 'reopen', 'withdraw']),
        ('answered', ['accept', 'reopen', {'write': 'no'}]),
        ('answered', ['request_evidence', {'add_evidence': [A]}, 'accept']),
    ]
    shapes = [[], [A], [B], ['notes.md', A], [A, B], [A, A], [A + '/files']]
    for kind in ('confirm', 'choice', 'multi', 'text'):
        for i, (status, actions) in enumerate(histories):
            for j, evidence in enumerate(shapes):
                yield f'{kind}-{i}-{j}', record(kind, evidence, status, actions)
            yield f'{kind}-{i}-pull', record(kind, [A], status, actions, ticket=None, pull=A)
    for name, items in [('missing', []), ('different', [B]), ('second', [A, B])]:
        yield name, record('confirm', items, 'answered', ['accept'], ticket=None, pull=A)
    yield 'two-subjects', record('confirm', [A], 'answered', ['accept'], pull=A)
    yield 'stale', record('confirm', [A], 'answered', ['accept', 'reopen'])
    for status in ('absent', 'open', 'set_aside', 'needs_evidence', 'withdrawn', 'unknown'):
        yield f'inconsistent-{status}', accepted([A]).replace('"answered"', json.dumps(status), 1)
    yield 'wrong-type', accepted([[A]])
    yield 'null', accepted([None])
    yield 'truncated', accepted([A]).split('## History')[0]
    yield 'invalid', 'not a record'


def commands():
    # Expected required URLs for each literal invocation, independent of policy parsing.
    for selector, url in [('42', A), ('420', B), (A, A), (B, B)]:
        for form in ('gh pr merge {}', 'gh pr merge -sd {}', 'gh pr merge --body 42 {}',
                     'gh --repo=example/project pr merge {}', "gh pr merge '{}' --auto"):
            yield form.format(selector), {url}
    for text in ('gh pr merge', 'gh pr merge --body 42', 'gh pr merge 42 420',
                 'gh pr merge $PR', 'gh pr merge -R other/project 42'):
        yield text, None
    for separator in ('; ', '\n', ' && '):
        yield f'gh pr merge 42{separator}gh pr merge 420', {A, B}
    # Shell spelling controls: literal words after quote removal / line joining.
    for text in ("gh 'pr' merge 42", "gh p'r' merge 42", "gh pr 'mer'ge 42", 'gh pr mer\\\nge 42',
                 'gh pr merge 42 >out', 'gh pr merge 42 # note'):
        yield text, {A}


def run(args, **kwargs):
    return subprocess.run(args, text=True, check=True, **kwargs)


def scratch(home, hooks):
    switch = home / '.config/docket/require-merge-approval'
    switch.parent.mkdir(parents=True)
    switch.touch()
    bin_dir = home / 'bin'
    bin_dir.mkdir()
    for tool in ('bash', 'cat', 'dirname', 'jq', 'grep', 'sed', 'python3', 'git'):
        (bin_dir / tool).symlink_to(shutil.which(tool))
    # A mise shim cannot find its installation under the isolated HOME.
    shfmt = shutil.which('shfmt')
    if not shfmt:
        raise RuntimeError('shfmt is required by the shell hook')
    if shutil.which('mise') and Path(shfmt).samefile(shutil.which('mise')):
        shfmt = run(['mise', 'which', 'shfmt'], cwd=hooks, capture_output=True).stdout.strip()
    (bin_dir / 'shfmt').symlink_to(Path(shfmt).absolute())
    metadata = json.loads(run(['cargo', 'metadata', '--locked', '--no-deps', '--format-version=1'],
                              capture_output=True).stdout)
    (bin_dir / 'docket').symlink_to(Path(metadata['target_directory']) / 'debug/docket')
    gh = bin_dir / 'gh'
    gh.write_text(f'''#!/bin/sh
case "$*" in
  'repo view --json url') echo '{{"url":"https://github.com/example/project"}}' ;;
  'pr view {A} --json headRefOid,state'|'pr view {B} --json headRefOid,state')
    echo '{{"headRefOid":"{HEAD}","state":"OPEN"}}' ;;
  *) exit 1 ;;
esac
''')
    gh.chmod(0o755)
    return dict(HOME=str(home), PATH=str(bin_dir), GH_HOST='github.com',
                HOUSE_GUARD_HOOKS_DIR=str(hooks), GIT_CONFIG_NOSYSTEM='1')


def repositories(root, env):
    template = root.parent / 'template'
    run(['git', 'init', '-q', template], env=env)
    run(['git', 'remote', 'add', 'origin', 'https://github.com/example/project.git'],
        cwd=template, env=env)
    (template / 'tickets').mkdir()
    (template / 'questions').mkdir()
    (template / 'docket.toml').write_text("prefix = 'test'\n")
    shutil.copy(ROOT / 'crates/docket-core/tests/fixtures/canonical.ticket', template / 'tickets/test-1.md')
    for name, text in files():
        repo = shutil.copytree(template, root / name)
        (repo / f'questions/{ID}.md').write_text(text)
    for name, approvals in [('none', []), ('first', [A]), ('second-only', [B]), ('both', [A, B])]:
        repo = shutil.copytree(template, root / name)
        for i, url in enumerate(approvals, 1):
            key = f'test-q-{i:016x}'
            (repo / f'questions/{key}.md').write_text(accepted([url]).replace(ID, key))
    bad = shutil.copytree(root / 'first', root / 'mixed')
    (bad / 'questions/test-q-0000000000000002.md').write_text('bad')

    repo = shutil.copytree(root / 'confirm-0-pull', root / 'cli')
    answer = ['docket', 'question', 'answer', ID]
    result = subprocess.run([*answer, '--accept'], env=env, cwd=repo, capture_output=True)
    if not result.returncode or b'only the owner' not in result.stderr:
        raise RuntimeError(f'unexpected unflagged answer: {result}')
    run([*answer, '--owner', '--accept'], env=env, cwd=repo, capture_output=True)


def oracle(root):
    out = run(['cargo', 'test', '--locked', '-p', 'docket-core', '--lib', 'merge_approval_closure',
               '--', '--nocapture'], env=dict(os.environ, DOCKET_MERGE_CASES=str(root)),
              stdout=subprocess.PIPE).stdout
    results = {}
    for line in out.splitlines():
        if line.startswith('oracle '):
            folder, verdict = line[7:].rsplit(' ', 1)
            results[Path(folder)] = verdict
    if set(results) != set(root.iterdir()):
        raise RuntimeError('missing Rust oracle results')
    for name, verdict in [('first', 'allow'), ('cli', 'deny'), ('none', 'deny'),
                          ('same-head', 'allow'), ('moved-head', 'deny'), ('legacy', 'deny'),
                          ('short-head', 'invalid'),
                          ('second-only', 'deny'), ('mixed', 'invalid')]:
        if results[root / name] != verdict:
            raise RuntimeError(f'bad control: {name}: {results[root / name]}')
    return results


PI = '''
import {readFileSync} from 'node:fs';
import {pathToFileURL} from 'node:url';
const {check} = await import(pathToFileURL(process.argv[1]));
const inputs = JSON.parse(readFileSync(0, 'utf8'));
console.log(JSON.stringify(inputs.map(({cwd, tool_input}) => {
    process.env.XDG_CONFIG_HOME = cwd + '/.config';
    return check(tool_input.command, cwd);
})));
'''


POLICY = '''
import runpy, sys
runpy.run_path(sys.argv[1])['require_approval'](sys.argv[2], sys.argv[3])
'''


def compare(home, hooks, guard, node):
    env = scratch(home, hooks)
    root = home / 'cases'
    repositories(root, env)
    results = oracle(root)
    cases = [(repo, MERGE, verdict == 'allow') for repo, verdict in sorted(results.items())]
    # URL and --repo selectors need exactly one configured checkout per fixture.
    for repo in results:
        config = repo / '.config/docket/config.toml'
        config.parent.mkdir(parents=True)
        config.write_text('repos = ' + json.dumps([str(repo)], ensure_ascii=False))
    for name, urls in [('none', set()), ('first', {A}), ('second-only', {B}), ('both', {A, B})]:
        for text, required in commands():
            cases.append((root / name, text, required is not None and required <= urls))
    payloads = [dict(tool_name='Bash', cwd=str(repo), tool_input=dict(command=text))
                for repo, text, _ in cases]
    messages = json.loads(run([node, '--input-type=module', '-e', PI, guard], env=env, cwd=home,
                              input=json.dumps(payloads), stdout=subprocess.PIPE).stdout)
    python, wrapper, pi = [], [], []
    for index, (payload, message) in enumerate(zip(payloads, messages, strict=True)):
        repo = cases[index][0]
        case_env = dict(env, XDG_CONFIG_HOME=str(repo / '.config'))
        if 'could not run' in (message or ''):
            raise RuntimeError(message)
        pi.append(message is None)
        hook = subprocess.run([hooks / 'block-dangerous-shell.sh'], env=case_env, cwd=home,
                              input=json.dumps(payload), capture_output=True, text=True)
        if hook.returncode not in (0, 2):
            raise RuntimeError(hook.stderr)
        wrapper.append(not hook.returncode)
        # The policy is a library. Only the wrapper parses shell commands.
        if index < len(results):
            policy = subprocess.run(['python3', '-I', '-c', POLICY, hooks / 'merge-approval.py', A, repo],
                                    env=case_env, cwd=home, capture_output=True, text=True)
            if policy.returncode not in (0, 1) or 'Traceback' in policy.stderr:
                raise RuntimeError(policy.stderr)
            python.append(not policy.returncode)
    return report(results, cases, python, wrapper, pi)


def report(results, cases, python, wrapper, pi):
    faults = []
    for name, answers in [('python', python), ('wrapper', wrapper), ('pi', pi)]:
        if len(set(answers)) == 1:
            faults.append(f'{name} always {"allows" if answers[0] else "denies"}')
    if faults:
        print('harness fault: ' + '; '.join(faults), file=sys.stderr)
        return 2

    file_count = len(results)
    failures = conservative = 0
    for index, ((repo, text, expected), shell, guard) in enumerate(zip(cases, wrapper, pi, strict=True)):
        direct = python[index] if index < file_count else None
        if shell == guard == expected and (direct is None or direct == expected):
            continue
        if index >= file_count and expected and not shell and not guard:
            conservative += 1
            continue
        failures += 1
        print(f'{repo.name}: {text!r} expected={expected} python={direct} wrapper={shell} pi={guard}')
    print(f'{len(results)} file sets ({list(results.values()).count("allow")} approve, '
          f'{list(results.values()).count("invalid")} invalid), '
          f'{len(cases)-file_count} command checks ({conservative} conservative denials); '
          f'{failures} discrepancies')
    return int(bool(failures))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('hooks', type=Path, help='directory containing merge-approval.py and shell hooks')
    parser.add_argument('guard', type=Path, help='house-guard/index.ts')
    args = parser.parse_args()
    os.chdir(ROOT)
    run(['cargo', 'test', '--locked', '-p', 'docket-core', '--lib', 'question::tests'])
    # Staged reader checks only. Neither external guard consumes v1 receipts yet.
    run(['cargo', 'test', '--locked', '-p', 'docket-core', '-p', 'docket-cli',
         '--no-default-features', '--test', 'receipt'])
    run(['cargo', 'build', '--locked', '-p', 'docket-cli', '--no-default-features'])
    node = run(['node', '-p', 'process.execPath'], capture_output=True).stdout.strip()
    with TemporaryDirectory() as tmp:
        return compare(Path(tmp), args.hooks.resolve(strict=True), args.guard.resolve(strict=True), node)


if __name__ == '__main__':
    sys.exit(main())
