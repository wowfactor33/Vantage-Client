#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <path-to-app-or-dmg>"
  exit 1
fi

if [[ -z "${APPLE_ID:-}" || -z "${APPLE_TEAM_ID:-}" || -z "${APPLE_APP_PASSWORD:-}" ]]; then
  echo "Missing notarization credentials."
  echo "Set APPLE_ID, APPLE_TEAM_ID, and APPLE_APP_PASSWORD first."
  exit 1
fi

ARTIFACT_PATH="$1"

echo "Submitting ${ARTIFACT_PATH} for notarization..."
xcrun notarytool submit "${ARTIFACT_PATH}" \
  --apple-id "${APPLE_ID}" \
  --team-id "${APPLE_TEAM_ID}" \
  --password "${APPLE_APP_PASSWORD}" \
  --wait

if [[ "${ARTIFACT_PATH}" == *.dmg ]]; then
  echo "Stapling notarization ticket to ${ARTIFACT_PATH}..."
  xcrun stapler staple "${ARTIFACT_PATH}"
elif [[ "${ARTIFACT_PATH}" == *.app ]]; then
  echo "Stapling notarization ticket to ${ARTIFACT_PATH}..."
  xcrun stapler staple "${ARTIFACT_PATH}"
fi

echo "Notarization complete."
