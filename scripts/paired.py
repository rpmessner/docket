"""Role-specific staging for updater. Enrollment supplies trusted local repositories
and probes, never commands or source locations from paired.json.

lookup(generation, name) exercises the effective launcher/task in the managed
execution environment and returns (capabilities, {relative file: actual Path}).
Include all helpers, prompts and skill lookups, not just the entry point. Before
selection simulate the managed bindings; after selection check the live ones.
guard(candidate_cli) checks the actual live JSON consumers, returning True only
on compatibility (including confirmed absence of consumers).

On work_mac repos point only to local fork mirrors. port(name, upstream_sha)
returns local evidence for that exact change, or None. Keep mappings stable
for retained revisions so recovery can verify the previous generation.
"""
from dataclasses import dataclass
import json
import os
import re
import subprocess

from updater import Waiting, read, write


TASKS = {'docket/install', 'docket/prerequisites'}
LAUNCHER = 'skills/dispatch/scripts/coordinator-start'


def commit(value):
    if not isinstance(value, str) or not re.fullmatch('[0-9a-f]{40}', value) or value == '0' * 40:
        raise ValueError('unqualified component revision')
    return value


def git(repo, *args):
    if not repo.is_absolute() or repo.resolve(strict=True) != repo:
        raise ValueError('unsafe component source')
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    env.update(GIT_NO_REPLACE_OBJECTS='1', GIT_NO_LAZY_FETCH='1', GIT_LITERAL_PATHSPECS='1')
    return subprocess.check_output(['git', *args], cwd=repo, env=env)


def extract(repo, revision, files, root):
    # Read blobs, not a worktree, archive filters, symlinks or submodules.
    if git(repo, 'rev-parse', '--show-prefix') != b'\n':
        raise ValueError('expected component repository root')
    if git(repo, 'cat-file', '-t', revision) != b'commit\n':
        raise ValueError('not a component commit')
    for item in files:
        entry = git(repo, 'ls-tree', '-z', revision, '--', item)
        meta, _, path = entry.partition(b'\t')
        if path != item.encode() + b'\0':
            raise ValueError('missing component file')
        mode, kind, oid = meta.split()
        if mode not in (b'100644', b'100755') or kind != b'blob':
            raise ValueError('unsafe component file')
        destination = root / item
        destination.parent.mkdir(parents=True, exist_ok=True)
        with destination.open('xb') as file:
            file.write(git(repo, 'cat-file', 'blob', oid))
        destination.chmod(0o755 if mode == b'100755' else 0o644)


def selection(plan, role):
    if type(plan['version']) is not int or plan['version'] != 1 or role not in ('viewer', 'home'):
        raise ValueError('unsupported pairing')
    specs = plan['roles'][role]
    if set(specs) != ({'dotfiles'} if role == 'viewer' else {'skills', 'dotfiles'}):
        raise ValueError('wrong role components')
    for name, spec in specs.items():
        commit(plan['pins'][name])
        files, requires = spec['files'], spec['requires']
        if (not isinstance(files, list) or not isinstance(requires, list) or not requires
                or not all(isinstance(x, str) and x for x in requires + files)
                or len(set(files)) != len(files)):
            raise ValueError('invalid component list')
        if name == 'dotfiles' and set(files) != TASKS:
            raise ValueError('only isolated docket tasks allowed')
        if name == 'skills' and LAUNCHER not in files:
            raise ValueError('missing coordinator launcher')
        for item in files:
            if not re.fullmatch(r'[A-Za-z0-9_-][A-Za-z0-9_.-]*(/[A-Za-z0-9_-][A-Za-z0-9_.-]*)+', item):
                raise ValueError('invalid component path')
    return specs


@dataclass(frozen=True)
class Port:
    revision: str
    reviewed: bool
    merged: bool


class Components:
    def __init__(self, role, repos, lookup, guard, *, work_mac, port=None):
        if type(work_mac) is not bool or work_mac != callable(port):
            raise ValueError('work enrollment requires local port checks')
        self.role, self.repos = role, repos
        self.lookup, self.guard, self.port = lookup, guard, port

    def resolve(self, name, pin):
        if self.port is None:
            return pin
        evidence = self.port(name, pin)
        if (not isinstance(evidence, Port) or evidence.reviewed is not True
                or evidence.merged is not True or evidence.revision == pin):
            raise Waiting('Fork')
        return commit(evidence.revision)

    def stage(self, checkout, folder):
        revision = git(checkout, 'rev-parse', 'HEAD').decode().strip()
        plan = json.loads(git(checkout, 'show', revision + ':paired.json'))
        specs = selection(plan, self.role)
        resolved = {name: self.resolve(name, plan['pins'][name]) for name in specs}
        for name, spec in specs.items():
            extract(self.repos[name], resolved[name], spec['files'], folder / name)
        write(folder / 'paired.json', dict(revision=revision, role=self.role, plan=plan, resolved=resolved))

    def verify(self, folder, target):
        receipt = read(folder / 'paired.json')
        if receipt['revision'] != target.revision or receipt['role'] != self.role:
            raise ValueError('wrong component generation')
        plan = receipt['plan']
        for name, spec in selection(plan, self.role).items():
            if receipt['resolved'][name] != self.resolve(name, plan['pins'][name]):
                raise ValueError('wrong component revision')
            expected = {item: folder / name / item for item in spec['files']}
            executable = name != 'skills' or os.access(expected[LAUNCHER], os.X_OK)
            if executable:
                capabilities, actual = self.lookup(folder, name)
                if actual == expected and set(spec['requires']).issubset(capabilities):
                    continue
            if self.port is not None:
                raise Waiting('Fork')
            raise ValueError('incompatible component lookup')
        if self.guard(folder / 'bin/docket') is not True:
            raise Waiting('Hook')
