"""Keep native phase and X sign together; AppKit may take over after Began."""

from itertools import groupby
from math import isfinite
import re

from checks import visit


def sign(value):
    return '+' if value > 0 else '-' if value < 0 else ''


def runs(tokens):
    return ''.join(key for key, _ in groupby(tokens)) or 'none'


def tracker(events):
    # Physical phases describe the fingers. Later animation callbacks can have
    # no phase; only isComplete supplies the final page amount, including zero.
    previous = 0
    physical = []
    final = '?'
    for phase, amount, complete in events:
        if phase != '-':
            physical.append(phase + sign(amount - previous))
        previous = amount
        if complete:
            final = f'{amount:g}'
    return f'{runs(physical)}={final}'


def summarize(lines, before, after):
    native = []
    flags = set()
    tracks = {}
    error = None
    for line in lines:
        if not line.startswith('docket gesture: '):
            continue
        fields = line.split()[2:-1]  # omit timestamp
        try:
            if fields[:1] == ['native']:
                _, code, dx, _, enabled, inverted = fields
                flags.add(enabled + inverted)
                direct, _, momentum = code
                x = float(dx)
                if not re.fullmatch(r'[PBSCEX-][SMEX][PBSCEX-]', code) or not isfinite(x):
                    error = 'native'
                token = direct if direct != '-' or momentum == '-' else ''
                if momentum != '-':
                    token += 'm' + momentum
                native.append(token + sign(x))
            elif fields[:1] == ['track']:
                _, key = fields
                if not key.isdecimal() or key in tracks:
                    error = 'track'
                    continue
                native.append('@' + key)
                tracks[key] = []
            elif fields[:1] == ['progress']:
                _, key, phase, value, done = fields
                events = tracks[key]
                amount = float(value)
                if (not isfinite(amount) or not re.fullmatch(r'[PBSCEX-]', phase)
                        or done not in ('0', '1') or (events and events[-1][2])):
                    error = 'progress'
                events.append((phase, amount, done == '1'))
            elif fields[:1] not in (['scroll'], ['bubble']):
                error = 'unexpected'
        except (ValueError, KeyError):
            error = 'invalid'

    setting = flags.pop() if len(flags) == 1 else '??'
    results = ' '.join(f'{key}:{tracker(events)}' for key, events in tracks.items())
    row = f'{setting} {runs(native)} {results or "untracked"}'
    if before['tickets'] != 'List' or visit(before) != visit(after):
        error = 'visit'
    elif not error:
        if setting not in ('10', '11'):
            error = 'setting'
        elif not tracks:
            error = 'untracked'
        elif any(not events or not events[-1][2] for events in tracks.values()):
            error = 'pending'
    return row, error
