"""Hermetic command-line contracts. Run: python3 commands.py /absolute/path/to/docket."""
import json
import os
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import tomllib
import unittest

BINARY = sys.argv.pop(1)
UNRECORDED = ["work branch team/next has no epic and end condition: "
              "set work_branch_epic and work_branch_until in docket.toml"]
BODY = (Path(__file__).resolve().parents[2] / 'docket-core/tests/fixtures/complete.ticket').read_text().split('\n---\n\n', 1)[1]
# A complete body for a design-labelled ticket: docket refuses one whose Visual change is not Yes.
DESIGN_BODY = BODY.replace('## Visual change\nNo', '## Visual change\nYes')


def ticket(ident, **changes):
    facts = dict(id=ident, title="Read me", type="task", status="open", priority=2,
                 parent=None, blocked_by=[], related=[], supersedes=[],
                 discovered_from=None, labels=[], created="2026-12-12", closed=None,
                 close_reason=None)
    facts.update(changes)
    return "---\n" + "\n".join(f"{k}: {json.dumps(v, ensure_ascii=False)}" for k, v in facts.items()) + "\n---\n\nHello.\n" + BODY


class Commands(unittest.TestCase):
    def setUp(self):
        from unittest.mock import patch
        self.enterContext(patch.dict(os.environ, {k: v for k, v in os.environ.items()
                                                  if not k.startswith('GIT_')}, clear=True))
        self.temp = tempfile.TemporaryDirectory(prefix="docket-cmd-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.data_home = Path(self.enterContext(tempfile.TemporaryDirectory(prefix='docket-data-')))
        clients = ['/usr/bin/hc']
        if sys.platform in ('darwin', 'linux'):
            clients.extend(['/opt/homebrew/bin/hc', '/usr/local/bin/hc'])
        for client in clients:
            self.assertFalse(Path(client).exists(), f'fixture PATH exposes {client}')
        # Darwin control discovery can create $XDG_RUNTIME_DIR/docket even without a window.
        self.enterContext(patch.dict(os.environ, PATH='/usr/bin', HOME=str(self.root),
                                     XDG_RUNTIME_DIR=str(self.root / 'run'), XDG_CONFIG_HOME=str(self.root),
                                     XDG_DATA_HOME=str(self.data_home),
                                     XDG_STATE_HOME=str(self.root / 'state'),
                                     DOCKET_HERDR_FIXTURE_ROOT=str(self.root), HC_SESSION='',
                                     HC_SOCKET=str(self.root / 'hc.sock')))
        os.environ.pop('HC_TERMINAL_SOCKET', None)
        self.listener = None
        subprocess.run(["git", "init", "--quiet", str(self.root)], check=True)
        (self.root / "tickets").mkdir()

    def install_hc(self, body='''echo "$@" >> calls
echo '{"terminals":[]}'
'''):
        hc = self.root / 'hc'
        hc.write_text('#!/bin/sh\n' + body)
        hc.chmod(0o700)
        if self.listener is None and sys.platform in ('darwin', 'linux'):
            self.listener = self.enterContext(socket.socket(socket.AF_UNIX))
            self.listener.bind(os.environ['HC_SOCKET'])
            self.listener.listen()
            self.listener.setblocking(False)
        return hc

    def put(self, ident, **changes):
        (self.root / "tickets" / f"{ident}.md").write_text(ticket(ident, **changes))

    def run_cli(self, *args, cwd=None):
        if self.listener is not None:
            while True:
                try:
                    conn, _ = self.listener.accept()
                except BlockingIOError:
                    break
                conn.close()
        return subprocess.run([BINARY, *args], cwd=cwd or self.root, capture_output=True, text=True, timeout=10)

    def read(self, *args, cwd=None):
        result = self.run_cli(*args, cwd=cwd)
        self.assertEqual(result.returncode, 0, result.stderr)
        return json.loads(result.stdout)

    def fresh_capacity(self, cwd=None):
        # Ranking on read keeps grants between reads (docket-nwi.11). These
        # checks pin what one read grants from an empty wait history.
        (self.data_home / 'docket/wait-history.jsonl').unlink(missing_ok=True)
        return self.read('capacity', '--json', cwd=cwd)

    def branch_remote(self, config=None, root=None):
        root = root or self.root
        def git(*args):
            subprocess.run(['git', *args], cwd=root, check=True, capture_output=True)

        git('init', '--bare', '-b', 'trunk', 'remote.git')
        if config is not None:
            (root / 'docket.toml').write_text(config)
            git('add', 'docket.toml')
        git('config', 'user.name', 'Test')
        git('config', 'user.email', 'test@example.org')
        git('commit', '--allow-empty', '--no-gpg-sign', '-m', 'seed')
        git('remote', 'add', 'origin', 'remote.git')
        git('push', 'origin', 'HEAD:refs/heads/trunk', 'HEAD:refs/heads/team/next')
        git('remote', 'set-head', 'origin', 'trunk')
        return git

    def test_branch_link_uses_committed_ticket_settings_without_writing_code(self):
        tickets = self.root
        code = tickets / 'darkroom'
        code.mkdir()
        subprocess.run(['git', 'init', '-q', code], check=True)
        code_git = self.branch_remote('work_branch = "trunk"\n', root=code)
        code_git('worktree', 'add', '-b', 'camera', 'studio')
        def git(*args):
            subprocess.run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org',
                            *args], cwd=tickets, check=True, capture_output=True)
        (tickets / '.gitignore').write_text('/darkroom/\n')
        config = tickets / 'docket.toml'
        config.write_text('prefix = "test"\ncode_repo = "./darkroom"\nwork_branch = "team/next"\n')
        git('add', '.gitignore', 'docket.toml')
        git('commit', '-m', 'link')
        git('worktree', 'add', '-b', 'reader', 'other')
        config.write_text('prefix = "test"\ncode_repo = "./wrong"\n')
        def snapshot():
            return {p: (p.stat().st_mtime_ns, p.read_bytes() if p.is_file() else None)
                    for p in code.rglob('*')}
        before = snapshot()
        for cwd in [tickets, tickets / 'other']:
            result = self.read('branch', '--json', cwd=cwd)
            self.assertEqual(result, dict(work_branch='team/next', default_branch='trunk',
                                          code_repo=str(code.resolve()), warnings=UNRECORDED))
            trees = subprocess.check_output(['git', 'worktree', 'list', '--porcelain'],
                                             cwd=result['code_repo'], text=True)
            self.assertIn('branch refs/heads/camera\n', trees)
            self.assertNotIn('branch refs/heads/reader\n', trees)
        config.write_text('prefix = "test"\ncode_repo = "./darkroom"\n')
        git('commit', '-am', 'remove required work branch')
        self.assert_branch_refusal('work_branch')
        self.assertEqual(before, snapshot())

    def test_branch_defaults_to_cached_origin_head(self):
        self.branch_remote()
        (self.root / 'docket.toml').write_text('prefix = "test"\nwork_branch = "team/next"\n')
        self.assertEqual(self.run_cli('branch', '--json', cwd=self.root / 'tickets').stdout,
                         '{"work_branch":"trunk","default_branch":"trunk","warnings":[]}\n')

    def test_branch_reads_work_branch_without_contacting_origin(self):
        self.branch_remote('prefix = "test"\nwork_branch = "team/next"\n')
        (self.root / 'remote.git').rename(self.root / 'offline.git')
        (self.root / 'docket.toml').unlink()
        self.assertEqual(self.read('branch', '--json'),
                         dict(work_branch='team/next', default_branch='trunk', warnings=UNRECORDED))

    def test_branch_ignores_feature_only_setting(self):
        git = self.branch_remote('prefix = "test"\n')
        git('switch', '-c', 'feature')
        (self.root / 'docket.toml').write_text('prefix = "test"\nwork_branch = "team/next"\n')
        git('commit', '-am', 'feature only', '--no-gpg-sign')
        self.assertEqual(self.read('branch', '--json'),
                         dict(work_branch='trunk', default_branch='trunk', warnings=[]))

    def test_branch_agrees_in_linked_and_detached_checkouts(self):
        git = self.branch_remote('prefix = "test"\nwork_branch = "team/next"\n')
        git('worktree', 'add', '-b', 'feature', 'linked')
        git('switch', '--detach')
        for cwd in [self.root, self.root / 'linked']:
            with self.subTest(cwd=cwd):
                (cwd / 'docket.toml').write_text('prefix = "test"\nwork_branch = "trunk"\n')
                self.assertEqual(self.read('branch', '--json', cwd=cwd),
                                 dict(work_branch='team/next', default_branch='trunk', warnings=UNRECORDED))

    def test_branch_refuses_malformed_cached_config(self):
        self.branch_remote('work_branch = [')
        (self.root / 'docket.toml').write_text('prefix = "test"\n')
        self.assert_branch_refusal('origin/trunk:docket.toml')

    def test_branch_refuses_unreadable_cached_blob(self):
        self.branch_remote('prefix = "test"\n')
        oid = subprocess.check_output(['git', 'rev-parse', 'origin/trunk:docket.toml'],
                                      cwd=self.root, text=True).strip()
        (self.root / '.git/objects' / oid[:2] / oid[2:]).unlink()
        self.assert_branch_refusal('origin/trunk:docket.toml')

    def assert_branch_refusal(self, *details):
        result = self.run_cli('branch', '--json')
        self.assertEqual(result.returncode, 2, result.stdout)
        reply = json.loads(result.stdout)
        self.assertEqual(set(reply), {'code', 'message'})
        self.assertEqual(reply['code'], 'docket_failed')
        self.assertEqual(result.stderr, f"error: {reply['message']}\n")
        for detail in details:
            self.assertIn(detail, result.stderr)

    def test_branch_requires_exact_remote_work_branch(self):
        git = self.branch_remote()
        git('branch', 'next')
        for name in ['next', 'HEAD', 'trunk~0']:
            with self.subTest(name=name):
                (self.root / 'docket.toml').write_text(f'prefix = "test"\nwork_branch = "{name}"\n')
                git('add', 'docket.toml')
                git('commit', '--no-gpg-sign', '-m', name)
                git('push', 'origin', 'HEAD:refs/heads/trunk')
                self.assert_branch_refusal('origin/trunk:docket.toml', name)

    def test_registered_work_branch_before_default_branch_names_one(self):
        # The default branch has no docket.toml; only team/next does.
        git = self.branch_remote()
        (self.root / 'docket.toml').write_text('prefix = "test"\n')
        git('add', 'docket.toml')
        git('commit', '--no-gpg-sign', '-m', 'staging setup')
        git('push', 'origin', 'HEAD:refs/heads/team/next')
        git('worktree', 'add', '-b', 'build', 'build')
        self.assertEqual(self.read('branch', '--json'), dict(work_branch='trunk', default_branch='trunk', warnings=[]))
        refused = self.run_cli('work-branch', 'team/next')
        self.assertEqual(refused.returncode, 2, refused.stdout)
        self.assertIn('--owner', refused.stderr)
        self.assertEqual(self.read('work-branch', 'team/next', '--owner', '--json'),
                         dict(work_branch='team/next'))
        store = self.root / '.git/docket/work-branch'
        self.assertEqual(store.read_text(), 'team/next\n')
        # Other readers of the shared store accept the new file.
        self.put('test-1')
        self.assertEqual([t['id'] for t in self.read('ls')], ['test-1'])
        self.assertTrue(self.read('check')['valid'])
        for cwd in [self.root, self.root / 'build', self.root / 'tickets']:
            with self.subTest(cwd=cwd):
                self.assertEqual(self.read('branch', '--json', cwd=cwd),
                                 dict(work_branch='team/next', default_branch='trunk', warnings=UNRECORDED))
        # Fail closed: a registered branch missing from origin never falls back to the default.
        git('update-ref', '-d', 'refs/remotes/origin/team/next')
        self.assert_branch_refusal('team/next', 'missing')
        git('fetch', 'origin')
        self.assertEqual(self.read('work-branch', '--clear', '--owner', '--json'), dict(work_branch=None))
        self.assertFalse(store.exists())
        self.assertEqual(self.read('branch', '--json'), dict(work_branch='trunk', default_branch='trunk', warnings=[]))

    def test_work_branch_registration_refuses_unknown_and_bad_names(self):
        self.branch_remote()
        page = self.run_cli('help', 'work-branch').stdout
        self.assertEqual(page, self.run_cli('work-branch', '--help').stdout)
        for text in ['Usage: docket work-branch', 'docket work-branch --clear --owner', 'Output', 'Exit']:
            self.assertIn(text, page)
        for name in ['missing', 'HEAD', 'trunk~0', 'team/next\n', '-x', '']:
            with self.subTest(name=name):
                result = self.run_cli('work-branch', name, '--owner')
                self.assertEqual(result.returncode, 2, result.stdout)
                if name != '-x':
                    self.assertIn('missing from the cached branches of origin', result.stderr)
                self.assertFalse((self.root / '.git/docket/work-branch').exists())
        for args in [(), ('team/next', '--clear')]:
            with self.subTest(args=args):
                result = self.run_cli('work-branch', *args, '--owner')
                self.assertNotEqual(result.returncode, 0, result.stdout)

    def test_registered_work_branch_must_agree_with_default_branch_setting(self):
        git = self.branch_remote()
        git('push', 'origin', 'HEAD:refs/heads/other')
        self.read('work-branch', 'team/next', '--owner')
        for setting, expected in [('team/next', 'team/next'), ('other', None), ('trunk', None)]:
            with self.subTest(setting=setting):
                (self.root / 'docket.toml').write_text(f'prefix = "test"\nwork_branch = "{setting}"\n')
                git('add', 'docket.toml')
                git('commit', '--no-gpg-sign', '-m', setting)
                git('push', 'origin', 'HEAD:refs/heads/trunk')
                if expected:
                    self.assertEqual(self.read('branch', '--json'),
                                     dict(work_branch=expected, default_branch='trunk', warnings=UNRECORDED))
                else:
                    self.assert_branch_refusal('team/next', setting, 'origin/trunk:docket.toml')

    def test_registered_work_branch_refuses_unreadable_store(self):
        self.branch_remote()
        store = self.root / '.git/docket/work-branch'
        store.parent.mkdir()
        for text in ['', 'team/next\nother\n', ' team/next\n']:
            with self.subTest(text=text):
                store.write_text(text)
                self.assert_branch_refusal('work-branch')
        store.unlink()
        (self.root / 'target').write_text('team/next\n')
        store.symlink_to(self.root / 'target')
        self.assert_branch_refusal('work-branch')

    def test_linked_project_ignores_and_refuses_registration(self):
        tickets = self.root
        code = tickets / 'darkroom'
        code.mkdir()
        subprocess.run(['git', 'init', '-q', code], check=True)
        self.branch_remote(root=code)
        def git(*args):
            subprocess.run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org',
                            *args], cwd=tickets, check=True, capture_output=True)
        (tickets / '.gitignore').write_text('/darkroom/\n')
        (tickets / 'docket.toml').write_text('prefix = "test"\ncode_repo = "./darkroom"\nwork_branch = "trunk"\n')
        git('add', '.gitignore', 'docket.toml')
        git('commit', '-m', 'link')
        refused = self.run_cli('work-branch', 'team/next', '--owner')
        self.assertEqual(refused.returncode, 2, refused.stdout)
        self.assertIn('work_branch stays in docket.toml', refused.stderr)
        for root in [tickets, code]:
            (root / '.git/docket').mkdir(exist_ok=True)
            (root / '.git/docket/work-branch').write_text('team/next\n')
        self.assertEqual(self.read('branch', '--json'), dict(
            work_branch='trunk', default_branch='trunk', code_repo=str(code.resolve()), warnings=[]))

    def test_branch_requires_origin_even_with_cached_refs(self):
        git = self.branch_remote()
        git('config', '--remove-section', 'remote.origin')
        self.assert_branch_refusal('remote', 'origin')

    def test_branch_requires_resolvable_default_even_with_work_branch(self):
        git = self.branch_remote('prefix = "test"\nwork_branch = "team/next"\n')
        git('update-ref', '-d', 'refs/remotes/origin/trunk')
        self.assert_branch_refusal('default branch', 'origin/HEAD')
        git('remote', 'set-head', 'origin', '--delete')
        self.assert_branch_refusal('default branch', 'origin/HEAD')

    def test_product_names_roles_not_people(self):
        root = Path(__file__).resolve().parents[3]
        name = 'ry' + 'an'
        allowed = {
            'crates/docket-cli/src/args.rs': [f'const OWNER_ALIAS: &str = "--{name}";'],
            'crates/docket-core/src/codec.rs': [f'Some("owner" | "{name}")'],
            'crates/docket-cli/tests/commands.py': [f"old = '--{name}'", f"by='{name}'"],
        }
        for scope in ['crates', 'docs', 'AGENTS.md', 'README.md']:
            base = root / scope
            for path in base.rglob('*') if base.is_dir() else [base]:
                if not path.is_file():
                    continue
                key = path.relative_to(root).as_posix()
                text = path.read_bytes().decode(errors='replace')
                for exception in allowed.get(key, []):
                    text = text.replace(exception, '', 1)
                self.assertFalse(name in text.lower(), key)

    def test_legacy_flag_is_hidden_and_warns_once(self):
        from unittest.mock import patch
        self.put('test-1')
        (self.root / 'docket.toml').write_text('prefix = "test"\n')
        old = '--ryan'
        with patch.dict(os.environ, XDG_CONFIG_HOME=str(self.root), PATH='/usr/bin'):
            os.environ.pop('HC_TERMINAL_ID', None)
            facts = self.read('guard', 'paths', '--json')
            self.assertEqual(facts['owner_flags'], ['--owner', old])
            for verb in ['done', 'cannot-do']:
                result = self.run_cli('step', verb, 'test-s-0123456789abcdef', old)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn('unknown option', result.stderr)
            question = self.read('question', 'new', '--ticket', 'test-1', '--kind', 'text',
                                 '--title', 'Release', '--ask', 'When?')['id']
            for cmd, args in [(['go'], ['test-1', old]), (['build-limit'], ['2', old]),
                              (['question', 'answer'], [question, old, '--text', old]),
                              (['question', 'reopen'], [question, old])]:
                result = self.run_cli(*cmd, *args)
                self.assertEqual(result.returncode, 0, result.stderr)
                warnings = f'warning: {old} is deprecated; use --owner\n'
                if 'question' in cmd:
                    warnings += "this repo is not in the owner's docket config; the window will not show this; run docket repo request\n"
                    self.assertIs(json.loads(result.stdout)['delivered'], False)
                self.assertEqual(result.stderr, warnings)
                if 'answer' in cmd:
                    self.assertIn(old, result.stdout)
                help_text = self.run_cli(*cmd, '--help').stdout
                self.assertNotIn(old, help_text)
                self.assertIn('--owner', help_text)
        self.assertNotIn(old, self.run_cli('--skill').stdout)

    def test_hold_survives_sync(self):
        self.put('test-1')
        self.put('test-2', status='in_progress')
        path = self.root / 'tickets/test-1.md'
        with unittest.mock.patch.dict(os.environ, XDG_CONFIG_HOME=str(self.root), HC_TERMINAL_ID='t8'):
            self.install_hc()
            os.environ['PATH'] = f'{self.root}:/usr/bin'
            self.read('go', 'test-1', '--owner')
            result = self.run_cli('hold', 'test-1', '--reason', 'Wait', '--waits-on', 'test-2')
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(result.stderr.count('docket repo request'), 1)
            hold = json.loads(result.stdout)
            for rewrite in [{'status': 'in_progress'}, None,
                            {'status': 'in_progress', 'blocked_by': ['test-2']}]:
                with self.subTest(rewrite=rewrite):
                    if rewrite is None:
                        path.unlink()
                    else:
                        self.put('test-1', **rewrite)
                    rows = self.read('ready', '--go')
                    if rewrite == {'status': 'in_progress'}:
                        self.assertEqual(rows[0]['pickup'], 'building')
                    self.put('test-1')
                    self.assertEqual(self.read('hold', '--list'), {'test-1': hold})
                    self.assertFalse(self.read('ready', '--go', '--unclaimed'))

    def test_owner_hold_outcomes_require_main_and_retire_immediately(self):
        self.put('test-1')
        (self.root / 'docket.toml').write_text('prefix = "test"\n')
        def git(*args):
            subprocess.run(['git', '-c', 'user.name=Demo', '-c', 'user.email=t@example.org',
                            *args], cwd=self.root, check=True)
        git('add', '.')
        git('commit', '-qm', 'base')
        with tempfile.TemporaryDirectory() as linked, unittest.mock.patch.dict(
                os.environ, XDG_CONFIG_HOME=str(self.root), HC_TERMINAL_ID='t8'):
            git('worktree', 'add', '-q', '-b', 'other', linked)
            self.read('go', 'test-1', '--owner')
            path = self.root / '.git/docket/hold/test-1'
            for verb, extra in [('done', []), ('cannot-do', ['--reason', 'Unavailable'])]:
                with self.subTest(verb=verb):
                    self.read('hold', 'test-1', '--reason', 'Try it', '--waits-on', 'owner')
                    step, = self.read('step', 'list', cwd=linked)
                    args = ['step', verb, step['id'], '--owner', *extra]
                    refused = self.run_cli(*args, cwd=linked)
                    self.assertNotEqual(refused.returncode, 0)
                    self.assertIn('main checkout', refused.stderr)
                    self.assertTrue(path.is_file())
                    self.assertEqual(self.read('step', 'list'), [step])
                    outcome = self.read(*args)
                    self.assertFalse(path.exists())  # no intervening refresh
                    self.assertEqual(outcome['state'], verb.replace('-', '_'))
                    self.assertEqual(self.read('step', 'show', step['id'])['state'], outcome['state'])

    def test_linked_owner_edits_require_main(self):
        import shlex
        self.put('test-1')
        self.put('test-2', status='deferred')
        self.put('test-3')
        def git(*args):
            subprocess.run(['git', '-c', 'user.name=Demo', '-c', 'user.email=t@example.org', *args],
                           cwd=self.root, check=True)
        git('add', 'tickets')
        git('commit', '-qm', 'base')
        with tempfile.TemporaryDirectory() as branch:
            git('worktree', 'add', '-q', '--detach', branch)
            linked = Path(branch)
            def snapshot():
                roots = (self.root / 'tickets', linked / 'tickets', self.root / '.git/docket')
                return {p: p.read_bytes() if p.is_file() else None
                        for root in roots if root.exists() for p in (root, *root.rglob('*'))}

            def refused(*args):
                before = snapshot()
                result = self.run_cli(*args, cwd=linked / 'tickets')
                self.assertEqual(result.returncode, 2, result)
                self.assertIn('main checkout', result.stderr)
                self.assertIn(str(self.root.resolve()), result.stderr)
                self.assertIn(shlex.join(['docket', *args]), result.stderr)
                self.assertEqual(snapshot(), before)

            approve = ('go', 'test-2', '--owner')
            refused(*approve)
            self.read('go', 'test-1', '--owner')
            clear = ('go', 'test-1', '--clear', '--owner')
            park = ('triage', 'test-1', 'park', '--owner', '--reason', "don't ship $yet")
            bring = ('triage', 'test-2', 'bring-back', '--owner')
            stale = ('triage', 'test-1', 'close-stale', '--owner')
            wanted = ('triage', 'test-3', 'still-wanted', '--owner')
            migrate = ('go', '--migrate', '--owner')
            clean = ('check', '--clean-go', '--owner')
            for args in (clear, park, bring, stale, wanted, migrate, clean, ('park-unmarked',)):
                refused(*args)
            self.assertIn('go', self.read('show', 'test-1'))
            self.assertTrue(self.read('triage', '--backlog', cwd=linked))
            self.read(*migrate)
            self.read(*clean)
            self.read(*bring)
            self.assertEqual(self.read(*approve)['status'], 'open')
            self.assertEqual(self.read(*clear)['status'], 'deferred')
            self.read('go', 'test-1', '--owner')
            self.assertEqual(self.read(*park)['status'], 'deferred')
            self.read(*wanted)
            self.assertEqual(self.read(*stale)['status'], 'closed')

    def test_linked_store(self):
        self.put('test-1')
        def git(*args, cwd=self.root):
            return subprocess.check_output(['git', '-c', 'user.name=Demo', '-c', 'user.email=t@example.org', *args], cwd=cwd)
        git('add', '.')
        git('commit', '-qm', 'base')
        with tempfile.TemporaryDirectory() as linked:
            git('worktree', 'add', '-q', '-b', 'other', linked)
            mark = self.read('go', 'test-1', '--owner')
            self.assertEqual(self.read('ready', '--go', cwd=linked),
                             [dict(mark, pickup='unclaimed', pulls_checked=False)])
            with unittest.mock.patch.dict(os.environ, HC_TERMINAL_ID='t8'):
                hold = self.read('hold', 'test-1', '--reason', 'Split it', cwd=linked)
            self.assertEqual(self.read('hold', '--list'), {'test-1': hold})
            self.read('build-limit', '--repo', '2', '--owner', cwd=linked)
            self.assertEqual((self.root / '.git/docket/build-limit').read_text().strip(), '2')
            for path in [linked, self.root]:
                self.assertFalse(git('status', '--porcelain', cwd=path))
            self.read('update', 'test-1', '--title', 'Merged', cwd=linked)
            git('commit', '-qam', 'change', cwd=linked)
            git('merge', '--ff-only', 'other')
            self.assertEqual(self.read('show', 'test-1')['go'], mark['go'])
            self.assertNotIn('go:', (self.root / 'tickets/test-1.md').read_text())
            self.read('go', 'test-1', '--clear', '--owner')
            record = self.root / '.git/docket/hold/test-1'
            for _ in range(2):
                self.assertFalse(self.read('hold', '--list', cwd=linked))
                self.assertTrue(record.exists())
            self.assertFalse(self.read('ready', '--go'))
            self.assertFalse(record.exists())
            self.assertFalse(self.read('hold', '--list'))
            # Main writers can contend for the checkout lock or see a stale ticket.
            from concurrent.futures import ThreadPoolExecutor
            with ThreadPoolExecutor(2) as pool:
                results = list(pool.map(lambda p: self.run_cli('go', 'test-1', '--owner', cwd=p),
                                        [self.root, self.root]))
            winner = self.read('show', 'test-1')['go']
            self.assertTrue(any(r.returncode == 0 for r in results))
            for result in results:
                if result.returncode:
                    self.assertRegex(result.stderr, 'Ticket changed|docket-write-lock: write lock')
                else:
                    self.assertEqual(json.loads(result.stdout)['go'], winner)
            with tempfile.TemporaryDirectory() as clone:
                git('clone', '-q', '.', clone)
                self.assertFalse(self.read('ready', '--go', cwd=clone))
                self.assertFalse((Path(clone) / '.git/docket').exists())

    def test_linked_checkout_predates_go_ticket(self):
        def git(*args, cwd=self.root):
            return subprocess.check_output(['git', '-c', 'user.name=Demo', '-c', 'user.email=t@example.org', *args], cwd=cwd)
        self.put('test-1')
        git('add', '.')
        git('commit', '-qm', 'base')
        with tempfile.TemporaryDirectory() as linked:
            git('worktree', 'add', '-q', '-b', 'older', linked)
            self.put('test-2')
            # An older branch cannot distinguish deleted tickets from newly filed ones.
            mark = self.read('go', 'test-2', '--owner')
            with unittest.mock.patch.dict(os.environ, HC_TERMINAL_ID='t8'):
                self.read('hold', 'test-2', '--reason', 'Split it')
            self.assertFalse(self.read('hold', '--list', cwd=linked))
            check = self.run_cli('check', cwd=linked)
            self.assertEqual(check.returncode, 0, check.stdout + check.stderr)
            result = json.loads(check.stdout)
            self.assertTrue(result['valid'])
            self.assertEqual(result['warnings'], ['ticket test-1 has no Go; run docket park-unmarked'])
            self.assertFalse(self.read('ready', '--go', cwd=linked))
            cleaned = self.run_cli('check', '--clean-go', '--owner', cwd=linked)
            self.assertNotEqual(cleaned.returncode, 0)
            self.assertIn('main checkout', cleaned.stderr)
            self.read('release', 'test-2')
            self.assertEqual(self.read('ready', '--go'),
                             [dict(mark, pickup='unclaimed', pulls_checked=False)])
            self.read('update', 'test-1', '--title', 'Change', cwd=linked)
            hook = self.root / '.git/hooks/pre-commit'
            hook.parent.mkdir(exist_ok=True)
            hook.write_text('#!/bin/sh\nexec "$DOCKET_BIN" check > /dev/null\n')
            hook.chmod(0o700)
            from unittest.mock import patch
            with patch.dict(os.environ, DOCKET_BIN=BINARY):
                git('-c', f'core.hooksPath={hook.parent}', 'commit', '-qam', 'change', cwd=linked)
            (self.root / '.git/docket/go/test-2').write_text('{}')
            self.assertEqual(self.run_cli('check', cwd=linked).returncode, 2)

    def test_obsolete_not_now_is_ignored(self):
        self.read('build-limit', '1', '--owner')
        self.put('test-1', status='deferred')
        entry = self.root / '.git/docket/not-now/test-2'
        entry.parent.mkdir(parents=True, exist_ok=True)
        entry.write_text('0' * 64)
        report = self.read('check')
        self.assertTrue(report['valid'])
        self.assertFalse(report.get('warnings'))
        self.read('check', '--clean-go', '--owner')
        self.assertTrue(entry.exists())

    def test_store_check(self):
        self.read('build-limit', '1', '--owner')
        self.put('test-1')
        mark = self.read('go', 'test-1', '--owner')['go']
        path = self.root / '.git/docket/go/test-1'
        limit = path.parents[1] / 'build-limit'
        limit.write_text('-1')
        self.assertEqual(self.run_cli('check').returncode, 2)
        limit.unlink()
        path.rename(path.with_name('test-2'))
        report = self.read('check')
        self.assertTrue(report['valid'])
        self.assertEqual(len(report['warnings']), 2)
        self.assertIn('ticket test-1 has no Go; run docket park-unmarked', report['warnings'])
        self.assertTrue(any('test-2' in warning for warning in report['warnings']))
        self.read('check', '--clean-go', '--owner')
        self.assertFalse(path.with_name('test-2').exists())
        for invalid in [{}, mark | {'by': 'agent'}, mark | {'at': 'today'}, mark | {'x': 1}]:
            path.write_text(json.dumps(invalid))
            self.assertEqual(self.run_cli('check').returncode, 2)
        path.unlink()
        path.with_name('.tmpAbc123').write_text(json.dumps(mark))
        self.assertFalse(self.read('ready', '--go'))
        self.assertTrue(self.read('check')['valid'])
        self.read('close', 'test-1', '--reason', 'done')
        path.write_text(json.dumps(mark))
        self.assertNotIn('go', self.read('show', 'test-1'))
        self.assertIn('test-1', str(self.read('check')['warnings']))
        self.assertTrue(path.exists())
        self.assertNotEqual(self.run_cli('check', '--clean-go').returncode, 0)
        self.read('check', '--clean-go', '--owner')
        self.assertFalse(path.exists())

    def test_legacy_mark_migrates_only_on_owner_request(self):
        self.put('test-1', go=dict(by='ryan', at='2026-12-13T01:02:03Z'))
        path = self.root / 'tickets/test-1.md'
        original = path.read_bytes()
        self.assertEqual(self.run_cli('check').returncode, 0)
        self.assertEqual(path.read_bytes(), original)
        self.assertNotEqual(self.run_cli('go', '--migrate').returncode, 0)
        self.assertEqual(self.read('go', '--migrate', '--owner'), ['tickets/test-1.md'])
        self.assertEqual(path.read_bytes(), original)
        mark = json.loads((self.root / '.git/docket/go/test-1').read_text())
        self.assertEqual(mark, dict(by='owner', at='2026-12-13T01:02:03Z'))
        self.read('go', 'test-1', '--clear', '--owner')
        self.read('go', '--migrate', '--owner')
        self.assertFalse(self.read('ready', '--go'))
        self.read('update', 'test-1', '--title', 'Changed')
        self.assertNotIn('go:', path.read_text())

    def capacity_fixture(self):
        self.install_hc()
        os.environ.update(PATH=f'{self.root}:/usr/bin', XDG_CONFIG_HOME=str(self.root),
                          XDG_RUNTIME_DIR=str(self.root / 'run'), HC_TERMINAL_ID='t8')
        (self.root / 'run').mkdir()
        (self.root / 'docket.toml').write_text('prefix = "test"\n')

    def test_linked_pulls_follow_code_and_go_stays_with_tickets(self):
        self.capacity_fixture()
        self.put('test-1')
        self.read('go', 'test-1', '--owner')
        self.read('build-limit', '1', '--owner')
        def git(*args):
            subprocess.run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org',
                            *args], cwd=self.root, check=True)
        (self.root / 'docket.toml').write_text('prefix = "test"\ncode_repo = "./darkroom"\nwork_branch = "develop"\n')
        git('add', 'docket.toml', 'tickets')
        git('commit', '-qm', 'link')
        git('init', '-q', 'darkroom')
        git('-C', 'darkroom', 'remote', 'add', 'origin', 'https://github.com/silverleaf/darkroom.git')
        gh = self.root / 'gh'
        gh.write_text('#!/bin/sh\necho "$@" >> "$HOME/requests"\necho "[]"\n')
        gh.chmod(0o700)
        row, = self.read('ready', '--go', '--json')
        self.assertTrue(row['pulls_checked'])
        self.assertIn('--repo github.com/silverleaf/darkroom', (self.root / 'requests').read_text())
        self.assertTrue((self.root / '.git/docket/go/test-1').exists())
        self.assertFalse((self.root / 'darkroom/.git/docket').exists())
        git('remote', 'add', 'origin', 'https://github.com/demo/private.git')
        (self.root / 'darkroom').rename(self.root / 'offline')
        row, = self.read('ready', '--go', '--json')
        self.assertFalse(row['pulls_checked'])
        self.assertNotIn('private', (self.root / 'requests').read_text())

    def test_check_warns_only_until_global_limit_is_set(self):
        self.capacity_fixture()
        self.read('build-limit', '2', '--repo', '--owner')
        warning = 'Global build limit unset. The owner can set it in Builds.'
        self.assertIn(warning, self.read('check', '--json')['warnings'])
        for limit in ['1', '0']:
            self.read('build-limit', limit, '--owner')
            self.assertFalse(self.read('check', '--json').get('warnings'))

    def test_capacity_requires_global_limit(self):
        self.capacity_fixture()
        self.put('test-1')
        self.read('go', 'test-1', '--owner')
        for repo_limit in [None, 2]:
            if repo_limit:
                self.read('build-limit', str(repo_limit), '--repo', '--owner')
            result = self.fresh_capacity()
            self.assertEqual(result['status'], 'global limit unset')
            self.assertIsNone(result['limit'])
            self.assertIsNone(result['remaining'])
            self.assertEqual(result['next'], [])
        for limit, status, ids in [(1, 'available', ['test-1']), (0, 'limit reached', [])]:
            self.read('build-limit', str(limit), '--owner')
            result = self.fresh_capacity()
            self.assertEqual((result['status'], result['remaining'], result['next']),
                             (status, limit, ids))

    def test_slot_waits_agree_across_commands(self):
        self.capacity_fixture()
        ids = ['test-2', 'test-1']
        for priority, ident in enumerate(ids):
            self.put(ident, priority=priority)
            self.read('go', ident, '--owner')
        hc = self.install_hc('''case "$1" in
ls) echo '{"terminals":[{"address":"t1","state":"live"}]}' ;;
get) echo '{"state":"live","labels":{"ticket":"test-9"}}' ;;
esac
''')
        for limit, repo, slots, why in [
            ('--clear', '--clear', 0, 'limit_unset'),
            ('1', '--clear', 0, 'limit_reached'),
            ('3', '1', 0, 'limit_reached'),
            ('3', '--clear', 2, None),
            ('2', '--clear', 1, 'limit_reached'),
            ('--clear', '--clear', None, None),
        ]:
            with self.subTest(limit=limit, repo=repo, slots=slots):
                self.read('build-limit', limit, '--owner')
                self.read('build-limit', repo, '--repo', '--owner')
                if slots is None:
                    hc.write_text('#!/bin/sh\nexit 1\n')
                cap = self.fresh_capacity()
                ready = self.read('ready', '--go', '--json')
                stalled = self.read('stalled', '--json')['tickets']
                accounts = {r['id']: r['accounted'] for r in stalled}
                self.assertEqual(cap['next'], ids[:slots or 0])
                self.assertEqual([r['id'] for r in ready], ids)
                for row in ready:
                    account = accounts[row['id']]
                    if row['id'] in ids[:slots]:
                        # ready --go reads the grant the capacity read logged (docket-nwi.13).
                        self.assertEqual(row['pickup'], 'granted' if slots is not None else 'unclaimed')
                        self.assertNotIn('why', row)
                        self.assertEqual(account['kind'], 'stalled')
                    else:
                        self.assertEqual(row['pickup'], 'waiting_for_slot')
                        self.assertEqual(row['why'], why)
                        # A wait in the history also carries its place in line.
                        account.pop('place', None)
                        self.assertEqual(account, dict(kind='waiting_for_slot', why=why))
                if slots is not None:
                    ranked = limit != '--clear'
                    self.assertEqual(cap['excluded']['waiting_for_slot'], len(ids) - slots if ranked else 0)
                    self.assertEqual(cap['excluded']['unclaimed'], 0 if ranked else len(ids))

    def test_stopped_turn_outranks_slot_wait_and_wait_accounts_for_dependants(self):
        self.capacity_fixture()
        for ident, blockers in [('test-1', []), ('test-2', []), ('test-3', ['test-2'])]:
            self.put(ident, blocked_by=blockers)
            self.read('go', ident, '--owner')
        self.install_hc('''case "$1" in
ls) echo '{"terminals":[{"address":"t1","state":"live"}]}' ;;
get) echo '{"state":"live","labels":{"ticket":"test-1"},"status":{"state":"done"}}' ;;
esac
''')
        self.assertEqual([r['pickup'] for r in self.read('ready', '--go', '--json')],
                         ['turn_ended', 'waiting_for_slot'])
        self.assertEqual({r['id']: r['accounted']['kind'] for r in self.read('stalled', '--json')['tickets']},
                         {'test-1': 'turn_ended', 'test-2': 'waiting_for_slot', 'test-3': 'blocked_by'})
        counts = self.fresh_capacity()['excluded']
        self.assertEqual((counts['turn_ended'], counts['waiting_for_slot'], counts['unclaimed']), (1, 0, 1))

    @unittest.skipUnless(os.name == 'posix', 'PTY requires POSIX')
    def test_plain_design_omission_and_go_hold_precedence(self):
        import pty
        self.capacity_fixture()
        os.environ['HOME'] = str(self.root)
        ticket = self.read('new', 'Card', '--labels', 'design', '--body', DESIGN_BODY)['id']
        self.read('go', ticket, '--owner')
        master, slave = pty.openpty()
        try:
            result = subprocess.run([BINARY, 'ready'], cwd=self.root, stdout=slave, timeout=10)
            self.assertEqual(result.returncode, 0)
            self.assertEqual(os.read(master, 65536).decode().strip(),
                             f'Not ready: {ticket} needs design approval (missing)')
        finally:
            os.close(master)
            os.close(slave)
        self.assertEqual(self.read('ready'), [])
        self.read('hold', ticket, '--reason', 'Rescope')
        row, = self.read('ready', '--go')
        self.assertEqual(row['pickup'], 'held')
        self.assertNotIn('why', row)
        self.assertEqual(self.fresh_capacity()['excluded']['needs_design'], 0)

    def test_design_dispatch_across_worktrees(self):
        self.capacity_fixture()
        os.environ['HOME'] = str(self.root)
        gh = self.root / 'gh'  # No pull listing: stay offline.
        gh.write_text('#!/bin/sh\nexit 1\n')
        gh.chmod(0o700)
        def git(*args):
            subprocess.run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org',
                            *args], cwd=self.root, check=True)
        git('remote', 'add', 'origin', 'https://github.com/demo/alpha.git')
        epic = self.read('new', 'Epic', '--type', 'epic', '--labels', 'design',
                         '--body', DESIGN_BODY)['id']
        self.read('go', epic, '--owner')
        marked = self.read('new', 'Card', '--parent', epic, '--priority', '0', '--labels', 'design',
                           '--body', DESIGN_BODY)['id']
        plain = self.read('new', 'Sibling', '--parent', epic, '--body', BODY)['id']
        self.read('build-limit', '1', '--owner')
        git('add', 'tickets', 'docket.toml')
        git('commit', '-qm', 'fixture')
        linked = self.root / 'linked'
        git('worktree', 'add', '-q', '--detach', str(linked))
        history = self.data_home / 'docket/wait-history.jsonl'
        def check(reason):
            # Decision 20: a design round joins the slot line by itself unless
            # the owner's pick is pending (docket-nwi.13).
            joins = reason != 'pending'
            for cwd in (self.root, linked):
                # The pickups before any capacity read, from an empty wait history.
                history.unlink(missing_ok=True)
                ready = self.read('ready', '--json', cwd=cwd)
                self.assertEqual([r['id'] for r in ready], [plain] if reason else [marked, plain])
                rows = self.read('ready', '--go', '--json', cwd=cwd)
                self.assertEqual([(r['id'], r['pickup'], r.get('why'), r['pulls_checked']) for r in rows],
                                 [(marked, 'needs_design' if reason else 'unclaimed', reason, False),
                                  (plain, 'unclaimed' if reason else 'waiting_for_slot',
                                   None if reason else 'limit_reached', False)])
                self.assertEqual(self.read('ready', '--go', '--unclaimed', cwd=cwd),
                                 [rows[1 if reason else 0]])
                cap = self.fresh_capacity(cwd=cwd)
                self.assertEqual(cap['next'], [marked if joins else plain])
                self.assertEqual(cap['excluded'], dict(building=0, held=0, in_review=0, waiting_on_you=0,
                                 needs_design=int(not joins), waiting_for_slot=int(joins), unclaimed=0))
                after = {r['id']: r['pickup'] for r in self.read('ready', '--go', '--json', cwd=cwd)}
                self.assertEqual(after, {marked: 'granted' if joins else 'needs_design',
                                         plain: 'waiting_for_slot' if joins else 'granted'})
        check('missing')
        def accounts():
            return {row['id']: row['accounted']['kind'] for row in self.read('stalled', '--json')['tickets']}
        # The design round holds the one slot; the plain ticket waits in line behind it.
        self.assertEqual(accounts()[plain], 'waiting_for_slot')
        self.assertEqual(accounts()[marked], 'stalled')
        url = f'https://github.com/demo/alpha/blob/{"a"*40}/{marked}/badge/a.png?raw=true'
        proposal = ['question', 'new', '--ticket', marked, '--kind', 'design', '--title', 'Badge',
                    '--ask', 'Which badge?', '--option', 'Blue', '--option', 'Neither', '--evidence', url,
                    '--design-options', json.dumps({'Blue': {'badge': [url]}, 'Neither': {}})]
        q = self.read(*proposal)['id']
        check('pending')
        self.assertEqual(accounts()[marked], 'asked')
        def answer(*args):
            self.read('question', 'answer', q, '--owner', *args, cwd=linked)
        answer('--not-now')
        check('pending')
        answer('--needs-evidence')
        check('incomplete')
        self.read('question', 'evidence', q, marked)
        check('pending')
        for response, reason in [(('--pick', 'Neither'), 'not_approved'), (('yes',), 'not_approved'),
                                 (('--pick', 'Blue'), None)]:
            answer(*response)
            check(reason)
            self.read('question', 'reopen', q, '--owner')
            check('pending')
        answer('--pick', 'Blue')
        successor = self.read(*proposal, '--supersedes', q)['id']
        check('pending')
        self.read('question', 'withdraw', successor)
        check('missing')
        record = self.root / '.git' / 'docket' / 'questions' / f'{q}.md'
        record.write_text(record.read_text().replace('Which badge?', 'Changed badge?'))
        for args in [('ready',), ('ready', '--go'), ('capacity',)]:
            self.assertEqual(self.run_cli(*args, '--json').returncode, 2)

    def test_capacity_filters_pickup_before_filling_slots(self):
        self.capacity_fixture()
        for ident in ['test-1', 'test-2', 'test-3', 'test-4', 'test-5', 'test-6']:
            self.put(ident)
            self.read('go', ident, '--owner')
        self.read('hold', 'test-1', '--reason', 'Rescope')
        self.read('hold', 'test-2', '--reason', 'Check', '--waits-on', 'owner')
        self.read('step', 'create', 'Verify', '--then', 'Ship', '--ticket', 'test-3')
        self.read('hold', 'test-4', '--reason', 'Review')
        self.read('update', 'test-4', '--status', 'in_progress')
        self.assertFalse(self.read('ready', '--go', '--unclaimed'))
        self.read('build-limit', '4', '--owner')
        free = self.read('ready', '--go', '--unclaimed')
        self.assertEqual([t['id'] for t in free], ['test-5', 'test-6'])
        for slots, expected in [(1, ['test-5']), (0, [])]:
            self.read('build-limit', str(slots), '--repo', '--owner')
            result = self.fresh_capacity()
            self.assertEqual(result['next'], expected)
            self.assertEqual(result['excluded'], dict(held=1, in_review=0, waiting_on_you=2, building=1, needs_design=0,
                                                      waiting_for_slot=2 - slots, unclaimed=0))

    def test_capacity_respects_foreign_blocker(self):
        self.capacity_fixture()
        other = self.root / 'other'
        subprocess.run(['git', 'init', '-q', str(other)], check=True)
        (other / 'tickets').mkdir()
        (other / 'docket.toml').write_text('prefix = "other"\n')
        (other / 'tickets/other-1.md').write_text(ticket('other-1'))
        (self.root / 'docket').mkdir()
        (self.root / 'docket/config.toml').write_text(f'repos = ["{other}"]\n')
        self.put('test-1', blocked_by=['other-1'])
        self.read('build-limit', '1', '--owner')
        self.read('go', 'test-1', '--owner')
        self.assertEqual(self.fresh_capacity()['next'], [])
        self.read('close', 'other-1', '--reason', 'Done', cwd=other)
        self.assertEqual(self.fresh_capacity()['next'], ['test-1'])

    def test_capacity_counts_distinct_builds_and_applies_both_limits(self):
        from unittest.mock import patch
        for ident in ['test-1', 'test-2', 'test-3']:
            self.put(ident, priority=1 if ident == 'test-3' else 2,
                     status='in_progress' if ident == 'test-3' else 'open')
            self.read('go', ident, '--owner')
        marks = self.root / '.git/docket/go'
        (marks / 'test-4').write_bytes((marks / 'test-1').read_bytes())
        hc = self.install_hc('''case "$1:$2" in
ls:*) echo '{"terminals":[{"address":"t1","state":"live"},{"address":"t2","state":"live"},{"address":"t3","state":"live"}]}' ;;
get:t1|get:t2) echo '{"state":"live","labels":{"ticket":"test-1"}}' ;;
get:t3) echo '{"state":"live","labels":{"ticket":"other-1"}}' ;;
esac
''')
        with patch.dict(os.environ, XDG_CONFIG_HOME=str(self.root), PATH=f'{self.root}:/usr/bin'):
            result = self.fresh_capacity()
            self.assertIsNone(result['limit'])
            self.assertIsNone(result['remaining'])
            self.assertEqual(result['running'], 2)
            self.assertCountEqual(result['ids'], ['test-1', 'other-1'])
            self.assertEqual(result['next'], [])
            self.assertEqual(result['excluded']['building'], 1)
            self.assertEqual([t['id'] for t in self.read('ready', '--go')], ['test-3', 'test-2'])
            config = self.root / 'docket/config.toml'
            config.parent.mkdir()
            original = ('# Keep this\nrepos = ["~/demo"]\ncoordinator = "t1"\n'
                        'notifications = false\n[coordinators]\n"~/demo" = "t66"\n')
            config.write_text(original)
            self.assertIn('owner', self.run_cli('build-limit', '4').stderr)
            self.assertEqual(config.read_text(), original)
            self.read('build-limit', '3', '--owner')
            result = self.fresh_capacity()
            self.assertEqual((result['limit'], result['remaining'], result['next']), (3, 1, ['test-3']))
            self.read('build-limit', '1', '--repo', '--owner')
            expected = tomllib.loads(original)
            expected['builds'] = {'global': 3}
            self.assertEqual(tomllib.loads(config.read_text()), expected)
            result = self.fresh_capacity()
            self.assertEqual((result['repo_limit'], result['repo_running']), (1, 1))
            self.assertEqual((result['remaining'], result['next']), (0, []))
            self.read('build-limit', '--clear', '--repo', '--owner')
            self.read('build-limit', '0', '--owner')
            self.assertEqual(self.fresh_capacity()['remaining'], 0)
            self.assertIn(original, config.read_text())
            self.read('build-limit', '--clear', '--owner')
            cleared = tomllib.loads(config.read_text())
            cleared.pop('builds', None)
            self.assertEqual(cleared, tomllib.loads(original))
            hc.unlink()
            (self.root / 'git').symlink_to('/usr/bin/git')
            os.environ['PATH'] = str(self.root)
            result = self.fresh_capacity()
            self.assertIsNone(result['running'])
            self.assertIsNone(result['excluded'])
            fallback = self.run_cli('ready', '--go')
            self.assertIn('liveness unknown', fallback.stderr)
            self.assertEqual([t['id'] for t in json.loads(fallback.stdout)], ['test-1', 'test-2'])
            self.assertEqual(result['next'], [])

    def test_ages_follow_commits_not_working_copy_or_import_dates(self):
        def commit(day):
            subprocess.run(['git', 'add', 'tickets'], cwd=self.root, check=True)
            subprocess.run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org',
                            'commit', '--quiet', '--no-gpg-sign', '-m', 'ticket edits'], cwd=self.root,
                           env=dict(os.environ, GIT_COMMITTER_DATE=f'2026-12-{day}T12:00:00Z'), check=True)

        self.put('test-1', blocked_by=['test-2'])
        self.put('test-2', created='2025-01-01')
        self.assertIsNone(self.read('ages')[0]['idle_days'])
        commit(12)
        self.assertEqual([row['dirty'] for row in self.read('ages')], [False, False])
        self.assertEqual(self.read('ages')[0]['status_since'], '2026-12-12')
        self.put('test-1', status='in_progress', blocked_by=['test-2'])
        commit(13)
        self.put('test-1', status='in_progress', title='Changed')
        commit(14)
        self.put('test-3')
        with (self.root / 'tickets/test-1.md').open('a') as file:
            file.write('## Notes\n- 2026-12-15 user: working copy\n')
        args = ['ages', '--today', '2026-12-16']
        imported, active, new = self.read(*args)
        self.assertEqual([imported['id'], active['id'], new['id']], ['test-2', 'test-1', 'test-3'])
        self.assertEqual((imported['commits'], imported['status_since'], imported['ready'], imported['dirty']),
                         (1, None, True, False))
        self.assertEqual((active['last_commit'], active['last_note'], active['status_since']),
                         ('2026-12-14', '2026-12-15', '2026-12-13'))
        self.assertEqual((active['age_days'], active['idle_days'], active['commits'], active['ready'], active['dirty']),
                         (4, 2, 3, False, True))
        self.assertIsNone(new['commits'])
        self.assertEqual([(r['effective_idle_days'], r['idle_basis']) for r in (imported, active, new)],
                         [(imported['age_days'], 'created'), (2, 'commit'), (None, None)])
        self.assertEqual(self.read(*args, '--idle-over', '4'), [])
        with (self.root / 'tickets/test-2.md').open('a') as file:
            file.write('## Notes\n- 2026-12-15 user: after import\n')
        self.assertEqual(self.read('ls', '--ages')[1]['idle_basis'], 'note')
        imported = self.read(*args)[0]
        self.assertEqual((imported['idle_days'], imported['effective_idle_days'], imported['idle_basis']),
                         (4, 1, 'note'))
        self.assertEqual(self.read(*args, '--status=open', '--idle-over', '3'), [imported])
        self.put('test-1', status='open')
        self.assertIsNone(self.read('ls', '--json', '--ages')[0]['status_since'])
        self.assertNotIn('idle_days', self.read('ls')[0])
        for flag, bad in [('--today', '2026-02-29'), ('--idle-over', '-1')]:
            self.assertEqual(self.run_cli('ages', flag, bad).returncode, 2)
        clone = self.root / 'shallow'
        subprocess.run(['git', 'clone', '--quiet', '--depth=1', self.root.as_uri(), clone], check=True)
        self.assertIsNone(self.read('ages', cwd=clone)[0]['commits'])

    def test_natural_order_replaces_bytewise_order_for_all_three_collections(self):
        self.put("test-a", type="epic")
        for suffix in ("10", "2", "1"):
            self.put(f"test-a.{suffix}", parent="test-a")
        # Foreman's old order is .1, .10, .2. The new order is .1, .2, .10.
        expected = ["test-a.1", "test-a.2", "test-a.10"]
        self.assertEqual([t["id"] for t in self.read("ls")], ["test-a", *expected])
        self.assertEqual([t["id"] for t in self.read("ready")], expected)
        self.assertEqual([t["id"] for t in self.read("tree", "test-a")["children"]], expected)

    def test_closed_parent_is_not_ready_unlike_foreman(self):
        self.put("test-parent", type="epic", status="closed")
        self.put("test-child", parent="test-parent")
        self.assertEqual(self.read("ready"), [])

    def test_hold_is_rejected_unlike_foreman(self):
        self.put("test-hold", status="parked", parked="2026-12-12", parked_reason="Waiting")
        result = self.run_cli("show", "test-hold", "--json")
        self.assertEqual(result.returncode, 2)
        self.assertIn("test-hold.md", result.stderr)
        self.assertTrue("status" in result.stderr or "parked" in result.stderr)

    def test_ready_filters_blockers_and_priority_then_date(self):
        self.put("test-epic", type="epic", blocked_by=["test-blocker"])
        self.put("test-blocker", status="deferred")
        self.put("test-blocked", blocked_by=["test-blocker"])
        self.put("test-active", status="in_progress")
        self.put("test-done", status="closed")
        self.put("test-later", blocked_by=["test-done"], parent="test-epic", priority=1)
        self.put("test-older", created="2025-01-01", priority=1)
        self.put("test-first", priority=0, type="bug")
        self.assertEqual([t["id"] for t in self.read("ready")], ["test-first", "test-older", "test-later"])
        self.assertEqual(self.read("ready", "--status", "closed"), [])
        self.assertEqual([t["id"] for t in self.read("ready", "--type", "bug")], ["test-first"])
        self.assertEqual(self.read("ls", "--status", "not-a-status"), [])
        self.assertEqual([t["id"] for t in self.read("ls", "--status", "closed")], ["test-done"])

    def test_filters_accept_equals_syntax(self):
        self.put("test-closed", status="closed")
        self.put("test-bug", type="bug")
        self.assertEqual([t["id"] for t in self.read("ls", "--status=closed")], ["test-closed"])
        self.assertEqual([t["id"] for t in self.read("ready", "--type=bug")], ["test-bug"])

    def test_tree_uses_parent_not_id_and_subdirectories_work(self):
        self.put("test-root", type="feature")
        self.put("other-9", parent="test-root")
        self.put("test-root.1")
        (self.root / "nested").mkdir()
        roots = self.read("tree", cwd=self.root / "nested")
        self.assertEqual([t["id"] for t in roots], ["test-root", "test-root.1"])
        self.assertEqual([t["id"] for t in roots[0]["children"]], ["other-9"])
        self.assertEqual(self.read("tree", "other-9")["children"], [])

    def test_yaml_variants_and_sorted_lists_keep_body_opaque(self):
        text = ticket("test-1", labels=["z", "a", "a"], related=["other-9", "other-1"])
        text = text.replace('parent: null', 'parent: # empty is null')
        text = text.replace('title: "Read me"', 'title: >-\n  Read\n  me')
        text = text.replace('labels: ["z", "a", "a"]', 'labels:\n  - z\n  - a\n  - a')
        text = text.replace('closed: null', 'closed: ~')
        text = text.replace('supersedes: []\n', '')
        text += '\n---\nBody delimiter stays.\n'
        (self.root / "tickets/test-1.md").write_text(text)
        result = self.read("show", "test-1")
        self.assertEqual(result["title"], "Read me")
        self.assertEqual(result["labels"], ["a", "a", "z"])
        self.assertEqual(result["related"], ["other-1", "other-9"])
        self.assertEqual(result["supersedes"], [])
        self.assertIsNone(result["parent"])
        self.assertEqual(result["body"], 'Hello.\n' + BODY + '\n---\nBody delimiter stays.\n')

    def test_yaml_aliases_resolve_to_typed_lists(self):
        text = ticket("test-1").replace('related: []', 'related: &ids [test-1]').replace('supersedes: []', 'supersedes: *ids')
        (self.root / "tickets/test-1.md").write_text(text)
        result = self.read("show", "test-1")
        self.assertEqual(result["related"], ["test-1"])
        self.assertEqual(result["supersedes"], ["test-1"])

    def test_crlf_and_optional_null_kind_are_preserved_in_json(self):
        text = ticket("test-1", kind=None).replace('\n', '\r\n')
        (self.root / "tickets/test-1.md").write_bytes(text.encode())
        result = self.read("show", "test-1")
        self.assertIsNone(result["kind"])
        self.assertEqual(result["body"], '\r\nHello.\r\n' + BODY.replace('\n', '\r\n'))

    def test_one_bad_file_stops_every_read_and_reports_the_file(self):
        self.put("test-good")
        for broken in [ticket("test-bad", priority="2"), ticket("test-bad", created="2025-02-29"),
                       ticket("test-bad") .replace('title: "Read me"', 'title: "Read me"\ntitle: "Again"'),
                       ticket("test-bad", extra="unknown"), ticket("test-bad", labels=[3]),
                       ticket("test-bad", parent="test-missing"), ticket("test-bad", blocked_by=["test-bad"]),
                       ticket("test-bad", parent="test-bad"), ticket("test-mismatch")]:
            (self.root / "tickets/test-bad.md").write_text(broken)
            for args in [("show", "test-good"), ("ls",), ("ready",), ("tree",)]:
                with self.subTest(broken=broken, args=args):
                    result = self.run_cli(*args)
                    self.assertEqual(result.returncode, 2)
                    self.assertIn("test-bad.md", result.stderr)
                    self.assertEqual(result.stdout, "")

    def test_descendant_of_parent_cycle_fails_without_hanging(self):
        self.put("test-a", parent="test-b")
        self.put("test-b", parent="test-c")
        self.put("test-c", parent="test-b")
        self.assertEqual(self.run_cli("ls").returncode, 2)

    def test_epic_cannot_block_its_descendant(self):
        self.put("test-epic", type="epic")
        self.put("test-child", parent="test-epic", blocked_by=["test-epic"])
        self.assertIn("cannot block", self.run_cli("ls").stderr)

    @unittest.skipUnless(os.name == "posix", "symlink semantics are platform-specific")
    def test_symlink_ticket_and_symlink_directory_are_rejected(self):
        self.put("test-1")
        (self.root / "tickets/test-2.md").symlink_to("test-1.md")
        self.assertEqual(self.run_cli("ls").returncode, 2)
        (self.root / "tickets/test-2.md").unlink()
        (self.root / "tickets").rename(self.root / "real-tickets")
        (self.root / "tickets").symlink_to("real-tickets", target_is_directory=True)
        self.assertEqual(self.run_cli("ls").returncode, 2)

    def test_invalid_arguments_and_missing_ticket_fail(self):
        for args in [("show",), ("show", "test-absent"), ("tree", "test-absent"), ("ls", "--status"), ("ls", "--wat"), ("ready", "extra")]:
            self.assertEqual(self.run_cli(*args).returncode, 2, args)

    @unittest.skipUnless(os.name == "posix", "closed pipe requires POSIX")
    def test_invalid_command_stays_failed_when_stderr_is_closed(self):
        reader, writer = os.pipe()
        os.close(reader)
        try:
            result = subprocess.run([BINARY, "unknown"], cwd=self.root, stderr=writer, stdout=subprocess.PIPE)
            self.assertEqual(result.returncode, 2)
        finally:
            os.close(writer)

    @unittest.skipUnless(os.name == "posix", "non-UTF-8 argv requires POSIX")
    def test_non_utf8_argument_is_a_usage_error_not_a_panic(self):
        result = subprocess.run([os.fsencode(BINARY), b"show", b"test-\xff"], cwd=self.root, capture_output=True)
        self.assertEqual(result.returncode, 2)
        self.assertNotIn(b"panicked", result.stderr)

    @unittest.skipUnless(os.name == "posix", "PTY requires POSIX")
    def test_terminal_text_and_forced_json(self):
        import pty
        import select
        self.put("test-1")
        for force_json in (False, True):
            master, slave = pty.openpty()
            try:
                args = [BINARY, "show", "test-1"] + (["--json"] if force_json else [])
                process = subprocess.Popen(args, cwd=self.root, stdout=slave, stderr=subprocess.PIPE)
                process.communicate(timeout=10)
                self.assertEqual(process.returncode, 0)
                # Darwin can discard unread output when the last slave closes.
                # The writer has exited, so drain queued bytes without waiting for EOF.
                output_bytes = bytearray()
                self.assertTrue(select.select([master], [], [], 10)[0], "no terminal output")
                while select.select([master], [], [], 0)[0]:
                    chunk = os.read(master, 65536)
                    if not chunk:
                        break
                    output_bytes.extend(chunk)
                output = output_bytes.decode()
                if force_json:
                    self.assertEqual(json.loads(output)["id"], "test-1")
                else:
                    self.assertIn("test-1  [open P2] Read me", output)
                    self.assertIn("Hello.", output)
                    self.assertFalse(output.startswith("{"))
            finally:
                os.close(slave)
                os.close(master)


if __name__ == "__main__":
    unittest.main()
