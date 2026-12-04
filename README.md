# VICECORE Launcher

Standalone Windows launcher and settings manager for VICECORE.

## Features

- First-run SETUP wizard and a permanent SETUP navigation tab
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

