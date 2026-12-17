"""Run by the CLI integration suite against the actual policy export."""
import fcntl
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from mac.install import install_lock
from updater import RollbackFailed, Target, Updater, Waiting


class Fixture(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(prefix='update home ')
        self.addCleanup(folder.cleanup)
        self.home = Path(folder.name).resolve()
        platform = patch('updater.sys.platform', 'linux')
        platform.start()
        self.addCleanup(platform.stop)
        self.source = self.home / 'owner'
        self.source.mkdir()
        self.git('init', '-q')
        self.target = self.commit(1)
        self.active = self.home / 'managed/current'
        self.cli = self.home / '.cargo/bin/docket'
        self.cli.parent.mkdir(parents=True)
        self.cli.symlink_to(self.active / 'bin/docket')
        self.tools = self.home / 'tools'
        self.tools.mkdir()
        cargo = self.tools / 'cargo'
        cargo.write_text('''#!/bin/sh
set -eu
test "$1 $2 $3 $4 $5 $7" = 'install --path crates/docket-cli --locked --root --force'
test "$(git rev-parse HEAD)" = "$DOCKET_SOURCE_SHA"
test "$(cat source)" != dirty
cat > "$6/bin/docket" <<EOF
#!/bin/sh
echo '{"version":1,"window":true,"revision":"$DOCKET_SOURCE_SHA","build":"$DOCKET_UPDATE_BUILD"}'
EOF
chmod +x "$6/bin/docket"
''')
        cargo.chmod(0o755)
        env = patch.dict(os.environ, HOME=str(self.home), PATH=f'{self.tools}:{os.environ["PATH"]}')
        env.start()
        self.addCleanup(env.stop)
        self.window = 'Closed'
        self.starts = []
        self.builds = []
        self.up = self.updater()

    def updater(self):
        return Updater(Path(os.environ['DOCKET_TEST_CLI']), self.home / 'managed', self.source,
                       lambda: self.target, self, self)

    def git(self, *args):
        return subprocess.check_output(['git', '-c', 'user.name=test', '-c', 'user.email=test@example.org',
                                        *args], cwd=self.source, text=True).strip()

    def commit(self, number):
        path = self.source / 'source'
        path.write_text(str(number))
        self.git('add', 'source')
        self.git('commit', '-qm', str(number))
        path.write_text('dirty')
        return Target(number, self.git('rev-parse', 'HEAD'))

    def stage(self, checkout, folder):
        self.builds.append(checkout)
        for component in ('skills', 'tasks'):
            (folder / component).write_bytes((checkout / 'source').read_bytes())

    def verify(self, folder, target):
        for component in ('skills', 'tasks'):
            if (folder / component).read_text() != str(target.generation):
                raise ValueError('mismatch')

    def observe(self):
        return self.window

    def relaunch(self, folder):
        self.starts.append(folder)

    def running(self, folder):
        self.assertEqual(folder, self.active.resolve())


class Rollout(Fixture):
    def test_failed_build_and_failed_relaunch(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.window = 'Open'
        self.up.launched()
        self.target = self.commit(2)
        with patch.object(self, 'stage', side_effect=OSError('failed build')):
            self.assertEqual(self.up.poll(), 'Retry')
            self.assertEqual(self.up.failure[0], 'Building')
        self.assertEqual(self.active.resolve(), old)
        self.assertEqual(self.up.poll(), 'Ready')
        candidate = self.up.candidate
        with patch.object(self, 'running', side_effect=[ValueError('wrong running build'), None]):
            self.assertEqual(self.up.click(), 'Retry')
        self.assertEqual(self.starts, [candidate, old])
        self.assertEqual(self.active.resolve(), old)
        self.assertEqual(self.cli.resolve(), old / 'bin/docket')
        self.assertEqual((self.active / 'tasks').read_text(), '1')
        self.assertEqual((self.active / 'skills').read_text(), '1')
        self.assertEqual(self.up.poll(), 'Ready')
        with patch.object(self, 'running', side_effect=ValueError('still broken')):
            with self.assertRaises(RollbackFailed):
                self.up.click()
        self.assertTrue(self.up.pending.exists())

    def test_closed_verifies_next_launch_after_restart(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.target = self.commit(2)
        self.window = 'Open'
        self.up.launched()
        self.assertEqual(self.up.poll(), 'Ready')
        self.window = 'Closed'
        self.assertEqual(self.up.poll(), 'Current')
        self.assertNotEqual(self.active.resolve(), old)
        with patch.object(self, 'running', side_effect=ValueError('wrong launch')):
            with self.assertRaisesRegex(ValueError, 'wrong launch'):
                self.updater().launched()
        self.assertEqual(self.active.resolve(), old)
        self.assertFalse(self.starts)

    def test_superseded_busy_and_revoked(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        second = self.commit(2)
        self.target = self.commit(3)
        with patch.object(self.up, 'latest', side_effect=[second, self.target]):
            self.assertEqual(self.up.poll(), 'Checking')
        self.window = 'Busy'
        self.assertEqual(self.up.poll(), 'Checking')
        self.window = 'Open'
        self.up.launched()
        self.assertEqual(self.up.poll(), 'Ready')
        self.target = self.commit(4)
        self.assertEqual(self.up.click(), 'Ready')
        self.window = 'Busy'
        self.assertEqual(self.up.click(), 'Ready')
        with patch.object(self.up, 'latest', side_effect=[self.target, None]):
            self.assertEqual(self.up.click(), 'NotEnrolled')
        self.assertFalse(self.starts)
        self.assertEqual(self.active.resolve(), old)
        self.assertIsNone(self.up.candidate)

    def test_unenrolled_and_manual_cargo_lock(self):
        metadata = self.home / '.cargo/.crates.toml'
        with patch.object(self.up, 'latest', return_value=None):
            self.assertEqual(self.up.poll(), 'NotEnrolled')
        self.assertFalse(metadata.exists())
        self.assertFalse(self.up.root.exists())
        with metadata.open('w') as file:
            fcntl.flock(file, fcntl.LOCK_EX)
            with self.assertRaises(BlockingIOError):
                self.up.poll()
        self.assertFalse(self.builds)
        self.assertEqual(self.up.poll(), 'Current')

    def test_retry_offline_and_repair_drift(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        with patch.object(self.up, 'latest', side_effect=OSError('offline')):
            for seconds in [1, 2, 4, 8, 16, 32, 64, 128, 256, 300, 300]:
                self.assertEqual(self.up.poll(), 'Retry')
                self.assertEqual(self.up.retry_seconds, seconds)
        self.assertEqual(self.active.resolve(), old)
        (self.active / 'tasks').write_text('drift')
        self.assertEqual(self.up.poll(), 'Current')
        self.assertEqual(self.up.retry_seconds, 0)
        self.assertNotEqual(self.active.resolve(), old)
        self.verify(self.active, self.target)

    def test_prerequisite_and_binding_fail_closed(self):
        with install_lock(self.cli.parent):
            with self.assertRaises(BlockingIOError):
                self.up.poll()
        for blocker in ('Hook', 'Fork'):
            with patch.object(self, 'verify', side_effect=Waiting(blocker)):
                self.assertEqual(self.up.poll(), 'Waiting')
                self.assertEqual(self.up.blocker, blocker)
        self.window = 'Open'
        self.assertEqual(self.up.poll(), 'Ready')
        (self.up.candidate / 'skills').write_text('changed')
        self.assertEqual(self.up.click(), 'Retry')
        self.assertEqual(self.up.poll(), 'Ready')
        self.cli.unlink()
        self.cli.write_text('unmanaged')
        self.assertEqual(self.up.click(), 'Retry')
        self.assertFalse(self.active.exists())
        self.assertEqual(self.cli.read_text(), 'unmanaged')

    def test_interrupted_selection_recovers_before_retry(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.target = self.commit(2)
        with patch.object(self.up, 'verify', side_effect=[None, KeyboardInterrupt]):
            with self.assertRaises(KeyboardInterrupt):
                self.up.poll()
        self.assertNotEqual(self.active.resolve(), old)
        retry = self.updater()
        with patch.object(self, 'stage', side_effect=ValueError('build failed')):
            self.assertEqual(retry.poll(), 'Retry')
        self.assertEqual(self.active.resolve(), old)
        self.assertFalse(self.starts)

    def test_ready_target_changes_during_preflight(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.window = 'Open'
        self.up.launched()
        self.target = self.commit(2)
        self.assertEqual(self.up.poll(), 'Ready')
        third = self.commit(3)
        with patch.object(self.up, 'latest', side_effect=[self.target, third, third]):
            self.assertEqual(self.up.click(), 'Ready')
        self.assertFalse(self.starts)
        self.assertEqual(self.active.resolve(), old)
        self.verify(self.up.candidate, third)
        with patch.object(self.up, 'latest', return_value=third), \
             patch.object(self, 'verify', side_effect=Waiting('Hook')):
            self.assertEqual(self.up.poll(), 'Waiting')
        self.assertIsNone(self.up.candidate)

    def test_wait_for_click_and_no_duplicate(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.assertFalse(self.starts)
        self.assertEqual(self.up.poll(), 'Current')
        self.assertEqual(len(self.builds), 1)
        self.window = 'Open'
        self.up.launched()
        self.target = self.commit(2)
        self.assertEqual(self.up.poll(), 'Ready')
        self.assertEqual(self.active.resolve(), old)
        self.assertFalse(self.starts)
        self.assertEqual(self.up.click(), 'Current')
        self.assertEqual(self.starts, [self.active.resolve()])
        self.verify(self.active, self.target)
        self.assertEqual(self.cli.resolve(), self.active.resolve() / 'bin/docket')
        self.assertEqual((self.source / 'source').read_text(), 'dirty')
        self.assertTrue(all(not path.exists() for path in self.builds))


class PairedRollout(Fixture):
    def setUp(self):
        super().setUp()
        from paired import Components
        self.plan = json.loads(Path(__file__).resolve().parents[1].joinpath('paired.json').read_text())
        self.repos = {}
        self.ports = {}
        self.compatible = True
        self.launcher = 'skills/dispatch/scripts/coordinator-start'
        for name, spec in self.plan['roles']['home'].items():
            repo = self.home / name
            self.repos[name] = repo
            repo.mkdir()
            subprocess.check_call(['git', 'init', '-q', repo])
            for item in spec['files'] + ['unrelated']:
                path = repo / item
                path.parent.mkdir(exist_ok=True, parents=True)
                path.write_text(item)
            self.pin(name, 'first')
        self.target = self.declare(2)
        self.up.components = Components('home', self.repos, self.lookup, self.guard, work_mac=False)

    def pin(self, name, value, launcher=None):
        repo = self.repos[name]
        if name == 'skills':
            script = repo / self.launcher
            script.write_text(launcher or '#!/bin/sh\necho pair headless isolated-lookup\necho "$1"\n')
            script.chmod(0o755)
            (repo / 'prompts/owner.md').write_text(value)
        else:
            (repo / 'docket/install').write_text(value)
        with patch.object(self, 'source', repo):
            self.git('add', '.')
            self.git('commit', '-qm', value)
            self.plan['pins'][name] = self.git('rev-parse', 'HEAD')

    def declare(self, number):
        (self.source / 'paired.json').write_text(json.dumps(self.plan))
        self.git('add', 'paired.json')
        return self.commit(number)

    def lookup(self, folder, name):
        root = folder / name
        capabilities = {'docket:install', 'prerequisites', 'live-guards'}
        if name == 'skills':
            output = subprocess.check_output([root / self.launcher, root], text=True)
            modes, location = output.splitlines()
            capabilities = set(modes.split())
            root = Path(location)
        return capabilities, {str(p.relative_to(root)): p for p in root.rglob('*') if p.is_file()}

    def guard(self, cli):
        self.assertTrue(cli.is_file())
        return self.compatible

    def test_work_requires_reviewed_merged_equivalents_and_rechecks(self):
        from paired import Components, Port
        self.up.components = Components('home', self.repos, self.lookup, self.guard,
                                        work_mac=True, port=lambda name, pin: self.ports.get((name, pin)))
        upstream = self.plan['pins'].copy()
        for name, pin in upstream.items():
            self.pin(name, 'local')
            self.ports[name, pin] = Port(self.plan['pins'][name], reviewed=True, merged=True)
        self.assertEqual(self.up.poll(), 'Current', self.up.failure)
        old = self.active.resolve()
        self.up.launched()
        self.plan['pins'] = upstream
        self.pin('skills', 'new upstream')
        self.target = self.declare(3)
        key = ('skills', self.plan['pins']['skills'])
        self.pin('skills', 'incompatible port', '#!/bin/sh\necho headless; echo "$1"\n')
        incompatible = self.plan['pins']['skills']
        self.pin('skills', 'new local')
        fork = self.plan['pins']['skills']
        for port in (None, Port(fork, False, True), Port(fork, True, False),
                     Port(key[1], True, True), Port(incompatible, True, True)):
            self.ports[key] = port
            self.assertEqual(self.up.poll(), 'Waiting', self.up.failure)
            self.assertEqual(self.up.blocker, 'Fork')
            self.assertEqual(self.active.resolve(), old)
            self.assertIsNone(self.up.candidate)
        self.ports[key] = Port(fork, True, True)
        self.assertEqual(self.up.poll(), 'Current', self.up.failure)
        self.assertEqual((self.active / 'skills/prompts/owner.md').read_text(), 'new local')
        self.assertEqual((self.active / 'dotfiles/docket/install').read_text(), 'local')

    def test_source_must_be_a_repository_root(self):
        repo = self.repos['dotfiles']
        nested = repo / 'nested'
        nested.mkdir()
        (nested / 'docket').mkdir()
        for file in ('install', 'prerequisites'):
            (nested / 'docket' / file).write_text('wrong source')
        self.pin('dotfiles', 'new')
        self.target = self.declare(3)
        self.repos['dotfiles'] = nested
        self.assertEqual(self.up.poll(), 'Retry')
        self.assertFalse(self.active.exists())

    def test_guard_rechecked_at_click(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.up.launched()
        self.window = 'Open'
        self.target = self.declare(3)
        self.assertEqual(self.up.poll(), 'Ready')
        self.compatible = False
        self.assertEqual(self.up.click(), 'Waiting')
        self.assertEqual(self.up.blocker, 'Hook')
        self.assertEqual(self.active.resolve(), old)
        self.assertFalse(self.starts)
        self.compatible = True
        self.assertEqual(self.up.poll(), 'Ready')
        self.assertEqual(self.up.click(), 'Current')

    def test_old_launcher_and_stale_prompt_paths_never_activate(self):
        self.assertEqual(self.up.poll(), 'Current')
        old = self.active.resolve()
        self.up.launched()
        for index, script in enumerate(['echo headless; echo "$1"',
                                        f'echo pair headless isolated-lookup; echo "{old}/skills"'], 3):
            self.pin('skills', str(index), '#!/bin/sh\n' + script + '\n')
            self.target = self.declare(index)
            self.assertEqual(self.up.poll(), 'Retry')
            self.assertEqual(self.active.resolve(), old)
            self.assertIsNone(self.up.candidate)

    def test_viewer_needs_no_skills_and_rejects_unqualified_or_unsafe_tasks(self):
        from paired import Components
        del self.repos['skills']
        self.up.components = Components('viewer', self.repos, self.lookup, self.guard, work_mac=False)
        self.assertEqual(self.up.poll(), 'Current')
        self.assertFalse((self.active / 'skills').exists())
        old = self.active.resolve()
        pin = self.plan['pins']['dotfiles']
        self.plan['pins']['dotfiles'] = None
        self.target = self.declare(3)
        self.assertEqual(self.up.poll(), 'Retry')
        self.plan['pins']['dotfiles'] = pin
        self.plan['roles']['viewer']['dotfiles']['files'].append('unrelated')
        self.target = self.declare(4)
        self.assertEqual(self.up.poll(), 'Retry')
        self.assertEqual(self.active.resolve(), old)

    def test_pinned_set_switches_only_on_docket_change_and_rolls_back(self):
        self.assertEqual(self.up.poll(), 'Current', self.up.failure)
        old = self.active.resolve()
        self.up.launched()
        self.window = 'Open'
        self.pin('skills', 'second')
        self.pin('dotfiles', 'second')
        self.assertEqual(self.up.poll(), 'Current')
        self.assertEqual(self.active.resolve(), old)
        self.target = self.declare(3)
        self.pin('skills', 'unrelated upstream tip')
        self.assertEqual(self.up.poll(), 'Ready', self.up.failure)
        self.assertEqual(self.active.resolve(), old)
        with patch.object(self, 'running', side_effect=[ValueError('wrong build'), None]):
            self.assertEqual(self.up.click(), 'Retry')
        self.assertEqual(self.active.resolve(), old)
        for path in ('skills/prompts/owner.md', 'dotfiles/docket/install'):
            self.assertEqual((self.active / path).read_text(), 'first')
        self.assertEqual(self.up.poll(), 'Ready')
        self.assertEqual(self.up.click(), 'Current')
        for path in ('skills/prompts/owner.md', 'dotfiles/docket/install'):
            self.assertEqual((self.active / path).read_text(), 'second')
        self.assertFalse((self.active / 'skills/unrelated').exists())
        self.assertEqual(self.cli.resolve(), self.active.resolve() / 'bin/docket')


if __name__ == '__main__':
    unittest.main()
