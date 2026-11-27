#!/usr/bin/env bash
# Build native macOS "야채한글.app" bundle (Apple Silicon or Intel)
set -euo pipefail

# ---------------------------------------------------------------------------
# Configurable bundle metadata and build paths (override via env vars)
# ---------------------------------------------------------------------------
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

APP_NAME="${APP_NAME:-야채한글}"
BUNDLE_ID="${BUNDLE_ID:-kr.yachae.hangul}"
APP_VERSION="${APP_VERSION:-0.1.0}"
EXECUTABLE_NAME="${EXECUTABLE_NAME:-yachae-hangul}"
CLI_BIN_NAME="${CLI_BIN_NAME:-hwpx-cli}"

TARGET_RELEASE_DIR="${TARGET_RELEASE_DIR:-$ROOT_DIR/target/release}"
APP_BUNDLE="$TARGET_RELEASE_DIR/${APP_NAME}.app"
ICON_SRC="${ICON_SRC:-$ROOT_DIR/assets/yachae-hangul.png}"
ICONSET_DIR="$TARGET_RELEASE_DIR/${EXECUTABLE_NAME}.iconset"
ICON_SIZES=(16 32 64 128 256 512)

build_binaries() {
    echo "==> Building release binary for macOS..."
    cargo build --release \
        --manifest-path "$ROOT_DIR/Cargo.toml" \
        --bin "$EXECUTABLE_NAME" \
        --bin "$CLI_BIN_NAME"
}

prepare_bundle_dirs() {
    rm -rf "$ICONSET_DIR" "$APP_BUNDLE"
    mkdir -p "$ICONSET_DIR" "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"
}

generate_icns() {
    echo "==> Generating macOS .icns icon from $(basename "$ICON_SRC")..."
    local sz sz2
    for sz in "${ICON_SIZES[@]}"; do
        sips -z "$sz" "$sz" "$ICON_SRC" --out "$ICONSET_DIR/icon_${sz}x${sz}.png" >/dev/null
        sz2=$((sz * 2))
        if [ "$sz2" -le 1024 ]; then
            sips -z "$sz2" "$sz2" "$ICON_SRC" --out "$ICONSET_DIR/icon_${sz}x${sz}@2x.png" >/dev/null
        fi
    done
    iconutil -c icns "$ICONSET_DIR" -o "$APP_BUNDLE/Contents/Resources/AppIcon.icns"
    rm -rf "$ICONSET_DIR"
}

install_executable() {
    cp "$TARGET_RELEASE_DIR/$EXECUTABLE_NAME" "$APP_BUNDLE/Contents/MacOS/$EXECUTABLE_NAME"
    chmod +x "$APP_BUNDLE/Contents/MacOS/$EXECUTABLE_NAME"
}

write_info_plist() {
    cat > "$APP_BUNDLE/Contents/Info.plist" << EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleDisplayName</key>
    <string>${APP_NAME}</string>
    <key>CFBundleIdentifier</key>
    <string>${BUNDLE_ID}</string>
    <key>CFBundleVersion</key>
    <string>${APP_VERSION}</string>
    <key>CFBundleShortVersionString</key>
    <string>${APP_VERSION}</string>
    <key>CFBundleExecutable</key>
    <string>${EXECUTABLE_NAME}</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>CFBundleDocumentTypes</key>
    <array>
        <dict>
            <key>CFBundleTypeName</key>
            <string>Hangul HWPX Document</string>
            <key>CFBundleTypeRole</key>
            <string>Editor</string>
            <key>CFBundleTypeExtensions</key>
            <array>
                <string>hwpx</string>
                <string>hwp</string>
            </array>
        </dict>
    </array>
</dict>
</plist>
EOF
}

main() {
    build_binaries
    prepare_bundle_dirs
    generate_icns
    install_executable
    write_info_plist

    echo ""
    echo "SUCCESS! Built macOS app bundle:"
    echo "  $APP_BUNDLE"
    echo "Drag it to /Applications or Desktop, or launch with:"
    echo "  open \"$APP_BUNDLE\""
}

main "$@"
