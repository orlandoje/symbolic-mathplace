#!/bin/sh
# Builds Symbolic Mathplace.app around the release binary and packs it into a .dmg:
# make-dmg.sh <version> <binary> <out dir>
set -eu
version=$1 binary=$2 out=$3
name="Symbolic-Mathplace-macos-arm64"
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
stage="$work/dmg"
app="$stage/Symbolic Mathplace.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources" "$out"
cp "$binary" "$app/Contents/MacOS/symbolic-mathplace"
sed "s|@VERSION@|${version#v}|" "$here/Info.plist.in" > "$app/Contents/Info.plist"
# The icon: an .icns made from the logo at the sizes macOS asks for.
set_dir="$work/icon.iconset"
mkdir -p "$set_dir"
logo="$here/../../assets/icon/symbolic-mathplace.png"
for size in 16 32 64 128 256; do
  sips -z "$size" "$size" "$logo" --out "$set_dir/icon_${size}x${size}.png" >/dev/null
done
cp "$set_dir/icon_32x32.png" "$set_dir/icon_16x16@2x.png"
cp "$set_dir/icon_64x64.png" "$set_dir/icon_32x32@2x.png"
cp "$set_dir/icon_256x256.png" "$set_dir/icon_128x128@2x.png"
rm "$set_dir/icon_64x64.png"
iconutil -c icns "$set_dir" -o "$app/Contents/Resources/symbolic-mathplace.icns"
# Not notarized; an ad-hoc signature is what lets an arm64 program start at all.
codesign --force --deep --sign - "$app"
ln -s /Applications "$stage/Applications"
hdiutil create -volname "Symbolic Mathplace" -srcfolder "$stage" -ov -format UDZO "$out/$name.dmg" >/dev/null
echo "$out/$name.dmg"
