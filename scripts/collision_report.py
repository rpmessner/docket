#!/usr/bin/env python3
"""Offline, record-only collision pilot report."""
import argparse
import json
import math
import os
import re
import statistics
import subprocess
import tempfile
from collections import Counter, defaultdict
from dataclasses import dataclass, field, replace
from datetime import datetime, timedelta, timezone
from pathlib import Path


@dataclass(frozen=True)
class Project:
    prefix: str
    repo: str
    path: Path
    target: str


def instant(value):
    at = datetime.fromisoformat(value)
    if at.tzinfo is None:
        raise ValueError(f'timestamp requires an offset: {value}')
    return at.astimezone(timezone.utc)


PR_SUBJECT = re.compile(r'^Merge pull request #(\d+) from \S+?/(\S+)(?: |$)')
OID = re.compile(r'(?:[0-9a-f]{40}|[0-9a-f]{64})')
REPO_SLUG = r'[a-z0-9_-]+/(?!\.{1,2}(?:/|$))[a-z0-9_.-]+'
PULL_URL = re.compile(rf'https://github\.com/({REPO_SLUG})/pull/([1-9][0-9]*)')


def git(project, *args, env=None):
    return subprocess.run(
        ['git', '--no-lazy-fetch', '--no-replace-objects', '-C', str(project.path), *args],
        capture_output=True, text=True, errors='replace', env=env, check=False,
    )


def records(project, start, end, sends):
    if sends is None:
        return None, None
    matching_url = re.compile(rf'https://github\.com/{re.escape(project.repo)}/pull/\d+', re.I)
    conflicts = {}
    other = set()
    for row in sends:
        if not (matching_url.fullmatch(row['pull']) and row.get('conflicts_with')
                and start <= instant(row['at']) < end):
            continue
        key = (row['pull'].lower(), row['head'])
        if row['conflicts_with'] != project.target:
            other.add(key)
        elif key not in conflicts or instant(row['at']) < instant(conflicts[key]['at']):
            conflicts[key] = row
    return list(conflicts.values()), len(other)


def landed(project, start, end):
    ref = f'refs/remotes/origin/{project.target}'
    tip = git(project, 'rev-parse', '--verify', f'{ref}^{{commit}}')
    shallow = git(project, 'rev-parse', '--is-shallow-repository')
    if tip.returncode or shallow.returncode or shallow.stdout.strip() != 'false':
        return None, None, None, 'cached target is unavailable or history is shallow'
    tip = tip.stdout.strip()
    walk = git(project, 'log', '--first-parent', '--format=%H%x09%ct%x09%P%x09%s', tip)
    if walk.returncode:
        return tip, None, None, 'cannot read cached target history'
    base_commits = set()
    prs = {}
    for line in reversed(walk.stdout.splitlines()):
        commit, timestamp, parents, subject = line.split('\t', 3)
        match = PR_SUBJECT.match(subject)
        at = datetime.fromtimestamp(int(timestamp), timezone.utc)
        parents = parents.split()
        if match and len(parents) == 2 and start <= at < end:
            number, branch = match.groups()
            # A tip merge is a side-branch merge with a second parent already
            # on the landing target. This is a topology proxy, not a motive.
            side = git(project, 'log', '--first-parent', '--format=%P',
                       f'{parents[0]}..{parents[1]}')
            tip_merge = None if side.returncode else any(
                len(merge) == 2 and merge[1] in base_commits
                for merge in (row.split() for row in side.stdout.splitlines())
            )
            prs.setdefault(number, (branch, tip_merge))
        base_commits.add(commit)
    tip_at = walk.stdout.splitlines()[0].split('\t', 3)[1]
    return tip, datetime.fromtimestamp(int(tip_at), timezone.utc).isoformat(), prs, None


def merge_metrics(conflicts, other, tip, tip_at, prs, error):
    send_count = None if conflicts is None else len(conflicts)
    landed_count = None if prs is None else len(prs)
    tip_count = None
    if prs is not None and all(merged is not None for _, merged in prs.values()):
        tip_count = sum(merged for _, merged in prs.values())
    return {
        'conflict_send_backs': send_count,
        'distinct_sent_back_prs': None if conflicts is None else len({r['pull'].lower() for r in conflicts}),
        'conflict_heads_on_other_targets_excluded': other,
        'landed_prs': landed_count,
        'send_backs_per_100_landed': round(100 * send_count / landed_count, 2)
        if send_count is not None and landed_count else None,
        'landed_prs_with_tip_merge': tip_count,
        'tip_merge_share_percent': round(100 * tip_count / landed_count, 2)
        if tip_count is not None and landed_count else None,
        'cached_target_tip': tip,
        'cached_target_tip_commit_time': tip_at,
        'landed_data_missing': error,
    }


def observation(project, row):
    score = row.get('collision')
    if score and score.get('target') not in (None, {'repo': project.repo, 'branch': project.target}):
        return None
    return score


def verdict(score):
    return score['verdict']['kind'] if score else None


def job_rows(project, end, history):
    return sorted(
        (r for r in history if r['project'] == project.prefix and instant(r['at']) < end),
        key=lambda r: instant(r['at']),
    )


def decisions(row):
    return row['event'] == 'granted' or (row['event'] == 'started' and not row.get('continued'))


def observed_waits(project, rows):
    pending = {}
    sampled = []
    seconds = []
    censored = 0
    for row in rows:
        key = (row['ticket'], row['job'])
        score = observation(project, row)
        event = row['event']
        if key in pending and event in ('startable', 'left', 'lapsed'):
            pending.pop(key)
            censored += 1
        kind = verdict(score)
        unknown_blockers = score['verdict'].get('blockers') if kind == 'unknown_footprint' else None
        if key in pending and (kind == 'clear' or unknown_blockers == []):
            seconds.append((instant(row['at']) - instant(pending.pop(key)['at'])).total_seconds())
        if decisions(row) and (kind == 'exact_overlap' or unknown_blockers
                               or (kind == 'unavailable_roster' and score.get('target'))):
            pending.setdefault(key, row)
            if kind == 'exact_overlap':
                sampled.append(row)
    seconds.sort()
    return {
        'observed_clear': len(seconds),
        'censored': censored + len(pending),
        'median_seconds': statistics.median(seconds) if seconds else None,
        'p90_seconds': seconds[math.ceil(0.9 * len(seconds)) - 1] if seconds else None,
    }, sampled


def scoring_metrics(project, rows):
    totals = Counter()
    missing = Counter()
    unknown = 0
    for row in rows or ():
        score = observation(project, row)
        if decisions(row):
            totals['scored' if score else 'unscored', row['event']] += 1
        if not score:
            continue
        kind = verdict(score)
        totals['observation', kind] += 1
        if (kind in ('unknown_footprint', 'unavailable_roster')
                or score['verdict'].get('unknown') or score.get('footprint', {}).get('complete') is False):
            unknown += 1
            missing.update(score['verdict'].get('missing', ()))
    counts = {k: n for (category, k), n in totals.items() if category == 'observation'}
    waits, candidates = observed_waits(project, rows) if counts else (None, [])
    return {
        'verdict_observations': counts or None,
        **{f'{coverage}_{event}': totals[coverage, key] if rows is not None else None
           for coverage in ('scored', 'unscored')
           for event, key in (('grants', 'granted'), ('starts', 'started'))},
        'unknowns': {'observations': unknown, 'missing_roster_or_input_reasons': dict(missing)} if counts else None,
        'hypothetical_waits': waits,
        'idle_slot_time_with_other_eligible_work': None,
        'idle_slot_time_missing': 'no consecutive capacity snapshots for this project and target',
    }, candidates


def branch_ticket(project, branch):
    match = re.fullmatch(
        rf'[a-z]+/({re.escape(project.prefix)}-[a-z0-9]+(?:\.[1-9][0-9]*)*)-([a-z0-9._-]+)', branch,
    )
    if match and '..' not in match[2] and not match[2].startswith('-') and not match[2].endswith('-'):
        return match[1]
    return None


def pull_pins(project, end, history):
    target = {'repo': project.repo, 'branch': project.target}
    pins = []
    for row in history:
        mark = row.get('collision_roster')
        at = instant(row['at'])
        if not mark or mark['target'] != target or at >= end:
            continue
        observed_at = instant(mark.get('at', row['at']))
        for pull in mark.get('pulls') or ():
            pin = pull['pin']
            if (pin.get('isCrossRepository') or pin.get('baseRefName', project.target) != project.target
                    or pull.get('settlement')):
                continue
            ticket = branch_ticket(project, pin['headRefName'])
            if ticket:
                pins.append((observed_at, ticket, pin['url'].lower(), pin.get('headRefOid', '')))
    return sorted(pins)


def conflict_audit(project, start, conflicts, prs, pins, rows):
    if conflicts is None:
        return None
    links = defaultdict(set)
    for number, (branch, _) in (prs or {}).items():
        ticket = branch_ticket(project, branch)
        if ticket:
            links[f'https://github.com/{project.repo}/pull/{number}'].add(ticket)
    for _, ticket, url, _ in pins:
        links[url].add(ticket)
    first_start = {}
    for row in rows or ():
        if row['job'] == 'new' and row['event'] == 'started' and not row.get('continued'):
            first_start.setdefault(row['ticket'], row)
    reviewed = []
    for row in sorted(conflicts, key=lambda r: (instant(r['at']), r['pull'], r['head'])):
        matches = links[row['pull'].lower()]
        ticket = next(iter(matches)) if len(matches) == 1 else None
        began = first_start.get(ticket)
        score = None
        issue = None
        if rows is None:
            issue = 'wait history unavailable'
        elif not ticket:
            issue = 'missing or ambiguous PR-to-ticket link'
        elif not began or not start <= instant(began['at']) <= instant(row['at']):
            issue = 'no initial start in this period before send-back'
        else:
            score = observation(project, began)
            if not score:
                issue = 'no score for this target at initial start'
        reviewed.append({
            'pull': row['pull'], 'head': row['head'], 'sent_back_at': row['at'], 'ticket': ticket,
            'start_at': began['at'] if began else None, 'start_verdict': verdict(score),
            'start_tip': score.get('tip') if score else None,
            'start_roster_at': score.get('roster_at') if score else None,
            'start_verdict_detail': score['verdict'] if score else None,
            'missing': issue,
        })
    classified = Counter(r['start_verdict'] for r in reviewed)
    comparable = classified['clear'] + classified['exact_overlap']
    return {
        'observed_misses': classified['clear'] if comparable else None,
        'exact_overlap_at_start': classified['exact_overlap'] if comparable else None,
        'unknown_outcomes': len(reviewed) - comparable,
        'records': reviewed,
    }


def trial_merge(project, tip, blocker, candidate):
    if not all(oid and OID.fullmatch(oid) for oid in (tip, blocker, candidate)):
        return 'missing_recorded_head_or_tip'
    objects = git(project, 'rev-parse', '--path-format=absolute', '--git-path', 'objects')
    fmt = git(project, 'rev-parse', '--show-object-format')
    if objects.returncode or fmt.returncode:
        return 'objects_unavailable'
    with tempfile.TemporaryDirectory(prefix='collision-trial-') as scratch:
        project = replace(project, path=Path(scratch))
        env = {key: value for key, value in os.environ.items() if not key.startswith('GIT_')}
        env.update(GIT_CONFIG_NOSYSTEM='1', GIT_CONFIG_GLOBAL=os.devnull, GIT_ATTR_NOSYSTEM='1',
                   GIT_AUTHOR_NAME='Collision trial', GIT_AUTHOR_EMAIL='trial@example.invalid',
                   GIT_COMMITTER_NAME='Collision trial', GIT_COMMITTER_EMAIL='trial@example.invalid')
        if git(project, 'init', '--bare', '--template=', f'--object-format={fmt.stdout.strip()}', env=env).returncode:
            return 'objects_or_trial_unavailable'
        (project.path / 'objects/info/alternates').write_text(objects.stdout, encoding='utf-8')

        def merge(left, right):
            return git(project, 'merge-tree', '--write-tree', '--no-messages', left, right, env=env)

        baseline = merge(tip, candidate)
        if baseline.returncode == 1:
            return 'candidate_already_conflicts_with_tip'
        added = merge(tip, blocker)
        if added.returncode == 1:
            return 'blocker_already_conflicts_with_tip'
        if baseline.returncode or added.returncode:
            return 'objects_or_trial_unavailable'
        synthetic = git(project, '-c', 'commit.gpgSign=false', 'commit-tree', added.stdout.strip(),
                        '-p', tip, '-p', blocker, '-m', 'Counterfactual blocker landing', env=env)
        if synthetic.returncode:
            return 'objects_or_trial_unavailable'
        trial = merge(synthetic.stdout.strip(), candidate)
        return {0: 'clean_after_blocker', 1: 'conflict_after_blocker'}.get(
            trial.returncode, 'objects_or_trial_unavailable',
        )


def publication_pin(project, stage):
    pull, sep, head = stage.get('evidence', '').partition(' at ')
    pull = pull.lower()
    match = PULL_URL.fullmatch(pull)
    if not (sep and match and match[1] == project.repo and OID.fullmatch(head)):
        raise ValueError('invalid publication evidence for this repo')
    pin = stage.get('pull_pin')
    target, base = None, None
    if pin is not None:
        if (pin['pull'].lower(), pin['head']) != (pull, head):
            raise ValueError('publication pin disagrees with stage evidence')
        if not isinstance(pin['target'], str) or not pin['target'] or not OID.fullmatch(pin['base']):
            raise ValueError('invalid base pin')
        target, base = pin['target'], pin['base']
    return {'at': stage['at'], 'pull': pull, 'head': head, 'target': target, 'base': base}


def loop_launches(project, path, end):
    ticket = path.parent.name
    if not re.fullmatch(rf'{re.escape(project.prefix)}-[a-z0-9]+(?:\.[1-9][0-9]*)*', ticket):
        return [], 0
    lines = path.read_text(encoding='utf-8').splitlines()
    if not lines or lines[0] != f'# Loop: {ticket}':
        return [], 0
    branch = next((text.removeprefix('- Branch: ') for text in lines if text.startswith('- Branch: ')), None)
    launches = []
    malformed = 0
    for text in lines:
        if not text.startswith('- Stage log: '):
            continue
        try:
            stage = json.loads(text.removeprefix('- Stage log: '))
            at = instant(stage['at'])
            if stage['kind'] != 'stage' or at >= end:
                continue
            edge = (stage.get('from'), stage.get('to'))
            if (edge in (('prepare', 'build'), ('prepare', 'design'), ('design', 'build'), ('design', 'design'))
                    and (terminal := re.fullmatch(r'terminal (t[a-z0-9]+)(?: continued on \S+)?',
                                                  stage.get('evidence', '')))):
                launches.append({'ticket': ticket, 'branch': branch, 'launched_at': stage['at'],
                                 'stage': edge[1], 'terminal': terminal[1], 'publications': [],
                                 'incomplete': False, 'abandoned': False})
            elif launches:
                if edge == ('publish', 'merge-approval'):
                    launches[-1]['publications'].append(publication_pin(project, stage))
                elif (edge[1] == 'end' and stage.get('reason') == 'retired without a pull request'
                      and stage.get('evidence', '').startswith('retire --')):
                    launches[-1]['abandoned'] = True
        except (AttributeError, KeyError, TypeError, ValueError):
            malformed += 1
            if launches:
                launches[-1]['incomplete'] = True
    return launches, malformed


def pin_refs(pin):
    return pin['head'], pin['target'], pin['base']


def join_launches(project, start, end, observations, prediction_tickets):
    by_pull = defaultdict(list)
    for pin in observations:
        if instant(pin['at']) < end:
            by_pull[pin['pull']].append(pin)
    local = {}

    def availability(pin):
        for oid in (pin['head'], pin['base']):
            if oid and oid not in local:
                result = git(project, 'cat-file', '-t', oid)
                local[oid] = result.returncode == 0 and result.stdout.strip() == 'commit'
        return dict(pin, head_local=local[pin['head']], base_local=local.get(pin['base']))

    joined = []
    problems = []
    for path in sorted(project.path.glob('builds/*/loop.md')):
        try:
            launches, malformed = loop_launches(project, path, end)
        except (OSError, UnicodeError) as error:
            problems.append(f'{path}: {error}')
            continue
        if malformed:
            problems.append(f'{path}: {malformed} malformed stage lines skipped')
        for index, launch in enumerate(launches):
            began = instant(launch['launched_at'])
            until = instant(launches[index + 1]['launched_at']) if index + 1 < len(launches) else end
            if began < until and until > start and (began >= start or launch['ticket'] in prediction_tickets):
                joined.append(join_launch(launch, until, by_pull, availability))
    return joined, problems


def join_launch(launch, until, by_pull, availability):
    publications = launch.pop('publications')
    incomplete = launch.pop('incomplete')
    abandoned = launch.pop('abandoned')
    status = ('publication_record_unavailable' if incomplete
              else 'never_published' if abandoned else 'not_published_by_cutoff')
    publication, moves = None, []
    if publications and not incomplete:
        first = publications[0]
        if any(pin['pull'] != first['pull'] for pin in publications):
            status = 'ambiguous_publication'
        else:
            status = 'published' if first['base'] else 'publication_base_unknown'
            publication = availability(first)
            previous = first
            later = [*publications[1:], *by_pull[first['pull']]]
            for pin in sorted(later, key=lambda pin: instant(pin['at'])):
                at = instant(pin['at'])
                if not instant(first['at']) <= at < until or pin_refs(pin) == pin_refs(previous):
                    continue
                if pin['base'] is None and pin['head'] == previous['head']:
                    continue  # An older republish with no pin does not prove a base move.
                moves.append(availability(pin))
                previous = pin
    return dict(launch, status=status, publication=publication, moves=moves)


def launch_for_prediction(row, launches, resets):
    turn = row.get('terminal_turn')
    terminal = turn.get('address') if isinstance(turn, dict) else None
    stage = 'design' if row['job'] == 'design_round' else 'build'
    matches = [launch for launch in launches if launch['stage'] == stage
               and (not terminal or row['event'] != 'started' or launch['terminal'] == terminal)]
    if len(matches) != 1:
        return None
    launch = matches[0]
    if row['event'] == 'granted':
        at, began = instant(row['at']), instant(launch['launched_at'])
        if any(at < reset <= began for reset in resets):
            return None
        if row['job'] in ('new', 'after_pick', 'design_round') and at > began:
            return None
    return launch


def trial_candidate(project, row, pins, publication, moves, allow_roster):
    at = instant(row['at'])
    if publication:
        joined = (publication, *moves)
        candidate = next((pin for pin in joined
                          if pin['target'] == project.target and instant(pin['at']) >= at), None)
        if candidate:
            return candidate, 'launch_join'
        if publication['base'] is not None or moves:
            return None, None
    if allow_roster or publication:
        later = [pin for pin in pins if pin[1] == row['ticket'] and pin[0] >= at and OID.fullmatch(pin[3])
                 and (not publication or (pin[2] == publication['pull'] and pin[0] >= instant(publication['at'])))]
        if len({pin[2] for pin in later}) == 1:
            pinned, _, url, head = later[0]
            return dict(pull=url, head=head, at=pinned.isoformat(), base=None), 'capacity_roster'
    return None, None


def trial_sample(project, episodes, pins, launches, rows):
    # Earliest observed launch prediction per pair, at most five trials per project.
    seen = set()
    no_pin = 0
    pairs = []
    eligible = 0
    not_published = 0
    by_ticket = defaultdict(list)
    for launch in launches:
        by_ticket[launch['ticket']].append(launch)
    resets = defaultdict(list)
    for row in rows or ():
        if row['event'] in ('startable', 'left', 'lapsed'):
            resets[row['ticket'], row['job']].append(instant(row['at']))
    for row in episodes:
        score = row['collision']
        ticket = row['ticket']
        matches = by_ticket[ticket]
        launch = launch_for_prediction(row, matches, resets[ticket, row['job']])
        publication = launch['publication'] if launch else None
        moves = launch['moves'] if launch else ()
        candidate, source = trial_candidate(project, row, pins, publication, moves, not matches)
        for blocker in score['verdict'].get('blockers', ()):
            key = (ticket, launch['launched_at'] if launch else None, blocker['source'], blocker.get('head'))
            if key in seen:
                continue
            seen.add(key)
            if launch and launch['status'] in ('not_published_by_cutoff', 'never_published'):
                not_published += 1
                continue
            if not candidate:
                no_pin += 1
                continue
            eligible += 1
            if len(pairs) >= 5:
                continue
            tip, other = score.get('tip'), blocker.get('head')
            pairs.append({'ticket': ticket, 'prediction_at': row['at'], 'candidate_pr': candidate['pull'],
                          'candidate_head': candidate['head'], 'candidate_base': candidate['base'],
                          'candidate_pin_at': candidate['at'], 'candidate_pin_source': source,
                          'launch_at': launch['launched_at'] if launch else None,
                          'blocker': blocker['source'], 'blocker_head': other,
                          'predicted_paths': blocker.get('paths'), 'pilot_tip': tip,
                          'result': trial_merge(project, tip, other, candidate['head'])})
    return {'pair_predictions': len(seen), 'pairs_without_later_candidate_pin': no_pin,
            'pairs_not_published_by_cutoff': not_published,
            'pinned_pairs_not_sampled': eligible - len(pairs), 'pairs': pairs}


def project_report(project, start, end, history, sends, *, observations=()):
    conflicts, other = records(project, start, end, sends)
    tip, tip_at, prs, error = landed(project, start, end)
    rows = None if history is None else job_rows(project, end, history)
    within = None if rows is None else [r for r in rows if instant(r['at']) >= start]
    scoring, episodes = scoring_metrics(project, within)
    pins = pull_pins(project, end, history or ())
    launches, problems = join_launches(project, start, end, observations, {row['ticket'] for row in episodes})
    return {'merges': merge_metrics(conflicts, other, tip, tip_at, prs, error),
            'scoring': scoring, 'conflict_audit': conflict_audit(project, start, conflicts, prs, pins, rows),
            'launches': launches, 'launch_record_problems': problems,
            'trial_merge_sample': trial_sample(project, episodes, pins, launches, rows)
            if scoring['verdict_observations'] else None}


def first_scored_grant(project, history, start, end):
    if history is not None:
        for row in job_rows(project, end, history):
            at = instant(row['at'])
            if row['event'] == 'granted' and at >= start and observation(project, row):
                return at
    return None


def read_history(path):
    with path.open(encoding='utf-8') as file:
        rows = []
        malformed = 0
        for text in file:
            if not text.strip():
                continue
            try:
                row = json.loads(text)
                instant(row['at'])
                for key in ('event', 'project', 'ticket', 'job'):
                    if not isinstance(row[key], str):
                        raise ValueError(f'invalid {key}')
                score = row.get('collision')
                if score is not None:
                    if verdict(score) not in ('clear', 'exact_overlap', 'unknown_footprint', 'unavailable_roster'):
                        raise ValueError('unknown collision verdict')
                    for key in ('blockers', 'missing', 'unknown'):
                        if key in score['verdict'] and not isinstance(score['verdict'][key], list):
                            raise ValueError(f'invalid {key} in collision verdict')
                mark = row.get('collision_roster')
                if mark is not None:
                    instant(mark['at'])
                    for pull in mark['pulls'] or ():
                        for key in ('url', 'headRefName'):
                            if not isinstance(pull['pin'][key], str):
                                raise ValueError(f'invalid roster pin {key}')
                rows.append(row)
            except (AttributeError, KeyError, TypeError, ValueError):
                malformed += 1
    return rows, malformed


# Window polls nominally every 3 s. Do not bridge more than one missed poll.
CAPACITY_GAP = timedelta(seconds=6)
READY_BUT_WAITING = {'project_cap', 'no_free_slot', 'lending_off'}


@dataclass(frozen=True)
class CapacityRead:
    at: datetime
    targets: dict
    waiting: Counter
    free: int
    alternate_free: int | None
    displaced: set
    replacements: set


def capacity_run(text, day, version):
    if version == 1:
        row = json.loads(text)
        at, deltas = instant(row['at']), ()
    else:
        timestamp, payload, codes = text.rstrip('\n').split('\t')
        row = json.loads(payload)
        at = instant(timestamp)
        if any(code not in '0123456' for code in codes):
            raise ValueError('invalid capacity read delta')
        deltas = tuple(map(int, codes))
    if row['version'] != version:
        raise ValueError('unsupported capacity snapshot version')
    if at.date() != day or (at + timedelta(seconds=sum(deltas))).date() != day:
        raise ValueError('wrong capacity snapshot day')
    projects = {p['project']: p['target'] for p in row['projects']}
    waiting = Counter(c['project'] for c in row['candidates'] if c['exclusion'] in READY_BUT_WAITING)
    alternate = row['counterfactual']
    actual_ids = {(g['project'], g['ticket']) for g in row['grants']}
    alternate_ids = actual_ids if alternate is None else {(g['project'], g['ticket']) for g in alternate['grants']}
    free, alternate_free = row['free_after'], None if alternate is None else alternate['free_after']
    counts = (free,) if alternate is None else (free, alternate_free)
    if any(type(n) is not int or n < 0 for n in counts):
        raise ValueError('invalid free slot count')
    if not all(isinstance(p, str) and isinstance(t, str) for p, t in actual_ids | alternate_ids):
        raise ValueError('invalid grant identity')
    return CapacityRead(at, projects, waiting, free, alternate_free,
                        actual_ids - alternate_ids, alternate_ids - actual_ids), deltas


def capacity_rows(data, start, end, problems):
    """Stream just the UTC days that can bracket this report window."""
    start, end = start - CAPACITY_GAP, end + CAPACITY_GAP
    day = start.date()
    skipped = 0
    while day <= end.date():
        for version, suffix in ((1, 'jsonl'), (2, 'runs')):
            path = data / 'wait-capacity' / f'{day.isoformat()}.{suffix}'
            try:
                with path.open(encoding='utf-8', errors='replace') as file:
                    for text in file:
                        try:
                            row, deltas = capacity_run(text, day, version)
                            at = row.at
                            if start <= at <= end:
                                yield row
                            for seconds in deltas:
                                at += timedelta(seconds=seconds)
                                if at > end:
                                    break
                                if at >= start:
                                    yield replace(row, at=at)
                        except (AttributeError, KeyError, TypeError, ValueError, OverflowError):
                            skipped += 1
                            yield None  # A damaged/unknown row breaks the interval.
            except FileNotFoundError:
                pass  # The cadence bound prevents bridging a missing day.
            except OSError as error:
                problems.append(f'capacity snapshots unavailable for {day}: {error}')
                yield None
        day += timedelta(days=1)
    if skipped:
        problems.append(f'{skipped} malformed or unsupported capacity snapshots skipped')


@dataclass
class CapacityTotals:
    target: dict
    start: datetime
    end: datetime
    covered: float = 0
    idle: float = 0
    more_idle: float = 0
    reads: int = 0
    idle_reads: int = 0
    alternate_reads: int = 0
    alternate_covered: float = 0
    displaced: Counter = field(default_factory=Counter)
    replacements: Counter = field(default_factory=Counter)


def add_capacity_metrics(projects, data, problems):
    totals = {
        prefix: CapacityTotals({'repo': p['repo'], 'branch': p['target']},
                               instant(p['window_start']), instant(p['window_end_exclusive']))
        for prefix, p in projects.items() if p['scoring'] is not None
    }
    if not totals:
        return
    previous = high_water = None
    for row in capacity_rows(data, min(t.start for t in totals.values()),
                             max(t.end for t in totals.values()), problems):
        if row is None or (high_water is not None and row.at < high_water):
            previous = None
            continue
        high_water = row.at
        for prefix, t in totals.items():
            if row.targets.get(prefix) != t.target:
                continue
            if t.start <= row.at < t.end:
                t.reads += 1
                t.idle_reads += bool(row.free and row.waiting[prefix])
                if row.alternate_free is not None:
                    t.alternate_reads += 1
                    t.displaced.update(ticket for project, ticket in row.displaced if project == prefix)
                    t.replacements.update(ticket for project, ticket in row.replacements if project == prefix)
            if (previous is None or previous.targets.get(prefix) != t.target
                    or not timedelta(0) < row.at - previous.at <= CAPACITY_GAP):
                continue
            seconds = max(0, (min(row.at, t.end) - max(previous.at, t.start)).total_seconds())
            t.covered += seconds
            t.idle += min(previous.free, previous.waiting[prefix]) * seconds
            if row.alternate_free is not None and previous.alternate_free is not None:
                t.alternate_covered += seconds
                if any(project == prefix for project, _ in previous.displaced):
                    t.more_idle += max(0, previous.alternate_free - previous.free) * seconds
        previous = row
    for prefix, t in totals.items():
        scoring = projects[prefix]['scoring']
        if t.reads or t.covered:
            scoring['idle_slot_time_with_other_eligible_work'] = {
                'reads': t.reads, 'idle_reads': t.idle_reads,
                'slot_seconds': t.idle if t.covered else None, 'covered_seconds': t.covered,
            }
        if t.covered:
            scoring['idle_slot_time_missing'] = None
        scoring['capacity_counterfactual'] = {
            'reads': t.alternate_reads,
            'covered_seconds': t.alternate_covered,
            'displaced_grant_reads': dict(t.displaced),
            'replacement_grant_reads': dict(t.replacements),
            'additional_machine_idle_slot_seconds_on_displacement': t.more_idle if t.alternate_covered else None,
        } if t.alternate_reads or t.alternate_covered else None

def read_pull_observations(project, data):
    folder = data / 'pull-observations' / project.repo
    if not folder.is_dir():
        return [], [f'{project.prefix}: no local pull observation history']
    rows, problems = [], []
    for path in sorted(folder.glob('*.jsonl')):
        try:
            malformed = 0
            for text in path.read_text(encoding='utf-8').splitlines():
                if not text.strip():
                    continue
                try:
                    row = json.loads(text)
                    instant(row['at'])
                    match = PULL_URL.fullmatch(row['pull'])
                    if (not match or (match[1], match[2]) != (project.repo, path.stem)
                            or not isinstance(row['target'], str) or not row['target']
                            or not OID.fullmatch(row['head']) or not OID.fullmatch(row['base'])):
                        raise ValueError('invalid pull observation')
                    rows.append({key: row[key] for key in ('at', 'pull', 'head', 'target', 'base')})
                except (KeyError, TypeError, ValueError):
                    malformed += 1
            if malformed:
                problems.append(f'{path}: {malformed} malformed pull observations skipped')
        except (OSError, UnicodeError) as error:
            problems.append(f'{path}: {error}')
    return rows, problems


def read_sends(root, history_dir):
    if not (history_dir / 'sent-back').is_dir():
        raise ValueError('no local sent-back store; cannot distinguish an empty store from unavailable history')
    result = subprocess.run(['docket', 'pull', 'sent-back', '--json'], cwd=root,
                            capture_output=True, text=True, check=True, timeout=60)
    return json.loads(result.stdout)


PRE_PILOT = {'docket': [26, 403, 68], 'sk': [9, 231, 45], 'dot': [0, 133, 33]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--docket-root', required=True, type=Path, help='main checkout for the offline sent-back read')
    parser.add_argument('--project', nargs=4, action='append', required=True,
                        metavar=('PREFIX', 'OWNER/REPO', 'CHECKOUT', 'TARGET'))
    parser.add_argument('--from', dest='start', required=True, type=instant, help='inclusive ISO timestamp')
    parser.add_argument('--until', type=instant, help='exclusive ISO timestamp (default: now)')
    parser.add_argument('--days', type=int, help='cap each project window to this many days from its start')
    parser.add_argument('--first-grant', action='append', default=[], metavar='PREFIX',
                        help='start this project at its first scored grant on or after --from')
    parser.add_argument('--scoring-rule', required=True, help='deployed score-only rule version for this period')
    parser.add_argument('--merge-policy', required=True, help='active merge policy version for this period')
    args = parser.parse_args()
    now = datetime.now(timezone.utc)
    end = min(args.until, now) if args.until else now
    if end <= args.start or (args.days is not None and args.days <= 0):
        parser.error('window must have a positive duration and cannot start in the future')
    prefixes = [p[0] for p in args.project]
    if len(set(prefixes)) != len(prefixes) or set(args.first_grant) - set(prefixes):
        parser.error('projects need unique prefixes; --first-grant must name a listed prefix')
    if not all(re.fullmatch(REPO_SLUG, repo.lower()) for _, repo, _, _ in args.project):
        parser.error('projects need GitHub owner/repo slugs')
    data_home = Path(os.environ.get('XDG_DATA_HOME', ''))
    data = (data_home if data_home.is_absolute() else Path.home() / '.local/share') / 'docket'
    problems = []
    try:
        history, malformed = read_history(data / 'wait-history.jsonl')
        if malformed:
            problems.append(f'{malformed} malformed wait lines skipped; observations may be incomplete')
    except (OSError, UnicodeError) as error:
        history = None
        problems.append(f'wait history unavailable: {error}')
    try:
        sends = read_sends(args.docket_root, data)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        sends = None
        problems.append(f'send-back history unavailable: {error}')
    projects = {}
    for prefix, repo, checkout, target in args.project:
        project = Project(prefix, repo.lower(), Path(checkout), target)
        start = args.start
        if prefix in args.first_grant:
            start = first_scored_grant(project, history, start, end)
        project_end = min(end, start + timedelta(days=args.days)) if start and args.days else end
        pending = 'no scored grant in requested window' if start is None else None
        if start:
            observations, gaps = read_pull_observations(project, data)
            problems.extend(gaps)
            result = project_report(project, start, project_end, history, sends, observations=observations)
        else:
            result = {'merges': None, 'scoring': None, 'conflict_audit': None, 'launches': None,
                      'launch_record_problems': [], 'trial_merge_sample': None}
        projects[prefix] = {
            'repo': project.repo, 'target': target,
            'window_start': start.isoformat() if start else None,
            'window_end_exclusive': project_end.isoformat() if start else None,
            'pending': pending, **result,
        }
    add_capacity_metrics(projects, data, problems)
    print(json.dumps({
        'mode': 'score-only; comparison period for enforcement under the same merge policy',
        'scoring_rule': args.scoring_rule, 'merge_policy': args.merge_policy,
        'requested_start': args.start.isoformat(), 'observed_through_exclusive': end.isoformat(),
        'problems': problems, 'projects': projects,
        'historical_context_docket_p9m_7': {
            prefix: dict(zip(('conflict_send_backs', 'landed_prs', 'tip_merge_share_percent'), values))
            for prefix, values in PRE_PILOT.items() if prefix in projects
        },
    }, indent=2))


if __name__ == '__main__':
    main()
