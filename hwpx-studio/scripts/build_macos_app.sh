#!/usr/bin/env bash
# Build native or Universal macOS "야채한글.app" bundle (Apple Silicon + Intel)
set -euo pipefail

# ---------------------------------------------------------------------------
# Configurable bundle metadata and build paths (override via env vars or flags)
# ---------------------------------------------------------------------------
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ROOT_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"

read_workspace_version() {
    awk '
        /^\[workspace\.package\]/ { in_pkg = 1; next }
        /^\[/ { in_pkg = 0 }
        in_pkg && /^version[[:space:]]*=/ {
            gsub(/.*=[[:space:]]*"/, "")
            gsub(/".*/, "")
            print
            exit
        }
    ' "$ROOT_DIR/Cargo.toml"
}

APP_NAME="${APP_NAME:-야채한글}"
BUNDLE_ID="${BUNDLE_ID:-kr.yachae.hangul}"
APP_VERSION="${APP_VERSION:-$(read_workspace_version)}"
APP_VERSION="${APP_VERSION:-0.1.0}"
EXECUTABLE_NAME="${EXECUTABLE_NAME:-yachae-hangul}"
CLI_BIN_NAME="${CLI_BIN_NAME:-hwpx-cli}"
ARCH="${ARCH:-native}" # native | arm64 | x86_64 | universal
MACOSX_DEPLOYMENT_TARGET="${MACOSX_DEPLOYMENT_TARGET:-11.0}"
CODESIGN_IDENTITY="${CODESIGN_IDENTITY:--}" # "-" for ad-hoc signing, or "Developer ID Application: ..."

TARGET_RELEASE_DIR="${TARGET_RELEASE_DIR:-$ROOT_DIR/target/release}"
ICON_SRC="${ICON_SRC:-$ROOT_DIR/assets/yachae-hangul.png}"
ICON_SIZES=(16 32 128 256 512)

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Build the macOS "${APP_NAME}.app" application bundle.

Options:
  --arch <native|arm64|x86_64|universal>  Target CPU architecture (default: ${ARCH})
  --universal                             Shorthand for --arch universal
  --output-dir <dir>                      Output directory for ${APP_NAME}.app (default: ${TARGET_RELEASE_DIR})
  -h, --help                              Show this help message

Environment variables:
  APP_NAME, BUNDLE_ID, APP_VERSION, ARCH, TARGET_RELEASE_DIR,
  ICON_SRC, MACOSX_DEPLOYMENT_TARGET, CODESIGN_IDENTITY
EOF
}

parse_args() {
    while [ "$#" -gt 0 ]; do
        case "$1" in
            --arch)
                [ "$#" -ge 2 ] || { echo "Error: --arch requires a value" >&2; exit 1; }
                ARCH="$2"
                shift 2
                ;;
            --universal)
                ARCH="universal"
                shift
                ;;
            --output-dir)
                [ "$#" -ge 2 ] || { echo "Error: --output-dir requires a value" >&2; exit 1; }
                TARGET_RELEASE_DIR="$2"
                shift 2
                ;;
            -h|--help)
                usage
                exit 0
                ;;
            *)
                echo "Error: Unknown option: $1" >&2
                usage >&2
                exit 1
                ;;
        esac
    done
}

require_macos() {
    if [ "$(uname -s)" != "Darwin" ]; then
        echo "Error: $(basename "$0") must be run on macOS (needs sips, iconutil, lipo, codesign)." >&2
        echo "Tip: On Linux or Windows, trigger the GitHub Actions workflow 'Build macOS DMG Installer' to build on GitHub's macOS runners." >&2
        exit 1
    fi
}

ensure_rust_target() {
    local target="$1"
    if command -v rustup >/dev/null 2>&1; then
        if ! rustup target list --installed | grep -qx "$target"; then
            echo "==> Installing Rust target ${target}..."
            rustup target add "$target"
        fi
    fi
}

cargo_build_target() {
    local target="$1"
    export MACOSX_DEPLOYMENT_TARGET
    if [ -z "$target" ]; then
        echo "==> Building release binaries for native macOS host (MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET})..."
        cargo build --release \
            --manifest-path "$ROOT_DIR/Cargo.toml" \
            --bin "$EXECUTABLE_NAME" \
            --bin "$CLI_BIN_NAME"
    else
        ensure_rust_target "$target"
        echo "==> Building release binaries for ${target} (MACOSX_DEPLOYMENT_TARGET=${MACOSX_DEPLOYMENT_TARGET})..."
        cargo build --release \
            --manifest-path "$ROOT_DIR/Cargo.toml" \
            --target "$target" \
            --bin "$EXECUTABLE_NAME" \
            --bin "$CLI_BIN_NAME"
    fi
}

build_binaries() {
    case "$ARCH" in
        native)
            cargo_build_target ""
            ;;
        arm64|aarch64)
            ARCH="arm64"
            cargo_build_target "aarch64-apple-darwin"
            ;;
        x86_64|amd64|intel)
            ARCH="x86_64"
            cargo_build_target "x86_64-apple-darwin"
            ;;
        universal)
            cargo_build_target "aarch64-apple-darwin"
            cargo_build_target "x86_64-apple-darwin"
            ;;
        *)
            echo "Error: Unsupported --arch value '${ARCH}'. Use native, arm64, x86_64, or universal." >&2
            exit 1
            ;;
    esac
}

prepare_bundle_dirs() {
    APP_BUNDLE="$TARGET_RELEASE_DIR/${APP_NAME}.app"
    ICONSET_DIR="$TARGET_RELEASE_DIR/${EXECUTABLE_NAME}.iconset"
    mkdir -p "$TARGET_RELEASE_DIR"
    rm -rf "$ICONSET_DIR" "$APP_BUNDLE"
    mkdir -p "$ICONSET_DIR" "$APP_BUNDLE/Contents/MacOS" "$APP_BUNDLE/Contents/Resources"
}

generate_icns() {
    if [ ! -f "$ICON_SRC" ]; then
        echo "Error: Icon source not found at ${ICON_SRC}" >&2
        exit 1
    fi
    echo "==> Generating macOS AppIcon.icns from $(basename "$ICON_SRC")..."
    local sz sz2
    for sz in "${ICON_SIZES[@]}"; do
        sips -s format png -z "$sz" "$sz" "$ICON_SRC" --out "$ICONSET_DIR/icon_${sz}x${sz}.png" >/dev/null
        sz2=$((sz * 2))
        sips -s format png -z "$sz2" "$sz2" "$ICON_SRC" --out "$ICONSET_DIR/icon_${sz}x${sz}@2x.png" >/dev/null
    done
    iconutil -c icns "$ICONSET_DIR" -o "$APP_BUNDLE/Contents/Resources/AppIcon.icns"
    rm -rf "$ICONSET_DIR"
}

install_binary() {
    local bin_name="$1"
    local dest="$APP_BUNDLE/Contents/MacOS/$bin_name"
    case "$ARCH" in
        native)
            cp "$ROOT_DIR/target/release/$bin_name" "$dest"
            ;;
        arm64)
            cp "$ROOT_DIR/target/aarch64-apple-darwin/release/$bin_name" "$dest"
            ;;
        x86_64)
            cp "$ROOT_DIR/target/x86_64-apple-darwin/release/$bin_name" "$dest"
            ;;
        universal)
            echo "==> Creating Universal Mach-O binary for ${bin_name}..."
            lipo -create \
                "$ROOT_DIR/target/aarch64-apple-darwin/release/$bin_name" \
                "$ROOT_DIR/target/x86_64-apple-darwin/release/$bin_name" \
                -output "$dest"
            ;;
    esac
    chmod +x "$dest"
}

install_executables() {
    install_binary "$EXECUTABLE_NAME"
    install_binary "$CLI_BIN_NAME"
}

write_info_plist() {
    cat > "$APP_BUNDLE/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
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
    <key>CFBundleIconName</key>
    <string>AppIcon</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>LSMinimumSystemVersion</key>
    <string>${MACOSX_DEPLOYMENT_TARGET}</string>
    <key>LSApplicationCategoryType</key>
    <string>public.app-category.productivity</string>
    <key>NSPrincipalClass</key>
    <string>NSApplication</string>
    <key>NSHighResolutionCapable</key>
    <true/>
    <key>CFBundleDocumentTypes</key>
    <array>
        <dict>
            <key>CFBundleTypeName</key>
            <string>Hangul HWPX Document</string>
            <key>CFBundleTypeRole</key>
            <string>Editor</string>
            <key>CFBundleTypeIconFile</key>
            <string>AppIcon</string>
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

sign_bundle() {
    if ! command -v codesign >/dev/null 2>&1; then
        echo "Warning: codesign not found; skipping code signing." >&2
        return
    fi

    if [ "$CODESIGN_IDENTITY" = "-" ]; then
        echo "==> Ad-hoc signing ${APP_NAME}.app..."
        codesign --force --deep --sign - "$APP_BUNDLE"
    else
        echo "==> Signing ${APP_NAME}.app with identity '${CODESIGN_IDENTITY}'..."
        codesign --force --deep --options runtime --timestamp --sign "$CODESIGN_IDENTITY" "$APP_BUNDLE"
    fi
    codesign --verify --deep --strict "$APP_BUNDLE"
}

main() {
    parse_args "$@"
    require_macos
    build_binaries
    prepare_bundle_dirs
    generate_icns
    install_executables
    write_info_plist
    sign_bundle

    echo ""
    echo "SUCCESS! Built macOS app bundle (${ARCH}):"
    echo "  $APP_BUNDLE"
    if command -v lipo >/dev/null 2>&1; then
        echo "Architectures: $(lipo -archs "$APP_BUNDLE/Contents/MacOS/$EXECUTABLE_NAME")"
    fi
    echo "Drag it to /Applications or launch with:"
    echo "  open \"$APP_BUNDLE\""
}

main "$@"
