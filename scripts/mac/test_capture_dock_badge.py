import json
import os
from pathlib import Path
import runpy
import stat
import subprocess
import sys
import tempfile
import unittest

CAPTURE = runpy.run_path(str(Path(__file__).with_name('capture-dock-badge.py')))


class DockBadgeScratch(unittest.TestCase):
    def test_both_runtime_dirs_are_private_regardless_of_umask(self):
        with tempfile.TemporaryDirectory() as directory:
            for revision, mask in (('before', 0o022), ('after', 0o777)):
                with self.subTest(revision=revision):
                    root = Path(directory) / revision
                    original = os.umask(mask)
                    try:
                        env = CAPTURE['scratch_env'](root)
                    finally:
                        os.umask(original)
                    self.assertEqual(Path(env['XDG_RUNTIME_DIR']), root)
                    self.assertEqual(stat.S_IMODE(root.stat().st_mode), 0o700)


@unittest.skipUnless(sys.platform == 'darwin', 'requires the macOS Swift SDK')
class DockBadgeWindowSelection(unittest.TestCase):
    def test_full_screen_dock_windows_use_the_dock_layer(self):
        source = Path(__file__).resolve().parent
        with tempfile.TemporaryDirectory() as directory:
            executable = Path(directory) / 'dock-window-selection'
            subprocess.run(['/usr/bin/xcrun', 'swiftc', '-swift-version', '5', '-parse-as-library',
                            '-D', 'DOCK_BADGE_SELECTION_TEST', source / 'capture-dock-badge.swift',
                            source / 'test_capture_dock_badge.swift', '-o', executable],
                           check=True, timeout=120)
            subprocess.run([executable], check=True, timeout=10)


class DockBadgeEvidence(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        root = Path(scratch.name)
        self.before = root / 'before'
        self.after = root / 'after'
        self.output = root / 'evidence'
        for folder in (self.before, self.after):
            folder.mkdir()
            for key in ('dock-badge-3', 'dock-badge-99-plus', 'dock-badge-cleared', 'command-tab-3'):
                (folder / f'{key}.png').write_bytes(CAPTURE['PNG'])

    def publish(self, switcher=False):
        CAPTURE['publish'](self.output, self.before, self.after, switcher)
        return json.loads((self.output / 'manifest.json').read_text())

    def test_manifest_has_three_dock_pairs_without_a_confirmed_switcher_badge(self):
        rows = self.publish()
        keys = ['dock-badge-3', 'dock-badge-99-plus', 'dock-badge-cleared']
        self.assertEqual([row['change'] for row in rows], [f'docket-el0/{key}' for key in keys])
        for key, row in zip(keys, rows):
            for revision in ('before', 'after'):
                self.assertEqual(Path(row[revision]), self.output / 'compare' / key / f'{revision}.png')
                self.assertTrue(Path(row[revision]).is_file())
        self.assertFalse((self.output / 'compare/command-tab-3').exists())

    def test_manifest_adds_the_confirmed_switcher_pair(self):
        self.assertEqual(self.publish(switcher=True)[-1]['change'], 'docket-el0/command-tab-3')

    def test_missing_crop_does_not_publish_a_partial_manifest(self):
        (self.after / 'dock-badge-cleared.png').unlink()
        with self.assertRaises(FileNotFoundError):
            self.publish()
        self.assertFalse(self.output.exists())

    def test_refuses_to_overwrite_an_existing_pair(self):
        self.publish()
        with self.assertRaisesRegex(RuntimeError, 'Remove any old capture'):
            self.publish()


if __name__ == '__main__':
    unittest.main()
