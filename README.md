# Luminous Launcher

A native Rust desktop launcher for Minecraft Java Edition on Windows 10/11 x64. **Horizon Free is not required.**

## What it does

- Uses the Rust library `mc-launcher-core` for Minecraft version installation and launch preparation.
- Downloads vanilla version metadata, client files, libraries, assets and natives through the launcher core.
- Builds a structured Java command and starts Minecraft directly.
- Supports a selected `.minecraft` folder or a Prism Launcher instance folder.
- Runs installation in a background thread so the UI remains responsive.
- Uses an offline profile for the initial launch flow.

## Requirements and account notes

- A compatible Java runtime must be installed and available on `PATH`. The current integration does not bundle or install Java automatically.
- The offline profile is not Microsoft authentication and does not prove game ownership. Servers that require an authenticated account will reject it. Microsoft sign-in is a separate feature to implement; use an account you own and the official authentication flow.
- Minecraft itself is still Java Edition. Rust is the launcher and installation engine, not a rewrite of the game.
- This first native integration targets vanilla versions. Mod-loader installation and Microsoft account sign-in are not yet exposed in the UI.

## Usage

1. Build and open Luminous Launcher.
2. Select your `.minecraft` folder or a Prism instance folder.
3. Enter a Minecraft version ID (for example, `1.21.11`).
4. Click **Download / install version** and wait for completion.
5. Click **Play**.

The selected directory is used as the launcher's game directory. Keep enough free disk space for the selected version, libraries and assets.

## Build locally (Windows)

Install Rust stable with the MSVC toolchain and a compatible Java runtime:

    cargo fmt --check
    cargo clippy --release -- -D warnings
    cargo build --release

## GitHub Actions

Pushes to `main` run formatting, Clippy and the Windows x64 release build. Download `LuminousLauncher-Windows-x64` from the successful Actions run.
