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
RECEIPT_ALLOWS = ('current', 'unlinked-other-target', 'linked-on-target', 'linked-recorded',
                  'work-on-target', 'work-epic-close', 'work-checks-failed', 'work-registered-on-target',
                  'work-record-elsewhere', 'order-closed')
# docket-0my: allowed by docket without a receipt; guards allow them only once they accept records_only.
RECORDS_ALLOWS = ('records-allowed', 'records-advisory-failed', 'records-rename', 'records-builds',
                  'records-tickets-builds', 'records-main')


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
  'api repos/example/project/pulls/42/files?per_page=100&page='*)
    page=${{2##*page=}}
    [ -f "$PWD/pages/$page.json" ] || exit 1
    cat "$PWD/pages/$page.json"
    exit 0 ;;
  'api repos/example/project/git/ref/heads/main --hostname github.com')
    [ -s "$PWD/live-base" ] || exit 1
    cat "$PWD/live-base"
    exit 0 ;;
  'api '*)
    [ -f "$PWD/compare" ] && [ -s "$PWD/compare" ] || exit 1
    cat "$PWD/compare"
    exit 0 ;;
esac
if [ -f "$PWD/live" ]; then
  [ -s "$PWD/live" ] || exit 1
  cat "$PWD/live"
  exit 0
fi
case "$*" in
  'pr view {A} --json url,state,headRefOid,headRefName,baseRefName,statusCheckRollup'|'pr view {B} --json url,state,headRefOid,headRefName,baseRefName,statusCheckRollup')
    echo '{{"url":"'"$3"'","headRefOid":"{HEAD}","headRefName":"feat/test-1-work","state":"OPEN","baseRefName":"main","statusCheckRollup":[{{"status":"COMPLETED","conclusion":"SUCCESS"}}]}}' ;;
  'pr view {A} --json url,state,headRefOid,headRefName,baseRefName'|'pr view {B} --json url,state,headRefOid,headRefName,baseRefName')
    echo '{{"url":"'"$3"'","headRefOid":"{HEAD}","headRefName":"feat/test-1-work","state":"OPEN","baseRefName":"main"}}' ;;
  'pr view {A} --json url,state,headRefOid,baseRefName'|'pr view {B} --json url,state,headRefOid,baseRefName')
    echo '{{"url":"'"$3"'","headRefOid":"{HEAD}","state":"OPEN","baseRefName":"main"}}' ;;
  'pr view {A} --json url,state,headRefOid'|'pr view {B} --json url,state,headRefOid')
    echo '{{"url":"'"$3"'","headRefOid":"{HEAD}","state":"OPEN"}}' ;;
  'repo view --json url') echo '{{"url":"https://github.com/example/project"}}' ;;
  'pr view {A} --json headRefOid,state'|'pr view {B} --json headRefOid,state')
    echo '{{"headRefOid":"{HEAD}","state":"OPEN"}}' ;;
  *) exit 1 ;;
esac
''')
    gh.chmod(0o755)
    return dict(HOME=str(home), XDG_DATA_HOME=str(home / 'data'), PATH=str(bin_dir), GH_HOST='github.com',
                HOUSE_GUARD_HOOKS_DIR=str(hooks), GIT_CONFIG_NOSYSTEM='1')


def commit(repo, env, *args):
    run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org', 'commit', '-qm', 'seed', *args],
        cwd=repo, env=env)


def work_branch_repo(repo, env, name):
    # docket-nu9: an unlinked project whose work branch is not its default (main).
    epic_close = name.startswith('work-epic-close')
    branch = 'feat/test-1-work' if epic_close else 'develop'
    if name == 'unlinked-no-origin-head':
        run(['git', 'symbolic-ref', '--delete', 'refs/remotes/origin/HEAD'], cwd=repo, env=env)
        return
    if name.startswith('work-registered') or name == 'work-unresolved':
        store = repo / '.git/docket'
        store.mkdir(parents=True, exist_ok=True)
        (store / 'work-branch').write_text('staging\n' if name == 'work-unresolved' else 'develop\n')
    else:
        release = "release_branches = ['staging']\n" if epic_close else ''
        config = f"prefix = 'test'\nwork_branch = '{branch}'\n{release}"
        (repo / 'docket.toml').write_text(config)
        run(['git', 'add', 'docket.toml', 'tickets'], cwd=repo, env=env)
        commit(repo, env)
        run(['git', 'update-ref', 'refs/remotes/origin/main', 'HEAD'], cwd=repo, env=env)
    if name == 'work-record-elsewhere':
        # docket-40o: the record is committed on develop while the main checkout stays on main.
        run(['git', 'checkout', '-q', '-b', 'develop'], cwd=repo, env=env)
        (repo / 'recorded-pulls.txt').write_text(f'{A}\n')
        run(['git', 'add', 'recorded-pulls.txt'], cwd=repo, env=env)
        commit(repo, env)
        run(['git', 'checkout', '-q', '-'], cwd=repo, env=env)
    run(['git', 'update-ref', f'refs/remotes/origin/{branch}', 'HEAD'], cwd=repo, env=env)


def records_repo(repo, env, name):
    # docket-0my: work branch develop; records_merge and advisory mac committed on cached origin/main.
    setting = '' if name in ('records-setting-off', 'records-local-only') else 'records_merge = true\n'
    work = '' if name in ('records-main', 'records-release') else "work_branch = 'develop'\n"
    releases = "release_branches = ['staging']\n" if name == 'records-release' else ''
    (repo / 'docket.toml').write_text(f"prefix = 'test'\n{work}{setting}{releases}advisory_checks = ['mac']\n")
    run(['git', 'add', 'docket.toml'], cwd=repo, env=env)
    commit(repo, env)
    run(['git', 'update-ref', 'refs/remotes/origin/main', 'HEAD'], cwd=repo, env=env)
    run(['git', 'update-ref', 'refs/remotes/origin/develop', 'HEAD'], cwd=repo, env=env)
    if name == 'records-local-only':
        (repo / 'docket.toml').write_text("prefix = 'test'\nwork_branch = 'develop'\nrecords_merge = true\n")
    changed = [dict(filename=f'tickets/test-{n}.md', previous_filename=None) for n in range(150)]
    if name == 'records-other-path':
        changed[-1] = dict(filename='src/main.rs', previous_filename=None)
    elif name == 'records-rename':
        changed[0] = dict(filename='tickets/test-new.md', previous_filename='tickets/test-1.md')
    elif name == 'records-builds':
        changed = [dict(filename=f'builds/test-{n}/report.md', previous_filename=None) for n in range(3)]
    elif name in ('records-tickets-builds', 'records-builds-plus-other'):
        changed[1] = dict(filename='builds/test-1/pr.md', previous_filename='builds/test-1/brief.md')
        if name == 'records-builds-plus-other':
            changed.append(dict(filename='README.md', previous_filename=None))
    elif name == 'records-rename-out':
        changed[0] = dict(filename='tickets/test-new.md', previous_filename='src/main.rs')
    pages = repo / 'pages'
    pages.mkdir()
    for number in (1, 2):
        if name == 'records-unreadable' and number == 2:
            continue
        (pages / f'{number}.json').write_text(json.dumps(changed[(number - 1) * 100:number * 100]))
    return len(changed)


def ticket(id, status='open', blocked_by=()):
    text = (ROOT / 'crates/docket-core/tests/fixtures/canonical.ticket').read_text().replace('test-1', id)
    text = text.replace('blocked_by: []', 'blocked_by: ' + json.dumps(list(blocked_by)))
    if status == 'closed':
        text = text.replace('closed: null\nclose_reason: null', 'closed: 2026-01-02\nclose_reason: "done"')
    return text.replace('status: open', f'status: {status}')


def order_repo(home, repo, env, name):
    # docket-p9m.10: test-1 waits on other-1 in another project. Returns the configured repos.
    (repo / 'tickets/test-1.md').write_text(ticket('test-1', 'in_progress', ['other-1']))
    other = home / f'{name}-other'
    other.mkdir()
    run(['git', 'init', '-q', other], env=env)
    (other / 'tickets').mkdir()
    (other / 'docket.toml').write_text("prefix = 'other'\n")
    status = 'closed' if name == 'order-closed' else 'open'
    (other / 'tickets/other-1.md').write_text(ticket('other-1', status))
    return [repo] if name == 'order-unreadable' else [repo, other]


def repositories(root, env):
    template = root.parent / 'template'
    run(['git', 'init', '-q', template], env=env)
    run(['git', 'remote', 'add', 'origin', 'https://github.com/example/project.git'],
        cwd=template, env=env)
    (template / 'tickets').mkdir()
    (template / 'questions').mkdir()
    (template / 'docket.toml').write_text("prefix = 'test'\n")
    shutil.copy(ROOT / 'crates/docket-core/tests/fixtures/canonical.ticket', template / 'tickets/test-1.md')
    # A clone caches origin/HEAD; without it the work branch is unresolved and approval fails closed.
    commit(template, env, '--allow-empty')
    run(['git', 'update-ref', 'refs/remotes/origin/main', 'HEAD'], cwd=template, env=env)
    run(['git', 'symbolic-ref', 'refs/remotes/origin/HEAD', 'refs/remotes/origin/main'], cwd=template, env=env)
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
console.log(JSON.stringify(inputs.map(({cwd, config_home, tool_input}) => {
    process.env.XDG_CONFIG_HOME = config_home || (cwd + '/.config');
    return check(tool_input.command, cwd);
})));
'''


POLICY = '''
import runpy, sys
runpy.run_path(sys.argv[1])['require_approval'](*sys.argv[2:])
'''


def check_history(repo, env, previous):
    for action in (['show', ID], ['ls']):
        args = ['question', *action, '--json']
        current = run(['docket', *args], cwd=repo, env=env, capture_output=True).stdout
        result = json.loads(current)
        question = result[0] if isinstance(result, list) else result
        last = question['history'][-1]
        if last.get('head') != HEAD or last.get('action') != 'accept':
            raise RuntimeError('lost legacy approval head')
        if previous:
            old = run([previous, *args], cwd=repo, env=env, capture_output=True).stdout
            if current != old:
                raise RuntimeError(f'legacy output changed: {args}')
            print(f'question {action[0]}: identical ({len(current)} bytes), final accept at {HEAD}')


def parse_linked_model(output):
    summary = None
    for line in output.splitlines():
        if line.startswith('linked-model '):
            _, states, allowed = line.split()
            summary = (int(states), int(allowed))
    if summary != (10080, 386):
        raise RuntimeError(f'unexpected linked_merge model summary: {summary}')
    return summary


def records_model():
    output = run(['cargo', 'test', '--locked', '-p', 'docket-core', '--test', 'records_merge',
                  '--', '--nocapture'], stdout=subprocess.PIPE).stdout
    summary = None
    for line in output.splitlines():
        if line.startswith('records-model '):
            summary = tuple(int(x) for x in line.split()[1:])
    if summary != (9072, 160, 594):
        raise RuntimeError(f'unexpected records_merge model summary: {summary}')
    print(f'records model: {summary[0]} states ({summary[1]} records only, {summary[2]} owner), 0 mismatches')


def linked_model():
    output = run(['cargo', 'test', '--locked', '-p', 'docket-core', '--test', 'linked_merge',
                  '--', '--nocapture'], stdout=subprocess.PIPE).stdout
    states, allowed = parse_linked_model(output)
    print(f'linked model: {states} states ({allowed} approve), 0 mismatches')


def receipt_cases(home, env):
    other = 'b' * 40
    base_tip = '1' * 40
    older_base = '2' * 40
    receipt = dict(version=1, pull=A, head=HEAD, by='owner', source='window', at=AT)
    live = dict(url=A, state='OPEN', headRefOid=HEAD, headRefName='feat/test-1-work', baseRefName='main')
    passing_checks = [dict(status='COMPLETED', conclusion='SUCCESS'), dict(state='SUCCESS')]
    records_checks = [dict(name='tests', status='COMPLETED', conclusion='SUCCESS')]
    records_live = dict(live, headRefName='chore/records', baseRefName='develop', statusCheckRollup=records_checks)
    linked_live = dict(live, baseRefName='develop', statusCheckRollup=passing_checks)
    fresh_compare = dict(status='ahead', behind_by=0, base_sha=base_tip, merge_base_sha=base_tip)
    behind_compare = dict(status='diverged', behind_by=1, base_sha=base_tip, merge_base_sha=older_base)
    inconsistent_compare = dict(status='ahead', behind_by=1, base_sha=base_tip, merge_base_sha=older_base)
    cases = []
    for name, data, snapshot, compare_data, reason, status in [
        ('current', receipt, live, None, 'owner_approved', 0),
        ('unlinked-other-target', receipt, dict(live, headRefName='deps/decoder-3.2', baseRefName='release/2.4'),
         None, 'owner_approved', 0),
        ('watch', receipt, live, None, 'owner_approved', 0),
        ('linked-on-target', receipt, linked_live, fresh_compare, 'owner_approved', 0),
        ('linked-release', None, linked_live, fresh_compare, 'release_branch', 0),
        ('linked-release-behind', receipt, linked_live, behind_compare, 'base_behind', 0),
        ('linked-release-off-target', receipt, dict(linked_live, baseRefName='staging'), fresh_compare, 'wrong_target', 0),
        ('linked-changed', receipt, dict(linked_live, headRefOid=other), fresh_compare, 'stale', 0),
        ('linked-missing', None, linked_live, fresh_compare, 'missing', 0),
        ('linked-closed', receipt, dict(linked_live, state='MERGED'), fresh_compare, 'closed', 0),
        ('linked-other-owner', dict(receipt, by='agent'), linked_live, fresh_compare, 'not_owner', 1),
        ('linked-other-source', dict(receipt, source='cli'), linked_live, fresh_compare, 'not_window', 1),
        ('linked-watch', receipt, linked_live, fresh_compare, 'owner_approved', 0),
        ('linked-off-target', receipt, dict(linked_live, baseRefName='main'), fresh_compare, 'wrong_target', 0),
        ('linked-uncommitted-target', receipt, dict(linked_live, baseRefName='main'), fresh_compare, 'wrong_target', 0),
        ('linked-broken-link', receipt, linked_live, fresh_compare, 'unconfigured', 0),
        ('linked-unrecorded', receipt, dict(linked_live, headRefName='deps/decoder-3.2'),
         fresh_compare, 'unrecorded', 0),
        ('linked-missing-ticket', receipt, dict(linked_live, headRefName='feat/test-999-missing'),
         fresh_compare, 'unrecorded', 0),
        ('linked-uncommitted-recorded', receipt, dict(linked_live, headRefName='deps/decoder-3.2'),
         fresh_compare, 'unrecorded', 0),
        ('linked-recorded-other-url', receipt, dict(linked_live, headRefName='deps/decoder-3.2'),
         fresh_compare, 'unrecorded', 0),
        ('linked-recorded', receipt, dict(linked_live, headRefName='deps/decoder-3.2'),
         fresh_compare, 'owner_approved', 0),
        ('linked-recorded-malformed', receipt, linked_live, fresh_compare, 'malformed', 1),
        ('linked-recorded-symlink', receipt, linked_live, fresh_compare, 'malformed', 1),
        ('linked-stacked', receipt, dict(linked_live, headRefName='feat/test-2-child', baseRefName='feat/test-1-work'),
         fresh_compare, 'wrong_target', 0),
        ('linked-recorded-stacked', receipt, dict(linked_live, headRefName='deps/child-1.0', baseRefName='deps/parent-1.0'),
         fresh_compare, 'wrong_target', 0),
        ('linked-checks-missing', receipt, dict(linked_live, statusCheckRollup=[]), fresh_compare, 'checks_missing', 0),
        ('linked-checks-null', receipt, dict(linked_live, statusCheckRollup=None), fresh_compare, 'checks_missing', 0),
        ('linked-checks-pending', receipt,
         dict(linked_live, statusCheckRollup=[dict(status='COMPLETED', conclusion='SUCCESS'),
                                              dict(status='IN_PROGRESS', conclusion=None)]),
         fresh_compare, 'checks_pending', 0),
        ('linked-checks-failed', receipt,
         dict(linked_live, statusCheckRollup=[dict(status='COMPLETED', conclusion='FAILURE')]),
         fresh_compare, 'checks_failed', 0),
        ('linked-checks-skipped', receipt,
         dict(linked_live, statusCheckRollup=[dict(status='COMPLETED', conclusion='SKIPPED')]),
         fresh_compare, 'checks_failed', 0),
        ('linked-base-behind', receipt, linked_live, behind_compare, 'base_behind', 0),
        ('linked-compare-error', receipt, linked_live, None, 'unavailable', 1),
        ('linked-compare-inconsistent', receipt, linked_live, inconsistent_compare, 'unavailable', 1),
        ('work-on-target', receipt, dict(live, baseRefName='develop'), None, 'owner_approved', 0),
        ('work-checks-failed', receipt,
         dict(live, baseRefName='develop', statusCheckRollup=[dict(status='COMPLETED', conclusion='FAILURE')]),
         None, 'owner_approved', 0),
        ('work-off-target', receipt, live, None, 'wrong_target', 0),
        ('work-epic-close', receipt, live, None, 'owner_approved', 0),
        ('work-epic-close-missing', None, live, None, 'missing', 0),
        ('work-epic-close-release', receipt, dict(live, baseRefName='staging'), None, 'wrong_target', 0),
        ('work-unrecorded', receipt, dict(live, headRefName='deps/decoder-3.2', baseRefName='develop'),
         None, 'unrecorded', 0),
        ('work-missing-ticket', receipt, dict(live, headRefName='feat/test-999-missing', baseRefName='develop'),
         None, 'unrecorded', 0),
        ('work-stacked', receipt, dict(live, headRefName='feat/test-1-child', baseRefName='feat/test-1-work'),
         None, 'wrong_target', 0),
        ('work-registered-on-target', receipt, dict(live, baseRefName='develop'), None, 'owner_approved', 0),
        ('work-registered-off-target', receipt, live, None, 'wrong_target', 0),
        ('work-record-elsewhere', receipt, dict(live, headRefName='deps/decoder-3.2', baseRefName='develop'),
         None, 'owner_approved', 0),
        ('work-unresolved', receipt, dict(live, baseRefName='staging'), None, 'work_branch_unresolved', 0),
        ('unlinked-no-origin-head', receipt, live, None, 'work_branch_unresolved', 0),
        ('missing', None, live, None, 'missing', 0),
        ('wrong-url', dict(receipt, pull=B), live, None, 'wrong_pull', 1),
        ('other-owner', dict(receipt, by='agent'), live, None, 'not_owner', 1),
        ('other-source', dict(receipt, source='cli'), live, None, 'not_window', 1),
        ('unknown', dict(receipt, version=3), live, None, 'unsupported_version', 1),
        ('v2-missing-fields', dict(receipt, version=2), live, None, 'malformed', 1),
        ('headless', dict(receipt, head=''), live, None, 'malformed', 1),
        ('closed', receipt, dict(live, state='MERGED'), None, 'closed', 0),
        ('changed', receipt, dict(live, headRefOid=other), None, 'stale', 0),
        ('wrong-live', receipt, dict(live, url=B), None, 'wrong_pull', 1),
        ('empty-error', receipt, None, None, 'unavailable', 1),
        ('records-allowed', None, records_live, None, 'records_only', 0),
        ('records-main', None, dict(records_live, baseRefName='main'), None, 'records_only', 0),
        ('records-release', receipt, dict(records_live, baseRefName='staging'), None, 'release_branch', 0),
        ('records-advisory-failed', None,
         dict(records_live, statusCheckRollup=[*records_checks, dict(name='mac', status='COMPLETED', conclusion='FAILURE')]),
         None, 'records_only', 0),
        ('records-rename', None, records_live, None, 'records_only', 0),
        ('records-other-path', None, records_live, None, 'unrecorded', 0),
        ('records-builds', None, records_live, None, 'records_only', 0),
        ('records-tickets-builds', None, records_live, None, 'records_only', 0),
        ('records-builds-plus-other', None, records_live, None, 'unrecorded', 0),
        ('records-rename-out', None, records_live, None, 'unrecorded', 0),
        ('records-other-branch', None, dict(records_live, baseRefName='main'), None, 'unrecorded', 0),
        ('records-checks-failed', None,
         dict(records_live, statusCheckRollup=[dict(name='tests', status='COMPLETED', conclusion='FAILURE'),
                                               dict(name='mac', status='COMPLETED', conclusion='SUCCESS')]),
         None, 'checks_failed', 0),
        ('records-checks-pending', None,
         dict(records_live, statusCheckRollup=[dict(name='tests', status='IN_PROGRESS', conclusion=None)]),
         None, 'checks_pending', 0),
        ('records-checks-missing', None,
         dict(records_live, statusCheckRollup=[dict(name='mac', status='COMPLETED', conclusion='SUCCESS')]),
         None, 'checks_missing', 0),
        ('records-setting-off', None, records_live, None, 'unrecorded', 0),
        ('records-local-only', None, records_live, None, 'unrecorded', 0),
        ('records-unreadable', None, records_live, None, 'unavailable', 1),
        ('records-not-owner', dict(receipt, by='agent'), dict(records_live, headRefName='feat/test-1-work'),
         None, 'not_owner', 1),
        ('order-blocked', receipt, live, None, 'blocked', 0),
        ('order-closed', receipt, live, None, 'owner_approved', 0),
        ('order-unreadable', receipt, live, None, 'unavailable', 1),
    ]:
        linked = name.startswith('linked-')
        if linked:
            repo = home / name
            repos = [repo]
            repo.mkdir()
            run(['git', 'init', '-q', repo], env=env)
            (repo / 'tickets').mkdir()
            # Valid tickets: the merge verdict reads the head branch's ticket for blockers.
            (repo / 'tickets/test-1.md').write_text(ticket('test-1'))
            (repo / 'tickets/test-2.md').write_text(ticket('test-2'))
            release = "release_branches = ['develop', 'staging']\n" if name.startswith('linked-release') else ''
            (repo / 'docket.toml').write_text("prefix = 'test'\ncode_repo = './code'\nwork_branch = 'develop'\n" + release)
            committed = ['docket.toml', 'tickets']
            if name in ('linked-recorded', 'linked-recorded-stacked'):
                (repo / 'recorded-pulls.txt').write_text(A + '\n')
                committed.append('recorded-pulls.txt')
            elif name == 'linked-recorded-other-url':
                (repo / 'recorded-pulls.txt').write_text(B + '\n')
                committed.append('recorded-pulls.txt')
            elif name == 'linked-recorded-malformed':
                (repo / 'recorded-pulls.txt').write_text('not-a-pull-url\n')
                committed.append('recorded-pulls.txt')
            elif name == 'linked-recorded-symlink':
                (repo / 'recorded-pulls.txt').symlink_to('docket.toml')
                committed.append('recorded-pulls.txt')
            run(['git', 'add', *committed], cwd=repo, env=env)
            run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org',
                 'commit', '-qm', 'link'], cwd=repo, env=env)
            if name == 'linked-uncommitted-target':
                (repo / 'docket.toml').write_text("prefix = 'test'\ncode_repo = './code'\nwork_branch = 'main'\n")
            elif name == 'linked-uncommitted-recorded':
                (repo / 'recorded-pulls.txt').write_text(A + '\n')
            if name == 'linked-broken-link':
                # Ticket repo's own origin must never substitute for a missing code_repo.
                run(['git', 'remote', 'add', 'origin', 'https://github.com/example/project.git'],
                    cwd=repo, env=env)
            else:
                code = repo / 'code'
                run(['git', 'init', '-q', code], env=env)
                run(['git', 'remote', 'add', 'origin', 'https://github.com/example/project.git'],
                    cwd=code, env=env)
        else:
            repo = shutil.copytree(home / 'template', home / name)
            repos = [repo]
            if name.startswith('order-'):
                repos = order_repo(home, repo, env, name)
            elif name.startswith('work-') or name == 'unlinked-no-origin-head':
                work_branch_repo(repo, env, name)
            elif name.startswith('records-'):
                snapshot = dict(snapshot, changedFiles=records_repo(repo, env, name))
        watch = name in ('watch', 'linked-watch')
        config = repo / '.config/docket/config.toml'
        config.parent.mkdir(parents=True)
        config.write_text(('watch' if watch else 'repos') + ' = '
                          + json.dumps([str(path) for path in repos]))
        base = Path(env['XDG_DATA_HOME']) if watch else repo / '.git'
        if data:
            file = base / 'docket/approvals/example/project/42' / f'{HEAD}.json'
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(json.dumps(data))
        (repo / 'live').write_text(json.dumps(snapshot) if snapshot else '')
        if linked:
            (repo / 'compare').write_text(json.dumps(compare_data) if compare_data else '')
        result = subprocess.run(['docket', 'pull', 'show', A, '--json'], cwd=repo, capture_output=True,
                                env=dict(env, XDG_CONFIG_HOME=str(repo / '.config')))
        expected_head = (snapshot['headRefOid']
                         if reason != 'unconfigured' and snapshot and snapshot['url'] == A else None)
        expected = dict(version=1, pull=A, head=expected_head,
                        approved=reason in ('owner_approved', 'records_only'),
                        approved_at=AT if reason == 'owner_approved' else None,
                        reason=reason)
        if reason == 'blocked':
            expected['blockers'] = ['other-1']
        if result.returncode != status or json.loads(result.stdout) != expected:
            raise RuntimeError(f'{name}: expected {expected} exit {status}, got {result}')
        cases.append((repo, MERGE, name in RECEIPT_ALLOWS or name in RECORDS_ALLOWS))
    print(f'docket: {len(cases)} receipt cases, 0 mismatches')
    for target in (home / 'current', home / 'linked-on-target', home / 'work-epic-close', home / 'records-allowed'):
        for command in (MERGE.replace(HEAD, other), MERGE + f' --match-head-commit={HEAD}',
                        MERGE + f' --match-head-commit {other}', MERGE + ' --auto',
                        MERGE.split(' --')[0]):
            cases.append((target, command, False))
    return cases


def exercise(home, hooks, guard, node, env, cases, direct_count):
    payloads = []
    configs = []
    for item in cases:
        repo, text = item[0], item[1]
        config_home = str(item[3]) if len(item) > 3 else str(repo / '.config')
        configs.append(config_home)
        payloads.append(dict(tool_name='Bash', cwd=str(repo), config_home=config_home,
                             tool_input=dict(command=text)))
    messages = json.loads(run([node, '--input-type=module', '-e', PI, guard], env=env, cwd=home,
                              input=json.dumps(payloads), stdout=subprocess.PIPE).stdout)
    python, wrapper, pi = [], [], []
    for index, (payload, config_home, message) in enumerate(zip(payloads, configs, messages, strict=True)):
        repo = cases[index][0]
        case_env = dict(env, XDG_CONFIG_HOME=config_home)
        if 'could not run' in (message or ''):
            raise RuntimeError(message)
        pi.append(message is None)
        hook = subprocess.run([hooks / 'block-dangerous-shell.sh'], env=case_env, cwd=home,
                              input=json.dumps(payload), capture_output=True, text=True)
        if hook.returncode not in (0, 2):
            raise RuntimeError(hook.stderr)
        wrapper.append(not hook.returncode)
        if index < direct_count:
            policy = subprocess.run(['python3', '-I', '-c', POLICY, hooks / 'merge-approval.py', A, repo, HEAD],
                                    env=case_env, cwd=home, capture_output=True, text=True)
            if policy.returncode not in (0, 1) or 'Traceback' in policy.stderr:
                raise RuntimeError(policy.stderr)
            python.append(not policy.returncode)
    return python, wrapper, pi


def reader_matrix():
    output = run(['cargo', 'test', '--locked', '-p', 'docket-core', '--test', 'cutover',
                  '--', '--nocapture'], stdout=subprocess.PIPE).stdout
    matrix = {}
    for line in output.splitlines():
        if line.startswith('reader '):
            _, state, event, value = line.split()
            matrix[state, event] = value == 'true'
    if len(matrix) != 12:
        raise RuntimeError('missing cutover oracle results')
    return matrix


def racing_push(home, hooks, guard, node, env, initial):
    # A fake server changes the live head *after* all three checks. The only
    # atomic operation modeled is GitHub's expectedHeadOid equality condition.
    repo = home / 'current'
    live = repo / 'live'
    before = json.loads(live.read_text())
    after = dict(before, headRefOid='b' * 40)
    live.write_text(json.dumps(after))
    pin = MERGE.split('--match-head-commit ')[1]
    if not all(side[0] for side in initial) or pin != before['headRefOid'] or pin == after['headRefOid']:
        raise RuntimeError('racing push: invalid initial check or server pin')
    cases = [(repo, command, False) for command in (MERGE, MERGE.replace(pin, after['headRefOid']))]
    again = exercise(home, hooks, guard, node, env, cases, 1)
    if any(any(side) for side in again):
        raise RuntimeError('racing push: stale approval accepted on retry')
    live.write_text(json.dumps(before))
    print('racing push: simulated server rejected old pin; guards refused both retries')


def linked_transitions(home, hooks, guard, node, env):
    other = 'b' * 40
    base_tip = '1' * 40
    newer_base = '3' * 40
    bare_merge = f'gh pr merge 42 --match-head-commit {HEAD}'

    # 1. Running gh pr merge from inside the linked code checkout resolves to the ticket repo.
    code_cases = [
        (home / 'linked-on-target/code', MERGE, True, home / 'linked-on-target/.config'),
        (home / 'linked-on-target/code', bare_merge, True, home / 'linked-on-target/.config'),
        (home / 'linked-off-target/code', MERGE, False, home / 'linked-off-target/.config'),
        (home / 'linked-off-target/code', bare_merge, False, home / 'linked-off-target/.config'),
        (home / 'linked-unrecorded/code', MERGE, False, home / 'linked-unrecorded/.config'),
        (home / 'linked-stacked/code', MERGE, False, home / 'linked-stacked/.config'),
        (home / 'linked-checks-failed/code', MERGE, False, home / 'linked-checks-failed/.config'),
        (home / 'linked-base-behind/code', MERGE, False, home / 'linked-base-behind/.config'),
    ]
    _, wrapper, pi = exercise(home, hooks, guard, node, env, code_cases, 0)
    for (cwd, cmd, expected, _), shell, guard_ok in zip(code_cases, wrapper, pi, strict=True):
        if shell != expected or guard_ok != expected:
            raise RuntimeError(f'linked code cwd {cwd.parent.name} {cmd!r}: '
                               f'expected={expected} wrapper={shell} pi={guard_ok}')

    # 2. Linked racing push (Rule 1), racing retarget (Rules 2 & 4), and live check/base invalidation (Rule 5).
    repo = home / 'linked-on-target'
    live = repo / 'live'
    compare_file = repo / 'compare'
    before = json.loads(live.read_text())
    before_compare = json.loads(compare_file.read_text())
    try:
        live.write_text(json.dumps(dict(before, headRefOid=other)))
        pushed = exercise(home, hooks, guard, node, env,
                          [(repo, MERGE, False), (repo, MERGE.replace(HEAD, other), False)], 1)
        if any(any(side) for side in pushed):
            raise RuntimeError('linked racing push: stale approval accepted on retry')

        for bad_base in ('main', 'feat/test-2-parent'):
            live.write_text(json.dumps(dict(before, baseRefName=bad_base)))
            retargeted = exercise(home, hooks, guard, node, env, [(repo, MERGE, False)], 1)
            if any(any(side) for side in retargeted):
                raise RuntimeError(f'linked racing retarget to {bad_base}: merge allowed')

        for label, bad_checks in (
            ('empty', []),
            ('pending', [dict(status='IN_PROGRESS', conclusion=None)]),
            ('failed', [dict(status='COMPLETED', conclusion='FAILURE')]),
        ):
            live.write_text(json.dumps(dict(before, statusCheckRollup=bad_checks)))
            bad = exercise(home, hooks, guard, node, env, [(repo, MERGE, False)], 1)
            if any(any(side) for side in bad):
                raise RuntimeError(f'linked live checks ({label}): merge allowed')

        live.write_text(json.dumps(before))
        compare_file.write_text(json.dumps(dict(status='diverged', behind_by=1,
                                                base_sha=newer_base, merge_base_sha=base_tip)))
        moved_work = exercise(home, hooks, guard, node, env, [(repo, MERGE, False)], 1)
        if any(any(side) for side in moved_work):
            raise RuntimeError('linked work branch advanced: merge allowed against stale base')
    finally:
        live.write_text(json.dumps(before))
        compare_file.write_text(json.dumps(before_compare))

    # 3. Stacked pull becomes approvable/mergeable only after parent merges and child retargets work_branch (Rule 4).
    stacked = home / 'linked-stacked'
    stacked_live = stacked / 'live'
    stacked_before = json.loads(stacked_live.read_text())
    try:
        still_stacked = exercise(home, hooks, guard, node, env, [(stacked, MERGE, False)], 1)
        if any(any(side) for side in still_stacked):
            raise RuntimeError('linked stacked: allowed before parent merged')

        stacked_live.write_text(json.dumps(dict(stacked_before, baseRefName='develop')))
        after_parent = exercise(home, hooks, guard, node, env, [(stacked, MERGE, True)], 1)
        if not all(side == [True] for side in after_parent):
            raise RuntimeError(f'linked stacked after retarget to develop: expected allow, got {after_parent}')

        stacked_live.write_text(json.dumps(dict(stacked_before, baseRefName='develop', headRefOid=other)))
        after_push = exercise(home, hooks, guard, node, env,
                              [(stacked, MERGE, False), (stacked, MERGE.replace(HEAD, other), False)], 1)
        if any(any(side) for side in after_push):
            raise RuntimeError('linked stacked after retarget + new head: stale approval accepted')
    finally:
        stacked_live.write_text(json.dumps(stacked_before))

    # 4. docket-nu9: a separate work branch without a link refuses a racing retarget to the default branch.
    work = home / 'work-on-target'
    work_live = work / 'live'
    work_before = json.loads(work_live.read_text())
    try:
        work_live.write_text(json.dumps(dict(work_before, baseRefName='main')))
        retargeted = exercise(home, hooks, guard, node, env, [(work, MERGE, False)], 1)
        if any(any(side) for side in retargeted):
            raise RuntimeError('work branch racing retarget to main: merge allowed')
    finally:
        work_live.write_text(json.dumps(work_before))

    print('linked transitions: code cwd, racing push, racing retarget, live checks/base and stacked parent-merge verified')
    print('work branch transitions: racing retarget to the default branch refused')


def records_mode(expected, side):
    # The direct Python side covers only the leading pinned merges.
    if side == expected[:len(side)]:
        return 'enabled'
    return 'not enabled' if not any(side) else 'mismatch'


def records_merge(home, hooks, guard, node, env, records):
    # docket-0my: a guard either still refuses every records_only verdict (not enabled) or
    # allows exactly the records cases docket allows. Anything else is a mismatch.
    direct = [p for p in records if p[1] == MERGE]
    records = direct + [p for p in records if p not in direct]
    answers = exercise(home, hooks, guard, node, env, records, len(direct))
    expected = [allowed for _, _, allowed in records]
    if not any(expected) or all(expected):
        raise RuntimeError('records merge: harness fault, cases all allow or all refuse')
    modes = []
    for label, side in zip(('Python', 'shell', 'Pi'), answers, strict=True):
        mode = records_mode(expected, side)
        print(f'{label} records merge: {mode}')
        modes.append(mode)
        if mode == 'mismatch':
            for (repo, command, want), actual in zip(records, side):
                if actual != want:
                    print(f'{label}: {repo.name} {command!r} expected={want} got={actual}')
    return len(set(modes)) == 1 and 'mismatch' not in modes


def carry_repo(repo, env, name):
    # Approved at A, then the coordinator merges the cached tip. Pin GitHub's base separately.
    def git(*args):
        return run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org', *args],
                   cwd=repo, env=env, capture_output=True).stdout.strip()

    base = git('rev-parse', 'HEAD')
    git('checkout', '-q', '-b', 'pr')
    (repo / 'pr.txt').write_text('pull request\n')
    git('add', 'pr.txt')
    git('commit', '-qm', 'pull request')
    approved = git('rev-parse', 'HEAD')
    git('checkout', '-q', '--detach', base)
    (repo / 'main.txt').write_text('main moves\n')
    git('add', 'main.txt')
    git('commit', '-qm', 'main moves')
    git('update-ref', 'refs/remotes/origin/main', 'HEAD')
    if name != 'carry-unavailable':
        live_tip = base if name == 'carry-cached-only' else git('rev-parse', 'HEAD')
        (repo / 'live-base').write_text(json.dumps({'ref': 'refs/heads/main',
                                                   'object': {'type': 'commit', 'sha': live_tip}}))
    git('checkout', '-q', 'pr')
    git('merge', '--no-ff', '--no-edit', '-q', 'refs/remotes/origin/main')
    if name == 'carry-extra-commit':
        (repo / 'pr.txt').write_text('more\n')
        git('commit', '-qam', 'more')
    elif name == 'carry-rebase':
        git('reset', '-q', '--hard', approved)
        git('rebase', '-q', 'refs/remotes/origin/main')
    return approved, git('rev-parse', 'HEAD')


def carry_cases(home, env):
    # Docket answers approval_carried only for a clean tip merge corroborated by GitHub.
    receipt = dict(version=1, pull=A, by='owner', source='window', at=AT)
    live = dict(url=A, state='OPEN', headRefName='feat/test-1-work', baseRefName='main')
    cases = []
    for name, reason in [('carry-clean', 'approval_carried'), ('carry-extra-commit', 'stale'),
                         ('carry-rebase', 'stale'), ('carry-cached-only', 'stale'),
                         ('carry-unavailable', 'unavailable')]:
        repo = shutil.copytree(home / 'template', home / name)
        approved, head = carry_repo(repo, env, name)
        config = repo / '.config/docket/config.toml'
        config.parent.mkdir(parents=True)
        config.write_text('repos = ' + json.dumps([str(repo)]))
        file = repo / '.git/docket/approvals/example/project/42' / f'{approved}.json'
        file.parent.mkdir(parents=True)
        file.write_text(json.dumps(dict(receipt, head=approved)))
        (repo / 'live').write_text(json.dumps(dict(live, headRefOid=head)))
        result = subprocess.run(['docket', 'pull', 'show', A, '--json'], cwd=repo, capture_output=True,
                                env=dict(env, XDG_CONFIG_HOME=str(repo / '.config')))
        carried = reason == 'approval_carried'
        expected = dict(version=1, pull=A, head=head, approved=carried,
                        approved_at=AT if carried else None, reason=reason)
        if carried:
            expected['approved_head'] = approved
        if result.returncode != (1 if reason == 'unavailable' else 0) or json.loads(result.stdout) != expected:
            raise RuntimeError(f'{name}: expected {expected}, got {result}')
        merge = f'gh pr merge {A} --match-head-commit '
        cases.append((repo, merge + head, carried))
        # The approved head is not the live head: never a valid pin.
        cases.append((repo, merge + approved, False))
        if carried:
            cases.append((repo, merge + head + ' --auto', False))
    print(f'docket: {len(cases) // 2} carry cases, 0 mismatches')
    return cases


def carry_merge(home, hooks, guard, node, env, cases):
    # docket-p9m.8: like records merge, a guard either refuses every approval_carried verdict
    # (not enabled) or allows exactly the carried pins. The Python side is not run directly:
    # it pins HEAD, and the shell wrapper reaches the same policy.
    _, wrapper, pi = exercise(home, hooks, guard, node, env, cases, 0)
    expected = [allowed for _, _, allowed in cases]
    modes = []
    for label, side in (('shell', wrapper), ('Pi', pi)):
        mode = 'enabled' if side == expected else 'not enabled' if not any(side) else 'mismatch'
        print(f'{label} carried approval: {mode}')
        modes.append(mode)
        if mode == 'mismatch':
            for (repo, command, want), actual in zip(cases, side, strict=True):
                if actual != want:
                    print(f'{label}: {repo.name} {command!r} expected={want} got={actual}')
    return len(set(modes)) == 1 and 'mismatch' not in modes


FACTORY = '''x-house:
  merge-types:
    protectedPaths: [agents/claude-hooks/, pi/house-guard/, factory/, .factory/]
    types:
      production: {owner_approve: true, review: true, gate: full}
'''
SKILLS_ORIGIN = 'git@github.com:rpmessner/skills.git'


def stage_line(**fields):
    return '- Stage log: ' + json.dumps(dict(fields, head=HEAD)) + '\n'


def followed_repo(home, env, name, approve, *, skipped=False, copy_approve='never'):
    # docket-n0r.3: a project whose marker says it follows its settings. The build's rule copy and the
    # saved settings decide; nothing here is an owner receipt.
    skills = home / 'skills'
    if not skills.exists():
        run(['git', 'init', '-q', skills], env=env)
        run(['git', 'remote', 'add', 'origin', SKILLS_ORIGIN], cwd=skills, env=env)
        (skills / 'factory').mkdir()
        (skills / 'factory/factory.yaml').write_text(FACTORY)
        run(['git', 'add', 'factory/factory.yaml'], cwd=skills, env=env)
        commit(skills, env)
        run(['git', 'update-ref', 'refs/remotes/origin/main', 'HEAD'], cwd=skills, env=env)
        run(['git', 'symbolic-ref', 'refs/remotes/origin/HEAD', 'refs/remotes/origin/main'], cwd=skills, env=env)
    repo = shutil.copytree(home / 'template', home / name)
    (repo / 'tickets/test-1.md').write_text(
        ticket('test-1').replace('type: task', 'type: bug', 1) + '\n\n## Visual change\n\nNo\n')
    loop = repo / 'builds/test-1/loop.md'
    loop.parent.mkdir(parents=True)
    checks = [stage_line(kind='stage', **{'from': 'build', 'to': 'review'}, graph='allowed'),
              stage_line(kind='stage', **{'from': 'review', 'to': 'publish'}, graph='allowed'),
              stage_line(kind='check', check='gate', result='pass', stage='publish', evidence='builds/test-1/pr.md'),
              stage_line(kind='check', check='review', result='pass', stage='try-it', evidence='builds/test-1/pr.md')]
    if skipped:
        # docket-n0r.14: review was skipped as risky and never ran at the head.
        checks[-1] = stage_line(kind='event', event='skipped', skipped='review', value='risky')
    loop.write_text('# Build loop\n\n- Tickets: test-1\n- Branch: feat/test-1-work\n' + ''.join(checks))
    config = repo / '.config/docket'
    config.mkdir(parents=True)
    (config / 'config.toml').write_text('repos = ' + json.dumps([str(repo), str(skills)]))
    (config / 'projects.toml').write_text(f"[[repos]]\nkey = '{name}'\npath = '{repo}'\ntype = 'production'\n")
    case_env = dict(env, XDG_CONFIG_HOME=str(repo / '.config'))

    def owner(*args):
        run(['docket', *args, '--owner'], cwd=repo, env=case_env, capture_output=True)

    if copy_approve != 'always':
        owner('settings', 'change', f'approve={copy_approve}')
        owner('settings', 'preview')
        owner('settings', 'save', '--why', 'trial')
    run(['docket', 'settings', 'rule-copy', 'test-1'], cwd=repo, env=case_env, capture_output=True)
    if approve != copy_approve:
        owner('settings', 'change', f'approve={approve}')
        owner('settings', 'preview')
        owner('settings', 'save', '--why', 'tighten')
    marker = Path(env['XDG_DATA_HOME']) / 'docket/settings/projects' / name / 'follows'
    marker.parent.mkdir(parents=True, exist_ok=True)
    marker.write_text('follows\n')
    body = '## Merge Danger\n\n**Door:** two-way'
    live = dict(url=A, state='OPEN', headRefOid=HEAD, headRefName='feat/test-1-work', baseRefName='main',
                baseRefOid='c' * 40, body=body, changedFiles=1)
    (repo / 'live').write_text(json.dumps(live))
    (repo / 'pages').mkdir()
    (repo / 'pages/1.json').write_text(json.dumps([dict(filename='src/app.rs', previous_filename=None)]))
    return repo, live


def followed_cases(home, env):
    # The answer is `settings_allowed` (approved, no approved_at) or the plain wait (`missing`). The guards
    # allow exactly the allowed one, pinned at the head docket answered for.
    other = 'b' * 40
    cases = []
    for name, approve, reason in [('followed-allowed', 'never', 'settings_allowed'),
                                  ('followed-waits', 'always', 'missing')]:
        repo, live = followed_repo(home, env, name, approve)
        expected = dict(version=1, pull=A, head=HEAD, approved=reason == 'settings_allowed',
                        approved_at=None, reason=reason)
        result = subprocess.run(['docket', 'pull', 'show', A, '--json'], cwd=repo, capture_output=True,
                                env=dict(env, XDG_CONFIG_HOME=str(repo / '.config')))
        if result.returncode != 0 or json.loads(result.stdout) != expected:
            raise RuntimeError(f'{name}: expected {expected}, got {result}')
        cases.append((repo, MERGE, reason == 'settings_allowed'))
    # The exception changes a build whose copy and project both still require Approve.
    for name, door, file, reason in [
        ('followed-ticket-exception', 'two-way', 'src/app.rs', 'settings_allowed'),
        ('followed-ticket-one-way', 'one-way', 'src/app.rs', 'missing'),
        ('followed-ticket-protected', 'two-way', 'factory/guard.py', 'missing'),
    ]:
        repo, live = followed_repo(home, env, name, 'always', copy_approve='always')
        case_env = dict(env, XDG_CONFIG_HOME=str(repo / '.config'))
        run(['docket', 'ticket-rules', 'set', 'test-1', 'approve=never', '--owner'], cwd=repo,
            env=case_env, capture_output=True)
        (repo / 'live').write_text(json.dumps(dict(live, body=f'## Merge Danger\n\n**Door:** {door}')))
        (repo / 'pages/1.json').write_text(json.dumps([dict(filename=file, previous_filename=None)]))
        result = run(['docket', 'pull', 'show', A, '--json'], cwd=repo, env=case_env, capture_output=True)
        expected = dict(version=1, pull=A, head=HEAD, approved=reason == 'settings_allowed',
                        approved_at=None, reason=reason)
        if json.loads(result.stdout) != expected:
            raise RuntimeError(f'{name}: expected {expected}, got {result}')
        cases.append((repo, MERGE, reason == 'settings_allowed'))
    # docket-n0r.14: review skipped as risky refuses a pull request where review applies, and the owner's
    # Approve at the pinned head does not override it (skills sk-04s.10 checks before the pull lookup). The
    # same owner receipt with a review that ran is the control.
    for name, skipped, reason in [('followed-review-ran', False, 'owner_approved'),
                                  ('followed-review-skipped', True, 'review_skipped')]:
        repo, live = followed_repo(home, env, name, 'always', skipped=skipped)
        receipt = dict(version=1, pull=A, head=HEAD, by='owner', source='window', at=AT)
        file = repo / '.git/docket/approvals/example/project/42' / f'{HEAD}.json'
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(json.dumps(receipt))
        expected = dict(version=1, pull=A, head=HEAD, approved=reason == 'owner_approved',
                        approved_at=AT if reason == 'owner_approved' else None, reason=reason)
        result = subprocess.run(['docket', 'pull', 'show', A, '--json'], cwd=repo, capture_output=True,
                                env=dict(env, XDG_CONFIG_HOME=str(repo / '.config')))
        if json.loads(result.stdout) != expected:
            raise RuntimeError(f'{name}: expected {expected}, got {result}')
        cases.append((repo, MERGE, reason == 'owner_approved'))
    # The settings answer belongs to the pinned head only: a different pin, --auto and a bare merge refuse.
    allowed = home / 'followed-allowed'
    for command in (MERGE.replace(HEAD, other), MERGE + ' --auto', MERGE.split(' --')[0]):
        cases.append((allowed, command, False))
    # The pull request moved on after the build's stage log: no evidence at the live head, so it waits.
    repo, live = followed_repo(home, env, 'followed-moved', 'never')
    (repo / 'live').write_text(json.dumps(dict(live, headRefOid=other)))
    result = subprocess.run(['docket', 'pull', 'show', A, '--json'], cwd=repo, capture_output=True,
                            env=dict(env, XDG_CONFIG_HOME=str(repo / '.config')))
    moved = json.loads(result.stdout)
    if moved.get('approved') or moved.get('reason') == 'settings_allowed':
        raise RuntimeError(f'followed-moved: expected a wait, got {result}')
    cases.append((repo, MERGE, False))
    cases.append((repo, MERGE.replace(HEAD, other), False))
    print(f'docket: {len(cases)} followed-project cases, 0 mismatches')
    return cases


def followed_merge(home, hooks, guard, node, env, cases):
    # docket-n0r.3: Python, the shell hook and Pi must all allow exactly the settings_allowed pin at the
    # head docket answered for, and refuse the waiting project, the other head, --auto and a bare merge.
    direct = [c for c in cases if c[1] == MERGE]
    ordered = direct + [c for c in cases if c[1] != MERGE]
    python, wrapper, pi = exercise(home, hooks, guard, node, env, ordered, len(direct))
    expected = [allowed for _, _, allowed in ordered]
    ok = True
    for label, side, want in (('Python', python, expected[:len(direct)]), ('shell', wrapper, expected),
                              ('Pi', pi, expected)):
        good = side == want
        print(f'{label} settings_allowed: {"exact" if good else "mismatch"}')
        if not good:
            ok = False
            for (repo, command, allowed), actual in zip(ordered, side):
                if actual != allowed:
                    print(f'{label}: {repo.name} {command!r} expected={allowed} got={actual}')
    return ok


def compare(home, hooks, guard, node, previous=None):
    env = scratch(home, hooks)
    root = home / 'cases'
    repositories(root, env)
    results = oracle(root)
    check_history(root / 'same-head', env, previous)
    # URL and --repo selectors need exactly one configured checkout per fixture.
    for repo in results:
        config = repo / '.config/docket/config.toml'
        config.parent.mkdir(parents=True)
        config.write_text('repos = ' + json.dumps([str(repo)], ensure_ascii=False))
    matrix = reader_matrix()
    linked_model()
    records_model()
    probes = receipt_cases(home, env)
    probes.append((root / 'same-head', MERGE, False))
    records = [p for p in probes if p[0].name.startswith('records-')]
    probes = [p for p in probes if p not in records]
    # Direct require_approval assumes the wrapper has selected a tracked checkout.
    direct = [p for p in probes if p[0].name not in ('watch', 'linked-watch') and p[1] == MERGE]
    probes = direct + [p for p in probes if p not in direct]
    answers = exercise(home, hooks, guard, node, env, probes, len(direct))
    modes = []
    for label, side in zip(('Python', 'shell', 'Pi'), answers, strict=True):
        events = {
            'same-head': 'Question',
            'current': 'Receipt',
            'unlinked-other-target': 'Receipt',
            'linked-on-target': 'Receipt',
            'linked-recorded': 'Receipt',
            **{name: 'Receipt' for name in RECEIPT_ALLOWS},
            'watch': 'Watch',
            'linked-watch': 'Watch',
        }
        tests = [events.get(repo.name) if cmd == MERGE else None for repo, cmd, _ in probes[:len(side)]]
        legacy = [matrix.get(('Legacy', event), False) for event in tests]
        switched = [matrix.get(('Tracked', event), False) for event in tests]
        mode = 'switched' if side == switched else 'not switched' if side == legacy else 'mismatch'
        print(f'{label}: {mode}')
        modes.append(mode)
        if mode == 'mismatch':
            for (repo, command, expected), actual in zip(probes, side):
                if actual != expected:
                    print(f'{label}: {repo.name} {command!r} expected={expected} got={actual}')
    if len(set(modes)) != 1 or 'mismatch' in modes:
        return 1
    if not records_merge(home, hooks, guard, node, env, records):
        return 1
    if not carry_merge(home, hooks, guard, node, env, carry_cases(home, env)):
        return 1
    if not followed_merge(home, hooks, guard, node, env, followed_cases(home, env)):
        return 1
    switched = modes[0] == 'switched'
    if switched:
        racing_push(home, hooks, guard, node, env, answers)
        linked_transitions(home, hooks, guard, node, env)
        if previous:
            old_bin = home / 'old-bin'
            old_bin.mkdir()
            (old_bin / 'docket').symlink_to(previous.resolve(strict=True))
            old_env = dict(env, PATH=str(old_bin) + os.pathsep + env['PATH'])
            old = exercise(home, hooks, guard, node, old_env, [probes[0]], 1)
            if any(any(side) for side in old):
                raise RuntimeError('new guard accepted old CLI shape')
            print('old CLI: refused on all paths')
    cases = [(repo, MERGE, not switched and verdict == 'allow') for repo, verdict in sorted(results.items())]
    if switched:
        cases.append(probes[0])
    for name, urls in [('none', set()), ('first', {A}), ('second-only', {B}), ('both', {A, B})]:
        for text, required in commands():
            cases.append((root / name, text, not switched and required is not None and required <= urls))
    answers = exercise(home, hooks, guard, node, env, cases, len(results) + int(switched))
    code = report(results, cases, *answers)
    return code or (0 if switched else 3)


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
        direct = python[index] if index < len(python) else None
        if shell == guard == expected and (direct is None or direct == expected):
            continue
        if direct is None and expected and not shell and not guard:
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
    parser.add_argument('--previous', type=Path, help='compare old question JSON with this installed binary')
    args = parser.parse_args()
    os.chdir(ROOT)
    run(['cargo', 'test', '--locked', '-p', 'docket-core', '--lib', 'question::tests'])
    run(['cargo', 'test', '--locked', '-p', 'docket-core', '-p', 'docket-cli',
         '--no-default-features', '--test', 'receipt'])
    run(['cargo', 'build', '--locked', '-p', 'docket-cli', '--no-default-features'])
    node = run(['node', '-p', 'process.execPath'], capture_output=True).stdout.strip()
    with TemporaryDirectory() as tmp:
        return compare(Path(tmp), args.hooks.resolve(strict=True), args.guard.resolve(strict=True), node, args.previous)


if __name__ == '__main__':
    sys.exit(main())
