## macOS signing and notarization

Apple will still warn about an "unidentified" or "unauthorized" developer unless the app is:

1. signed with your Apple Developer `Developer ID Application` certificate
2. notarized by Apple
3. stapled after notarization

### What you need

- an active Apple Developer membership
- a `Developer ID Application` signing certificate installed in Keychain
- your Apple ID email
- your Apple Team ID
- an app-specific password for notarization, or an App Store Connect API key flow

### Typical release flow

```bash
bun run build
bun run tauri build
./scripts/build-themed-dmg.sh \
  "src-tauri/target/release/bundle/macos/Vantage Client.app" \
  "src-tauri/target/release/bundle/dmg/Vantage Client Themed.dmg"

APPLE_ID="you@example.com" \
APPLE_TEAM_ID="TEAMID1234" \
APPLE_APP_PASSWORD="xxxx-xxxx-xxxx-xxxx" \
./scripts/notarize-macos.sh "src-tauri/target/release/bundle/dmg/Vantage Client Themed.dmg"
```

### Important

Notarization does not replace signing. The `.app` or `.dmg` must already be signed with your Apple Developer identity before you submit it.

The themed DMG script generates a custom Finder background with a blocky green install-disk vibe and sets the app and Applications shortcut positions for a cleaner first-run install experience.
