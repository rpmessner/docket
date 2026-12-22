"""Read local consumer declarations without invoking or updating any consumer."""
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parent.parent
CONTRACT = Path('crates/docket-core/src/consumer_contract.json')
MAX_VERSION = 2**64 - 1


def valid_version(version):
    return type(version) is int and 0 < version <= MAX_VERSION


def declaration_version(path):
    try:
        if not path.is_file():
            return None
        with path.open('rb') as source:
            raw = source.read(257)
        if len(raw) <= 256:
            # Reject ambiguous duplicate version fields, like Rust's declaration reader.
            pairs = json.loads(raw.decode('utf-8'), object_pairs_hook=tuple)
            if (isinstance(pairs, tuple) and len(pairs) == 1 and pairs[0][0] == 'version'
                    and valid_version(pairs[0][1])):
                return pairs[0][1]
    except (OSError, ValueError, RecursionError):
        pass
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


def add_override(parser):
    parser.add_argument('--accept-behind', metavar='CONSUMER', action='append', default=[],
                        help='install despite this named consumer being behind (repeatable)')


def check_manual(accept_behind):
    contract = json.loads((ROOT / CONTRACT).read_bytes())
    known = {consumer['id'] for consumer in contract['consumers']}
    unknown = set(accept_behind) - known
    if unknown:
        raise ValueError(f'unknown consumer: {", ".join(sorted(unknown))}; choose {", ".join(sorted(known))}')
    blocked = []
    for consumer, message in behind(contract):
        if consumer['id'] in accept_behind:
            print(f'WARNING: --accept-behind {consumer["id"]}: {message}', file=sys.stderr)
        else:
            blocked.append(message)
    if blocked:
        raise ValueError('Docket install refused:\n' + '\n'.join(blocked))
