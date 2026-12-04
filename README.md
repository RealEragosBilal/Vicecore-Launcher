# VICECORE Launcher

Standalone Windows launcher and settings manager for VICECORE.

## Features

- Select and persist the game installation folder
- Detect game_scarlett_master.exe
- Edit the same settings exposed by VICECORE's in-game F1 menu
- Configure graphics, lighting, memory, frame generation, display, HUD, controls, tools and advanced options
- Select graphics presets and GPU adapters
- Configure VICECORE data and shader-cache folders
- Run shader preload/cache maintenance and save import/export actions through the VICECORE CLI

## Build

Requirements: Rust 1.89+ and the Windows MSVC build tools.

```powershell
cargo build --release -p vicecore-launcher
```

The executable is written to target/release/VICECORE-Launcher.exe.

## Running with VICECORE

Place VICECORE-Launcher.exe beside vicecore.exe. The launcher starts the game through the VICECORE runtime using the play command.

The vicecore.exe runtime is distributed separately in the main VICECORE repository:
https://github.com/RealEragosBilal/ViceCore

## Shared settings implementation

This repository includes the vicecore-core crate's configuration, folder and F1-menu definitions so the launcher can be built independently. When F1 settings or folder behavior change in the main VICECORE project, keep the corresponding shared files in this repository synchronized.

## License

GPL-3.0-or-later.
