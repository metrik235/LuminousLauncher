# Luminous Launcher

Initial Rust desktop UI for Windows 10/11 x64, targeting Minecraft Java 1.21.11.

## Current status

- Select a local Minecraft directory.
- Check for the usual `assets` and `versions` directories.
- Build a Windows x64 executable with GitHub Actions.

This is an early starter build, not a complete game launcher. It does **not** yet implement Horizon integration, Ely.by authentication, Microsoft authentication, game launching, or downloading game assets. The Horizon command-line interface and its authentication requirements must be verified before integration.

Use only game files and accounts you are authorized to use. This project does not bypass Minecraft licensing or account checks.

## Build locally (Windows)

Install Rust stable with the MSVC toolchain, then run:

```powershell
cargo build --release
```

The executable will be at `target/release/luminous-launcher.exe`.

## Build with GitHub Actions

Pushes to `main` trigger the workflow in `.github/workflows/windows.yml`. Open the repository's **Actions** tab and download the `LuminousLauncher-Windows-x64` artifact after a successful run.
