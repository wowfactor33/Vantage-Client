# Vantage Client

<p align="center">
  <img src="icon.png" width="120" alt="Vantage Client" />
</p>

<p align="center">
  <strong>Under construction: a barebones PvP-focused Minecraft launcher foundation.</strong>
</p>

<p align="center">
  Legacy + modern combat, instance-based profiles, launcher-managed runtimes, and an open-source roadmap.
</p>

<p align="center">
  <img alt="Status" src="https://img.shields.io/badge/status-under%20construction-f59e0b" />
  <img alt="Stack" src="https://img.shields.io/badge/stack-Tauri%20%2B%20Svelte%20%2B%20Rust-38bdf8" />
  <img alt="License" src="https://img.shields.io/badge/license-GPL--3.0-22c55e" />
</p>

## Status

Vantage is still under construction.

For now, Vantage should be treated as a compile-from-source development project. Prebuilt public releases are planned for the future, but this repository is not yet positioned as a finished packaged launcher download.

This repository currently represents the barebones open-source foundation for the launcher, not a finished public release. The goal is to build a Minecraft launcher specialized for PvP players who move between legacy combat and modern combat while still wanting strong performance, clean HUD choices, mod preset support, instance management, and account-aware launching.

At the moment, this repository is focused on the core launcher architecture:

- a Tauri + Svelte desktop client
- a Rust backend for launching and runtime management
- PvP-oriented mode and preset logic
- instance-based profile handling
- managed Java/runtime support
- mod installation and preset plumbing
- early Microsoft/Minecraft account flow infrastructure

## Vision

Vantage is meant to become a PvP-first launcher for players who want one home for:

- legacy click-based combat
- modern cooldown-based combat
- high-FPS optimized mod stacks
- separate instances for different servers and playstyles
- clean presets instead of a blank folder every time
- open-source development instead of closed launcher ecosystems

## What Vantage Is Intended To Do

Vantage is being built as a PvP-first launcher that eventually aims to provide:

- support for both legacy combat and modern combat setups
- CurseForge-style instances with separate versions, presets, and mod selections
- system default presets and user-created presets
- optimized starter stacks for PvP and high FPS
- managed Java installation and version routing
- integrated mod discovery and installs
- configurable onboarding instead of forced features
- a lightweight, open-source alternative to closed PvP launchers

## Current Highlights

Even in its barebones state, the project already includes work toward:

- legacy and modern PvP profile selection
- instance-based launcher flow
- system preset and custom preset support
- Modrinth-backed mod installs
- managed Java detection and installation
- launcher-side setup wizard flow
- launcher UI for play, presets, mods, console, and settings
- auth-service groundwork for Microsoft/Minecraft sign-in

This means the project is usable as a development foundation, but it should still be treated as an in-progress build rather than a polished end-user launcher.

## Preview

UI and workflow are still evolving, but the launcher is already structured around:

- a Play screen with account-aware launching
- CurseForge-style instance direction with per-instance presets
- PvP mode switching between legacy and modern combat
- mod queueing, preset selection, and managed runtime controls

If you are reviewing this repository, treat the current UI as a functional development preview rather than final product design.

## Roadmap

Short-term priorities:

- finish the instance system so every profile fully owns its version, preset, and mod state
- expand system presets for more PvP use cases
- improve login and account ownership flow
- make the onboarding flow feel more commercial-ready
- add more direct mod-management quality-of-life tools

Mid-term goals:

- dual-provider mod installs from both Modrinth and CurseForge
- smarter modpack and preset merging
- more polished instance management UI
- deeper launcher configuration without forcing users into technical setup
- stronger commercial-readiness around account, session, and runtime handling

## Build

Requirements:

- Rust
- Node.js
- Bun

```bash
git clone https://github.com/wowfactor33/Vantage-Client
cd Vantage-Client
bun install
bun run tauri dev
```

For the local auth service:

```bash
bun run auth:dev
```

At the current stage, building from source is the expected way to run Vantage.

## Future Releases

Future releases are planned once the launcher foundation is more stable. Those releases are expected to focus on:

- cleaner end-user onboarding
- more complete instance and preset workflows
- stronger account/session handling
- broader mod-management support
- packaged builds that do not require compiling the repository manually

## Why Open Source

Vantage is intended to stay open-source. The goal is to build original launcher infrastructure and avoid depending on stolen or closed client code. This repository is meant to be a clean development base for that work.

## FAQ

### Is Vantage finished?

No. This repository is still under active development and should be treated as a barebones foundation.

### Is this trying to copy or repackage a closed-source PvP client?

No. The intent is to build original launcher infrastructure in an open-source repository.

### What is the current focus?

The current focus is the launcher core: instances, presets, runtime handling, mod plumbing, and account/auth architecture.

### Is this meant to support both legacy and modern combat?

Yes. Supporting both legacy PvP and modern PvP is one of the core goals of the project.

### Is this repository the final commercial product?

No. This repository is the open-source foundation and development base. The current code should be viewed as in-progress infrastructure.

## Project Structure

```text
src/                              Svelte frontend
src/lib/components/               Launcher UI
src/lib/stores/                   Launcher, preset, mod, and instance state
src-tauri/                        Rust backend
src-tauri/src/lib.rs              Tauri commands
src-tauri/src/minecraft.rs        Launch/bootstrap logic
src-tauri/src/java.rs             Managed Java/runtime handling
src-tauri/src/modrinth.rs         Modrinth install/search logic
src-tauri/src/auth.rs             Account/auth flow
services/vantage-auth-service/    Local auth service prototype
```

## License

This project is subject to the GNU General Public License v3.0. This does only apply for source code located directly in this clean repository. During the development and compilation process, additional source code may be used to which we have obtained no rights. Such code is not covered by the GPL license.

For those who are unfamiliar with the license, here is a summary of its main points. This is by no means legal advice nor legally binding.

You are allowed to

- use
- share
- modify

this project entirely or partially for free and even commercially. However, please consider the following:

- You must disclose the source code of your modified work and the source code you took from this project. This means you are not allowed to use code from this project (even partially) in a closed-source (or even obfuscated) application.
- Your modified application must also be licensed under the GPL.
- Do the above and share your source code with everyone; just like we do.
## macOS release build

For now, Vantage is meant to be compiled locally. On macOS, the normal release command now builds the app with Tauri and then replaces the plain generated disk image with the custom Vantage-themed DMG:

```bash
npm run tauri:build
```

If you ever need the unmodified Tauri output for debugging, you can still use:

```bash
npm run tauri:build:stock
```

Before building a tester or release `.dmg`, set `VANTAGE_AUTH_SERVICE_URL` in [`src-tauri/.env`](/Users/wesley/Downloads/files/src-tauri/.env.example) so the packaged app knows which hosted Microsoft sign-in service to use.

## Hosted Microsoft sign-in

Packaged Vantage builds are now expected to use a hosted auth helper instead of a local `localhost:8787` listener.

- Free hosting guide: [`docs/hosted-auth-service.md`](/Users/wesley/Downloads/files/docs/hosted-auth-service.md)
- Service source: [`services/vantage-auth-service`](/Users/wesley/Downloads/files/services/vantage-auth-service/README.md)
- Render blueprint: [`render.yaml`](/Users/wesley/Downloads/files/render.yaml)

## In-app updates

Vantage now includes a Tauri v2 updater flow so testers do not need to manually reinstall every build once the release feed is configured.

Set these in `src-tauri/.env` for release builds:

```bash
VANTAGE_UPDATE_PUBKEY=...
VANTAGE_UPDATE_ENDPOINTS=https://your-update-host/latest.json
TAURI_SIGNING_PRIVATE_KEY=...
TAURI_SIGNING_PRIVATE_KEY_PASSWORD=...
```

`tauri.conf.json` is configured to generate updater artifacts during release builds, and the Settings screen includes a manual update check / install flow.

### Release feed flow

1. Generate a signing key once:

```bash
npm run tauri:update:keygen
```

2. Copy the generated public key into `src-tauri/.env` as `VANTAGE_UPDATE_PUBKEY`.

3. Build a release:

```bash
npm run tauri:build
```

4. Stage the updater feed:

```bash
npm run tauri:update:feed
```

That creates a `release-feed/` folder with `latest.json` plus versioned updater artifacts you can upload to any static host. If `src-tauri/Cargo.toml` already has a GitHub repository URL, the script can infer the GitHub Pages base URL automatically.

For the current repository metadata, the GitHub Pages updater endpoint is:

```bash
https://wowfactor33.github.io/Vantage-Client/stable/latest.json
```

The built-in updater uses the signed updater artifacts from that feed, while the DMG remains the first-install download for users who do not have Vantage yet.

## GitHub releases

This repository is now structured so source code stays in Git, while large build outputs should go to GitHub Releases instead of being committed directly into the repository.

If you want a cleaner public release flow, use the GitHub Actions workflow in:

```text
.github/workflows/release.yml
```

That workflow is meant to:

- build the macOS release bundle
- upload the DMG as a GitHub Release asset
- publish the updater feed to GitHub Pages

More setup notes are in:

```text
docs/github-releases.md
```

More detailed GitHub Pages notes live in [`docs/github-pages-updates.md`](./docs/github-pages-updates.md).
