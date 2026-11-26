#!/bin/bash
# Builds an installable .deb package (amd64) from a program built in release mode.
#
# Usage:  ./packaging/build-deb.sh [output_directory]
# By default the package lands in ./dist.
set -euo pipefail

cd "$(dirname "$0")/.."
PROJECT=$(pwd)
OUT=${1:-dist}

VERSION=$(sed -n 's/^version *= *"\(.*\)"/\1/p' Cargo.toml | head -1)
ARCH=amd64
NAME="yerba_${VERSION}_${ARCH}.deb"

export PATH="$HOME/.cargo/bin:$PATH"
echo "Buduję program (release)..."
cargo build --release

TREE=$(mktemp -d)
chmod 0755 "$TREE"
cleanup() { rm -rf "$TREE"; }
trap cleanup EXIT

install -Dm755 target/release/yerba "$TREE/usr/bin/yerba"
install -Dm644 packaging/yerba.desktop "$TREE/usr/share/applications/yerba.desktop"

# Full icon set: every PNG size plus the vector version. Without this, parts of
# the system (application menu, taskbar, file manager) have nothing to display.
while IFS= read -r icon; do
    rel=${icon#packaging/icons/}          # e.g. 256x256/yerba.png
    dir=${rel%/*}                          # e.g. 256x256
    install -Dm644 "$icon" "$TREE/usr/share/icons/hicolor/$dir/apps/${rel##*/}"
done < <(find packaging/icons -type f \( -name '*.png' -o -name '*.svg' \) | sort)

install -Dm644 README.md "$TREE/usr/share/doc/yerba/README.md"
if [ -f assets/icon.png ]; then
    install -Dm644 assets/icon.png "$TREE/usr/share/doc/yerba/icon.png"
fi
if [ -f LICENSE ]; then
    install -Dm644 LICENSE "$TREE/usr/share/doc/yerba/copyright"
fi

mkdir -p "$TREE/DEBIAN"
sed -e "s/^Version: .*/Version: $VERSION/" \
    -e "s/^Architecture: .*/Architecture: $ARCH/" \
    packaging/control > "$TREE/DEBIAN/control"
install -Dm755 packaging/postinst "$TREE/DEBIAN/postinst"
install -Dm755 packaging/postrm "$TREE/DEBIAN/postrm"

mkdir -p "$PROJECT/$OUT"
TARGET="$PROJECT/$OUT/$NAME"
rm -f "$TARGET"
dpkg-deb --build --root-owner-group "$TREE" "$TARGET"

echo
echo "Gotowe: $TARGET"
dpkg-deb --info "$TARGET"
