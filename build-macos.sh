#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ "$(uname -s)" != Darwin ]]; then
 echo "Run on macOS with Rust and Xcode Command Line Tools installed." >&2
 exit 1
fi
export MACOSX_DEPLOYMENT_TARGET=12.0
export CARGO_TARGET_DIR="$PWD/target"
app="$PWD/dist/Flux.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
if [[ "${1:-}" == "--universal" ]]; then
 for arch in aarch64 x86_64; do
  cargo build --locked --release --target "$arch-apple-darwin"
 done
 lipo -create target/{aarch64,x86_64}-apple-darwin/release/flux-game -output "$app/Contents/MacOS/flux-game"
elif [[ "${1:-}" == aarch64 || "${1:-}" == x86_64 ]]; then
 cargo build --locked --release --target "$1-apple-darwin"
 cp "target/$1-apple-darwin/release/flux-game" "$app/Contents/MacOS/flux-game"
 lipo -verify_arch "$1" "$app/Contents/MacOS/flux-game"
else
 cargo build --locked --release
 cp target/release/flux-game "$app/Contents/MacOS/flux-game"
fi
chmod +x "$app/Contents/MacOS/flux-game"
cp Info.plist "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"
icons="$PWD/target/Flux.iconset"
mkdir -p "$icons"
for n in 16 32 128 256 512; do
 sips -z "$n" "$n" assets/icon.png --out "$icons/icon_${n}x${n}.png" >/dev/null
 sips -z "$((2*n))" "$((2*n))" assets/icon.png --out "$icons/icon_${n}x${n}@2x.png" >/dev/null
done
iconutil -c icns "$icons" -o "$app/Contents/Resources/Flux.icns"
cp LICENSE THIRD_PARTY.md DEPENDENCIES.txt "$app/Contents/Resources/"
mkdir -p "$app/Contents/Resources/fonts"
cp fonts/*.txt "$app/Contents/Resources/fonts/"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" "$PWD/dist/Flux-macOS.zip"
echo "$app"
