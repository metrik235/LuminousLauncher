# Luminous Launcher

Rust desktop UI for Windows 10/11 x64. The existing Luminous interface delegates game preparation and launching to **Horizon Free**.

## What it does

- Keeps the Luminous interface.
- Lets the user select the installed Horizon Free executable (`horizon-launcher.exe`).
- Lets the user select their local Minecraft Java game directory.
- Checks that the selected folder contains `assets` and `versions`.
- Runs Horizon Free's documented commands:
  1. `horizon-launcher account offline` — select the local/offline profile.
  2. `horizon-launcher prepare --minecraft <game-folder>` — prepare from the selected local game files.
  3. `horizon-launcher play` — launch the game.
- Builds a Windows x64 executable with GitHub Actions.

## Setup

1. Download and install Horizon Free from its [official GitHub releases](https://github.com/0CYBER/horizon-free/releases).
2. Make sure you have a Minecraft Java game folder with its own `assets` and `versions` files already present.
3. Build and open Luminous Launcher.
4. Select Horizon Free's `horizon-launcher.exe` and your Minecraft game folder.
5. Click **Локальный профиль**, then **Подготовить ресурсы**, then **Запустить игру**.

Horizon Free project and CLI documentation: https://github.com/0CYBER/horizon-free

## Notes

- Luminous itself does not require an account or registration.
- The local profile is Horizon Free's offline account mode; it does not sign in to Microsoft.
- Use files from your own Minecraft Java Edition installation. Luminous does not provide or fetch game assets from unauthorized sources.
- Horizon Free's current releases and exact supported game/protocol versions are defined by the Horizon Free project; this Luminous UI does not independently implement a Minecraft client.

## Build locally (Windows)

Install Rust stable with the MSVC toolchain:

```powershell
cargo build --release
```

The executable is at `target/release/luminous-launcher.exe`.

## Build with GitHub Actions

Pushes to `main` trigger `.github/workflows/windows.yml`. Download the `LuminousLauncher-Windows-x64` artifact from the successful Actions run.
