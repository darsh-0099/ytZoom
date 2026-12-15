#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export MACOSX_DEPLOYMENT_TARGET=13.0
cargo test --locked
cargo build --release --locked
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
bundle="$stage/ytZoom.app"
mkdir -p "$bundle/Contents/MacOS" dist
cp target/release/ytZoom "$bundle/Contents/MacOS/"
cp Info.plist "$bundle/Contents/"
plutil -lint "$bundle/Contents/Info.plist"
codesign --force --sign - "$bundle"
codesign --verify --strict "$bundle"
"$bundle/Contents/MacOS/ytZoom" --self-test
arch=$(uname -m)
if [[ "$arch" == x86_64 ]]; then arch=Intel; fi
archive="dist/ytZoom-macOS-$arch.zip"
ditto -c -k --keepParent "$bundle" "$stage/build.zip"
unzip -t "$stage/build.zip"
mv "$stage/build.zip" "$archive"
