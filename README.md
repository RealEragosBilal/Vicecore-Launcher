# VICECORE Launcher

Standalone Windows launcher and settings manager for VICECORE.

## Features

- First-run SETUP wizard and a permanent SETUP navigation tab
- Automatic VICECORE runtime and launcher self-update checks on startup
- One-click source download and release build with backup/rollback protection
- Select and persist the game, VICECORE installation and source folders
- Download the latest source from the VICECORE GitHub repository and build/install the release runtime automatically
- Build an existing VICECORE source checkout and copy `vicecore.exe` into the selected install folder
- Edit the same settings exposed by VICECORE's in-game F1 menu
- Configure graphics, lighting, memory, frame generation, display, HUD, controls, tools and advanced options
- Select graphics presets and GPU adapters
- Configure VICECORE data and shader-cache folders
- Run shader preload/cache maintenance and save import/export actions through the VICECORE CLI

## Setup and automatic installation

On first launch, SETUP is opened automatically. Choose the game folder, runtime install folder, and either browse to an existing source checkout or choose **Automatically install latest source + build**. Automatic installation clones the latest `main` branch from GitHub, builds the `vicecore` release target with Cargo, and copies `vicecore.exe` into the selected install folder.

The VICECORE repository currently does not publish a GitHub Release binary or a GitHub Actions build artifact. Therefore, automatic installation downloads the latest source and builds it locally rather than downloading a precompiled binary. Rust/Cargo and Git must be installed for this operation.

The **BUILD VICECORE** button builds the selected source checkout and copies the resulting runtime to the install folder. For the PLAY button and CLI actions, select the same install folder that contains `VICECORE-Launcher.exe`.

## Runtime updater

The UPDATES tab checks the latest `main` commit on the VICECORE repository when the launcher starts and allows a manual recheck. Updates are built from a separate staging clone; the configured source checkout, settings and game files are not modified. The installed `vicecore.exe` is replaced only after a successful release build, and the previous executable is retained as `vicecore-backup-*.exe` for manual rollback. The first update records the installed commit because older runtime builds do not contain updater metadata.

The VICECORE source repository is private. Git must be installed and authenticated with an account that has repository read access. Rust/Cargo and the Windows MSVC build tools are required to compile updates. The updater updates the VICECORE runtime, not the launcher executable itself.

## Launcher self-update

The UPDATES page also checks the private `Vicecore-Launcher` repository. A launcher update is built from a separate staging clone. Once the new executable is ready, a small helper waits for the current launcher to exit, backs up the old executable, installs the new one and restarts the launcher. If replacement fails, the previous executable is restored. The launcher and runtime have independent update checks and version markers.

The self-updater requires Git authentication with read access to the private launcher repository, Rust/Cargo and Windows MSVC build tools. It does not update while a game session or another build/update task is running.
## Build the launcher

Requirements: Rust 1.89+ and the Windows MSVC build tools.

```powershell
cargo build --release -p vicecore-launcher
```

The executable is written to `target/release/VICECORE-Launcher.exe`.

## Shared settings implementation

This repository includes the `vicecore-core` crate's configuration, folder and F1-menu definitions so the launcher can be built independently. When F1 settings or folder behavior change in the main VICECORE project, keep the corresponding shared files in this repository synchronized.

## License

GPL-3.0-or-later.

## Opt-in telemetry

The first-run SETUP wizard includes Step 5 for analytics consent. Telemetry is off by default. When enabled, the launcher monitors sessions it starts and, after the VICECORE process exits, submits a sanitized hardware/session summary as an issue to the private repository RealEragosBilal/ViceCore-Telemetry.

Raw runtime logs are never uploaded. The report is built from a strict allowlist of hardware facts (including logical processor count), selected rendering settings, session duration, exit status and warning/error counts. See PRIVACY.md for the exact data fields and exclusions.

Uploading requires GitHub CLI (gh) to be installed and authenticated with write access to the private telemetry repository. If upload fails, only the sanitized report is saved locally in %LOCALAPPDATA%\vicecore\analytics. The launcher must remain open until the game session ends for automatic session detection.

