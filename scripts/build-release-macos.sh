#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "This release script is for macOS only."
  exit 1
fi

echo "Building Vantage with Tauri..."
npx tauri build "$@"

APP_BUNDLE="$(find "$ROOT_DIR/src-tauri/target/release/bundle/macos" -maxdepth 1 -name '*.app' -print | head -n 1)"
if [[ -z "${APP_BUNDLE}" ]]; then
  echo "Could not find the built macOS app bundle."
  exit 1
fi

AUTH_RESOURCE_DIR="$APP_BUNDLE/Contents/Resources/services/vantage-auth-service"
mkdir -p "$AUTH_RESOURCE_DIR"
cp "$ROOT_DIR/services/vantage-auth-service/server.mjs" "$AUTH_RESOURCE_DIR/server.mjs"
cp "$ROOT_DIR/services/vantage-auth-service/package.json" "$AUTH_RESOURCE_DIR/package.json"
if [[ -f "$ROOT_DIR/services/vantage-auth-service/.env.example" ]]; then
  cp "$ROOT_DIR/services/vantage-auth-service/.env.example" "$AUTH_RESOURCE_DIR/.env.example"
fi
if [[ -f "$ROOT_DIR/services/vantage-auth-service/README.md" ]]; then
  cp "$ROOT_DIR/services/vantage-auth-service/README.md" "$AUTH_RESOURCE_DIR/README.md"
fi

STOCK_DMG="$(find "$ROOT_DIR/src-tauri/target/release/bundle/dmg" -maxdepth 1 -name '*.dmg' -print | head -n 1)"
if [[ -z "${STOCK_DMG}" ]]; then
  echo "Could not find the stock DMG emitted by Tauri."
  exit 1
fi

STOCK_BACKUP="${STOCK_DMG%.dmg}-stock.dmg"
KEEP_STOCK_DMG="${VANTAGE_KEEP_STOCK_DMG:-false}"
if [[ "$KEEP_STOCK_DMG" == "true" ]]; then
  if [[ -f "$STOCK_BACKUP" ]]; then
    rm -f "$STOCK_BACKUP"
  fi
  mv "$STOCK_DMG" "$STOCK_BACKUP"
else
  rm -f "$STOCK_DMG"
  STOCK_BACKUP=""
fi

echo "Rebuilding the DMG with the Vantage custom theme..."
"$ROOT_DIR/scripts/build-themed-dmg.sh" "$APP_BUNDLE" "$STOCK_DMG"

echo
if [[ -n "$STOCK_BACKUP" ]]; then
  echo "Stock DMG backup: $STOCK_BACKUP"
fi
echo "Themed DMG ready: $STOCK_DMG"
