#!/usr/bin/env bash
# Package a native, locked release build. Run from the repository root.
set -euo pipefail
version=$(cargo metadata --no-deps --locked --format-version 1 | jq -er '.packages[] | select(.name == "pimate-desktop").version')
arch=$(uname -m); icons=docs/design/icon-kit/desktop
stage=$(mktemp -d); trap 'rm -rf "$stage"' EXIT
bin=${CARGO_TARGET_DIR:-target}/release/pimate-desktop
mkdir -p dist "$stage/notices"
if [[ $# == 0 ]]; then
  cargo about generate --locked --fail --manifest-path apps/desktop/Cargo.toml -c apps/desktop/about.toml packages/pimate/notices/licenses.hbs -o "$stage/notices/crates.txt"
else
  cp "$1" "$stage/notices/crates.txt"
fi
cp LICENSE apps/ios/App/{Lucide,GrokBot}-LICENSE.txt "$stage/notices/"
cp "$(rustc --print sysroot)/share/doc/rust/COPYRIGHT-library.html" "$stage/notices/"
case $(uname -s) in
Darwin)
  volume="$stage/volume"; app="$volume/PiMate Desktop.app"; contents="$app/Contents"; p="$contents/Info.plist"
  mkdir -p "$contents/MacOS" "$contents/Resources"
  install -m755 "$bin" "$contents/MacOS/pimate-desktop"
  cp "$icons/macos/pimate-light.icns" "$contents/Resources/PiMate.icns"
  mv "$stage/notices" "$contents/Resources/"
  cp apps/desktop/Info.plist "$p"
  plutil -replace CFBundleName -string 'PiMate Desktop' "$p"
  plutil -replace CFBundleIdentifier -string dev.pimate.desktop "$p"
  plutil -replace CFBundleVersion -string "$version" "$p"
  plutil -insert CFBundleShortVersionString -string "$version" "$p"
  plutil -insert CFBundleIconFile -string PiMate.icns "$p"
  lipo "$contents/MacOS/pimate-desktop" -verify_arch "$arch"
  codesign --force --sign - "$app"
  codesign --verify --strict "$app"
  ln -s /Applications "$volume/Applications"
  hdiutil create -fs HFS+ -format UDZO -volname 'PiMate Desktop' -srcfolder "$volume" -ov "dist/PiMate-Desktop-$version-macos-$arch.dmg" ;;
Linux)
  [[ $(cargo deb --version) == 'cargo-deb 3.8.0' ]] || { echo 'cargo-deb 3.8.0 required' >&2; exit 1; }
  mkdir -p target/pimate-deb
  rm -rf target/pimate-deb/notices
  mv "$stage/notices" target/pimate-deb/
  desktop-file-validate apps/desktop/pimate-desktop.desktop
  cargo deb -p pimate-desktop --no-build --no-strip -o "dist/PiMate-Desktop-$version-linux-$(dpkg --print-architecture).deb" ;;
*) exit 2 ;;
esac
