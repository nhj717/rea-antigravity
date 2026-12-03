#!/usr/bin/env bash
# Build a macOS drag-to-Applications .dmg installer for 야채한글 (Universal by default)
set -euo pipefail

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
APP_VERSION="${APP_VERSION:-$(read_workspace_version)}"
APP_VERSION="${APP_VERSION:-0.1.0}"
ARCH="${ARCH:-universal}" # universal | arm64 | x86_64 | native
TARGET_RELEASE_DIR="${TARGET_RELEASE_DIR:-$ROOT_DIR/target/release}"
OUTPUT_DIR="${OUTPUT_DIR:-$TARGET_RELEASE_DIR}"
VOLUME_NAME="${VOLUME_NAME:-${APP_NAME} ${APP_VERSION}}"
CODESIGN_IDENTITY="${CODESIGN_IDENTITY:--}"
SKIP_BUILD=0
SKIP_FINDER_UI="${SKIP_FINDER_UI:-0}"
DMG_NAME="${DMG_NAME:-}"

if [ "${CI:-}" = "true" ] || [ "${CI:-}" = "1" ]; then
    SKIP_FINDER_UI=1
fi

WORK_DIR=""
MOUNT_DIR=""

cleanup() {
    if [ -n "$MOUNT_DIR" ] && [ -d "$MOUNT_DIR" ]; then
        hdiutil detach "$MOUNT_DIR" -quiet 2>/dev/null || hdiutil detach "$MOUNT_DIR" -force -quiet 2>/dev/null || true
    fi
    if [ -n "$WORK_DIR" ] && [ -d "$WORK_DIR" ]; then
        rm -rf "$WORK_DIR"
    fi
}
trap cleanup EXIT

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Build a macOS .dmg installer containing "${APP_NAME}.app" and an Applications shortcut.

Options:
  --arch <universal|arm64|x86_64|native>  Target CPU architecture (default: ${ARCH})
  --skip-build                            Package an existing "${APP_NAME}.app" without rebuilding
  --output-dir <dir>                      Output directory for the .dmg (default: ${OUTPUT_DIR})
  --no-finder-ui                          Skip Finder AppleScript window styling (auto-enabled in CI)
  -h, --help                              Show this help message

Environment variables:
  APP_NAME, APP_VERSION, ARCH, TARGET_RELEASE_DIR, OUTPUT_DIR,
  VOLUME_NAME, DMG_NAME, CODESIGN_IDENTITY, SKIP_FINDER_UI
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
            --skip-build)
                SKIP_BUILD=1
                shift
                ;;
            --output-dir)
                [ "$#" -ge 2 ] || { echo "Error: --output-dir requires a value" >&2; exit 1; }
                OUTPUT_DIR="$2"
                shift 2
                ;;
            --no-finder-ui)
                SKIP_FINDER_UI=1
                shift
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

    case "$ARCH" in
        aarch64) ARCH="arm64" ;;
        amd64|intel) ARCH="x86_64" ;;
        universal|arm64|x86_64|native) ;;
        *)
            echo "Error: Unsupported --arch value '${ARCH}'. Use universal, arm64, x86_64, or native." >&2
            exit 1
            ;;
    esac
}

require_macos() {
    if [ "$(uname -s)" != "Darwin" ]; then
        echo "Error: $(basename "$0") must be run on macOS (needs hdiutil, sips, iconutil, lipo)." >&2
        echo "Tip: On Linux or Windows, run the GitHub Actions workflow 'Build macOS DMG Installer' to build and download the Universal .dmg." >&2
        exit 1
    fi
}

build_app_bundle() {
    APP_BUNDLE="$TARGET_RELEASE_DIR/${APP_NAME}.app"
    if [ "$SKIP_BUILD" -eq 1 ]; then
        if [ ! -d "$APP_BUNDLE" ]; then
            echo "Error: --skip-build was set, but '${APP_BUNDLE}' does not exist." >&2
            exit 1
        fi
        echo "==> Reusing existing app bundle: $APP_BUNDLE"
        return
    fi

    APP_NAME="$APP_NAME" \
    APP_VERSION="$APP_VERSION" \
    TARGET_RELEASE_DIR="$TARGET_RELEASE_DIR" \
    CODESIGN_IDENTITY="$CODESIGN_IDENTITY" \
    "$SCRIPT_DIR/build_macos_app.sh" --arch "$ARCH"
}

try_create_dmg_tool() {
    if ! command -v create-dmg >/dev/null 2>&1; then
        return 1
    fi

    local stage_dir="$WORK_DIR/stage-create-dmg"
    rm -rf "$stage_dir"
    mkdir -p "$stage_dir"
    ditto "$APP_BUNDLE" "$stage_dir/${APP_NAME}.app"
    rm -f "$DMG_PATH"

    local args=(
        --volname "$VOLUME_NAME"
        --window-pos 200 120
        --window-size 600 380
        --icon-size 110
        --icon "${APP_NAME}.app" 165 180
        --hide-extension "${APP_NAME}.app"
        --app-drop-link 435 180
        --no-internet-enable
        --hdiutil-quiet
    )
    if [ -f "$APP_BUNDLE/Contents/Resources/AppIcon.icns" ]; then
        args+=(--volicon "$APP_BUNDLE/Contents/Resources/AppIcon.icns")
    fi
    if [ "$SKIP_FINDER_UI" -eq 1 ]; then
        args+=(--skip-jenkins)
    fi

    echo "==> Packaging DMG with create-dmg..."
    if create-dmg "${args[@]}" "$DMG_PATH" "$stage_dir"; then
        return 0
    fi

    echo "Warning: create-dmg failed; falling back to built-in hdiutil..." >&2
    rm -f "$DMG_PATH"
    return 1
}

apply_finder_layout_best_effort() {
    local vol_name="$1"
    if [ "$SKIP_FINDER_UI" -eq 1 ] || ! command -v osascript >/dev/null 2>&1; then
        return 0
    fi

    echo "==> Applying Finder icon layout (best-effort)..."
    osascript <<EOF >/dev/null 2>&1 || echo "Note: Skipping Finder layout styling (headless or Automation permission declined)."
tell application "Finder"
    tell disk "${vol_name}"
        open
        set current view of container window to icon view
        set toolbar visible of container window to false
        set statusbar visible of container window to false
        set the bounds of container window to {200, 120, 800, 500}
        set viewOptions to the icon view options of container window
        set arrangement of viewOptions to not arranged
        set icon size of viewOptions to 110
        set position of item "${APP_NAME}.app" of container window to {165, 180}
        set position of item "Applications" of container window to {435, 180}
        close
        open
        update without registering applications
        delay 1
        close
    end tell
end tell
EOF
}

build_dmg_with_hdiutil() {
    local stage_dir="$WORK_DIR/stage-hdiutil"
    local rw_dmg="$WORK_DIR/temp-rw.dmg"
    local mount_point="$WORK_DIR/mnt"

    rm -rf "$stage_dir" "$mount_point" "$rw_dmg" "$DMG_PATH"
    mkdir -p "$stage_dir"

    echo "==> Staging ${APP_NAME}.app and Applications shortcut..."
    ditto "$APP_BUNDLE" "$stage_dir/${APP_NAME}.app"
    ln -s /Applications "$stage_dir/Applications"
    if [ -f "$APP_BUNDLE/Contents/Resources/AppIcon.icns" ]; then
        cp "$APP_BUNDLE/Contents/Resources/AppIcon.icns" "$stage_dir/.VolumeIcon.icns"
    fi

    echo "==> Creating temporary read-write disk image..."
    local created=0 attempt
    for attempt in 1 2 3; do
        if hdiutil create -volname "$VOLUME_NAME" -srcfolder "$stage_dir" -ov -format UDRW -fs HFS+ "$rw_dmg" >/dev/null 2>&1 \
            || hdiutil create -volname "$VOLUME_NAME" -srcfolder "$stage_dir" -ov -format UDRW "$rw_dmg" >/dev/null; then
            created=1
            break
        fi
        echo "Warning: hdiutil create attempt ${attempt} failed; retrying in 2s..." >&2
        rm -f "$rw_dmg"
        sleep 2
    done
    if [ "$created" -ne 1 ]; then
        echo "Error: Failed to create temporary read-write DMG." >&2
        exit 1
    fi

    if [ "$SKIP_FINDER_UI" -eq 1 ]; then
        mkdir -p "$mount_point"
        hdiutil attach -readwrite -noverify -noautoopen -nobrowse -mountpoint "$mount_point" "$rw_dmg" >/dev/null
        MOUNT_DIR="$mount_point"
    else
        local attach_out
        attach_out="$(hdiutil attach -readwrite -noverify -noautoopen "$rw_dmg")"
        MOUNT_DIR="$(echo "$attach_out" | awk -F'\t' 'NF >= 3 && $3 ~ /^\/Volumes\// {print $3; exit}')"
    fi

    if [ -z "$MOUNT_DIR" ] || [ ! -d "$MOUNT_DIR" ]; then
        echo "Error: Failed to locate mounted DMG volume." >&2
        exit 1
    fi

    if [ -f "$MOUNT_DIR/.VolumeIcon.icns" ] && command -v SetFile >/dev/null 2>&1; then
        echo "==> Applying custom volume icon attribute..."
        SetFile -c icnC "$MOUNT_DIR/.VolumeIcon.icns" 2>/dev/null || true
        SetFile -a C "$MOUNT_DIR" 2>/dev/null || true
    fi

    apply_finder_layout_best_effort "$(basename "$MOUNT_DIR")"

    sync
    local detached=0
    for _ in 1 2 3 4 5; do
        if hdiutil detach "$MOUNT_DIR" -quiet 2>/dev/null; then
            detached=1
            break
        fi
        sleep 1
    done
    if [ "$detached" -ne 1 ]; then
        hdiutil detach "$MOUNT_DIR" -force -quiet
    fi
    MOUNT_DIR=""

    echo "==> Compressing final read-only DMG..."
    hdiutil convert "$rw_dmg" \
        -format UDZO \
        -imagekey zlib-level=9 \
        -ov \
        -o "$DMG_PATH" >/dev/null
}

finalize_dmg() {
    if [ "$CODESIGN_IDENTITY" != "-" ] && command -v codesign >/dev/null 2>&1; then
        echo "==> Signing DMG with identity '${CODESIGN_IDENTITY}'..."
        codesign --force --timestamp --sign "$CODESIGN_IDENTITY" "$DMG_PATH"
    fi

    local dmg_file
    dmg_file="$(basename "$DMG_PATH")"
    (
        cd "$OUTPUT_DIR"
        shasum -a 256 "$dmg_file" > "${dmg_file}.sha256"
    )

    echo ""
    echo "SUCCESS! Built macOS DMG installer:"
    echo "  DMG:    $DMG_PATH"
    echo "  SHA256: $(cat "${DMG_PATH}.sha256")"
    echo ""
    echo "To test it on macOS:"
    echo "  open \"$DMG_PATH\""
    echo "Then drag \"${APP_NAME}.app\" onto the \"Applications\" folder icon."
}

main() {
    parse_args "$@"
    require_macos
    mkdir -p "$OUTPUT_DIR"
    local tmp_base="${TMPDIR:-/tmp}"
    tmp_base="${tmp_base%/}"
    WORK_DIR="$(mktemp -d "${tmp_base}/yachae-dmg.XXXXXX")"
    WORK_DIR="$(cd "$WORK_DIR" && pwd -P)"

    if [ -n "$DMG_NAME" ]; then
        DMG_PATH="$OUTPUT_DIR/$DMG_NAME"
    else
        DMG_PATH="$OUTPUT_DIR/yachae-hangul-${APP_VERSION}-macos-${ARCH}.dmg"
    fi

    build_app_bundle

    if ! try_create_dmg_tool; then
        build_dmg_with_hdiutil
    fi

    finalize_dmg
}

main "$@"
