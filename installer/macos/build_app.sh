#!/bin/bash
# Builds GenshinHelper.app for Apple silicon and packs it with the browser extension:
#   dist/macos/GenshinHelper-macOS-arm64.zip
# The app is signed ad hoc (no Apple developer account), so macOS asks before its first start.
set -euo pipefail
cd "$(dirname "$0")/../.."

target=aarch64-apple-darwin
export MACOSX_DEPLOYMENT_TARGET=14.0
: "${CARGO_TARGET_DIR:=$HOME/Library/Caches/genshin-helper-cargo}"
export CARGO_TARGET_DIR
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' rust/Cargo.toml | head -1)
[ -n "$version" ]

cargo build --manifest-path rust/Cargo.toml --release --locked --target "$target" -p gh-app -p gh-host

out=dist/macos/GenshinHelper
app=$out/GenshinHelper.app
rm -rf dist/macos
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$CARGO_TARGET_DIR/$target/release/"{GenshinHelper,GenshinHelperHost} "$app/Contents/MacOS/"
sed "s/@VERSION@/$version/" installer/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

icons=dist/macos/AppIcon.iconset
mkdir "$icons"
for size in 16 32 128; do
  for scale in 1 2; do
    suffix=$([ "$scale" = 2 ] && echo @2x || true)
    sips -z $((size * scale)) $((size * scale)) assets/icons/app_compass_origin.png \
      --out "$icons/icon_${size}x${size}${suffix}.png" > /dev/null
  done
done
cp assets/icons/app_compass_origin.png "$icons/icon_256x256.png"
iconutil -c icns "$icons" -o "$app/Contents/Resources/AppIcon.icns"
rm -r "$icons"

cp LICENSE THIRD_PARTY_NOTICES.md "$app/Contents/Resources/"
python3 scripts/collect_licenses.py --cargo-manifest rust/Cargo.toml --target "$target" --strict \
  --output "$app/Contents/Resources/THIRD_PARTY_LICENSES.md"

codesign --force --sign - --identifier com.genshinhelper.host "$app/Contents/MacOS/GenshinHelperHost"
codesign --force --sign - "$app"
codesign --verify --deep --strict --verbose=2 "$app"

cp -R extension docs/macos.md "$out/"
ditto -c -k --norsrc --keepParent "$out" dist/macos/GenshinHelper-macOS-arm64.zip
echo "Built dist/macos/GenshinHelper-macOS-arm64.zip (v$version)"
