#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
npm test
archive=electron-v39.2.7-win32-x64.zip
if [[ ! -f $archive ]]; then
 curl -fSL "https://github.com/electron/electron/releases/download/v39.2.7/$archive" -o "$archive"
fi
echo "3464537fa4be6b7b073f1c9b694ac2eb1f632d6ec36f6eeac9e00d8a279f188c  $archive" | sha256sum -c -
mkdir KarstValley
unzip -q "$archive" -d KarstValley
mv KarstValley/{electron,KarstValley}.exe
cp -al app KarstValley/resources/app
cp README.md KarstValley/
zip -q -1 -r KarstValley-win64.zip KarstValley
unzip -tq KarstValley-win64.zip
