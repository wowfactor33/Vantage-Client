#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "This release script is for macOS only."
  exit 1
fi

TAURI_CONFIG="$ROOT_DIR/src-tauri/tauri.conf.json"
TAURI_ENV="$ROOT_DIR/src-tauri/.env"
TAURI_CONFIG_BACKUP=""

restore_tauri_config() {
  if [[ -n "$TAURI_CONFIG_BACKUP" && -f "$TAURI_CONFIG_BACKUP" ]]; then
    mv "$TAURI_CONFIG_BACKUP" "$TAURI_CONFIG"
  fi
}

trap restore_tauri_config EXIT

if [[ -f "$TAURI_ENV" ]]; then
  set -a
  # shellcheck disable=SC1090
  source "$TAURI_ENV"
  set +a
fi

if [[ -n "${VANTAGE_UPDATE_PUBKEY:-}" ]]; then
  NORMALIZED_PUBKEY="$(printf '%s' "$VANTAGE_UPDATE_PUBKEY" | tr -cd 'A-Za-z0-9+/=')"
  if [[ -z "$NORMALIZED_PUBKEY" ]]; then
    echo "VANTAGE_UPDATE_PUBKEY was provided, but it became empty after normalization."
    exit 1
  fi

  TAURI_CONFIG_BACKUP="$(mktemp "$ROOT_DIR/src-tauri/tauri.conf.json.backup.XXXXXX")"
  cp "$TAURI_CONFIG" "$TAURI_CONFIG_BACKUP"

  python3 - "$TAURI_CONFIG" "$NORMALIZED_PUBKEY" <<'PY'
import json
import pathlib
import sys

config_path = pathlib.Path(sys.argv[1])
pubkey = sys.argv[2]
config = json.loads(config_path.read_text())
plugins = config.setdefault("plugins", {})
updater = plugins.setdefault("updater", {})
updater["pubkey"] = pubkey
config_path.write_text(json.dumps(config, indent=2) + "\n")
PY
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
