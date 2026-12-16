"""Judge CLI snapshots and capture-phase trace lines without a display."""

import json


def visit(state):
    return (state['screen'], state['tickets'], state['history_position'],
            state['history_length'], state.get('repo'), state.get('selection'))


def control_result(pids, before, reply, after, events):
    # Pairs are ordered target first, then the window that must not move.
    if (reply['pid'] != pids[0] or any(
            (target['pid'], peer['pid']) != pids for target, peer in (before, after))):
        return 'pid'
    if visit(before[1]) != visit(after[1]):
        return 'peer'
    if before[0]['tickets'] == 'Graph' or any(
            s['tickets'] != 'Graph' for s in (reply, after[0])):
        return 'graph'
    records = events.splitlines()
    if not records or any(json.loads(line)['pid'] != pids[0] for line in records):
        return 'events'
    return 'ok'


# Wire tab names, not labels. Board is Dashboard.
TRAVEL = {
    'back1': ('Back', 'List', 'Timeline', -1),
    'back2': ('Back', 'Timeline', 'Dashboard', -1),
    'back3': ('Back', 'Dashboard', 'Dashboard', 0),
    'forward1': ('Forward', 'Dashboard', 'Timeline', 1),
    'forward2': ('Forward', 'Timeline', 'List', 1),
}


def gesture(lines):
    events = [line.split()[2:] for line in lines if line.startswith('docket gesture: ')]
    downs = [e[1] for e in events if e[:1] == ['down']]
    signal = 'scroll' if any(e[:1] == ['scroll'] for e in events) else 'none'
    if downs:
        return downs[0].lower() if len(downs) == 1 else 'multi'
    return signal


def swipe_result(name, lines, before, after):
    signal = gesture(lines)
    delta = after['history_position'] - before['history_position']
    if name in TRAVEL:
        direction, start, end, distance = TRAVEL[name]
        if (signal == direction.lower() and delta == distance and before['tickets'] == start
                and after['tickets'] == end and before['history_length'] == after['history_length']
                and (name != 'back3' or before['history_position'] == 0)):
            return 'ok'
    elif signal in ('none', 'scroll') and visit(before) == visit(after):
        if name == 'graph' and before['tickets'] != 'Graph':
            return 'setup'
        if name in ('graph', 'strip'):
            return 'ok' if signal == 'scroll' else signal
        if before['tickets'] == 'List' and before['history_position'] > 0:
            return 'ok'
        return 'setup'
    if signal in ('none', 'scroll') and visit(before) == visit(after):
        return signal
    return f'{signal}/{delta:+d}'
