"""Docket icon studies. Python 3.11+, rsvg-convert; no network or product build.

python3 render.py OUTPUT                 # paired comparison sheets
python3 render.py OUTPUT --export stub   # PNGs and Docket.iconset
python3 builds/docket-lqi.26/render.py --assets  # regenerate committed Ticket D assets
"""

import argparse
from pathlib import Path
import subprocess


INK = '#1e1e2e'
OPTIONS = {'stub': 'Ticket D', 'index': 'Card file', 'fork': 'Branch'}
NEIGHBORS = {
    'Sundrop': ('#bd604e', '<circle cx="64" cy="64" r="26" fill="#ffe3ac"/>'),
    'Craglet': ('#6374b1', '<path fill="white" d="M28 86L53 45L68 70L80 51L101 86Z"/>'),
    'Pipwell': ('#855e98', '<path stroke="#fee1f7" stroke-width="13" stroke-linecap="round" d="M42 60v20M64 39v50M86 49v20"/>'),
    'Leafbay': ('#388477', '<path fill="#c7f6bd" d="M36 91Q34 36 92 37Q93 91 36 91"/>'),
}
ROW = ['Sundrop', 'Craglet', 'Docket', 'Pipwell', 'Leafbay']


def gradient(name, top, bottom):
    return (f'<linearGradient id="{name}" x2="0" y2="1">'
            f'<stop stop-color="{top}"/><stop offset="1" stop-color="{bottom}"/>'
            '</linearGradient>')


DEFS = (gradient('night', '#373950', '#161622')
        + gradient('ice', '#adf4e2', '#94e2d5')
        + gradient('sky', '#b8d9ff', '#89b4fa')
        + gradient('lagoon', '#94e2d5', '#89b4fa'))


def mark(option, size):
    if option == 'stub':
        # A ticket punch interrupts the spine; omit the tear line below 48 px.
        perforation = '' if size < 48 else ''.join(
            f'<circle cx="48" cy="{y}" r="1.6" fill="{INK}"/>'
            for y in range(38, 96, 9))
        return ('''<path fill="url(#lagoon)" fill-rule="evenodd" d="
            M37 30H62C111 30 111 98 62 98H37Q32 98 32 93V72
            C43 72 43 56 32 56V35Q32 30 37 30Z
            M56 48V80H62C86 80 86 48 62 48Z"/>''' + perforation)
    if option == 'index':
        return '''<path fill="url(#sky)" d="M32 61V39Q32 31 40 31H56L65 40H88Q96 40 96 48V61Z"/>
            <rect x="29" y="50" width="70" height="34" rx="7" fill="#cdd6f4" stroke="#242538" stroke-width="5"/>
            <path fill="url(#ice)" stroke="#242538" stroke-width="5" d="M34 62H94Q104 62 102 72L98 92Q97 99 89 99H39Q31 99 30 92L26 72Q24 62 34 62Z"/>
            <rect x="51" y="74" width="26" height="6" rx="3" fill="#1e1e2e"/>'''
    if option == 'fork':
        return '''<path fill="none" stroke="#1e1e2e" stroke-width="12" d="M46 42V89C46 62 84 76 84 50"/>
            <circle cx="46" cy="40" r="12" fill="#1e1e2e"/>
            <circle cx="46" cy="89" r="12" fill="#1e1e2e"/>
            <circle cx="84" cy="49" r="12" fill="#cdd6f4" stroke="#1e1e2e" stroke-width="8"/>'''
    return NEIGHBORS[option][1]


def icon(option, size, x=0, y=0):
    fill = ('url(#lagoon)' if option == 'fork' else 'url(#night)')
    if option in NEIGHBORS:
        fill = NEIGHBORS[option][0]
    return f'''<g transform="translate({x} {y}) scale({size / 128})">
        <rect x="13" y="15" width="102" height="102" rx="24" fill="#101019" opacity=".22"/>
        <rect x="13" y="13" width="102" height="102" rx="24" fill="{fill}" stroke="#101019" stroke-opacity=".2"/>
        <rect x="14" y="14" width="100" height="100" rx="23" fill="none" stroke="white" stroke-opacity=".25"/>
        {mark(option, size)}</g>'''


def label(x, y, text, color, size=14):
    return (f'<text x="{x}" y="{y}" fill="{color}" font-family="sans-serif" '
            f'font-size="{size}" text-anchor="middle">{text}</text>')


def sheet(option, mac):
    width, height = (800, 1544) if mac else (480, 348)
    parts = []
    for start, bg, tray, ink in [(0, '#f4f5fa', '#dce1ee', INK),
                                  (width, '#161622', '#353646', '#e0e6fa')]:
        mid = start + width // 2
        panel_height = 472 if mac else height
        parts.append(f'<rect x="{start}" width="{width}" height="{panel_height}" fill="{bg}"/>')
        platform = 'macOS' if mac else 'Linux launcher'
        parts.append(label(mid, 38, f'{OPTIONS[option]}   /   {platform}', ink, 20))

        def row(size, top, gap, names, apps=ROW):
            for i, app in enumerate(apps):
                cx = mid + (i - len(apps) // 2) * gap
                parts.append(icon(option if app == 'Docket' else app, size, cx - size // 2, top))
                if names:
                    parts.append(label(cx, top + size + 15, app, ink))

        if mac:
            parts.append(label(mid, 76, 'Dock   ·   64 px', ink))
            parts.append(f'<rect x="{mid-182}" y="90" width="364" height="78" rx="22" fill="{tray}"/>')
            row(64, 94, 70, False)
            parts.append(f'<circle cx="{mid}" cy="159" r="2.5" fill="{ink}"/>')
            parts.append(label(mid, 208, 'Finder   ·   128 px', ink))
            row(128, 216, 152, True, ROW[1:4])
            for size, top in [(32, 385), (16, 437)]:
                parts.append(label(mid - 180, top + size // 2 + 5, f'{size} px', ink))
                row(size, top, 54, False)
            top = 472 if start == 0 else 1008
            mid = width
            parts.append(f'<rect y="{top}" width="{2 * width}" height="536" fill="{bg}"/>')
            parts.append(label(mid, top + 32, 'Finder   ·   512 px', ink))
            row(512, top + 24, 516, False, ROW[1:4])
        else:
            for size, top in [(48, 106), (32, 246)]:
                parts.append(label(mid, top - 20, f'{size} px', ink))
                row(size, top, 90, True)
    return width * 2, height, ''.join(parts)


def svg(width, height, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
            f'viewBox="0 0 {width} {height}"><defs>{DEFS}</defs>{body}</svg>')


def render(path, width, height, body):
    path.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(['rsvg-convert', '-o', path], input=svg(width, height, body).encode(), check=True)


def chunk(tag, payload):
    # ICNS lengths include the four-byte type and the length itself.
    return tag + (8 + len(payload)).to_bytes(4, 'big') + payload


def assets():
    root = Path(__file__).resolve().parents[2]
    folder = root / 'crates/docket-platform/icons'
    for size in (16, 32, 48, 64, 128, 256, 512, 1024):
        render(folder / f'docket-{size}.png', size, size, icon('stub', size))
    (folder / 'docket.svg').write_text(svg(128, 128, icon('stub', 128)) + '\n')

    # One PNG chunk per iconset slot, including distinct tags for Retina sizes.
    slots = [(16, b'icp4', b'ic11'), (32, b'icp5', b'ic12'), (128, b'ic07', b'ic13'),
             (256, b'ic08', b'ic14'), (512, b'ic09', b'ic10')]
    images = b''.join(chunk(tag, (folder / f'docket-{points * scale}.png').read_bytes())
                      for points, normal, retina in slots
                      for scale, tag in [(1, normal), (2, retina)])
    (root / 'scripts/mac/Docket.icns').write_bytes(chunk(b'icns', images))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path, nargs='?')
    parser.add_argument('--assets', action='store_true')
    parser.add_argument('--export', choices=OPTIONS)
    args = parser.parse_args()
    if args.assets:
        if args.output or args.export:
            parser.error('--assets takes no other arguments')
        return assets()
    if not args.output:
        parser.error('provide OUTPUT or --assets')
    if args.export:
        for size in (16, 32, 48, 64, 128, 256, 512, 1024):
            render(args.output / f'docket-{size}.png', size, size, icon(args.export, size))
        for points in (16, 32, 128, 256, 512):
            for scale, suffix in [(1, ''), (2, '@2x')]:
                name = f'icon_{points}x{points}{suffix}.png'
                source = args.output / f'docket-{points * scale}.png'
                folder = args.output / 'Docket.iconset'
                folder.mkdir(exist_ok=True)
                (folder / name).write_bytes(source.read_bytes())
    else:
        for option in OPTIONS:
            for platform in ('mac', 'linux'):
                render(args.output / option / f'{platform}.png', *sheet(option, platform == 'mac'))


if __name__ == '__main__':
    main()
