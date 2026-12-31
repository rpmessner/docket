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

from enrollment import (
    MISSING_CARGO_RECORD, SOURCE, canonical_build_source, consent_lock, grant, read, registration,
    update_root, valid_desktop, validate, write,
)
from managed import HandInstall, LegacyHistoryError
from removal import closed_window
import schedule_os
import signal
from updater import InstallLockBusy, RollbackFailed, Target, Updater, Waiting
from updater_hc import DesktopUnreachable, MalformedReceipt, exec_json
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


class ReplayedReceipt(Exception):
    """Older generation or conflicting SHA for an observed generation."""


class IncompatibleUpdater(Exception):
    """Unknown receipt format/version; stop activation and report incompatible updater."""


def parse_receipt(raw_text):
    try:
        data = json.loads(raw_text)
    except (TypeError, UnicodeDecodeError, json.JSONDecodeError) as error:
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
        reply = exec_json(hc, ['docket', 'install-receipt', '--json'],
                          timeout=timeout, desktop=desktop['name'])
    except (OSError, subprocess.SubprocessError) as error:
        raise DesktopUnreachable('herdr exec failed') from error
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
        try:
            fetch = subprocess.run(
                ['git', '-C', str(source), 'fetch', '-q', '--prune', '--', fetch_remote],
                env=dict(env, GIT_TERMINAL_PROMPT='0'), stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=60,
            )
        except (OSError, subprocess.TimeoutExpired) as error:
            raise DesktopUnreachable('pinned source unreachable') from error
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


def read_schedule_status(root):
    path = root / 'schedule-status.json'
    if path.is_symlink() or not path.is_file():
        return None
    try:
        data = read(path)
    except (OSError, ValueError):
        return None
    return data if isinstance(data, dict) else None


def write_schedule_status(root, payload):
    """Under the consent lock, write status only for an active enrollment."""
    validate(root)
    if grant(root) is None:
        return False
    path = root / 'schedule-status.json'
    if path.is_symlink():
        return False
    previous = read_schedule_status(root) or {}
    if 'hand_install_notice' in previous:
        payload.setdefault('hand_install_notice', previous['hand_install_notice'])
    write(path, payload)
    return True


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
                 now=None,
                 preflight=None,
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
        self.preflight = preflight
        self.window = window
        self.hc = hc
        self.integration_refs = integration_refs
        self.fetch_remote = fetch_remote
        self.receipt_reader = receipt_reader
        self.platform = platform
        self.os_runner = os_runner
        self.now = time.time if now is None else now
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
                preflight=self.preflight,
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
            with consent_lock(self.root):
                self._record_status()
        except (OSError, ValueError, KeyError, TypeError):
            pass

    def _record_status(self):
        payload = dict(version=1, state=self.state, status=self.status)
        if isinstance(self.last_error, MalformedReceipt):
            payload['last_error'] = str(self.last_error)
            print(f'desktop receipt rejected: {self.last_error}', file=sys.stderr)
        elif isinstance(self.last_error, InstallLockBusy):
            payload['last_error'] = str(self.last_error)
        previous = read_schedule_status(self.root) or {}
        diagnostic = None
        if self.status == 'hand install' and isinstance(self.last_error, HandInstall):
            if grant(self.root) != self.token:
                return
            key = enrollment_id(self.token)
            payload['hand_install_notice'] = key
            payload['last_error'] = str(self.last_error)
            if previous.get('hand_install_notice') != key:
                diagnostic = payload['last_error']
        if (self.status == 'offline'
                and previous.get('status') == 'ready'
                and isinstance(previous.get('candidate'), str)
                and (self.root / previous['candidate'] / 'receipt.json').is_file()):
            return
        if self.worker is not None:
            if self.worker.state == 'Ready' and self.worker.candidate is not None:
                receipt = read(self.worker.candidate / 'receipt.json')
                target = receipt['target']
                if (previous.get('status') == 'ready'
                        and previous.get('revision') == target['revision']
                        and type(previous.get('ready_since')) is int):
                    ready_since = previous['ready_since']
                else:
                    ready_since = int(self.now())
                payload.update(
                    candidate=self.worker.candidate.name,
                    generation=target['generation'],
                    revision=target['revision'],
                    ready_since=ready_since,
                )
            elif self.worker.state == 'Waiting' and self.worker.blocker in ('Fork', 'Hook'):
                payload['blocker'] = self.worker.blocker.lower()
                if self.worker.blocking_consumer is not None:
                    payload['consumer'] = self.worker.blocking_consumer
            elif self.worker.state == 'Retry' and self.worker.failure is not None:
                stage, error = self.worker.failure
                if not isinstance(error, (HandInstall, InstallLockBusy)):
                    stage_map = {
                        'Building': 'build',
                        'Checking': 'check',
                        'Activating': 'activation',
                        'Ready': 'relaunch',
                    }
                    payload['failure_stage'] = stage_map.get(stage, stage.lower())
                if isinstance(error, LegacyHistoryError) and self.status == 'retry':
                    payload['last_error'] = str(error)
                    if previous.get('last_error') != payload['last_error']:
                        diagnostic = payload['last_error']
        if write_schedule_status(self.root, payload) and diagnostic is not None:
            print(diagnostic, file=sys.stderr)

    def _set_worker_status(self, worker_state):
        self.status = worker_state.lower()
        if self.worker.failure is not None:
            _, error = self.worker.failure
            if isinstance(error, HandInstall):
                self.status = 'hand install'
                self.last_error = error
            elif isinstance(error, InstallLockBusy):
                self.last_error = error
                # Keep the ready marker and its age so the next poll can reuse the build.
                self.status = 'ready' if self.worker.state == 'Ready' else str(error)

    def sync(self):
        self.last_error = None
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
        self.last_error = None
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
                if self.worker.candidate is None:
                    previous = read_schedule_status(self.root)
                    if previous and previous.get('status') == 'ready':
                        self.worker.load_staged(previous.get('candidate'))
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
                    self._set_worker_status(worker_state)
                    if self.worker.failure and isinstance(self.worker.failure[1], MalformedReceipt):
                        self.last_error = self.worker.failure[1]
                self._report_checkin(reg, candidate, worker_state)
        self._write_status()
        return self.state

    def _report_checkin(self, reg, candidate, worker_state, *, rollback_failed=False):
        alias = self.checkin_alias or reg.get('alias')
        desktop = reg.get('desktop')
        if not alias or desktop is None:
            return
        if worker_state == 'NotEnrolled' or self.status == 'hand install':
            return
        if isinstance(self.last_error, InstallLockBusy):
            return
        active = _active_target(self.root)
        running_sha = active.revision if active is not None else None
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
        try:
            self.pending_reports.deliver(desktop, report, sender)
        except MalformedReceipt as error:
            print(f'bad desktop check-in reply: {error}', file=sys.stderr)

    def relaunch(self):
        self.last_error = None
        reg = registration(self.root)
        if reg is None:
            self.step('Revoke')
            self.status = 'not enrolled'
            self._write_status()
            return 'NotEnrolled'
        if self.state == 'Unscheduled':
            self.token = reg['token']
            self.step('Register')
        elif reg['token'] != self.token:
            self.token = reg['token']
            self.step('TokenChanged')
        if self.worker.candidate is None:
            previous = read_schedule_status(self.root)
            candidate_name = previous.get('candidate') if previous and previous.get('status') == 'ready' else None
            if not self.worker.load_staged(candidate_name):
                if self.worker.state == 'NotEnrolled':
                    self.worker.step('Consent')
                elif self.worker.state in ('Current', 'Retry', 'Waiting'):
                    self.worker.step('Poll')
                self.worker.failure = ('Ready', ValueError('no verified candidate'))
                self.worker.step('Failed')
                self.status = self.worker.state.lower()
                self._write_status()
                return self.worker.state
        worker_state = self.worker.click()
        if worker_state == 'NotEnrolled' and grant(self.root) is None:
            self.step('Revoke')
            self.status = 'not enrolled'
        else:
            self._set_worker_status(worker_state)
        self._write_status()
        return worker_state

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


CONTRACT = Path('crates/docket-core/src/consumer_contract.json')


def valid_version(version):
    return type(version) is int and 0 < version < 2**64


def unique_fields(pairs):
    fields = dict(pairs)
    if len(fields) != len(pairs):
        raise ValueError('duplicate declaration field')
    return fields


def declaration_version(path):
    # Also supports older staged contracts that still required a launcher declaration.
    launcher = path.name == 'launcher.json'
    limit = 8192 if launcher else 256
    try:
        if not path.is_file():
            return None
        with path.open('rb') as source:
            raw = source.read(limit + 1)
        if len(raw) > limit:
            return None
        fields = json.loads(raw.decode('utf-8'), object_pairs_hook=unique_fields)
        if not isinstance(fields, dict) or not valid_version(fields.get('version')):
            return None
        if launcher:
            if fields.keys() - {'version', 'issue_chat', 'executable'}:
                return None
            if type(fields.get('issue_chat', False)) is not bool:
                return None
            executable = fields.get('executable')
            if executable is not None and not isinstance(executable, str):
                return None
        elif fields.keys() != {'version'}:
            return None
        return fields['version']
    except (OSError, ValueError, RecursionError):
        return None


def behind(contract):
    required = contract['version']
    if not valid_version(required):
        raise ValueError('invalid Docket consumer contract version')
    for consumer in contract['consumers']:
        declared = declaration_version(Path.home() / consumer['declaration'])
        if declared is not None and declared >= required:
            continue
        version = 'declares no version' if declared is None else f'declares version {declared}'
        message = (f"{consumer['name']} {version}; Docket needs consumer contract version {required}. "
                   f"Update it to support {consumer['must_learn']}, then have its installer write "
                   f'{{"version":{required}}} to ~/{consumer["declaration"]}.')
        yield consumer, message


class ConsumerComponents:
    def stage(self, checkout, folder):
        # Snapshot the target's contract, not the running binary's. The existing
        # generation inventory already binds this file to its build receipt.
        shutil.copyfile(checkout / CONTRACT, folder / CONTRACT.name)

    def verify(self, folder, target):
        pass  # Running and rollback generations don't need to qualify for a new install.

    def check_source(self, checkout):
        self.check(checkout / CONTRACT)

    def check_candidate(self, folder):
        self.check(folder / CONTRACT.name)

    @staticmethod
    def check(path):
        contract = json.loads(path.read_bytes())
        for consumer, detail in behind(contract):
            raise Waiting(consumer['wait'], consumer=consumer['name'], detail=detail)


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


class InteractiveWindow:
    """Relaunches the running managed window after an owner click."""

    def __init__(self, wait_pid=None, *, close_timeout=5.0, launch_timeout=10.0):
        self.wait_pid = wait_pid
        self.close_timeout = close_timeout
        self.launch_timeout = launch_timeout
        self._launched_proc = None

    def observe(self):
        return 'Open'

    def _stop_pid(self, pid):
        try:
            os.kill(pid, signal.SIGTERM)
        except ProcessLookupError:
            pass

    def relaunch(self, folder):
        stop = self._launched_proc.pid if self._launched_proc is not None and self._launched_proc.poll() is None else self.wait_pid
        if stop is not None:
            self._stop_pid(stop)
            deadline = time.monotonic() + self.close_timeout
            while time.monotonic() < deadline:
                try:
                    with closed_window():
                        break
                except BlockingIOError:
                    time.sleep(0.05)
            else:
                raise RuntimeError('existing window did not close before relaunch')
        if sys.platform == 'darwin':
            app = (folder / 'Docket.app') if folder is not None else (Path.home() / 'Applications/Docket.app')
            self._launched_proc = subprocess.Popen(
                ['/usr/bin/open', '-n', str(app)],
                start_new_session=True,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )
        else:
            binary = (folder / 'bin/docket') if folder is not None else (Path.home() / '.cargo/bin/docket')
            self._launched_proc = subprocess.Popen(
                [str(binary), 'ui'],
                start_new_session=True,
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.DEVNULL,
            )

    def running(self, folder):
        expected_sha = None
        if folder is not None:
            expected_sha = read(folder / 'receipt.json')['target']['revision']
            cli = folder / 'bin/docket'
        else:
            cli = Path.home() / '.cargo/bin/docket'
        deadline = time.monotonic() + self.launch_timeout
        while time.monotonic() < deadline:
            try:
                out = subprocess.check_output([str(cli), 'ui', 'state'], text=True, stderr=subprocess.DEVNULL)
                state = json.loads(out)
                if expected_sha is None or state.get('source_sha') == expected_sha:
                    return
            except (OSError, ValueError, subprocess.CalledProcessError):
                pass
            time.sleep(0.1)
        raise RuntimeError('relaunched window did not confirm the staged revision')


def configuration_issue(record, hc, source):
    retire = 'Run a normal Docket install to retire automatic updates.'
    if record['desktop'] is None:
        return 'missing desktop', f'Enrollment has no pinned desktop. {retire}'
    if record['alias'] is None:
        return 'missing machine alias', f'Enrollment has no alias for this machine. {retire}'
    if shutil.which(hc) is None:
        return 'missing hc', f'Herdr executable not found. {retire}'
    if sys.platform == 'darwin' and 'cargo' not in record:
        return 'missing cargo path', MISSING_CARGO_RECORD
    path = Path(source)
    if not path.is_dir() or path.is_symlink():
        return 'missing updater source', f'Updater source is absent or redirected. {retire}'
    if source == record.get('build_source', {}).get('path') and not canonical_build_source(path):
        return 'invalid updater source', 'Updater mirror no longer matches the canonical Docket source.'
    return None


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument('--trigger', choices=sorted(TRIGGERS.keys()))
    mode.add_argument('--sync', action='store_true')
    mode.add_argument('--watch', action='store_true')
    mode.add_argument('--relaunch', action='store_true')
    parser.add_argument('--wait-pid', type=int, help='PID of the open window to close during --relaunch')
    parser.add_argument('--cli', help='Path to docket CLI for policy table')
    parser.add_argument('--source', help='Path to locally pinned git mirror/source')
    parser.add_argument('--hc', help='Path to hc executable (defaults to enrollment)')
    parser.add_argument('--ref', action='append', dest='refs',
                        help='Trusted published integration ref (repeatable)')
    parser.add_argument('--fetch-remote', help='Git remote name to fetch before verifying history')
    args = parser.parse_args(argv)
    root = update_root()
    record = registration(root)
    if record is None:
        schedule_os.withdraw()
        return 0
    enrolled_source = record.get('build_source', {})
    hc = args.hc or record.get('hc') or 'hc'
    source = args.source or enrolled_source.get('path') or os.getenv('DOCKET_UPDATER_SOURCE') or str(root / 'source.git')
    fetch_remote = args.fetch_remote
    if fetch_remote is None and source == enrolled_source.get('path'):
        fetch_remote = enrolled_source['remote']
    issue = configuration_issue(record, hc, source)
    if issue:
        status, reason = issue
        print(reason, file=sys.stderr)
        with consent_lock(root):
            write_schedule_status(root, dict(version=1, state='Scheduled', status=status, last_error=reason))
        return 1 if args.sync or args.relaunch else 0
    if args.sync:
        schedule_os.install(root)
        return 0
    cli = args.cli or os.getenv('DOCKET_UPDATER_CLI') or shutil.which('docket') or str(Path.home() / '.cargo/bin/docket')
    refs = tuple(args.refs) if args.refs else ('refs/heads/main', 'refs/heads/integration')
    window = InteractiveWindow(wait_pid=args.wait_pid) if args.relaunch else HeadlessWindow()
    components = ConsumerComponents()
    poller = SchedulePoller(
        Path(cli), root, Path(source), components, window,
        hc=hc, integration_refs=refs, fetch_remote=fetch_remote,
        preflight=components,
    )
    if args.relaunch:
        result = poller.relaunch()
        return 0 if result == 'Current' else 1
    if args.watch:
        return watch_linux(poller.trigger, root)
    poller.trigger(args.trigger)
    if poller.state == 'Incompatible':
        print(poller.status, file=sys.stderr)
        return 2
    return 0


if __name__ == '__main__':
    sys.exit(main())
