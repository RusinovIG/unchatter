#!/bin/bash
# Package a copy so local testing never modifies the original .app.
set -euo pipefail
app=${1:?Expected path to Unchatter.app}
out=${2:?Expected output directory}
version=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$app/Contents/Info.plist")
binary="$app/Contents/MacOS/unchatter"
if lipo "$binary" -verify_arch x86_64 arm64; then
  arch=universal
else
  arch=$(lipo -archs "$binary")
fi
if [[ "${REQUIRE_UNIVERSAL:-0}" == 1 && "$arch" != universal ]]; then
  echo "Missing Intel or Apple Silicon slice" >&2
  exit 1
fi
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
mkdir -p "$out"
ditto "$app" "$stage/Unchatter.app"
# Ad hoc signing only. No Apple Developer ID or notarization.
codesign --force --sign - "$stage/Unchatter.app"
codesign --verify --deep --strict "$stage/Unchatter.app"
if [[ "${PACKAGE_UPDATE:-0}" == 1 ]]; then
  COPYFILE_DISABLE=1 tar -czf "$out/Unchatter.app.tar.gz" -C "$stage" Unchatter.app
fi
ln -s /Applications "$stage/Applications"
name="Unchatter_${APP_VERSION:-$version}_${arch}.dmg"
hdiutil create -volname Unchatter -srcfolder "$stage" -format UDZO "$out/$name"
cd "$out"
hdiutil verify "$name"
shasum -a 256 "$name" > SHA256SUMS.txt
shasum -a 256 -c SHA256SUMS.txt
