#!/bin/sh
# Packs the release binary, the launcher entry and the icon: make-tarball.sh <version> <binary> <out dir>
set -eu
version=$1 binary=$2 out=$3
name="Symbolic-Mathplace-linux-x64"
dir=$(mktemp -d)/$name
here=$(dirname "$0")
mkdir -p "$dir" "$out"
install -m755 "$binary" "$dir/symbolic-mathplace"
install -m644 "$here/symbolic-mathplace.desktop" "$dir/"
install -m644 "$here/../../assets/icon/symbolic-mathplace.png" "$dir/"
cat > "$dir/README.txt" <<TXT
Symbolic Mathplace $version

Run ./symbolic-mathplace. Evaluating needs Wolfram Engine (wolframscript), which you install
and activate yourself: https://www.wolfram.com/engine/

To get the icon in your launcher, copy symbolic-mathplace.desktop to ~/.local/share/applications/
(set Exec= to the full path of the program) and symbolic-mathplace.png to
~/.local/share/icons/hicolor/256x256/apps/.
TXT
tar -C "$(dirname "$dir")" -czf "$out/$name.tar.gz" "$name"
echo "$out/$name.tar.gz"
