"""Create a disposable Atlas checkout and isolated docket config. Prints scratch root."""
import json
import os
import subprocess
import tempfile
from datetime import datetime, timedelta, timezone
from pathlib import Path

root = Path(tempfile.mkdtemp(prefix='ans-'))
repo = root / 'atlas'
repo.mkdir()
for folder in ('run', 'state', 'config/docket', 'bin'):
    (root / folder).mkdir(parents=True, mode=0o700)
(root / 'config/docket/config.toml').write_text(f'repos = ["{repo}"]\n')
stub = root / 'bin/hc'
stub.write_text('#!/bin/sh\necho "$@" >> "$XDG_STATE_HOME/hc.log"\nexit 1\n')
stub.chmod(0o700)
os.environ.update(XDG_CONFIG_HOME=str(root / 'config'), XDG_STATE_HOME=str(root / 'state'),
                  XDG_RUNTIME_DIR=str(root / 'run'), PATH=f"{root}/bin:{os.environ['PATH']}")
os.environ.pop('HC_TERMINAL_ID', None)
subprocess.run(['git', 'init', '-q'], cwd=repo, check=True)


def docket(*args):
    return json.loads(subprocess.check_output(['docket', *args], cwd=repo))


docket('init', '--prefix', 'map')
(repo / 'questions').mkdir()
now = datetime.now(timezone.utc).replace(hour=22, minute=0, second=0, microsecond=0) - timedelta(days=1)


def question(i, date, target, title, ask, reply, other=None):
    key = f'map-q-{i:016x}'
    kind = 'choice' if other else 'confirm' if reply == 'Yes' else 'text'
    answer = {'pick': [reply]} if other else 'accept' if reply == 'Yes' else {'write': reply}
    at = date.strftime('%Y-%m-%dT%H:%M:%SZ')
    done = i >= 3
    header = dict(id=key, title=title, kind=kind, options=[reply, other] if other else [],
                  recommendation=reply, asked_by=None, status='answered' if done else 'open',
                  created=(date - timedelta(minutes=35)).strftime('%Y-%m-%dT%H:%M:%SZ'),
                  answered=at if done else None, answer=answer if done else None)
    header['pull' if target.startswith('https:') else 'ticket'] = target
    body = f'---\n{json.dumps(header, indent=2)}\n---\n\n{ask}\n\n## Evidence\n- {json.dumps(target)}\n\n## History\n'
    if done:
        body += '- ' + json.dumps(dict(at=at, action=answer)) + '\n'
    (repo / 'questions' / f'{key}.md').write_text(body)


for i, (title, ask) in enumerate([
    ('Publish the trail guide?', 'Release the new guide to beta readers?'),
    ('Keep offline tiles?', 'Keep downloaded maps after sign-out?'),
    ('Enable route sharing?', 'Allow read-only links for team members?'),
]):
    question(i, now - timedelta(minutes=i), docket('new', title)['id'], title, ask, 'Yes')

choices = [
    ('Default map layer', 'Terrain', 'Satellite'), ('Save draft routes?', 'Yes', None),
    ('Export file name', 'Use the trip name and date', None), ('Distance units', 'Kilometres', 'Miles'),
    ('Show elevation?', 'Yes', None), ('Cache limit', '500 MB', '1 GB'),
    ('Missing GPS signal', 'Keep the last known position', None), ('Share trail notes?', 'Yes', None),
    ('Route colours', 'By difficulty', 'By region'), ('Print scale', '1:25,000', '1:50,000'),
    ('Archive old tracks?', 'Yes', None), ('Waypoint labels', 'Use local names first', None),
    ('Pin shape', 'Circle', 'Flag'), ('Sync over mobile?', 'Yes', None),
    ('Import format', 'GPX', 'KML'), ('Trail closures', 'Show dates on the map', None),
    ('Include photos?', 'Yes', None), ('Sort nearby routes', 'Distance', 'Rating'),
    ('Compass orientation', 'North up', 'Heading up'), ('Keep raw coordinates?', 'Yes', None),
    ('New trip title', 'Start with the trailhead', None), ('Basemap source', 'OpenStreetMap', 'Local'),
    ('Map grid', 'UTM', 'Latitude'), ('Warn before deleting?', 'Yes', None),
]
for n in range(72):
    date = now - timedelta(days=n // 6 * 2, minutes=45 + n % 6 * 83)
    if n % 3 == 0:
        title, reply, other = choices[n // 3]
        ask = title if reply == 'Yes' else f'What should we use for {title.lower()} in the trail planner?'
        question(n + 3, date, docket('new', title)['id'], title, ask, reply, other)
    else:
        url = f'https://github.com/example/atlas/pull/{240 - n}'
        question(n + 3, date, url, 'Merge PR?', f'Merge atlas #{240 - n} after the checks pass?', 'Yes')
docket('check')
print(root)
