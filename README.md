# Luminous Launcher

Rust desktop UI for Windows 10/11 x64 that launches the official Horizon Rust launcher workflow.

## What it does

- Selects a local Minecraft Java game directory.
- Checks for the usual `assets` and `versions` folders.
- Lets the user select `horizon-launcher.exe`.
- Starts Horizon's documented CLI commands in visible console windows:
  1. `horizon-launcher install latest`
  2. `horizon-launcher account sign-in`
  3. `horizon-launcher prepare --minecraft <game-folder>`
  4. `horizon-launcher play`
- Builds a Windows x64 executable with GitHub Actions.

## Important version and account notes

Horizon is a native Rust client. Its current client build supports Minecraft 1.21.11 server protocol compatibility; this is not the same as running the old Java 1.21.11 client. Horizon's own release and prepared resources are managed by Horizon Launcher.

Horizon requires a Microsoft account that owns Minecraft: Java Edition for normal play. Ely.by authentication is not a substitute for this ownership check. This project does not bypass licensing, account checks, or download protected game files for unlicensed use.

## Setup

1. Install the official Horizon Launcher for Windows from the Horizon project's releases/documentation.
2. Build and open Luminous Launcher.
3. Select `horizon-launcher.exe` and your local Minecraft game directory.
4. Use the four Horizon buttons in order. Microsoft sign-in opens in a separate console/browser flow.
5. After Horizon has prepared its resources, use **Запустить игру**.

Horizon CLI reference: https://github.com/horizon-rust/horizon/blob/main/docs/launcher-commands.md

## Build locally (Windows)

Install Rust stable with the MSVC toolchain:

```powershell
cargo build --release
```

The executable is at `target/release/luminous-launcher.exe`.

## Build with GitHub Actions

Pushes to `main` trigger `.github/workflows/windows.yml`. Download the `LuminousLauncher-Windows-x64` artifact from the successful Actions run.
