from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch


module = runpy.run_path(str(Path(__file__).with_name('capture-menu-prototype.py')))
capture_manifest = module['capture_manifest']
PNG = b'\x89PNG\r\n\x1a\n'


class CaptureManifestTest(unittest.TestCase):
    def test_names_and_saves_each_capture_before_starting_the_next_one(self):
        for style in ('light', 'dark'):
            with self.subTest(style=style), TemporaryDirectory() as temp:
                root = Path(temp)
                output = root / 'images'
                published = []

                def capture(_, docket, helper, slug, path):
                    self.assertEqual((docket, helper), ('scratch-docket', 'scratch-helper'))
                    self.assertEqual(sorted(output.glob('*/*.png')), sorted(published))
                    published.append(output / slug / f'standard-{style}.png')
                    path.write_bytes(PNG + slug.encode())

                with patch.dict(capture_manifest.__globals__, appearance=lambda _: style, capture=capture):
                    capture_manifest(root, 'scratch-docket', 'scratch-helper', output, style)

                self.assertEqual([p.parent.name for p in published], ['docket-menu', 'edit-menu', 'window-menu'])
                for path in published:
                    self.assertEqual(path.read_bytes(), PNG + path.parent.name.encode())

    def test_failed_edit_capture_keeps_only_the_successful_docket_capture(self):
        with TemporaryDirectory() as temp:
            root = Path(temp)
            output = root / 'images'

            def capture(_, _docket, _helper, slug, path):
                if slug == 'edit-menu':
                    raise RuntimeError('Edit has rows, but its popup is not on screen.')
                self.assertEqual(slug, 'docket-menu')
                path.write_bytes(PNG)

            with patch.dict(capture_manifest.__globals__, appearance=lambda _: 'dark', capture=capture):
                with self.assertRaisesRegex(RuntimeError, 'popup is not on screen'):
                    capture_manifest(root, 'docket', 'helper', output, 'dark')
            self.assertEqual(list(output.glob('*/*.png')), [output / 'docket-menu/standard-dark.png'])

    def test_appearance_change_does_not_publish_a_mislabeled_frame(self):
        with TemporaryDirectory() as temp:
            root = Path(temp)
            output = root / 'images'
            styles = iter(('dark', 'light'))

            def capture(_, _docket, _helper, _slug, path):
                path.write_bytes(PNG)

            with patch.dict(capture_manifest.__globals__, appearance=lambda _: next(styles), capture=capture):
                with self.assertRaisesRegex(RuntimeError, 'appearance changed during docket-menu'):
                    capture_manifest(root, 'docket', 'helper', output, 'dark')
            self.assertFalse(output.exists())


if __name__ == '__main__':
    unittest.main()
