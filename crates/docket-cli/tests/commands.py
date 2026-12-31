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

    def card(self, ident, *, cwd=None, column='ready', **details):
        moves = {'ready': ('backlog', 'schedule', 'owner'),
                 'in_progress': ('ready', 'pick_up', 'coordinator'),
                 'review': ('in_progress', 'hand_off', 'worker')}
        source, cause, actor = moves[column]
        self.read('ls', cwd=cwd)  # Finish automatic migration before saving a move.
        path = (cwd or self.root) / 'tickets' / f'{ident}.column.json'
        path.write_text(json.dumps(dict(column=column, cause=cause, actor=actor,
                                        at='2026-12-29T00:00:00Z', **{'from': source}, **details)) + '\n')
        return path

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
            for cmd, args in [(['build-limit'], ['2', old]),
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

    def test_saved_wait_survives_a_ticket_file_sync(self):
        self.put('test-1', blocked_by=['test-2'])
        self.put('test-2')
        self.card('test-1')
        path = self.root / 'tickets/test-1.md'
        wait_path = path.with_suffix('.column.json')
        self.read('column', 'wait', 'test-1', '--reason', 'Wait', '--waits-on', 'test-2')
        saved = wait_path.read_bytes()
        original = path.read_bytes()
        for changes in [{'status': 'in_progress'}, None, {'title': 'Edited upstream'}]:
            with self.subTest(changes=changes):
                if changes is None:
                    path.unlink()
                    missing = self.run_cli('ready')
                    self.assertEqual(missing.returncode, 2)
                    self.assertIn('column record has no matching ticket', missing.stderr)
                else:
                    self.put('test-1', blocked_by=['test-2'], **changes)
                    self.assertEqual(self.read('ready'), [])
                self.assertEqual(wait_path.read_bytes(), saved)
        path.write_bytes(original)
        self.read('close', 'test-2', '--reason', 'Done')
        self.assertEqual(self.read('column', 'clear', 'test-1')['column'], 'ready')
        self.assertEqual([row['id'] for row in self.read('ready')], ['test-1'])

    def test_step_outcomes_from_a_linked_checkout_allow_the_main_wait_to_clear(self):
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
            path = self.card('test-1')
            for verb, extra in [('done', []), ('cannot-do', ['--reason', 'Unavailable'])]:
                with self.subTest(verb=verb):
                    step = self.read('step', 'create', 'Try the display', '--then', 'Verify', '--ticket', 'test-1')
                    self.read('column', 'wait', 'test-1', '--reason', 'Try it', '--waits-on', step['id'])
                    saved = path.read_bytes()
                    args = ['step', verb, step['id'], '--owner', *extra]
                    self.assertEqual(self.read('step', 'show', step['id'], cwd=linked)['state'], 'open')
                    self.assertNotEqual(self.run_cli('column', 'clear', 'test-1').returncode, 0)
                    outcome = self.read(*args, cwd=linked)
                    self.assertEqual(path.read_bytes(), saved)
                    self.assertEqual(outcome['state'], verb.replace('-', '_'))
                    self.assertEqual(self.read('step', 'show', step['id'])['state'], outcome['state'])
                    self.assertEqual(self.read('column', 'clear', 'test-1')['column'], 'ready')

    def test_linked_board_edits_require_main(self):
        self.put('test-1')
        self.put('test-2', status='deferred')
        self.card('test-1')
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
                self.assertEqual(snapshot(), before)

            self.read('ready')  # Save first-load migration before snapshotting.
            wait = ('column', 'wait', 'test-1', '--reason', "don't ship $yet")
            refused(*wait)
            refused('close', 'test-1', '--reason', 'Done')
            self.assertEqual(self.read(*wait)['column'], 'blocked')
            self.assertEqual(self.read('column', 'clear', 'test-1')['column'], 'ready')
            self.assertEqual(self.read('close', 'test-1', '--reason', 'Done')['status'], 'closed')
            refused('reopen', 'test-2')

    def test_linked_store_shares_limits_but_board_moves_travel_with_tickets(self):
        self.put('test-1')
        self.card('test-1')
        self.read('ready')
        def git(*args, cwd=self.root):
            return subprocess.check_output(['git', '-c', 'user.name=Demo', '-c', 'user.email=t@example.org', *args], cwd=cwd)
        git('add', '.')
        git('commit', '-qm', 'base')
        with tempfile.TemporaryDirectory() as linked:
            git('worktree', 'add', '-q', '-b', 'other', linked)
            self.assertEqual(self.read('ready', cwd=linked), self.read('ready'))
            self.read('build-limit', '--repo', '2', '--owner', cwd=linked)
            self.assertEqual((self.root / '.git/docket/build-limit').read_text().strip(), '2')
            for path in [linked, self.root]:
                self.assertFalse(git('status', '--porcelain', cwd=path))
            self.read('update', 'test-1', '--title', 'Merged', cwd=linked)
            git('commit', '-qam', 'change', cwd=linked)
            git('merge', '--ff-only', 'other')
            row, = self.read('ready')
            self.assertEqual((row['id'], row['title']), ('test-1', 'Merged'))
            self.read('column', 'wait', 'test-1', '--reason', 'Split it')
            self.assertEqual(self.read('ready'), [])
            self.assertEqual(self.read('ready', cwd=linked), [])
            self.assertEqual(json.loads((Path(linked) / 'tickets/test-1.column.json').read_text())['column'], 'ready')
            git('add', 'tickets/test-1.column.json')
            git('commit', '-qm', 'Wait on the board')
            with tempfile.TemporaryDirectory() as clone:
                git('clone', '-q', '.', clone)
                self.assertEqual(self.read('ready', cwd=clone), [])
                self.assertFalse((Path(clone) / '.git/docket/build-limit').exists())

    def test_linked_checkout_predates_scheduled_ticket(self):
        def git(*args, cwd=self.root):
            return subprocess.check_output(['git', '-c', 'user.name=Demo', '-c', 'user.email=t@example.org', *args], cwd=cwd)
        self.put('test-1')
        git('add', '.')
        git('commit', '-qm', 'base')
        with tempfile.TemporaryDirectory() as linked:
            git('worktree', 'add', '-q', '-b', 'older', linked)
            self.put('test-2')
            self.card('test-2')
            self.assertTrue(self.read('check', cwd=linked)['valid'])
            self.assertEqual(self.read('ready', cwd=linked), [])
            self.assertEqual([row['id'] for row in self.read('ready')], ['test-2'])
            self.read('update', 'test-1', '--title', 'Change', cwd=linked)
            hook = self.root / '.git/hooks/pre-commit'
            hook.parent.mkdir(exist_ok=True)
            hook.write_text('#!/bin/sh\nexec "$DOCKET_BIN" check > /dev/null\n')
            hook.chmod(0o700)
            from unittest.mock import patch
            with patch.dict(os.environ, DOCKET_BIN=BINARY):
                git('-c', f'core.hooksPath={hook.parent}', 'commit', '-qam', 'change', cwd=linked)
            self.assertEqual(self.read('ready', cwd=linked), [])
            self.assertEqual([row['id'] for row in self.read('ready')], ['test-2'])

    def test_obsolete_not_now_is_ignored(self):
        self.read('build-limit', '1', '--owner')
        self.put('test-1', status='deferred')
        entry = self.root / '.git/docket/not-now/test-2'
        entry.parent.mkdir(parents=True, exist_ok=True)
        entry.write_text('0' * 64)
        report = self.read('check')
        self.assertTrue(report['valid'])
        self.assertFalse(report.get('warnings'))
        self.assertEqual(entry.read_text(), '0' * 64)

    def test_check_rejects_an_invalid_repo_build_limit(self):
        self.capacity_fixture()
        self.read('build-limit', '1', '--owner')
        self.read('build-limit', '2', '--repo', '--owner')
        self.put('test-1')
        limit = self.root / '.git/docket/build-limit'
        limit.write_text('-1')
        self.assertEqual(self.run_cli('check').returncode, 2)
        limit.unlink()
        self.assertTrue(self.read('check')['valid'])

    def test_an_inline_legacy_mark_does_not_schedule_the_card(self):
        self.put('test-1', go=dict(by='ryan', at='2026-12-13T01:02:03Z'))
        path = self.root / 'tickets/test-1.md'
        original = path.read_bytes()
        self.assertEqual(self.run_cli('check').returncode, 0)
        self.assertEqual(path.read_bytes(), original)
        self.assertEqual(self.read('ready'), [])
        migration = self.root / 'tickets/.board-cutover.json'
        saved = migration.read_bytes()
        self.assertEqual(self.read('ready'), [])
        self.assertEqual(migration.read_bytes(), saved)
        self.assertEqual(path.read_bytes(), original)
        self.assertFalse((self.root / '.git/docket/go/test-1').exists())

    def capacity_fixture(self):
        self.install_hc()
        os.environ.update(PATH=f'{self.root}:/usr/bin', XDG_CONFIG_HOME=str(self.root),
                          XDG_RUNTIME_DIR=str(self.root / 'run'), HC_TERMINAL_ID='t8')
        (self.root / 'run').mkdir()
        (self.root / 'docket.toml').write_text('prefix = "test"\n')

    def test_linked_pulls_follow_code_and_board_moves_stay_with_tickets(self):
        self.capacity_fixture()
        self.put('test-1')
        saved = self.card('test-1')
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
        self.read('ticket-state', '--json')
        self.assertIn('--repo github.com/silverleaf/darkroom', (self.root / 'requests').read_text())
        self.assertTrue(saved.is_file())
        self.assertFalse((self.root / 'darkroom/.git/docket').exists())
        git('remote', 'add', 'origin', 'https://github.com/demo/private.git')
        (self.root / 'darkroom').rename(self.root / 'offline')
        self.read('ticket-state', '--json')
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
        self.card('test-1')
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
            self.card(ident)
        hc = self.install_hc('''case "$1" in
ls) echo '{"terminals":[{"address":"t1","state":"live"}]}' ;;
get) echo '{"state":"live","labels":{"ticket":"test-9"}}' ;;
esac
''')
        for limit, repo, slots, ranked in [
            ('--clear', '--clear', 0, False),
            ('1', '--clear', 0, True),
            ('3', '1', 0, True),
            ('3', '--clear', 2, True),
            ('2', '--clear', 1, True),
            ('3', '--clear', None, False),
        ]:
            with self.subTest(limit=limit, repo=repo, slots=slots):
                self.read('build-limit', limit, '--owner')
                self.read('build-limit', repo, '--repo', '--owner')
                if slots is None:
                    hc.write_text('#!/bin/sh\nexit 1\n')
                cap = self.fresh_capacity()
                ready = self.read('ready', '--json')
                stalled = self.read('stalled', '--json')
                self.assertEqual(cap['next'], ids[:slots or 0])
                self.assertEqual([r['id'] for r in ready], ids)
                waits = ids[slots:] if ranked else []
                self.assertCountEqual([r['ticket'] for r in stalled.get('slot_waits', [])], waits)
                self.assertCountEqual([r['id'] for r in stalled['tickets']
                                       if r['accounted']['kind'] == 'waiting_for_slot'], waits)
                if ranked:
                    self.assertEqual([r['ticket'] for r in cap['waiting']], waits)

    def test_stopped_turn_outranks_slot_wait_and_wait_accounts_for_dependants(self):
        self.capacity_fixture()
        for ident, blockers in [('test-1', []), ('test-2', []), ('test-3', ['test-2'])]:
            self.put(ident, blocked_by=blockers)
            self.card(ident, column='in_progress' if ident == 'test-1' else 'ready')
        self.read('column', 'wait', 'test-3', '--reason', 'Await dependency', '--waits-on', 'test-2')
        self.read('build-limit', '0', '--owner')
        self.install_hc('''case "$1" in
ls) echo '{"terminals":[{"address":"t1","state":"live"}]}' ;;
get) echo '{"state":"live","labels":{"ticket":"test-1"},"status":{"state":"done"}}' ;;
esac
''')
        self.assertEqual(self.fresh_capacity()['granted'], [])
        self.assertEqual([r['id'] for r in self.read('ready', '--json')], ['test-2'])
        self.assertEqual({r['id']: r['accounted']['kind'] for r in self.read('stalled', '--json')['tickets']},
                         {'test-1': 'turn_ended', 'test-2': 'waiting_for_slot', 'test-3': 'blocked_by'})

    def test_a_saved_blocker_takes_a_design_round_out_of_admission(self):
        self.capacity_fixture()
        ticket = self.read('new', 'Card', '--labels', 'design', '--body', DESIGN_BODY)['id']
        self.card(ticket)
        self.read('build-limit', '1', '--owner')
        self.assertEqual([r['id'] for r in self.read('ready')], [ticket])
        granted, = self.fresh_capacity()['granted']
        self.assertEqual((granted['ticket'], granted['job']), (ticket, 'design_round'))
        self.read('column', 'wait', ticket, '--reason', 'Rescope')
        self.assertEqual(self.read('ready'), [])
        result = self.read('capacity', '--json')
        self.assertEqual(result['granted'], [])
        self.assertEqual(result['free'], 1)

    def test_design_dispatch_across_worktrees(self):
        self.capacity_fixture()
        os.environ['HOME'] = str(self.root)
        gh = self.root / 'gh'  # Offline forge listing.
        gh.write_text('#!/bin/sh\necho "[]"\n')
        gh.chmod(0o700)
        def git(*args):
            subprocess.run(['git', '-c', 'user.name=Test', '-c', 'user.email=test@example.org',
                            *args], cwd=self.root, check=True)
        git('remote', 'add', 'origin', 'https://github.com/demo/alpha.git')
        epic = self.read('new', 'Epic', '--type', 'epic', '--labels', 'design',
                         '--body', DESIGN_BODY)['id']
        marked = self.read('new', 'Card', '--parent', epic, '--priority', '0', '--labels', 'design',
                           '--body', DESIGN_BODY)['id']
        plain = self.read('new', 'Sibling', '--parent', epic, '--body', BODY)['id']
        for ident in (marked, plain):
            self.card(ident)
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
                self.assertEqual([r['id'] for r in ready], [marked, plain])
                cap = self.fresh_capacity(cwd=cwd)
                self.assertEqual(cap['next'], [marked if joins else plain])
                grant, = cap['granted']
                self.assertEqual(grant['job'], 'design_round' if joins and reason else 'new')
                self.assertEqual([r['ticket'] for r in cap['waiting']], [plain] if joins else [])
                self.assertEqual([r['id'] for r in self.read('ready', cwd=cwd)], [marked, plain])
        check('missing')
        def accounts():
            return {row['id']: row['accounted']['kind'] for row in self.read('stalled', '--json')['tickets']}
        # The design round holds the one slot; the plain ticket waits in line behind it.
        self.assertEqual(accounts()[plain], 'waiting_for_slot')
        self.assertNotIn(marked, accounts())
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
        self.assertEqual([r['id'] for r in self.read('ready')], [marked, plain])
        self.assertEqual(self.run_cli('capacity', '--json').returncode, 2)

    def test_capacity_filters_saved_waits_and_open_steps_before_filling_slots(self):
        self.capacity_fixture()
        for ident in ['test-1', 'test-2', 'test-3', 'test-4', 'test-5', 'test-6']:
            self.put(ident)
            self.card(ident, column='in_progress' if ident == 'test-4' else 'ready')
        self.read('column', 'wait', 'test-1', '--reason', 'Rescope')
        step = self.read('step', 'create', 'Connect display', '--then', 'Verify', '--ticket', 'test-2')
        self.read('column', 'wait', 'test-2', '--reason', 'Check', '--waits-on', step['id'])
        step = self.read('step', 'create', 'Verify', '--then', 'Ship', '--ticket', 'test-3')
        self.read('column', 'wait', 'test-3', '--reason', 'Check', '--waits-on', step['id'])
        self.assertEqual([t['id'] for t in self.read('ready')], ['test-5', 'test-6'])
        self.read('build-limit', '4', '--owner')
        for slots, expected in [(1, ['test-5']), (0, [])]:
            self.read('build-limit', str(slots), '--repo', '--owner')
            result = self.fresh_capacity()
            self.assertEqual(result['next'], expected)
            self.assertEqual([r['ticket'] for r in result['waiting']], ['test-5', 'test-6'][slots:])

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
        self.card('test-1')
        self.assertEqual(self.fresh_capacity()['next'], [])
        self.read('close', 'other-1', '--reason', 'Done', cwd=other)
        self.assertEqual(self.fresh_capacity()['next'], ['test-1'])

    def test_capacity_counts_distinct_builds_and_applies_both_limits(self):
        from unittest.mock import patch
        for ident in ['test-1', 'test-2', 'test-3']:
            self.put(ident, priority=1 if ident == 'test-3' else 2)
            self.card(ident, column='in_progress' if ident == 'test-1' else 'ready')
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
            self.assertEqual([t['id'] for t in self.read('ready')], ['test-3', 'test-2'])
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
            self.assertEqual([t['id'] for t in self.read('ready')], ['test-3', 'test-2'])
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
                         (1, None, False, False))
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
            self.card(f"test-a.{suffix}")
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

    def test_ready_reads_saved_cards_in_priority_then_date_order(self):
        self.put("test-epic", type="epic", blocked_by=["test-blocker"])
        self.put("test-blocker", status="deferred")
        self.put("test-blocked", blocked_by=["test-blocker"])
        self.put("test-active", status="in_progress")
        self.put("test-done", status="closed")
        self.put("test-later", blocked_by=["test-done"], parent="test-epic", priority=1)
        self.put("test-older", created="2025-01-01", priority=1)
        self.put("test-first", priority=0, type="bug")
        for ident in ['test-later', 'test-older', 'test-first']:
            self.card(ident)
        self.assertEqual([t["id"] for t in self.read("ready")], ["test-first", "test-older", "test-later"])
        self.assertEqual(self.read("ready", "--status", "closed"), [])
        self.assertEqual([t["id"] for t in self.read("ready", "--type", "bug")], ["test-first"])
        self.assertEqual(self.read("ls", "--status", "not-a-status"), [])
        self.assertEqual([t["id"] for t in self.read("ls", "--status", "closed")], ["test-done"])

    def test_filters_accept_equals_syntax(self):
        self.put("test-closed", status="closed")
        self.put("test-bug", type="bug")
        self.card("test-bug")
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
