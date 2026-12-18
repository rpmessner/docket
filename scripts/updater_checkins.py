"""Outbound check-in reporting and local pending-failure persistence for enrolled viewers.

Sends only minimal sanitized status (enrolled alias, derived enrollment ID, attempt ID,
generation, target and running SHAs, UTC timestamp, window open/closed state, and bounded
stage/error code) over the existing viewer-to-desktop Herdr route. Never includes logs,
host details, paths, or work data.
"""
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import uuid

from enrollment import consent_lock, read, valid_desktop, validate, write


STAGES = frozenset({'current', 'building', 'ready', 'failed'})
ERROR_CODES = frozenset({
    'check',
    'build',
    'verify',
    'activate',
    'relaunch',
    'rollback',
    'waiting_fork',
    'waiting_hook',
    'incompatible',
})
MAX_PENDING = 32
_SHA_RE = re.compile(r'^[0-9a-f]{40}$')
_HEX32_RE = re.compile(r'^[0-9a-f]{32}$')
_TOKEN_RE = re.compile(r'^[A-Za-z0-9._-]{1,64}$')
_TS_RE = re.compile(r'^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d{1,9})?(?:Z|[+-]\d{2}:\d{2})$')


def valid_alias(alias):
    return (isinstance(alias, str)
            and bool(_TOKEN_RE.fullmatch(alias))
            and not alias.startswith('-')
            and not alias.startswith('.'))


def valid_sha(sha):
    return isinstance(sha, str) and sha != '0' * 40 and bool(_SHA_RE.fullmatch(sha))


def enrollment_id(token):
    if not isinstance(token, str) or not _HEX32_RE.fullmatch(token):
        raise ValueError('invalid enrollment token')
    return hashlib.sha256(f'checkin:{token}'.encode('utf-8')).hexdigest()[:32]


def utc_now():
    return datetime.now(timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')


def validate_report(report):
    if not isinstance(report, dict):
        raise ValueError('check-in report must be a dict')
    allowed = {
        'version', 'alias', 'enrollment_id', 'attempt_id', 'generation',
        'target_sha', 'running_sha', 'observed_at', 'window_open', 'stage',
    }
    if report.get('stage') == 'failed':
        allowed.add('error_code')
    if set(report.keys()) != allowed:
        raise ValueError('unexpected or missing check-in report fields')
    if type(report['version']) is not int or report['version'] != 1:
        raise ValueError('unsupported check-in report version')
    if not valid_alias(report['alias']):
        raise ValueError('invalid machine alias')
    if not isinstance(report['enrollment_id'], str) or not _HEX32_RE.fullmatch(report['enrollment_id']):
        raise ValueError('invalid enrollment_id')
    if not isinstance(report['attempt_id'], str) or not _TOKEN_RE.fullmatch(report['attempt_id']):
        raise ValueError('invalid attempt_id')
    if type(report['generation']) is not int or not 0 < report['generation'] < 2**64:
        raise ValueError('invalid generation')
    if not valid_sha(report['target_sha']) or not valid_sha(report['running_sha']):
        raise ValueError('invalid revision SHA')
    if not isinstance(report['observed_at'], str) or not _TS_RE.fullmatch(report['observed_at']):
        raise ValueError('invalid observed_at timestamp')
    if type(report['window_open']) is not bool:
        raise ValueError('invalid window_open flag')
    if report['stage'] not in STAGES:
        raise ValueError('invalid check-in stage')
    if report['stage'] == 'failed':
        if report['error_code'] not in ERROR_CODES:
            raise ValueError('invalid error_code')
    return report


def build_report(*, alias, enrollment_id, generation, target_sha, running_sha,
                 window_open, stage, error_code=None, observed_at=None, attempt_id=None):
    report = {
        'version': 1,
        'alias': alias,
        'enrollment_id': enrollment_id,
        'attempt_id': uuid.uuid4().hex if attempt_id is None else attempt_id,
        'generation': generation,
        'target_sha': target_sha,
        'running_sha': running_sha,
        'observed_at': utc_now() if observed_at is None else observed_at,
        'window_open': window_open,
        'stage': stage,
    }
    if stage == 'failed':
        report['error_code'] = error_code
    elif error_code is not None:
        raise ValueError('error_code is only allowed for failed stage')
    return validate_report(report)


def classify_worker_outcome(worker_state, failure=None, blocker=None):
    if blocker == 'Fork':
        return 'failed', 'waiting_fork'
    if blocker == 'Hook':
        return 'failed', 'waiting_hook'
    if failure is not None:
        failed_state, _error = failure
        mapping = {
            'Checking': 'check',
            'Building': 'build',
            'Ready': 'verify',
            'Activating': 'activate',
        }
        return 'failed', mapping.get(failed_state, 'check')
    if worker_state == 'Current':
        return 'current', None
    if worker_state == 'Building':
        return 'building', None
    if worker_state == 'Ready':
        return 'ready', None
    return 'failed', 'check'


class PendingReports:
    """Private 0600 queue persisting unsent failure reports across offline periods."""

    def __init__(self, root):
        self.root = Path(root)
        self.path = self.root / 'pending-reports.json'

    def _read_unlocked(self):
        validate(self.root)
        if self.path.is_symlink():
            raise ValueError('redirected pending reports')
        if not self.path.exists():
            return []
        if not self.path.is_file():
            raise ValueError('expected regular pending reports file')
        stat = self.path.stat()
        if stat.st_mode & 0o077 or stat.st_uid != os.getuid():
            raise ValueError('unsafe pending reports permissions')
        data = read(self.path)
        if (not isinstance(data, dict) or data.get('version') != 1
                or not isinstance(data.get('unsent_reports'), list)):
            raise ValueError('invalid pending reports file')
        reports = data['unsent_reports']
        for item in reports:
            validate_report(item)
        return list(reports)

    def _write_unlocked(self, reports):
        validate(self.root)
        if self.path.is_symlink():
            raise ValueError('redirected pending reports')
        write(self.path, {'version': 1, 'unsent_reports': reports[-MAX_PENDING:]})

    def load(self):
        if not self.root.exists():
            return []
        return self._read_unlocked()

    def enqueue(self, report):
        validate_report(report)
        with consent_lock(self.root):
            reports = self._read_unlocked()
            key = (report['enrollment_id'], report['attempt_id'])
            if not any((r['enrollment_id'], r['attempt_id']) == key for r in reports):
                reports.append(report)
            self._write_unlocked(reports)

    def flush(self, desktop, sender):
        from updater_schedule import DesktopUnreachable
        if not self.root.exists():
            return 0
        with consent_lock(self.root):
            reports = self._read_unlocked()
            if not reports:
                return 0
            sent = 0
            remaining = []
            offline = False
            for item in reports:
                if offline:
                    remaining.append(item)
                    continue
                try:
                    sender(desktop, item)
                except DesktopUnreachable:
                    offline = True
                    remaining.append(item)
                else:
                    sent += 1
            if sent:
                self._write_unlocked(remaining)
            return sent

    def deliver(self, desktop, report, sender):
        from updater_schedule import DesktopUnreachable
        validate_report(report)
        try:
            sender(desktop, report)
        except DesktopUnreachable:
            if report['stage'] == 'failed':
                self.enqueue(report)
            return False
        self.flush(desktop, sender)
        return True


def send_desktop_checkin(desktop, report, *, hc='hc', timeout=15):
    from updater_schedule import DesktopUnreachable, MalformedReceipt
    if not valid_desktop(desktop):
        raise MalformedReceipt('invalid pinned desktop')
    validate_report(report)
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
        proc = subprocess.run(
            [hc, 'exec', '--on', desktop['name'], '--json', '--timeout', str(timeout),
             '--', 'docket', 'updater', 'check-in', '--json'],
            input=json.dumps(report),
            text=True, capture_output=True, timeout=timeout + 5, check=True,
        )
        reply = json.loads(proc.stdout)
    except (OSError, subprocess.SubprocessError, json.JSONDecodeError) as error:
        raise DesktopUnreachable('herdr exec check-in failed') from error
    if (not isinstance(reply, dict)
            or type(reply.get('code')) is not int
            or type(reply.get('timed_out')) is not bool
            or type(reply.get('truncated')) is not bool
            or not isinstance(reply.get('stdout'), str)
            or not isinstance(reply.get('stderr'), str)):
        raise DesktopUnreachable('invalid herdr exec reply')
    if reply['timed_out'] or reply['truncated'] or reply.get('signal') is not None or reply['code'] != 0:
        raise DesktopUnreachable('desktop check-in rejected or unavailable')
    try:
        ack = json.loads(reply['stdout'])
    except json.JSONDecodeError as error:
        raise DesktopUnreachable('invalid check-in ack json') from error
    if not isinstance(ack, dict) or ack.get('version') != 1:
        raise DesktopUnreachable('incompatible check-in ack')
    return ack
