# Luminous Launcher

Rust desktop UI for Windows 10/11 x64. Luminous delegates installation, preparation and startup to a locally installed Horizon Free executable.

## Features

- Select the Horizon Free executable.
- Select a Minecraft Java game directory or a Prism Launcher instance folder.
- Automatically detect the .minecraft directory inside a Prism instance.
- Check for assets and versions directories.
- Install/update Horizon Free, select its offline account mode, prepare files and launch.
- Show CLI output in separate console windows.

## Horizon Free CLI

Commands follow the current Horizon Free launcher CLI reference:

1. horizon-launcher install latest
2. horizon-launcher account offline
3. horizon-launcher prepare --minecraft <GAME_FOLDER>
4. horizon-launcher play

The current CLI account offline command takes no player-name argument. Luminous uses that syntax.

Horizon Free source, releases and CLI documentation:
- https://github.com/0CYBER/horizon-free
- https://github.com/0CYBER/horizon-free/releases

## Prism Launcher folder

Choose either the game's directory itself or the instance directory. For a Prism instance, Luminous checks for:

<Prism instances>/<instance name>/.minecraft

The selected game directory must contain assets and versions.

## Setup

1. Download Horizon Free from its official GitHub releases.
2. Install/start a compatible Minecraft Java instance in a compatible launcher using your own game files.
3. Build and open Luminous Launcher.
4. Select the Horizon Free executable and the Minecraft/Prism instance folder.
5. Check the folder, install/update Horizon Free, select offline account mode, prepare files, then play.

## Notes

- Luminous has no registration or account system.
- Horizon Free's offline account mode does not provide an authenticated Minecraft account; servers may apply their own account-mode requirements.
- Horizon Free does not ship Minecraft files. Use your own game files.
- Luminous reports that a child process was started; it does not currently wait for or interpret the child's final exit code. Read the separate console window before starting the next step.
- Supported Minecraft versions depend on the selected Horizon Free release. This project intentionally does not hardcode a game-version claim.

## Performance on older PCs

- The UI uses the lightweight Glow/OpenGL renderer; the heavier WGPU backend is not enabled.
- Multisampling is disabled to reduce GPU work, and vertical sync is enabled to avoid unnecessary rendering beyond the display refresh rate.
- The default window is 820×640 and can be resized down to 620×480.
- Release builds prioritize a smaller executable. These settings optimize the launcher UI, not Minecraft FPS; game performance depends on the PC and Minecraft settings.

## Build locally (Windows)

Install Rust stable with the MSVC toolchain:

    cargo fmt --check
    cargo clippy --release -- -D warnings
    cargo build --release

## GitHub Actions

Pushes to main run formatting, Clippy and the Windows x64 release build. Download the LuminousLauncher-Windows-x64 artifact from the successful Actions run.
