from pathlib import Path
import unittest


class Bundle(unittest.TestCase):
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
