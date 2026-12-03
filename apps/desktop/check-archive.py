#!/usr/bin/env python3
"""Inspect packages without starting the application (including before publication)."""
import argparse
import hashlib
import os
import plistlib
import subprocess
import tarfile
import tempfile
from pathlib import Path


def digest(file):
    sha = hashlib.sha256()
    while chunk := file.read(1024 * 1024):
        sha.update(chunk)
    return sha.hexdigest()


def check_volume(volume, version, arch):
    if os.readlink(volume / 'Applications') != '/Applications':
        raise ValueError('missing Applications link')
    if not (volume / '.DS_Store').is_file():
        raise ValueError('missing Finder layout')
    contents = volume / 'PiMate Desktop.app/Contents'
    with (contents / 'Info.plist').open('rb') as file:
        info = plistlib.load(file)
    if (info['CFBundleVersion'], info['CFBundleShortVersionString']) != (version, version):
        raise ValueError('bundle version mismatch')
    subprocess.run(['lipo', contents / 'MacOS/pimate-desktop', '-verify_arch', arch], check=True)
    subprocess.run(['codesign', '--verify', '--strict', contents.parent], check=True)


def verify(archive, version, receipts, record_dmg=False):
    arch = archive.stem.rsplit('-', 1)[-1]
    if archive.suffix == '.dmg' and arch in ('arm64', 'x86_64'):
        if archive.name != f'PiMate-Desktop-{version}-macos-{arch}.dmg':
            raise ValueError('unexpected disk image name')
        with archive.open('rb') as file:
            checksum = digest(file)
        receipt = receipts / (archive.name + '.sha256')
        if record_dmg:
            with tempfile.TemporaryDirectory() as mount:
                subprocess.run(['hdiutil', 'attach', '-readonly', '-nobrowse', '-mountpoint', mount, archive], check=True)
                try:
                    check_volume(Path(mount), version, arch)
                finally:
                    subprocess.run(['hdiutil', 'detach', mount], check=True)
            receipts.mkdir(exist_ok=True)
            receipt.write_text(checksum + '\n')
        elif receipt.read_text().strip() != checksum:
            raise ValueError('different image from validated macOS volume')
        return
    if arch not in ('amd64', 'arm64') or archive.name != f'PiMate-Desktop-{version}-linux-{arch}.deb':
        raise ValueError('unexpected package name')
    for field, expected in [('Package', 'pimate-desktop'), ('Version', version), ('Architecture', arch)]:
        if subprocess.check_output(['dpkg-deb', '-f', archive, field], text=True).strip() != expected:
            raise ValueError(f'{archive}: {field} mismatch')
    actual_version, expected_digest = (receipts / f'{arch}.txt').read_text().splitlines()
    found = []
    with subprocess.Popen(['dpkg-deb', '--fsys-tarfile', archive], stdout=subprocess.PIPE) as proc:
        with tarfile.open(fileobj=proc.stdout, mode='r|') as tar:
            for member in tar:
                if member.name.removeprefix('./') == 'usr/bin/pimate-desktop':
                    if not member.isfile() or not member.mode & 0o111:
                        raise ValueError('not an executable file')
                    found.append(digest(tar.extractfile(member)))
        proc.stdout.read()  # consume tar padding before waiting for dpkg-deb
        if proc.wait() != 0:
            raise ValueError('invalid deb data')
    if found != [expected_digest] or actual_version != f'pimate-desktop {version}':
        raise ValueError('different executable from native --version check')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--record-dmg', action='store_true', help='mount on macOS and record receipt instead of comparing it')
    parser.add_argument('version')
    parser.add_argument('receipts', type=Path)
    parser.add_argument('archives', type=Path, nargs='+')
    args = parser.parse_args()
    for path in args.archives:
        verify(path, args.version, args.receipts, args.record_dmg)
