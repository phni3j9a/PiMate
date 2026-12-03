"""A filename alone does not prove the installed executable or volume's version."""
import hashlib
import plistlib
import runpy
import subprocess
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

checks = runpy.run_path(str(Path(__file__).resolve().parents[1] / 'check-archive.py'))
verify = checks['verify']


class ArchiveTest(unittest.TestCase):
    def test_volume(self):
        with tempfile.TemporaryDirectory() as temp, patch('subprocess.run') as run:
            root = Path(temp)
            (root / 'Applications').symlink_to('/Applications')
            (root / '.DS_Store').touch()
            contents = root / 'PiMate Desktop.app/Contents'
            contents.mkdir(parents=True)
            for build, short in [('1', '1'), ('2', '1'), ('1', '2')]:
                (contents / 'Info.plist').write_bytes(plistlib.dumps(
                    dict(CFBundleVersion=build, CFBundleShortVersionString=short)))
                if build == short:
                    checks['check_volume'](root, '1', 'arm64')
                    self.assertEqual(run.call_count, 2)
                else:
                    with self.assertRaises(ValueError):
                        checks['check_volume'](root, '1', 'arm64')

    def test_dmg_receipt(self):
        with tempfile.TemporaryDirectory() as temp, patch('sys.platform', 'linux'):
            root = Path(temp)
            path = root / 'PiMate-Desktop-1-macos-arm64.dmg'
            path.write_bytes(b'image')
            (root / (path.name + '.sha256')).write_text(hashlib.sha256(b'image').hexdigest())
            verify(path, '1', root)
            path.write_bytes(b'changed')
            with self.assertRaises(ValueError):
                verify(path, '1', root)

    def test_prepare_rejects_replaced_build_image_even_on_macos(self):
        with tempfile.TemporaryDirectory() as temp, patch('sys.platform', 'darwin'), patch('subprocess.run') as run:
            root = Path(temp)
            dmg = root / 'PiMate-Desktop-1-macos-arm64.dmg'
            dmg.write_bytes(b'replacement before signing')
            receipt = root / (dmg.name + '.sha256')
            original = hashlib.sha256(b'launch-tested').hexdigest()
            receipt.write_text(original)
            with self.assertRaisesRegex(ValueError, 'different image'):
                verify(dmg, '1', root)
            self.assertEqual(receipt.read_text(), original)
            run.assert_not_called()

    def test_deb(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            tree = root / 'pkg'
            (tree / 'DEBIAN').mkdir(parents=True)
            (tree / 'DEBIAN').chmod(0o755)
            (tree / 'usr/bin').mkdir(parents=True)
            binary = tree / 'usr/bin/pimate-desktop'
            binary.write_bytes(b'x'); binary.chmod(0o755)
            path = root / 'PiMate-Desktop-1-linux-arm64.deb'
            for name, version, arch in [('pimate-desktop', '1', 'arm64'), ('other', '1', 'arm64'),
                                        ('pimate-desktop', '2', 'arm64'), ('pimate-desktop', '1', 'amd64')]:
                (tree / 'DEBIAN/control').write_text(f'Package: {name}\nVersion: {version}\nArchitecture: {arch}\nMaintainer: test <test@example.org>\nDescription: test\n')
                subprocess.run(['dpkg-deb', '--build', tree, path], check=True, stdout=subprocess.DEVNULL)
                for shown, content in [('1', b'x'), ('2', b'x'), ('1', b'y')]:
                    (root / 'arm64.txt').write_text(f'pimate-desktop {shown}\n{hashlib.sha256(content).hexdigest()}\n')
                    if (name, version, arch, shown, content) == ('pimate-desktop', '1', 'arm64', '1', b'x'):
                        verify(path, '1', root)
                    else:
                        with self.assertRaises(ValueError):
                            verify(path, '1', root)


if __name__ == '__main__':
    unittest.main()
