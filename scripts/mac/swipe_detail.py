"""Summarize delivery, not whether a gesture should navigate."""

from itertools import groupby
from math import isfinite
import re

from checks import visit


def phases(values):
    runs = ''.join(key for key, _ in groupby(values) if key != '-')
    return runs if len(runs) <= 8 else runs[:7] + '*'


def judge(name, lines, before, after, back_sign=None):
    """One row: setting/inversion, native/GPUI+momentum, peak:net X, net Y,
    direct motion reaching window bubble / captured, history position change.
    """
    samples = []
    bubbled = set()
    for line in lines:
        if not line.startswith('docket gesture: '):
            continue
        fields = line.split()[2:-1]  # omit prefix and timestamp
        if fields[:1] == ['native']:
            if len(fields) != 6:
                reason = fields[1] if fields[1:] in (['absent'], ['lines']) else 'invalid'
                return f'{name} {reason}', reason, None
            _, code, dx, dy, enabled, inverted = fields
            x, y = float(dx), float(dy)
            if not (re.fullmatch(r'[PBSCEX?-][SMEX][PBSCEX?-]', code)
                    and isfinite(x) and isfinite(y)):
                return f'{name} invalid', 'invalid', None
            samples.append((code, x, y, enabled + inverted))
        elif fields == ['bubble'] and samples:
            bubbled.add(len(samples) - 1)
        elif fields[:1] in (['down'], ['pinch']):
            return f'{name} {fields[0]}', 'mixed', None
    if not samples:
        return f'{name} none', 'none', None

    flags = {s[3] for s in samples}
    setting = flags.pop() if len(flags) == 1 else '??'
    native, touch, momentum = (phases(s[0][i] for s in samples) for i in range(3))
    total = peak = vertical = count = passed = 0
    signs = set()
    for i, (code, x, y, _) in enumerate(samples):
        # With no current NSEvent report all GPUI motion, including any tail.
        if code[2] not in '-?' or not (x or y):
            continue
        total += x
        vertical += y
        if abs(total) > abs(peak):
            peak = total
        if x:
            signs.add(x > 0)
        count += 1
        passed += i in bubbled
    delta = after['history_position'] - before['history_position']
    row = (f'{name} {setting} {native or "-"}/{touch or "-"}+{momentum or "-"} '
           f'x{peak:.0f}:{total:.0f} y{vertical:.0f} b{passed}/{count} h{delta:+d}')
    graph = name == 'graph'
    direct = ''.join(code[0] for code, *_ in samples if code[2] == '-')
    sign = (total > 0) - (total < 0)
    error = None
    if before['tickets'] != ('Graph' if graph else 'List'):
        error = 'setup'
    elif visit(before) != visit(after):
        error = 'visit'
    elif any(s[0][0] == '?' and s[0][2] == '?' for s in samples):
        error = 'absent'
    elif setting[0] != ('0' if name == 'off' else '1'):
        error = 'setting'
    elif not re.fullmatch(r'P?B[CS]*[EX]', direct) or not signs or '?' in momentum:
        error = 'phases'
    elif passed != (0 if graph else count):
        error = 'route'
    elif graph and not re.fullmatch(r'B[CS]*[EX]', momentum):
        error = 'momentum'
    elif name == 'reverse':
        if len(signs) != 2 and 'X' not in native:
            error = 'reversal'
    elif 'X' in native or abs(total) <= abs(vertical):
        error = 'incomplete'
    elif back_sign and name in ('forward', 'off') and (sign == back_sign) != (name == 'off'):
        error = 'direction'
    return row, error, sign
