"""Stage named test screenshots only; automatic XCTest diagnostics may show pairing links."""
import json
import re
import shutil
import sys
from pathlib import Path

def stage(source, dest):
    variant = 'light' if source.name == 'machine' else source.name
    dest.mkdir(parents=True, exist_ok=True)
    shots = []
    for test in json.loads((source / 'manifest.json').read_text()):
        for item in test['attachments']:
            name = item['suggestedHumanReadableName']
            if not re.fullmatch(rf'[A-Za-z-]+-{variant}_.*\.(?:png|jpe?g|heic)', name, re.I):
                continue
            filename = Path(item['exportedFileName']).name
            shutil.copyfile(source / filename, dest / filename)
            shots.append({'suggestedHumanReadableName': name, 'exportedFileName': filename})
    (dest / 'manifest.json').write_text(json.dumps([{'attachments': shots}]))


if __name__ == '__main__':
    stage(*map(Path, sys.argv[1:]))
