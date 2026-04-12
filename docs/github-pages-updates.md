# GitHub Pages updater hosting

Vantage can use GitHub Pages as a free static host for the updater feed.

## Resulting URL

For the repository configured in `src-tauri/Cargo.toml`:

- Repository: `wowfactor33/Vantage_Client`
- GitHub Pages base URL: `https://wowfactor33.github.io/Vantage_Client`
- Stable updater endpoint: `https://wowfactor33.github.io/Vantage_Client/stable/latest.json`

## One-time setup

1. Open the GitHub repository in the browser.
2. Go to `Settings`.
3. Open `Pages`.
4. Under `Build and deployment`, pick the branch you want to publish from.
5. Publish the static updater feed files so GitHub Pages serves them.

If you prefer to keep release-feed content out of the main source branch, use a separate branch such as `gh-pages`.

## Local release flow

1. Build the signed release artifacts:

```bash
npm run tauri:build
```

2. Prepare the feed:

```bash
npm run tauri:update:feed
```

Because `src-tauri/Cargo.toml` already contains the GitHub repository URL, the script can infer the GitHub Pages base URL automatically.

3. Upload the generated `release-feed/stable/` contents to the published GitHub Pages branch or repository path.

That folder includes:

- `latest.json`
- `.nojekyll`
- `index.html`
- versioned updater artifacts inside `release-feed/stable/<version>/`

## App configuration

Set this in `src-tauri/.env`:

```bash
VANTAGE_UPDATE_ENDPOINTS=https://wowfactor33.github.io/Vantage_Client/stable/latest.json
```

And keep your public key there too:

```bash
VANTAGE_UPDATE_PUBKEY=...
```
