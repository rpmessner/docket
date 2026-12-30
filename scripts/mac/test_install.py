import json
import plistlib
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

from install import install
from consumer_contract import CONTRACT, ROOT


class Install(unittest.TestCase):
    def setUp(self):
        home = self.enterContext(tempfile.TemporaryDirectory())
        self.enterContext(patch.dict('os.environ', HOME=home))
        declarations = Path(home) / '.config/docket/consumer-contract'
        declarations.mkdir(parents=True)
        version = json.loads((ROOT / CONTRACT).read_text())['version']
        (declarations / 'guard-hook.json').write_text(json.dumps({'version': version}))

    def test_icon_contains_normal_and_retina_artwork(self):
        folder = Path(__file__).resolve().parents[2] / 'crates/docket-platform/icons'
        data = Path(__file__).with_name('Docket.icns').read_bytes()[8:]
        slots = {b'icp4': 16, b'ic11': 32, b'icp5': 32, b'ic12': 64, b'ic07': 128,
                 b'ic13': 256, b'ic08': 256, b'ic14': 512, b'ic09': 512, b'ic10': 1024}
        while data:
            size = slots.pop(data[:4])
            end = int.from_bytes(data[4:8], 'big')
            self.assertGreater(end, 8)
            self.assertLessEqual(end, len(data))
            png = data[8:end]
            self.assertEqual(png[16:24], size.to_bytes(4, 'big') * 2)
            self.assertEqual(png, (folder / f'docket-{size}.png').read_bytes())
            data = data[end:]
        self.assertFalse(slots)

    def test_unmanaged_and_linked_destinations_stop_before_cargo(self):
        with tempfile.TemporaryDirectory() as root:
            home = Path(root)
            app = home / 'Docket.app'
            app.symlink_to(home / 'missing')
            for linked in (True, False):
                if not linked:
                    app.unlink()
                    (app / 'Contents').mkdir(parents=True)
                    (app / 'Contents/Info.plist').write_bytes(plistlib.dumps({
                        'CFBundleIdentifier': 'org.docketapp.Docket'}))
                with self.assertRaisesRegex(ValueError, 'unmanaged'):
                    install(app, home, lambda *args: self.fail(str(args)))

    def test_failed_signing_does_not_leave_a_mismatched_cli(self):
        with tempfile.TemporaryDirectory() as root:
            home = Path(root)
            cli = home / 'bin/docket'
            cli.parent.mkdir()
            cli.write_bytes(b'old')

            def run(*args):
                if args[0] == 'cargo':
                    cli.write_bytes(b'new')
                if args[0] == '/usr/bin/codesign':
                    raise OSError('signature')
                return '' if args[:2] == ('git', 'status') else 'docket 1.2.3'

            with self.assertRaisesRegex(OSError, 'signature'):
                install(home / 'Docket.app', home, run)
            self.assertEqual(cli.read_bytes(), b'old')

    def test_locked_build_supplies_both_entries(self):
        with tempfile.TemporaryDirectory(prefix='dry run ') as root:
            home = Path(root)
            cli = home / '.cargo/bin/docket'
            app = home / 'Applications/Docket.app'
            commands = []

            def run(*args):
                commands.append(args)
                if args[0] == 'cargo':
                    cli.parent.mkdir(parents=True, exist_ok=True)
                    cli.write_bytes(b'build')
                    cli.chmod(0o755)
                if args[-1] == '--version':
                    return 'docket 1.2.3'
                return '' if args[:2] == ('git', 'status') else 'abcdef'

            for _ in range(3):
                commands.clear()
                install(app, home / '.cargo', run)
                self.assertEqual([c for c in commands if c[0] == 'cargo'], [
                    ('cargo', 'install', '--path', 'crates/docket-cli', '--locked',
                     '--root', home / '.cargo', '--force')])
                contents = app / 'Contents'
                info = plistlib.loads((contents / 'Info.plist').read_bytes())
                self.assertEqual(info['CFBundleIdentifier'], 'org.docketapp.Docket')
                self.assertEqual(info['CFBundlePackageType'], 'APPL')
                self.assertEqual(info['CFBundleShortVersionString'], '1.2.3')
                self.assertEqual(info['CFBundleExecutable'], 'Docket')
                self.assertEqual(info['CFBundleIconFile'], 'Docket.icns')
                icon = (contents / 'Resources/Docket.icns').read_bytes()
                self.assertEqual(icon, Path(__file__).with_name('Docket.icns').read_bytes())
                self.assertEqual(icon[:4], b'icns')
                self.assertEqual(int.from_bytes(icon[4:8], 'big'), len(icon))
                self.assertEqual((contents / 'MacOS/Docket').read_bytes(), cli.read_bytes())
                self.assertIn(('/usr/bin/codesign', '--verify', '--strict', app), commands)
