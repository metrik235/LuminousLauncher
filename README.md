# Luminous Launcher

Rust desktop UI for Windows 10/11 x64. Luminous delegates installation, resource preparation and game startup to Horizon Free.

## Current compatibility limit

The Horizon Free repository README currently identifies its game as Minecraft **26.4.1**. It does not document support for Minecraft Java 1.21.11. This launcher therefore does **not** claim to launch 1.21.11. Do not select or label it as 1.21.11 unless Horizon Free adds explicit support for that version.

## Features

- Select the installed `horizon-launcher.exe`.
- Select a local Minecraft Java game directory.
- Check for `assets` and `versions`.
- Install/update the latest Horizon Free release.
- Choose a local offline profile name (3–16 ASCII letters, digits or underscore).
- Prepare resources from the user's own Minecraft installation.
- Start the selected Horizon Free instance.
- Show CLI output in separate console windows.

## Horizon Free command workflow

The commands are based on the fork's published CLI reference:

1. `horizon-launcher install latest`
2. `horizon-launcher account offline <PLAYER_NAME>`
3. `horizon-launcher prepare --minecraft <GAME_FOLDER>`
4. `horizon-launcher play`

Horizon Free source and CLI documentation: https://github.com/0CYBER/horizon-free

## Setup

1. Download Horizon Free only from its [official releases](https://github.com/0CYBER/horizon-free/releases/latest).
2. Install Minecraft Java Edition version required by the Horizon Free release and start it once.
3. Build and open Luminous Launcher.
4. Select Horizon Free's `horizon-launcher.exe` and your Minecraft game folder.
5. Install/update Horizon Free, choose a local profile, prepare resources, then play.

## Account and asset notes

- Luminous itself has no registration or account system.
- Horizon Free's local/offline profile avoids Microsoft profile authentication. It is intended for offline play and servers that allow offline-mode; it does not provide an authenticated Minecraft account or online-mode identity.
- Use your own Minecraft game files. Luminous does not distribute Minecraft assets or bypass ownership checks.
- The Horizon Free fork states that it is unofficial and unaffiliated with Mojang/Microsoft or the original Horizon developers.

## Build locally (Windows)

Install Rust stable with the MSVC toolchain:

```powershell
cargo build --release
```

The executable is at `target/release/luminous-launcher.exe`.

## GitHub Actions

Pushes to `main` trigger the Windows x64 workflow. Download the `LuminousLauncher-Windows-x64` artifact from the successful Actions run.
