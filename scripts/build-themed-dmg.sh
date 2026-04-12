#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 2 ]]; then
  echo "Usage: $0 <path-to-app> <output-dmg>"
  exit 1
fi

APP_PATH="$1"
OUTPUT_DMG="$2"
APP_NAME="$(basename "$APP_PATH")"
VOLUME_NAME="Vantage Client"
WORK_DIR="$(mktemp -d)"
STAGING_DIR="$WORK_DIR/staging"
RW_DMG="$WORK_DIR/vantage-temp.dmg"
BACKGROUND_DIR="$STAGING_DIR/.background"
BACKGROUND_PNG="$BACKGROUND_DIR/background.png"
DEVICE=""
MOUNT_POINT=""
SOURCE_BACKGROUND="src-tauri/dmg/background.png"

cleanup() {
  if [[ -n "${DEVICE}" ]]; then
    hdiutil detach "${DEVICE}" -quiet || true
  fi
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

mkdir -p "$BACKGROUND_DIR"
cp -R "$APP_PATH" "$STAGING_DIR/"
ln -s /Applications "$STAGING_DIR/Applications"

if [[ -f "$SOURCE_BACKGROUND" ]]; then
  cp "$SOURCE_BACKGROUND" "$BACKGROUND_PNG"
else
  mkdir -p .swift-module-cache
  swift -module-cache-path ./.swift-module-cache ./scripts/generate_dmg_background.swift "$BACKGROUND_PNG" >/dev/null
fi

hdiutil create -quiet -fs HFS+ -srcfolder "$STAGING_DIR" -volname "$VOLUME_NAME" -format UDRW "$RW_DMG"
ATTACH_OUTPUT="$(hdiutil attach -readwrite -noverify -noautoopen "$RW_DMG")"
DEVICE="$(printf '%s\n' "$ATTACH_OUTPUT" | awk '/Apple_HFS/ {print $1; exit}')"
MOUNT_POINT="$(printf '%s\n' "$ATTACH_OUTPUT" | awk '/Apple_HFS/ {sub(/^[^\t]+\t[^\t]+\t[^\t]+\t/, ""); print; exit}')"
if [[ -z "$MOUNT_POINT" ]]; then
  MOUNT_POINT="/Volumes/$VOLUME_NAME"
fi

osascript <<EOF >/dev/null
tell application "Finder"
  tell disk "$VOLUME_NAME"
    open
    delay 1
    set current view of container window to icon view
    set toolbar visible of container window to false
    set statusbar visible of container window to false
    set the bounds of container window to {120, 120, 1080, 700}
    set viewOptions to the icon view options of container window
    set arrangement of viewOptions to not arranged
    set icon size of viewOptions to 128
    set text size of viewOptions to 14
    try
      set bgAlias to (POSIX file "$MOUNT_POINT/.background/background.png") as alias
      set background picture of viewOptions to bgAlias
    on error
      try
        set background picture of viewOptions to file ".background:background.png"
      end try
    end try
    set position of item "$APP_NAME" of container window to {225, 360}
    set position of item "Applications" of container window to {735, 360}
    close
    open
    update without registering applications
    delay 2
  end tell
end tell
EOF

hdiutil detach "$DEVICE" -quiet
DEVICE=""

mkdir -p "$(dirname "$OUTPUT_DMG")"
hdiutil convert "$RW_DMG" -quiet -format UDZO -imagekey zlib-level=9 -o "$OUTPUT_DMG"
echo "Created themed DMG at $OUTPUT_DMG"
