#!/usr/bin/env bash
# Builds SoupMashine-<version>-x86_64.AppImage (the standalone app, all
# features) and the plugin bundles into dist/. Needs Rust plus the ALSA and
# libudev dev packages for the target.
#
#   packaging/appimage/build-appimage.sh                # on x86_64 Linux
#   TARGET=x86_64-unknown-linux-gnu packaging/...       # cross-compile (e.g. from arm64)
#
# Plugins can't live inside an AppImage (hosts scan ~/.vst3 and ~/.clap), so
# they ship as a separate tarball.
set -euo pipefail
cd "$(dirname "$0")/../.."
ROOT=$PWD
TARGET_DIR=${CARGO_TARGET_DIR:-$ROOT/target}
DIST=$ROOT/dist
VERSION=$(cargo metadata --no-deps --format-version 1 | sed -n 's/.*"name":"soupmashine","version":"\([^"]*\)".*/\1/p')
mkdir -p "$DIST"

TARGET_ARGS=()
BIN_DIR=$TARGET_DIR/release
if [ -n "${TARGET:-}" ]; then
  TARGET_ARGS=(--target "$TARGET")
  BIN_DIR=$TARGET_DIR/$TARGET/release
fi

cargo build --release --features full --bin soupmashine "${TARGET_ARGS[@]}"
cargo xtask bundle soupmashine-plugin --release "${TARGET_ARGS[@]}"

# --- AppImage ---
APPDIR=$(mktemp -d)/SoupMashine.AppDir
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/share/applications" "$APPDIR/usr/share/icons/hicolor/scalable/apps"
install -m755 "$BIN_DIR/soupmashine" "$APPDIR/usr/bin/soupmashine"
install -m644 packaging/appimage/soupmashine.desktop "$APPDIR/usr/share/applications/"
install -m644 packaging/appimage/soupmashine.svg "$APPDIR/usr/share/icons/hicolor/scalable/apps/"
cp packaging/appimage/soupmashine.desktop packaging/appimage/soupmashine.svg "$APPDIR/"
ln -s usr/bin/soupmashine "$APPDIR/AppRun"
# libasound and libudev are left to the system on purpose: both are on the
# AppImage excludelist because bundling them breaks ALSA configs and udev.

# appimagetool runs on the build machine's arch; ARCH picks the x86_64 runtime.
HOST_ARCH=$(uname -m)
APPIMAGETOOL=${APPIMAGETOOL:-$TARGET_DIR/appimagetool-$HOST_ARCH.AppImage}
if [ ! -x "$APPIMAGETOOL" ]; then
  mkdir -p "$(dirname "$APPIMAGETOOL")"
  curl -fsSL -o "$APPIMAGETOOL" \
    "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$HOST_ARCH.AppImage"
  chmod +x "$APPIMAGETOOL"
fi
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream "$APPDIR" \
  "$DIST/SoupMashine-$VERSION-x86_64.AppImage"

# --- Plugin bundles ---
tar -C "$TARGET_DIR/bundled" -czf "$DIST/SoupMashine-Drums-plugin-$VERSION-linux-x86_64.tar.gz" \
  "SoupMashine Drums.vst3" "SoupMashine Drums.clap"

(cd "$DIST" && sha256sum ./*"$VERSION"* >"SHA256SUMS-$VERSION.txt")
ls -la "$DIST"
