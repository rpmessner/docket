#!/usr/bin/env python3
"""Schedule and desktop receipt poller for `docket updater schedule-table --json`.

Reads `docket install-receipt --json` from the pinned desktop over the existing
viewer-to-desktop Herdr route with no running window needed. Accepts only a
verified newer (or current) generation whose commit belongs to the pinned
official source's published integration history. Takes no commands, URLs or
paths from the receipt, and never relaunches a running window.
"""
import argparse
import json
import os
from pathlib import Path
import re
import select
import shutil
import subprocess
import sys
import time

from enrollment import SOURCE, consent_lock, grant, read, registration, update_root, valid_desktop, validate, write
from removal import closed_window
import schedule_os
from updater import RollbackFailed, Target, Updater
from updater_checkins import (
    PendingReports, build_report, classify_worker_outcome,
    enrollment_id, send_desktop_checkin,
)


TRIGGERS = {
    'login': 'Login',
    'wake': 'Wake',
    'reconnect': 'Reconnect',
    'timer': 'Timer',
}


class DesktopUnreachable(Exception):
    """Desktop offline, Herdr route unavailable, or source fetch unreachable."""


class MalformedReceipt(Exception):
    """Malformed receipt, desktop identity mismatch, or unverified revision."""


class ReplayedReceipt(Exception):
    """Older generation or conflicting SHA for an observed generation."""


class IncompatibleUpdater(Exception):
    """Unknown receipt format/version; stop activation and report incompatible updater."""


def parse_receipt(raw_text):
    try:
        data = json.loads(raw_text)
    except (TypeError, json.JSONDecodeError) as error:
        raise MalformedReceipt('invalid receipt json') from error
    if not isinstance(data, dict):
        raise MalformedReceipt('receipt must be a json object')
    if 'version' not in data or type(data['version']) is not int:
        raise MalformedReceipt('missing or invalid receipt version')
    if data['version'] != 1:
        raise IncompatibleUpdater(f"incompatible updater: unsupported receipt version {data['version']}")
    if set(data.keys()) != {'version', 'generation', 'source_sha'}:
        raise MalformedReceipt('unexpected or missing receipt fields')
    generation = data['generation']
    source_sha = data['source_sha']
    if type(generation) is not int or not 0 < generation < 2**64:
        raise MalformedReceipt('invalid receipt generation')
    if (not isinstance(source_sha, str) or source_sha == '0' * 40
            or not re.fullmatch('[0-9a-f]{40}', source_sha)):
        raise MalformedReceipt('invalid receipt source_sha')
    return Target(generation=generation, revision=source_sha)


def read_desktop_receipt(desktop, *, hc='hc', timeout=15):
    if not valid_desktop(desktop):
        raise MalformedReceipt('invalid pinned desktop')
    try:
        listing = subprocess.check_output([hc, 'machine', 'ls', '--json'], text=True, timeout=5)
        machines = json.loads(listing)['machines']
    except (OSError, subprocess.SubprocessError, KeyError, TypeError, json.JSONDecodeError) as error:
        raise DesktopUnreachable('herdr directory unavailable') from error
    if not isinstance(machines, list):
        raise DesktopUnreachable('invalid herdr directory')
    matches = [m for m in machines if isinstance(m, dict) and m.get('name') == desktop['name']]
    if not matches:
        raise DesktopUnreachable('desktop not listed in herdr')
    if len(matches) > 1:
        raise MalformedReceipt('ambiguous desktop alias')
    entry = matches[0]
    if entry.get('id') != desktop['id']:
        raise MalformedReceipt('desktop identity mismatch')
    if entry.get('state') != 'connected':
        raise DesktopUnreachable('desktop offline')
    try:
        raw = subprocess.check_output(
            [hc, 'exec', '--on', desktop['name'], '--json', '--timeout', str(timeout),
             '--', 'docket', 'install-receipt', '--json'],
            text=True, timeout=timeout + 5,
        )
        reply = json.loads(raw)
    except (OSError, subprocess.SubprocessError, json.JSONDecodeError) as error:
        raise DesktopUnreachable('herdr exec failed') from error
    if (not isinstance(reply, dict)
            or type(reply.get('code')) is not int
            or type(reply.get('timed_out')) is not bool
            or type(reply.get('truncated')) is not bool
            or not isinstance(reply.get('stdout'), str)
            or not isinstance(reply.get('stderr'), str)):
        raise DesktopUnreachable('invalid herdr exec reply')
    if reply['timed_out'] or reply['truncated'] or reply.get('signal') is not None or reply['code'] != 0:
        raise DesktopUnreachable('desktop receipt unavailable')
    return parse_receipt(reply['stdout'])


def verify_integration_history(source, sha, *,
                               integration_refs=('refs/heads/main', 'refs/heads/integration'),
                               fetch_remote=None):
    source = Path(source)
    if not source.is_absolute():
        raise ValueError('absolute pinned source path required')
    env = {k: v for k, v in os.environ.items() if not k.startswith('GIT_')}
    if fetch_remote is not None:
        fetch = subprocess.run(
            ['git', '-C', str(source), 'fetch', '-q', '--prune', fetch_remote],
            env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        if fetch.returncode != 0:
            raise DesktopUnreachable('pinned source unreachable')
    tips = []
    for ref in integration_refs:
        resolved = subprocess.run(
            ['git', '-C', str(source), 'rev-parse', '--verify', '--quiet', f'{ref}^{{commit}}'],
            env=env, text=True, capture_output=True,
        )
        if resolved.returncode == 0:
            tip = resolved.stdout.strip()
            if re.fullmatch('[0-9a-f]{40}', tip):
                tips.append(tip)
    if not tips:
        raise DesktopUnreachable('no published integration refs in pinned source')
    commit = subprocess.run(
        ['git', '-C', str(source), 'rev-parse', '--verify', '--quiet', f'{sha}^{{commit}}'],
        env=env, text=True, capture_output=True,
    )
    if commit.returncode != 0 or commit.stdout.strip() != sha:
        raise MalformedReceipt('revision not in published integration history')
    for tip in tips:
        ancestor = subprocess.run(
            ['git', '-C', str(source), 'merge-base', '--is-ancestor', sha, tip],
            env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        if ancestor.returncode == 0:
            return True
    raise MalformedReceipt('revision not in published integration history')


def _active_target(root):
    current = root / 'current'
    if not current.is_symlink():
        return None
    name = os.readlink(current)
    if not re.fullmatch('build-[a-f0-9]{32}', name):
        return None
    receipt = root / name / 'receipt.json'
    if receipt.is_symlink() or not receipt.is_file():
        return None
    return Target(**read(receipt)['target'])


def load_high_water(root, desktop):
    seen = None
    path = root / 'receipt-state.json'
    if path.is_symlink():
        raise MalformedReceipt('redirected receipt state')
    if path.is_file():
        if path.stat().st_mode & 0o077 or path.stat().st_uid != os.getuid():
            raise MalformedReceipt('unsafe receipt state permissions')
        data = read(path)
        if (not isinstance(data, dict) or data.get('version') != 1
                or data.get('source') != SOURCE or data.get('desktop') != desktop):
            raise MalformedReceipt('receipt state mismatch')
        seen = Target(generation=data['generation'], revision=data['revision'])
    active = _active_target(root)
    if seen is None:
        return active
    if active is None:
        return seen
    if seen.generation == active.generation and seen.revision != active.revision:
        raise ReplayedReceipt('conflicting active generation')
    return seen if seen.generation >= active.generation else active


def save_high_water(root, desktop, target):
    with consent_lock(root):
        path = root / 'receipt-state.json'
        if path.is_symlink():
            raise MalformedReceipt('redirected receipt state')
        current = load_high_water(root, desktop)
        if current is not None:
            if target.generation < current.generation:
                raise ReplayedReceipt('older or replayed receipt')
            if target.generation == current.generation and target.revision != current.revision:
                raise ReplayedReceipt('conflicting receipt for generation')
            if target == current and path.is_file():
                return
        write(path, dict(version=1, source=SOURCE, desktop=desktop,
                         generation=target.generation, revision=target.revision))


def classify_target(high_water, candidate):
    if high_water is None or candidate.generation > high_water.generation:
        return 'Newer'
    if candidate.generation < high_water.generation:
        raise ReplayedReceipt('older or replayed receipt')
    if candidate.revision != high_water.revision:
        raise ReplayedReceipt('conflicting receipt for generation')
    return 'Current'


class SchedulePoller:
    def __init__(self, policy_cli, root, source, components, window, *,
                 hc='hc',
                 integration_refs=('refs/heads/main', 'refs/heads/integration'),
                 fetch_remote=None,
                 receipt_reader=None,
                 platform=None,
                 os_runner=None,
                 checkin_alias=None,
                 checkin_sender=None):
        policy = json.loads(subprocess.check_output([policy_cli, 'updater', 'schedule-table', '--json']))
        if policy['version'] != 1:
            raise ValueError('incompatible updater schedule')
        self.steps = policy['steps']
        self.policy_cli = policy_cli
        self.root = Path(root)
        self.source = Path(source)
        self.components = components
        self.window = window
        self.hc = hc
        self.integration_refs = integration_refs
        self.fetch_remote = fetch_remote
        self.receipt_reader = receipt_reader
        self.platform = platform
        self.os_runner = os_runner
        self.checkin_alias = checkin_alias
        self.checkin_sender = checkin_sender
        self.pending_reports = PendingReports(self.root)
        self.state = 'Unscheduled'
        self.token = None
        self.worker = None
        self.status = None
        self.last_error = None
        self.workers_created = 0
        self._pending_target = None

    def step(self, event):
        self.state, effects = self.steps[f'{self.state}.{event}']
        if 'WithdrawJob' in effects:
            schedule_os.withdraw(platform=self.platform, runner=self.os_runner)
            self.token = None
            self.worker = None
            self._pending_target = None
        if 'InstallJob' in effects:
            schedule_os.install(self.root, platform=self.platform, runner=self.os_runner)
        if 'ResetWorker' in effects:
            self.worker = Updater(
                self.policy_cli, self.root, self.source,
                self._worker_latest, self.components, self.window,
            )
            self.workers_created += 1
            self._pending_target = None
        if 'ReportIncompatible' in effects:
            self.status = 'incompatible updater'
        return effects

    def _read_and_verify(self, reg):
        if reg['source'] != SOURCE:
            raise MalformedReceipt('untrusted source')
        desktop = reg['desktop']
        if desktop is None:
            raise MalformedReceipt('no pinned desktop')
        if self.receipt_reader is not None:
            candidate = self.receipt_reader(desktop)
        else:
            candidate = read_desktop_receipt(desktop, hc=self.hc)
        high_water = load_high_water(self.root, desktop)
        event = classify_target(high_water, candidate)
        verify_integration_history(
            self.source, candidate.revision,
            integration_refs=self.integration_refs,
            fetch_remote=self.fetch_remote,
        )
        return event, candidate

    def _worker_latest(self):
        reg = registration(self.root)
        if reg is None or reg['token'] != self.token:
            return None
        if self._pending_target is not None:
            target = self._pending_target
            self._pending_target = None
            return target
        _, candidate = self._read_and_verify(reg)
        save_high_water(self.root, reg['desktop'], candidate)
        return candidate

    def _write_status(self):
        if not self.root.exists():
            return
        try:
            validate(self.root)
            path = self.root / 'schedule-status.json'
            if path.is_symlink():
                return
            write(path, dict(version=1, state=self.state, status=self.status))
        except (OSError, ValueError):
            pass

    def sync(self):
        reg = registration(self.root)
        if reg is None:
            self.step('Revoke')
            self.status = 'not enrolled'
            self._write_status()
            return self.state
        if self.state == 'Unscheduled':
            self.token = reg['token']
            self.step('Register')
        elif reg['token'] != self.token:
            self.token = reg['token']
            self.step('TokenChanged')
        else:
            self.step('Register')
        self._write_status()
        return self.state

    def trigger(self, kind):
        event_name = TRIGGERS.get(kind.lower(), kind)
        if event_name not in TRIGGERS.values():
            raise ValueError(f'unknown trigger: {kind}')
        reg = registration(self.root)
        if reg is None:
            self.step('Revoke')
            self.status = 'not enrolled'
            self._write_status()
            return self.state
        if self.state == 'Unscheduled':
            self.token = reg['token']
            self.step('Register')
        elif reg['token'] != self.token:
            self.token = reg['token']
            self.step('TokenChanged')
        self.last_error = None
        self.step(event_name)
        reg = registration(self.root)
        if reg is None:
            self.step('Revoke')
            self.status = 'not enrolled'
            self._write_status()
            return self.state
        if reg['token'] != self.token:
            self.token = reg['token']
            self.step('TokenChanged')
            self._write_status()
            return self.state
        try:
            outcome, candidate = self._read_and_verify(reg)
        except DesktopUnreachable as error:
            self.last_error = error
            self.status = 'offline'
            self.step('Unreachable')
        except MalformedReceipt as error:
            self.last_error = error
            self.status = 'rejected'
            self.step('Malformed')
        except ReplayedReceipt as error:
            self.last_error = error
            self.status = 'replayed'
            self.step('Replayed')
        except IncompatibleUpdater as error:
            self.last_error = error
            self.step('Incompatible')
        else:
            save_high_water(self.root, reg['desktop'], candidate)
            effects = self.step(outcome)
            if 'HandOff' in effects:
                self._pending_target = candidate
                try:
                    worker_state = self.worker.poll()
                except RollbackFailed:
                    self._report_checkin(reg, candidate, 'Retry', rollback_failed=True)
                    raise
                if self.worker.failure and isinstance(self.worker.failure[1], IncompatibleUpdater):
                    self.last_error = self.worker.failure[1]
                    self.step(event_name)
                    self.step('Incompatible')
                elif worker_state == 'NotEnrolled' and grant(self.root) is None:
                    self.step('Revoke')
                    self.status = 'not enrolled'
                else:
                    self.status = worker_state.lower()
                self._report_checkin(reg, candidate, worker_state)
        self._write_status()
        return self.state

    def _report_checkin(self, reg, candidate, worker_state, *, rollback_failed=False):
        alias = self.checkin_alias or reg.get('alias')
        desktop = reg.get('desktop')
        if not alias or desktop is None:
            return
        if worker_state == 'NotEnrolled':
            return
        active = _active_target(self.root)
        running_sha = active.revision if active is not None else candidate.revision
        if rollback_failed:
            stage, error_code = 'failed', 'rollback'
        elif self.state == 'Incompatible':
            stage, error_code = 'failed', 'incompatible'
        else:
            stage, error_code = classify_worker_outcome(
                worker_state, self.worker.failure, self.worker.blocker,
            )
        try:
            window_open = self.window.observe() == 'Open'
        except Exception:
            window_open = False
        report = build_report(
            alias=alias,
            enrollment_id=enrollment_id(reg['token']),
            generation=candidate.generation,
            target_sha=candidate.revision,
            running_sha=running_sha,
            window_open=window_open,
            stage=stage,
            error_code=error_code,
        )
        sender = self.checkin_sender or (lambda d, r: send_desktop_checkin(d, r, hc=self.hc))
        self.pending_reports.deliver(desktop, report, sender)


def classify_watch_line(source, line):
    if source == 'sleep' and 'PrepareForSleep' in line and 'false' in line.lower():
        return 'Wake'
    if source == 'net' and line.strip():
        return 'Reconnect'
    return None


def watch_linux(on_trigger, root, *, debounce_seconds=2.0):
    """User-level Linux wake (logind) and reconnect (ip monitor) watcher."""
    if grant(root) is None:
        schedule_os.withdraw()
        return 0
    procs = {}
    commands = {
        'sleep': ['gdbus', 'monitor', '--system', '--dest', 'org.freedesktop.login1',
                  '--object-path', '/org/freedesktop/login1'],
        'net': ['ip', 'monitor', 'link', 'addr', 'route'],
    }
    try:
        for name, argv in commands.items():
            try:
                procs[name] = subprocess.Popen(
                    argv, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
                )
            except OSError:
                continue
        if not procs:
            return 0
        last_fired = {}
        while True:
            if grant(root) is None:
                schedule_os.withdraw()
                return 0
            streams = {p.stdout: name for name, p in procs.items() if p.stdout and p.poll() is None}
            if not streams:
                return 0
            ready, _, _ = select.select(list(streams.keys()), [], [], 30.0)
            for stream in ready:
                line = stream.readline()
                if not line:
                    continue
                kind = classify_watch_line(streams[stream], line)
                if kind is None:
                    continue
                now = time.monotonic()
                if now - last_fired.get(kind, 0.0) < debounce_seconds:
                    continue
                last_fired[kind] = now
                on_trigger(kind)
    finally:
        for proc in procs.values():
            proc.terminate()


class NoopComponents:
    def stage(self, checkout, folder):
        pass

    def verify(self, folder, target):
        pass


class HeadlessWindow:
    """Observes whether a managed window lock is held; never relaunches a window."""

    def observe(self):
        try:
            with closed_window():
                return 'Closed'
        except BlockingIOError:
            return 'Open'

    def relaunch(self, folder):
        raise RuntimeError('schedule never relaunches an open window')

    def running(self, folder):
        if folder is not None and not folder.is_dir():
            raise ValueError('missing generation')


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--trigger', choices=sorted(TRIGGERS.keys()))
    mode.add_argument('--sync', action='store_true')
    mode.add_argument('--watch', action='store_true')
    parser.add_argument('--cli', help='Path to docket CLI for policy table')
    parser.add_argument('--source', help='Path to locally pinned git mirror/source')
    parser.add_argument('--hc', default='hc', help='Path to hc executable')
    parser.add_argument('--ref', action='append', dest='refs',
                        help='Trusted published integration ref (repeatable)')
    parser.add_argument('--fetch-remote', help='Git remote name to fetch before verifying history')
    args = parser.parse_args(argv)
    root = update_root()
    if grant(root) is None:
        schedule_os.withdraw()
        return 0
    if args.sync:
        schedule_os.install(root)
        return 0
    cli = args.cli or os.getenv('DOCKET_UPDATER_CLI') or shutil.which('docket') or str(Path.home() / '.cargo/bin/docket')
    source = args.source or os.getenv('DOCKET_UPDATER_SOURCE') or str(root / 'source.git')
    refs = tuple(args.refs) if args.refs else ('refs/heads/main', 'refs/heads/integration')
    poller = SchedulePoller(
        Path(cli), root, Path(source), NoopComponents(), HeadlessWindow(),
        hc=args.hc, integration_refs=refs, fetch_remote=args.fetch_remote,
    )
    if args.watch:
        return watch_linux(poller.trigger, root)
    poller.trigger(args.trigger)
    if poller.state == 'Incompatible':
        print(poller.status, file=sys.stderr)
        return 2
    return 0


if __name__ == '__main__':
    sys.exit(main())
