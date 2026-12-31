#!/usr/bin/env bash
# Run after build.sh. Requires NSIS 3, unzip, curl and Python 3.
set -euo pipefail
cd "$(dirname "$0")"
output=$(realpath -m "${1:-../target/Second-Bell-Setup.exe}")
mkdir -p "$(dirname "$output")"
temp=$(mktemp -d)
trap 'rm -rf -- "$temp"' EXIT
archive=electron-v39.2.7-win32-x64.zip
runtime=${ELECTRON_ZIP:-$temp/$archive}
if [[ ! -f "$runtime" ]]; then
  curl -fSL "https://github.com/electron/electron/releases/download/v39.2.7/$archive" -o "$runtime"
fi
echo "3464537fa4be6b7b073f1c9b694ac2eb1f632d6ec36f6eeac9e00d8a279f188c  $runtime" | sha256sum -c -
payload="$temp/game"
unzip -q "$runtime" -d "$payload"
mv "$payload/electron.exe" "$payload/Second Bell.exe"
bash stage-desktop.sh "$payload/resources/app"
cp ../../../blender/docs/*LICENCES*.md "$payload/"
# Never recursively remove an installation folder selected by the player.
python3 - "$payload" > "$temp/uninstall.nsh" <<'PY'
from pathlib import Path
import sys
root = Path(sys.argv[1])
for path in sorted(root.rglob('*'), reverse=True):
    command = 'RMDir' if path.is_dir() else 'Delete'
    name = str(path.relative_to(root)).replace('/', chr(92)).replace('$', '$$')
    print(f'{command} "$INSTDIR\\{name}"')
PY
makensis -V2 "-DPAYLOAD=$payload" "-DOUTPUT=$output" "-DUNINSTALL_FILES=$temp/uninstall.nsh" windows.nsi
sha256sum "$output"
