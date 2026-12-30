#!/bin/sh
# Build, package and install mThreads.app on macOS.
#   ./packaging/macos/install.sh              build release, bundle /Applications/mThreads.app, link CLI
#   ./packaging/macos/install.sh --no-build   reuse existing target/release/mthreads
#   ./packaging/macos/install.sh --uninstall  remove app and CLI symlink
set -eu

APP_NAME="mThreads.app"
APP_DEST="/Applications/$APP_NAME"
CLI_DIR="$HOME/.cargo/bin"
CLI_LINK="$CLI_DIR/mthreads"
REPO_ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
VERSION="$(awk -F'"' '/^version =/{print $2; exit}' "$REPO_ROOT/Cargo.toml")"

if [ "${1:-}" = "--uninstall" ]; then
    rm -rf "$APP_DEST" "$CLI_LINK"
    echo "Removed $APP_DEST and $CLI_LINK."
    exit 0
fi

if [ "${1:-}" != "--no-build" ]; then
    echo "Building mthreads (release)..."
    (cd "$REPO_ROOT" && cargo build --release)
fi

BIN="$REPO_ROOT/target/release/mthreads"
if [ ! -x "$BIN" ]; then
    echo "Error: $BIN not found. Run without --no-build first." >&2
    exit 1
fi

TMP_APP="$(mktemp -d)/$APP_NAME"
mkdir -p "$TMP_APP/Contents/MacOS" "$TMP_APP/Contents/Resources"
cp "$BIN" "$TMP_APP/Contents/MacOS/mthreads"
chmod +x "$TMP_APP/Contents/MacOS/mthreads"

if [ -f "$REPO_ROOT/assets/icon.png" ]; then
    sips -s format icns "$REPO_ROOT/assets/icon.png" --out "$TMP_APP/Contents/Resources/AppIcon.icns" >/dev/null
fi

cat > "$TMP_APP/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>mThreads</string>
  <key>CFBundleDisplayName</key>
  <string>mThreads</string>
  <key>CFBundleIdentifier</key>
  <string>io.github.dipanshwave.mthreads</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleExecutable</key>
  <string>mthreads</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>LSMinimumSystemVersion</key>
  <string>11.0</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>CFBundleDocumentTypes</key>
  <array>
    <dict>
      <key>CFBundleTypeName</key>
      <string>mThreads Graph</string>
      <key>CFBundleTypeRole</key>
      <string>Editor</string>
      <key>CFBundleTypeExtensions</key>
      <array>
        <string>mthx</string>
        <string>madhu</string>
      </array>
    </dict>
  </array>
</dict>
</plist>
EOF

rm -rf "$APP_DEST"
cp -R "$TMP_APP" "$APP_DEST"
rm -rf "$(dirname "$TMP_APP")"
codesign --force --deep --sign - "$APP_DEST"

mkdir -p "$CLI_DIR"
ln -sf "$APP_DEST/Contents/MacOS/mthreads" "$CLI_LINK"

echo "Installed $APP_DEST (v${VERSION}) and linked $CLI_LINK"
