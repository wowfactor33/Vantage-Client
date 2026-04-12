# GitHub Releases for Vantage

Use GitHub Releases for packaged app files.

Do not commit DMGs, ZIPs, or other large release artifacts into the source repository. Keep source code in `main`, and let GitHub Releases hold the downloadable builds.

## What the workflow does

The workflow at `.github/workflows/release.yml` is designed to:

- build the macOS app and themed DMG
- create or update a GitHub Release
- attach the DMG and updater artifacts to that release
- publish `release-feed/` to GitHub Pages so in-app updates can work

## One-time GitHub setup

### 1. Enable GitHub Pages

In your repository:

1. Open `Settings`
2. Open `Pages`
3. Set the source to `GitHub Actions`

### 2. Add repository secrets

Open `Settings` -> `Secrets and variables` -> `Actions`, then add:

- `TAURI_SIGNING_PRIVATE_KEY`
- `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
- `VANTAGE_UPDATE_PUBKEY`

Use the contents of:

- `src-tauri/keys/updater.key` for `TAURI_SIGNING_PRIVATE_KEY`
- your chosen password for `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`
- `src-tauri/keys/updater.key.pub` for `VANTAGE_UPDATE_PUBKEY`

## Making a release

### Option 1. Push a version tag

```bash
git tag v1.0.1
git push origin v1.0.1
```

### Option 2. Run it from GitHub

1. Open `Actions`
2. Open `Release Vantage Client`
3. Click `Run workflow`
4. Enter a tag like `v1.0.1`

## Result

After the workflow finishes:

- the DMG is attached to the GitHub Release
- updater files are published to GitHub Pages
- the updater endpoint should be:

```text
https://wowfactor33.github.io/Vantage-Client/stable/latest.json
```

## Notes

- This workflow is currently aimed at your macOS release path.
- If you later add Windows or Linux packaging, we can extend the workflow into a multi-platform matrix.
- Notarization is still separate from GitHub Releases. Releases make distribution easier, but Apple notarization is what removes the damaged/untrusted warning for normal macOS users.
