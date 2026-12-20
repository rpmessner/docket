"""Herdr exec transport for the updater."""
import base64
import json
import subprocess


class DesktopUnreachable(Exception):
    """Desktop offline, Herdr route unavailable, or source fetch unreachable."""


class MalformedReceipt(Exception):
    """Malformed desktop reply, desktop identity mismatch, or unverified revision."""


def exec_json(hc, command, *, timeout, desktop=None, input_text=None):
    """Run hc exec and return its JSON reply with stdout and stderr as bytes."""
    args = [hc, 'exec']
    if desktop is not None:
        args.extend(['--on', desktop])
    if input_text is not None:
        args.append('-i')
    args.extend(['--json', '--timeout', str(timeout), '--', *command])
    proc = subprocess.run(args, input=None if input_text is None else input_text.encode('utf-8'),
                          capture_output=True, timeout=timeout + 5, check=True)
    try:
        reply = json.loads(proc.stdout)
    except (UnicodeDecodeError, json.JSONDecodeError) as error:
        raise MalformedReceipt('invalid herdr exec json') from error
    if (not isinstance(reply, dict)
            or 'code' not in reply
            or (reply['code'] is not None and type(reply['code']) is not int)
            or type(reply.get('timed_out')) is not bool
            or type(reply.get('truncated')) is not bool
            or not isinstance(reply.get('stdout'), str)
            or not isinstance(reply.get('stderr'), str)):
        raise MalformedReceipt('invalid herdr exec reply')
    for stream in ('stdout', 'stderr'):
        try:
            reply[stream] = base64.b64decode(reply[stream], validate=True)
        except ValueError as error:
            raise MalformedReceipt(f'invalid herdr exec {stream} encoding') from error
    return reply
