#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
(cd ../story-mode && sh build.sh && npm test)
archive=electron-v39.2.7-win32-x64.zip
if [[ ! -f $archive ]]; then
  curl -fSL "https://github.com/electron/electron/releases/download/v39.2.7/$archive" -o "$archive"
fi
echo "3464537fa4be6b7b073f1c9b694ac2eb1f632d6ec36f6eeac9e00d8a279f188c  $archive" | sha256sum -c -
rm -rf KarstValley KarstValley-win64.zip KarstValley-win64.zip.sha256
mkdir KarstValley
unzip -q "$archive" -d KarstValley
mv KarstValley/{electron,KarstValley}.exe
bash ../story-mode/stage-desktop.sh "$PWD/KarstValley/resources/app"
cp ../story-mode/README.md KarstValley/
cp ../../../blender/docs/*LICENCES*.md ../story-mode/node_modules/three/LICENSE KarstValley/ 2>/dev/null || true
zip -q -1 -r KarstValley-win64.zip KarstValley
unzip -tq KarstValley-win64.zip
sha256sum KarstValley-win64.zip > KarstValley-win64.zip.sha256
cat KarstValley-win64.zip.sha256
ls -lh KarstValley-win64.zip
