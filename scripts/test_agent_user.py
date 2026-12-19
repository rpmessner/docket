"""Tests for desktop agent-user state check, setup, and undo."""
from __future__ import annotations

import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

import agent_user


class FakeSystem:
    def __init__(
        self,
        *,
        platform: str = 'linux',
        euid: int = 1000,
        users: dict[str, agent_user.PasswdEntry] | None = None,
        groups: dict[str, agent_user.GroupEntry] | None = None,
        procs: list[agent_user.ProcessInfo] | None = None,
        acls: dict[Path, str] | None = None,
        bins: dict[str, str] | None = None,
        uid_overrides: dict[Path, tuple[int, int]] | None = None,
    ):
        self._platform = platform
        self._euid = euid
        self._users = dict(users or {})
        self._groups = dict(groups or {})
        self._procs = list(procs or [])
        self._acls = dict(acls or {})
        self._bins = dict(bins or {})
        self._uid_overrides = dict(uid_overrides or {})

    def lstat(self, path: Path) -> os.stat_result:
        st = os.lstat(path)
        matches = [
            (len(prefix.parts), uid, gid)
            for prefix, (uid, gid) in self._uid_overrides.items()
            if path == prefix or prefix in path.parents
        ]
        if matches:
            _, uid, gid = max(matches, key=lambda item: item[0])
            vals = list(st)
            vals[4] = uid
            vals[5] = gid
            return os.stat_result(vals)
        return st

    @property
    def platform(self) -> str:
        return self._platform

    def geteuid(self) -> int:
        return self._euid

    def passwd(self, name: str) -> agent_user.PasswdEntry | None:
        return self._users.get(name)

    def group(self, name: str) -> agent_user.GroupEntry | None:
        return self._groups.get(name)

    def groups_for_user(self, name: str) -> tuple[str, ...]:
        user = self._users.get(name)
        if user is None:
            return ()
        found = []
        for grp in self._groups.values():
            if grp.gid == user.gid or name in grp.members:
                found.append(grp.name)
        return tuple(sorted(set(found)))

    def processes(self) -> list[agent_user.ProcessInfo]:
        return list(self._procs)

    def getfacl(self, path: Path) -> str | None:
        return self._acls.get(path)

    def which(self, name: str) -> str | None:
        return self._bins.get(name)


class StateCheckTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix='agent-user-test-')
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.uid = os.getuid()
        self.gid = os.getgid()
        self.owner_home = self.root / 'home' / 'alice'
        self.owner_home.mkdir(parents=True)
        os.chmod(self.owner_home, 0o700)
        self.data_dir = self.owner_home / '.local' / 'share' / 'docket'
        self.config_dir = self.owner_home / '.config' / 'docket'
        self.shared_dir = self.root / 'srv' / 'docket-work'

    def test_reports_today_when_agent_user_does_not_exist(self):
        self.data_dir.mkdir(parents=True)
        os.chmod(self.data_dir, 0o755)
        self.config_dir.mkdir(parents=True)
        os.chmod(self.config_dir, 0o755)
        system = FakeSystem(
            euid=self.uid,
            users={'alice': agent_user.PasswdEntry('alice', self.uid, self.gid, self.owner_home)},
            groups={'alice': agent_user.GroupEntry('alice', self.gid, ())},
            procs=[agent_user.ProcessInfo(101, self.uid, 'herdr-core')],
        )
        config = agent_user.CheckConfig(
            owner_user='alice',
            agent_user='agent',
            group='docket-agent',
            shared_dir=self.shared_dir,
            data_dir=self.data_dir,
            config_dir=self.config_dir,
        )
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_TODAY)
        self.assertFalse(report.user_ready)
        self.assertFalse(report.owner_records_owner_only)
        self.assertTrue(any('agent' in r for r in report.reasons))

    def _make_ready_layout(self, procs: list[agent_user.ProcessInfo]):
        agent_uid = self.uid + 1000
        agent_gid = self.gid + 1000
        shared_gid = self.gid + 2000
        agent_home = self.root / 'home' / 'agent'
        agent_home.mkdir(parents=True, exist_ok=True)
        os.chmod(agent_home, 0o700)

        self.data_dir.mkdir(parents=True, exist_ok=True)
        (self.data_dir / 'approvals').mkdir(exist_ok=True)
        (self.data_dir / 'signed-approval').mkdir(exist_ok=True)
        (self.data_dir / 'install-receipt.json').write_text('{}\n')
        os.chmod(self.data_dir / 'install-receipt.json', 0o600)
        os.chmod(self.data_dir / 'approvals', 0o700)
        os.chmod(self.data_dir / 'signed-approval', 0o700)
        os.chmod(self.data_dir, 0o700)

        self.config_dir.mkdir(parents=True, exist_ok=True)
        (self.config_dir / 'config.toml').write_text('repos = []\n')
        os.chmod(self.config_dir / 'config.toml', 0o600)
        os.chmod(self.config_dir, 0o700)

        self.shared_dir.mkdir(parents=True, exist_ok=True)
        os.chmod(self.shared_dir, 0o2770)

        repo = self.shared_dir / 'demo'
        git_docket = repo / '.git' / 'docket'
        (git_docket / 'go').mkdir(parents=True, exist_ok=True)
        (git_docket / 'go' / 'demo-1').write_text('{}\n')
        os.chmod(git_docket / 'go' / 'demo-1', 0o640)
        os.chmod(git_docket / 'go', 0o750)
        os.chmod(git_docket, 0o750)

        system = FakeSystem(
            euid=self.uid,
            users={
                'alice': agent_user.PasswdEntry('alice', self.uid, self.gid, self.owner_home),
                'agent': agent_user.PasswdEntry('agent', agent_uid, agent_gid, agent_home),
            },
            groups={
                'alice': agent_user.GroupEntry('alice', self.gid, ()),
                'agent': agent_user.GroupEntry('agent', agent_gid, ()),
                'docket-agent': agent_user.GroupEntry('docket-agent', shared_gid, ('alice', 'agent')),
            },
            procs=procs,
            uid_overrides={
                agent_home: (agent_uid, agent_gid),
                self.shared_dir: (self.uid, shared_gid),
                git_docket: (self.uid, shared_gid),
            },
        )
        config = agent_user.CheckConfig(
            owner_user='alice',
            agent_user='agent',
            group='docket-agent',
            shared_dir=self.shared_dir,
            data_dir=self.data_dir,
            config_dir=self.config_dir,
        )
        return config, system, repo, agent_uid

    def test_reports_dual_when_setup_ready_and_owner_still_runs_herdr(self):
        config, system, _, _ = self._make_ready_layout(
            procs=[agent_user.ProcessInfo(101, self.uid, 'herdr-core')],
        )
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_DUAL, report.reasons)
        self.assertTrue(report.user_ready)
        self.assertTrue(report.owner_records_owner_only)
        self.assertEqual(report.owner_agent_processes, ('herdr-core(101)',))
        self.assertEqual(report.agent_user_processes, ())

    def test_reports_dual_when_both_owner_and_agent_run_sessions(self):
        agent_uid = self.uid + 1000
        config, system, _, _ = self._make_ready_layout(
            procs=[
                agent_user.ProcessInfo(101, self.uid, 'herdr-core'),
                agent_user.ProcessInfo(202, agent_uid, 'herdr-core'),
            ],
        )
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_DUAL, report.reasons)

    def test_reports_dual_fail_closed_when_no_agent_processes_are_observed(self):
        config, system, _, _ = self._make_ready_layout(procs=[])
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_DUAL, report.reasons)

    def test_reports_separated_when_only_agent_runs_herdr_and_agents(self):
        agent_uid = self.uid + 1000
        config, system, _, _ = self._make_ready_layout(
            procs=[
                agent_user.ProcessInfo(202, agent_uid, 'herdr-core'),
                agent_user.ProcessInfo(203, agent_uid, 'pi'),
                agent_user.ProcessInfo(300, self.uid, 'herdr-app'),  # GUI app runs as owner
            ],
        )
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_SEPARATED, report.reasons)
        self.assertEqual(report.owner_agent_processes, ())
        self.assertEqual(report.agent_user_processes, ('herdr-core(202)', 'pi(203)'))

    def test_refuses_on_macos(self):
        config, _, _, _ = self._make_ready_layout(procs=[])
        mac_system = FakeSystem(platform='darwin', euid=self.uid)
        with self.assertRaises(agent_user.PlatformError):
            agent_user.check_state(config, system=mac_system)

    def test_drops_to_today_when_data_dir_file_is_group_readable(self):
        agent_uid = self.uid + 1000
        config, system, _, _ = self._make_ready_layout(
            procs=[agent_user.ProcessInfo(202, agent_uid, 'herdr-core')],
        )
        os.chmod(self.data_dir / 'install-receipt.json', 0o640)
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_TODAY)
        self.assertFalse(report.owner_records_owner_only)
        self.assertTrue(any('install-receipt.json' in r for r in report.reasons))

    def test_drops_to_today_when_git_docket_go_is_group_writable(self):
        agent_uid = self.uid + 1000
        config, system, repo, _ = self._make_ready_layout(
            procs=[agent_user.ProcessInfo(202, agent_uid, 'herdr-core')],
        )
        os.chmod(repo / '.git' / 'docket' / 'go', 0o770)
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_TODAY)
        self.assertFalse(report.owner_records_owner_only)
        self.assertTrue(any('git_common/docket' in r for r in report.reasons))

    def test_drops_to_today_when_acl_grants_agent_access_to_data_dir(self):
        agent_uid = self.uid + 1000
        config, system, _, _ = self._make_ready_layout(
            procs=[agent_user.ProcessInfo(202, agent_uid, 'herdr-core')],
        )
        system._acls[self.data_dir] = 'user::rwx\nuser:agent:r-x\ngroup::---\nmask::r-x\nother::---\n'
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_TODAY)
        self.assertFalse(report.owner_records_owner_only)
        self.assertTrue(any('ACL' in r for r in report.reasons))

    def test_drops_to_today_when_agent_in_forbidden_group(self):
        agent_uid = self.uid + 1000
        config, system, _, _ = self._make_ready_layout(
            procs=[agent_user.ProcessInfo(202, agent_uid, 'herdr-core')],
        )
        system._groups['input'] = agent_user.GroupEntry('input', 995, ('agent',))
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_TODAY)
        self.assertFalse(report.user_ready)
        self.assertTrue(any('input' in r for r in report.reasons))

    def test_drops_to_today_when_shared_dir_lacks_setgid(self):
        agent_uid = self.uid + 1000
        config, system, _, _ = self._make_ready_layout(
            procs=[agent_user.ProcessInfo(202, agent_uid, 'herdr-core')],
        )
        os.chmod(self.shared_dir, 0o770)
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_TODAY)
        self.assertFalse(report.user_ready)
        self.assertTrue(any('setgid' in r for r in report.reasons))

    def test_drops_to_today_when_owner_home_is_group_writable(self):
        agent_uid = self.uid + 1000
        config, system, _, _ = self._make_ready_layout(
            procs=[agent_user.ProcessInfo(202, agent_uid, 'herdr-core')],
        )
        os.chmod(self.owner_home, 0o770)
        report = agent_user.check_state(config, system=system)
        self.assertEqual(report.state, agent_user.STATE_TODAY)
        self.assertFalse(report.owner_records_owner_only)
        self.assertTrue(any('owner_home' in r for r in report.reasons))

    def test_checks_git_common_through_linked_worktree(self):
        agent_uid = self.uid + 1000
        config, system, repo, _ = self._make_ready_layout(
            procs=[agent_user.ProcessInfo(202, agent_uid, 'herdr-core')],
        )
        wt_meta = repo / '.git' / 'worktrees' / 'wt1'
        wt_meta.mkdir(parents=True)
        (wt_meta / 'commondir').write_text('../..\n')
        wt_dir = self.shared_dir / 'demo-wt1'
        wt_dir.mkdir()
        (wt_dir / '.git').write_text(f'gitdir: {wt_meta}\n')
        # Pass only the worktree via config.repos with empty shared_dir scan
        empty_shared = self.root / 'srv' / 'other-shared'
        empty_shared.mkdir(parents=True)
        os.chmod(empty_shared, 0o2770)
        system._uid_overrides[empty_shared] = (self.uid, self.gid + 2000)
        os.chmod(repo / '.git' / 'docket' / 'go', 0o770)
        wt_config = agent_user.CheckConfig(
            owner_user='alice',
            agent_user='agent',
            group='docket-agent',
            shared_dir=empty_shared,
            data_dir=self.data_dir,
            config_dir=self.config_dir,
            repos=(wt_dir,),
        )
        report = agent_user.check_state(wt_config, system=system)
        self.assertEqual(report.state, agent_user.STATE_TODAY)
        self.assertFalse(report.owner_records_owner_only)

    def test_parses_getent_passwd_and_group_lines(self):
        pw = agent_user.parse_getent_passwd('agent:x:970:970:Docket build agent:/home/agent:/bin/bash\n')
        self.assertEqual(pw, agent_user.PasswdEntry('agent', 970, 970, Path('/home/agent')))
        grp = agent_user.parse_getent_group('docket-agent:x:971:alice,agent\n')
        self.assertEqual(grp, agent_user.GroupEntry('docket-agent', 971, ('alice', 'agent')))
        empty_grp = agent_user.parse_getent_group('docket-agent:x:971:\n')
        self.assertEqual(empty_grp, agent_user.GroupEntry('docket-agent', 971, ()))

    def test_live_system_detects_real_posix_acl_on_temp_dir(self):
        if not shutil.which('setfacl') or not shutil.which('getfacl'):
            self.skipTest('setfacl/getfacl not installed')
        target = self.root / 'acl-dir'
        target.mkdir()
        os.chmod(target, 0o700)
        live = agent_user.LiveSystem()
        # Clean 0700 dir has no group/other ACL grants
        self.assertEqual(
            agent_user._acl_grants_access(
                live.getfacl(target), agent_user='agent', group='docket-agent', write_only=False
            ),
            [],
        )
        # Granting group read via real setfacl is caught by getfacl inspection
        group_name = live.groups_for_user(agent_user.resolve_owner_user(None, system=live))[0]
        subprocess.run(['setfacl', '-m', f'g:{group_name}:r-x', str(target)], check=True)
        leaks = agent_user._acl_grants_access(
            live.getfacl(target), agent_user='agent', group=group_name, write_only=False
        )
        self.assertTrue(leaks, 'expected real POSIX ACL grant to be detected')
        # Base group:: / other:: entries without named or default ACLs are not duplicated as ACL leaks
        base_only = 'user::rwx\ngroup::r-x\nother::r-x\n'
        self.assertEqual(
            agent_user._acl_grants_access(
                base_only, agent_user='agent', group='docket-agent', write_only=False
            ),
            [],
        )
        # Default ACL grant is caught
        default_acl = 'user::rwx\ngroup::---\nother::---\ndefault:group:docket-agent:rwx\n'
        self.assertEqual(
            agent_user._acl_grants_access(
                default_acl, agent_user='agent', group='docket-agent', write_only=True
            ),
            ['default:group:docket-agent:rwx'],
        )

    def test_check_cli_reports_json_against_temp_dirs_without_sudo(self):
        script = Path(__file__).with_name('agent-user-check')
        self.data_dir.mkdir(parents=True)
        os.chmod(self.data_dir, 0o700)
        self.config_dir.mkdir(parents=True)
        os.chmod(self.config_dir, 0o700)
        proc = subprocess.run(
            [
                str(script),
                '--agent-user', 'nonexistent_agent_user_for_test',
                '--group', 'nonexistent_group_for_test',
                '--shared-dir', str(self.shared_dir),
                '--data-dir', str(self.data_dir),
                '--config-dir', str(self.config_dir),
                '--json',
            ],
            text=True,
            capture_output=True,
            timeout=10,
        )
        self.assertEqual(proc.returncode, 0, proc.stderr)
        payload = json.loads(proc.stdout)
        self.assertEqual(payload['state'], 'Today')
        self.assertFalse(payload['user_ready'])
        self.assertTrue(payload['owner_records_owner_only'])


class RecordingRunner:
    def __init__(self, *, apply_writes: bool = True):
        self.commands: list[tuple[str, ...]] = []
        self.written: dict[Path, tuple[str, int, str, str]] = {}
        self.removed_files: list[Path] = []
        self.removed_dirs: list[Path] = []
        self._apply_writes = apply_writes

    def run(self, argv: tuple[str, ...]) -> None:
        self.commands.append(argv)

    def write_file(self, path: Path, content: str, mode: int, owner: str, group: str) -> None:
        self.written[path] = (content, mode, owner, group)
        if self._apply_writes:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content, encoding='utf-8')
            os.chmod(path, mode)

    def remove_file(self, path: Path) -> None:
        self.removed_files.append(path)
        if self._apply_writes and (path.exists() or path.is_symlink()):
            path.unlink()

    def rmdir(self, path: Path) -> None:
        self.removed_dirs.append(path)
        if self._apply_writes and path.is_dir():
            path.rmdir()


class SetupTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix='agent-setup-test-')
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.uid = os.getuid()
        self.gid = os.getgid()
        self.owner_home = self.root / 'home' / 'alice'
        self.owner_home.mkdir(parents=True)
        os.chmod(self.owner_home, 0o700)
        self.agent_home = self.root / 'home' / 'agent'
        self.data_dir = self.owner_home / '.local' / 'share' / 'docket'
        self.config_dir = self.owner_home / '.config' / 'docket'
        self.shared_dir = self.root / 'srv' / 'docket-work'
        self.manifest = self.root / 'var' / 'lib' / 'docket-agent-user' / 'manifest.json'
        self.bins = {
            'mise': '/usr/sbin/mise',
            'useradd': '/usr/sbin/useradd',
            'groupadd': '/usr/sbin/groupadd',
            'gpasswd': '/usr/sbin/gpasswd',
            'runuser': '/usr/sbin/runuser',
            'git': '/usr/sbin/git',
            'setfacl': '/usr/sbin/setfacl',
            'userdel': '/usr/sbin/userdel',
            'groupdel': '/usr/sbin/groupdel',
        }

    def _base_config(self, **overrides) -> agent_user.SetupConfig:
        params = dict(
            owner_user='alice',
            agent_user='agent',
            agent_home=self.agent_home,
            group='docket-agent',
            shared_dir=self.shared_dir,
            data_dir=self.data_dir,
            config_dir=self.config_dir,
            manifest=self.manifest,
            repos=(),
        )
        params.update(overrides)
        return agent_user.SetupConfig(**params)

    def _fresh_system(self, *, euid: int = 0, platform: str = 'linux') -> FakeSystem:
        return FakeSystem(
            platform=platform,
            euid=euid,
            users={'alice': agent_user.PasswdEntry('alice', self.uid, self.gid, self.owner_home)},
            groups={'alice': agent_user.GroupEntry('alice', self.gid, ())},
            bins=self.bins,
        )

    def test_setup_refuses_on_macos(self):
        config = self._base_config()
        system = self._fresh_system(euid=0, platform='darwin')
        with self.assertRaises(agent_user.PlatformError):
            agent_user.run_setup(config, apply=False, system=system, runner=RecordingRunner())

    def test_setup_refuses_apply_without_root(self):
        config = self._base_config()
        system = self._fresh_system(euid=self.uid)
        with self.assertRaises(PermissionError):
            agent_user.run_setup(config, apply=True, system=system, runner=RecordingRunner())

    def test_setup_dry_run_prints_every_command_without_mutating(self):
        self.shared_dir.mkdir(parents=True)
        repo = self.shared_dir / 'sample'
        (repo / '.git').mkdir(parents=True)
        config = self._base_config()
        system = self._fresh_system(euid=self.uid)  # non-root dry-run allowed
        runner = RecordingRunner()
        lines = agent_user.run_setup(config, apply=False, system=system, runner=runner)
        joined = '\n'.join(lines)
        self.assertEqual(runner.commands, [])
        self.assertEqual(runner.written, {})
        self.assertFalse(self.manifest.exists())
        for expected in (
            'groupadd --system docket-agent',
            'gpasswd -a alice docket-agent',
            'useradd --system --create-home',
            'mise install --yes',
            'rustup component add rustfmt clippy',
            'cargo install cargo-deny --version 0.22.3 --locked',
            'core.sharedRepository group',
            'env -C / runuser -u agent -- env -C ',
            '--fixed-value --replace-all safe.directory',
            '.bashrc',
            'chmod 0700',
            'chmod 0750',
        ):
            self.assertIn(expected, joined)

    def test_setup_refuses_shared_dir_inside_owner_home(self):
        config = self._base_config(shared_dir=self.owner_home / 'dev')
        system = self._fresh_system(euid=0)
        with self.assertRaises(ValueError):
            agent_user.plan_setup(config, system=system)

    def test_setup_apply_records_manifest_and_second_run_is_idempotent(self):
        self.shared_dir.mkdir(parents=True)
        repo = self.shared_dir / 'sample'
        (repo / '.git').mkdir(parents=True)
        config = self._base_config()
        runner1 = RecordingRunner()
        system1 = self._fresh_system(euid=0)
        agent_user.run_setup(config, apply=True, system=system1, runner=runner1)

        manifest1 = json.loads(self.manifest.read_text(encoding='utf-8'))
        self.assertTrue(manifest1['created_group'])
        self.assertTrue(manifest1['added_owner_to_group'])
        self.assertTrue(manifest1['created_user'])
        self.assertFalse(manifest1['created_shared_dir'])
        self.assertEqual(manifest1['configured_repos'], [str(repo)])
        self.assertIn(self.agent_home / '.config' / 'mise' / 'config.toml', runner1.written)
        mise_toml = runner1.written[self.agent_home / '.config' / 'mise' / 'config.toml'][0]
        self.assertIn(str(self.shared_dir), mise_toml)
        self.assertIn('rust = "stable"', mise_toml)
        self.assertIn('node = "lts"', mise_toml)

        # Second idempotent run: user and group now exist, manifest must preserve created_*=True
        self.agent_home.mkdir(parents=True, exist_ok=True)
        os.chmod(self.agent_home, 0o700)
        agent_uid = self.uid + 1000
        agent_gid = self.gid + 1000
        shared_gid = self.gid + 2000
        system2 = FakeSystem(
            euid=0,
            users={
                'alice': agent_user.PasswdEntry('alice', self.uid, self.gid, self.owner_home),
                'agent': agent_user.PasswdEntry('agent', agent_uid, agent_gid, self.agent_home),
            },
            groups={
                'alice': agent_user.GroupEntry('alice', self.gid, ()),
                'agent': agent_user.GroupEntry('agent', agent_gid, ()),
                'docket-agent': agent_user.GroupEntry('docket-agent', shared_gid, ('alice', 'agent')),
            },
            bins=self.bins,
            uid_overrides={self.agent_home: (agent_uid, agent_gid)},
        )
        runner2 = RecordingRunner()
        agent_user.run_setup(config, apply=True, system=system2, runner=runner2)
        flat2 = [' '.join(cmd) for cmd in runner2.commands]
        self.assertFalse(any(cmd.startswith('groupadd ') for cmd in flat2))
        self.assertFalse(any(cmd.startswith('useradd ') for cmd in flat2))
        self.assertFalse(any(cmd.startswith('gpasswd -a ') for cmd in flat2))
        manifest2 = json.loads(self.manifest.read_text(encoding='utf-8'))
        self.assertTrue(manifest2['created_group'])
        self.assertTrue(manifest2['added_owner_to_group'])
        self.assertTrue(manifest2['created_user'])

    def test_setup_cli_dry_run_and_non_root_apply_refusal(self):
        script = Path(__file__).with_name('agent-user-setup')
        common = [
            '--agent-user', 'agent_test_dry',
            '--agent-home', str(self.agent_home),
            '--group', 'docket-agent-test',
            '--shared-dir', str(self.shared_dir),
            '--data-dir', str(self.data_dir),
            '--config-dir', str(self.config_dir),
            '--manifest', str(self.manifest),
        ]
        dry = subprocess.run([str(script), *common], text=True, capture_output=True, timeout=10)
        self.assertEqual(dry.returncode, 0, dry.stderr)
        self.assertIn('dry-run', dry.stdout.lower())
        self.assertIn('useradd', dry.stdout)
        self.assertFalse(self.manifest.exists())

        if os.geteuid() != 0:
            applied = subprocess.run(
                [str(script), *common, '--apply'], text=True, capture_output=True, timeout=10
            )
            self.assertNotEqual(applied.returncode, 0)
            self.assertIn('root', applied.stderr.lower())

    def test_setup_preserves_false_flags_for_preexisting_user_and_group(self):
        self.agent_home.mkdir(parents=True)
        os.chmod(self.agent_home, 0o700)
        self.shared_dir.mkdir(parents=True)
        agent_uid = self.uid + 1000
        agent_gid = self.gid + 1000
        shared_gid = self.gid + 2000
        system = FakeSystem(
            euid=0,
            users={
                'alice': agent_user.PasswdEntry('alice', self.uid, self.gid, self.owner_home),
                'agent': agent_user.PasswdEntry('agent', agent_uid, agent_gid, self.agent_home),
            },
            groups={
                'alice': agent_user.GroupEntry('alice', self.gid, ()),
                'agent': agent_user.GroupEntry('agent', agent_gid, ()),
                'docket-agent': agent_user.GroupEntry('docket-agent', shared_gid, ('alice', 'agent')),
            },
            bins=self.bins,
            uid_overrides={self.agent_home: (agent_uid, agent_gid)},
        )
        runner = RecordingRunner()
        agent_user.run_setup(self._base_config(), apply=True, system=system, runner=runner)
        manifest = json.loads(self.manifest.read_text(encoding='utf-8'))
        self.assertFalse(manifest['created_group'])
        self.assertFalse(manifest['added_owner_to_group'])
        self.assertFalse(manifest['created_user'])
        self.assertFalse(manifest['created_shared_dir'])

    def test_setup_refuses_existing_agent_in_forbidden_group(self):
        self.agent_home.mkdir(parents=True)
        agent_uid = self.uid + 1000
        agent_gid = self.gid + 1000
        system = FakeSystem(
            euid=0,
            users={
                'alice': agent_user.PasswdEntry('alice', self.uid, self.gid, self.owner_home),
                'agent': agent_user.PasswdEntry('agent', agent_uid, agent_gid, self.agent_home),
            },
            groups={
                'alice': agent_user.GroupEntry('alice', self.gid, ()),
                'agent': agent_user.GroupEntry('agent', agent_gid, ()),
                'wheel': agent_user.GroupEntry('wheel', 998, ('agent',)),
            },
            bins=self.bins,
        )
        with self.assertRaises(ValueError):
            agent_user.plan_setup(self._base_config(), system=system)


class UndoTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory(prefix='agent-undo-test-')
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name).resolve()
        self.uid = os.getuid()
        self.gid = os.getgid()
        self.agent_uid = self.uid + 1000
        self.agent_gid = self.gid + 1000
        self.shared_gid = self.gid + 2000
        self.owner_home = self.root / 'home' / 'alice'
        self.owner_home.mkdir(parents=True)
        self.agent_home = self.root / 'home' / 'agent'
        self.agent_home.mkdir(parents=True)
        self.data_dir = self.owner_home / '.local' / 'share' / 'docket'
        self.data_dir.mkdir(parents=True)
        os.chmod(self.data_dir, 0o700)
        self.config_dir = self.owner_home / '.config' / 'docket'
        self.config_dir.mkdir(parents=True)
        os.chmod(self.config_dir, 0o700)
        self.shared_dir = self.root / 'srv' / 'docket-work'
        self.shared_dir.mkdir(parents=True)
        self.manifest = self.root / 'var' / 'lib' / 'docket-agent-user' / 'manifest.json'
        self.manifest.parent.mkdir(parents=True)
        self.bins = {
            'userdel': '/usr/sbin/userdel',
            'groupdel': '/usr/sbin/groupdel',
            'gpasswd': '/usr/sbin/gpasswd',
            'setfacl': '/usr/sbin/setfacl',
            'git': '/usr/sbin/git',
        }

    def _write_manifest(self, **overrides) -> dict[str, object]:
        data: dict[str, object] = {
            'version': 1,
            'owner_user': 'alice',
            'owner_primary_group': 'alice',
            'agent_user': 'agent',
            'agent_home': str(self.agent_home),
            'group': 'docket-agent',
            'shared_dir': str(self.shared_dir),
            'data_dir': str(self.data_dir),
            'config_dir': str(self.config_dir),
            'created_group': True,
            'added_owner_to_group': True,
            'created_user': True,
            'added_agent_to_group': False,
            'created_shared_dir': True,
            'created_files': [
                str(self.agent_home / '.config' / 'mise' / 'config.toml'),
                str(self.agent_home / '.profile'),
            ],
            'configured_repos': [],
        }
        data.update(overrides)
        self.manifest.write_text(json.dumps(data, indent=2) + '\n', encoding='utf-8')
        return data

    def _system(self, *, euid: int = 0, platform: str = 'linux', procs=(), extra_members=()):
        return FakeSystem(
            platform=platform,
            euid=euid,
            users={
                'alice': agent_user.PasswdEntry('alice', self.uid, self.gid, self.owner_home),
                'agent': agent_user.PasswdEntry('agent', self.agent_uid, self.agent_gid, self.agent_home),
            },
            groups={
                'alice': agent_user.GroupEntry('alice', self.gid, ()),
                'agent': agent_user.GroupEntry('agent', self.agent_gid, ()),
                'docket-agent': agent_user.GroupEntry(
                    'docket-agent', self.shared_gid, ('alice', 'agent', *extra_members)
                ),
            },
            procs=list(procs),
            bins=self.bins,
        )

    def test_undo_refuses_on_macos(self):
        self._write_manifest()
        with self.assertRaises(agent_user.PlatformError):
            agent_user.run_undo(
                self.manifest, apply=False, system=self._system(platform='darwin'), runner=RecordingRunner()
            )

    def test_undo_refuses_apply_without_root(self):
        self._write_manifest()
        with self.assertRaises(PermissionError):
            agent_user.run_undo(
                self.manifest, apply=True, system=self._system(euid=self.uid), runner=RecordingRunner()
            )

    def test_undo_refuses_without_manifest(self):
        with self.assertRaises(ValueError):
            agent_user.plan_undo(self.manifest, system=self._system())

    def test_undo_refuses_while_agent_has_running_processes(self):
        self._write_manifest()
        system = self._system(procs=[agent_user.ProcessInfo(555, self.agent_uid, 'herdr-core')])
        with self.assertRaises(ValueError):
            agent_user.plan_undo(self.manifest, system=system)

    def test_undo_removes_only_created_resources_and_preserves_owner_records(self):
        self._write_manifest()
        runner = RecordingRunner()
        lines = agent_user.run_undo(self.manifest, apply=True, system=self._system(), runner=runner)
        joined = '\n'.join(lines)
        flat_cmds = [' '.join(cmd) for cmd in runner.commands]
        self.assertIn('userdel --remove agent', flat_cmds)
        self.assertIn('gpasswd -d alice docket-agent', flat_cmds)
        self.assertIn('groupdel docket-agent', flat_cmds)
        self.assertIn(self.shared_dir, runner.removed_dirs)
        self.assertIn(self.manifest, runner.removed_files)
        self.assertIn(self.manifest.parent, runner.removed_dirs)
        # Never weakens owner records
        self.assertFalse(any(str(self.data_dir) in cmd for cmd in flat_cmds))
        self.assertFalse(any(str(self.config_dir) in cmd for cmd in flat_cmds))
        self.assertIn('preserving owner-only permissions', joined.lower())

    def test_undo_keeps_non_empty_shared_dir_and_resets_repo_group(self):
        repo = self.shared_dir / 'demo'
        (repo / '.git' / 'docket').mkdir(parents=True)
        self._write_manifest(configured_repos=[str(repo)])
        runner = RecordingRunner()
        lines = agent_user.run_undo(self.manifest, apply=True, system=self._system(), runner=runner)
        self.assertNotIn(self.shared_dir, runner.removed_dirs)
        self.assertTrue(repo.is_dir())
        joined = '\n'.join(lines)
        self.assertIn('keeping non-empty shared directory', joined.lower())
        flat_cmds = [' '.join(cmd) for cmd in runner.commands]
        self.assertTrue(any('chgrp -R alice' in cmd and str(repo / '.git' / 'docket') in cmd for cmd in flat_cmds))

    def test_undo_does_not_delete_preexisting_user_group_or_shared_dir(self):
        managed = self.agent_home / '.profile'
        managed.write_text('# managed\n', encoding='utf-8')
        self._write_manifest(
            created_group=False,
            added_owner_to_group=False,
            created_user=False,
            created_shared_dir=False,
            created_files=[str(managed)],
        )
        runner = RecordingRunner()
        agent_user.run_undo(self.manifest, apply=True, system=self._system(), runner=runner)
        flat_cmds = [' '.join(cmd) for cmd in runner.commands]
        self.assertFalse(any(cmd.startswith('userdel ') for cmd in flat_cmds))
        self.assertFalse(any(cmd.startswith('groupdel ') for cmd in flat_cmds))
        self.assertFalse(any(cmd.startswith('gpasswd -d alice ') for cmd in flat_cmds))
        self.assertNotIn(self.shared_dir, runner.removed_dirs)
        self.assertIn(managed, runner.removed_files)

    def test_undo_dry_run_proceeds_when_stub_reports_no_agent_processes(self):
        self._write_manifest()
        runner = RecordingRunner()
        lines = agent_user.run_undo(
            self.manifest, apply=False, system=self._system(procs=[]), runner=runner
        )
        self.assertIn('dry-run', lines[0].lower())
        self.assertIn('userdel --remove agent', '\n'.join(lines))
        self.assertEqual(runner.commands, [])
        self.assertTrue(self.manifest.exists())

    def test_undo_dry_run_refuses_when_stub_reports_agent_processes(self):
        self._write_manifest()
        system = self._system(procs=[agent_user.ProcessInfo(555, self.agent_uid, 'herdr-core')])
        runner = RecordingRunner()
        with self.assertRaises(ValueError):
            agent_user.run_undo(self.manifest, apply=False, system=system, runner=runner)
        self.assertEqual(runner.commands, [])
        self.assertTrue(self.manifest.exists())

    def test_undo_cli_refuses_non_root_apply(self):
        self._write_manifest()
        script = Path(__file__).with_name('agent-user-undo')
        if os.geteuid() != 0:
            applied = subprocess.run(
                [str(script), '--manifest', str(self.manifest), '--apply'],
                text=True, capture_output=True, timeout=10,
            )
            self.assertNotEqual(applied.returncode, 0)
            self.assertIn('root', applied.stderr.lower())


if __name__ == '__main__':
    unittest.main()
