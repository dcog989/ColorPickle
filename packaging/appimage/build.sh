#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$root"

linuxdeploy="${LINUXDEPLOY:-linuxdeploy}"
appdir="$root/target/appimage/ColorPickle.AppDir"
outdir="$root/target/appimage"

if ! command -v "$linuxdeploy" >/dev/null 2>&1; then
    echo "error: '$linuxdeploy' not found; install linuxdeploy or set LINUXDEPLOY" >&2
    exit 1
fi

build=1
if [ "${1:-}" = "--no-build" ]; then
    build=0
fi
if [ "$build" = 1 ]; then
    cargo build --release --locked
fi

rm -rf "$appdir"
mkdir -p "$outdir"

# linuxdeploy resolves the desktop Exec against the AppDir and only accepts a
# bare name; the installed desktop file keeps an absolute Exec so KWin can
# authorise ScreenShot2 from a system install.
appimage_desktop="$outdir/colorpickle.desktop"
sed 's#^Exec=/usr/bin/#Exec=#' "$root/packaging/colorpickle.desktop" > "$appimage_desktop"

# linuxdeploy writes the AppImage into the CWD, so run it from the output dir:
# an aborted build cannot leave one in the repo root.
cd "$outdir"
"$linuxdeploy" \
    --appdir "$appdir" \
    --executable "$root/target/release/colorpickle" \
    --desktop-file "$appimage_desktop" \
    --icon-file "$root/assets/colorpickle.svg" \
    --icon-file "$root/assets/colorpickle.png" \
    --output appimage

echo "AppImage written to $outdir"
