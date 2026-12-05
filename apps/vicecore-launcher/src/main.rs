#![windows_subsystem = "windows"]
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::mpsc::{self, Receiver},
    thread,
    time::{Instant, SystemTime, UNIX_EPOCH},
};

use eframe::egui;
use vicecore_core::menu::{self, ITEMS, Item, PAGES, PRESET, PRESETS, default_value, page_of};

const GAME_EXE: &str = "game_scarlett_master.exe";
const CORE_REPOSITORY: &str = "https://github.com/RealEragosBilal/ViceCore.git";
const LAUNCHER_REPOSITORY: &str = "https://github.com/RealEragosBilal/Vicecore-Launcher.git";

fn main() -> eframe::Result<()> {
    // Apply the same folder selection the game runtime applies before it reads settings.
    let folder_notes = unsafe { vicecore_core::folders::apply() };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 780.0])
            .with_min_inner_size([900.0, 620.0])
            .with_title("VICECORE Launcher"),
        ..Default::default()
    };
    eframe::run_native(
        "VICECORE Launcher",
        options,
        Box::new(move |cc| {
            style(&cc.egui_ctx);
            let mut launcher = Launcher::new();
            if !folder_notes.is_empty() {
                launcher.set_status(folder_notes.join(" "), false);
            }
            Ok(Box::new(launcher))
        }),
    )
}

fn style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = egui::Color32::from_rgb(17, 20, 27);
    visuals.panel_fill = egui::Color32::from_rgb(13, 16, 22);
    visuals.extreme_bg_color = egui::Color32::from_rgb(9, 12, 17);
    visuals.faint_bg_color = egui::Color32::from_rgb(28, 33, 43);
    visuals.widgets.noninteractive.bg_fill = egui::Color32::from_rgb(24, 29, 38);
    visuals.widgets.inactive.bg_fill = egui::Color32::from_rgb(31, 38, 49);
    visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(43, 55, 71);
    visuals.widgets.active.bg_fill = egui::Color32::from_rgb(30, 130, 170);
    visuals.selection.bg_fill = egui::Color32::from_rgb(0, 145, 190);
    visuals.selection.stroke.color = egui::Color32::WHITE;
    ctx.set_visuals(visuals);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(10.0, 10.0);
        s.visuals.override_text_color = Some(egui::Color32::from_rgb(225, 232, 241));
    });
}

struct Launcher {
    game_dir: String,
    settings: BTreeMap<String, String>,
    folders: BTreeMap<String, String>,
    folders_dirty: bool,
    page: String,
    status: String,
    status_error: bool,
    dirty: bool,
    source_dir: String,
    install_dir: String,
    setup_complete: bool,
    build_process: Option<Child>,
    dependencies_process: Option<Child>,
    dependencies_log: Option<PathBuf>,
    update_process: Option<Child>,
    update_log: Option<PathBuf>,
    update_check: Option<Receiver<Result<String, String>>>,
    latest_commit: Option<String>,
    installed_commit: Option<String>,
    launcher_update_check: Option<Receiver<Result<String, String>>>,
    latest_launcher_commit: Option<String>,
    installed_launcher_commit: Option<String>,
    analytics_enabled: bool,
    session_process: Option<Child>,
    session_started: Option<Instant>,
    session_started_at: Option<SystemTime>,
    previous_log: Option<PathBuf>,
}

impl Launcher {
    fn new() -> Self {
        let home = home_dir();
        let _ = fs::create_dir_all(&home);
        let game_path = fs::read_to_string(home.join("game-path.txt"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        let source_dir = fs::read_to_string(home.join("source-path.txt"))
            .unwrap_or_default()
            .trim()
            .to_owned();
        let install_dir = fs::read_to_string(home.join("install-path.txt"))
            .unwrap_or_else(|_| {
                std::env::current_exe()
                    .ok()
                    .and_then(|p| p.parent().map(|p| p.display().to_string()))
                    .unwrap_or_default()
            })
            .trim()
            .to_owned();
        let setup_complete = home.join("setup-complete.txt").is_file()
            && home.join("analytics-consent.txt").is_file();
        let analytics_enabled = fs::read_to_string(home.join("analytics-consent.txt"))
            .is_ok_and(|v| v.trim().eq_ignore_ascii_case("yes"));
        let settings_path = home.join("vicecore-settings.txt");
        let text = fs::read_to_string(settings_path).unwrap_or_default();
        let settings = menu::parse_settings(&text).into_iter().collect();
        let folder_file =
            vicecore_core::folders::file().unwrap_or_else(|| home.join("folders.txt"));
        let folder_text = fs::read_to_string(folder_file).unwrap_or_default();
        let folder_lines = vicecore_core::folders::parse(&folder_text);
        let mut folders = BTreeMap::new();
        folders.insert(
            menu::HOME_ROW.to_owned(),
            vicecore_core::folders::value(&folder_lines, vicecore_core::folders::HOME)
                .unwrap_or_default()
                .to_owned(),
        );
        folders.insert(
            menu::CACHE_ROW.to_owned(),
            vicecore_core::folders::value(&folder_lines, vicecore_core::folders::CACHE)
                .unwrap_or_default()
                .to_owned(),
        );
        let mut launcher = Self {
            game_dir: game_path,
            settings,
            folders,
            folders_dirty: false,
            page: if setup_complete { "home" } else { "setup" }.to_owned(),
            status: "Ready".to_owned(),
            status_error: false,
            dirty: false,
            source_dir,
            install_dir,
            setup_complete,
            build_process: None,
            dependencies_process: None,
            dependencies_log: None,
            update_process: None,
            update_log: None,
            update_check: None,
            latest_commit: None,
            launcher_update_check: None,
            latest_launcher_commit: None,
            installed_launcher_commit: fs::read_to_string(home.join("launcher-commit.txt"))
                .ok()
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty())
                .or_else(|| option_env!("VICECORE_LAUNCHER_COMMIT").map(str::to_owned)),
            installed_commit: fs::read_to_string(home.join("runtime-commit.txt"))
                .ok()
                .map(|v| v.trim().to_owned())
                .filter(|v| !v.is_empty()),
            analytics_enabled,
            session_process: None,
            session_started: None,
            session_started_at: None,
            previous_log: None,
        };
        launcher.start_update_check();
        launcher.start_launcher_update_check();
        launcher
    }

    fn set_status(&mut self, message: impl Into<String>, error: bool) {
        self.status = message.into();
        self.status_error = error;
    }

    fn selected(&self, var: &str) -> String {
        if var == menu::HOME_ROW || var == menu::CACHE_ROW {
            return self.folders.get(var).cloned().unwrap_or_default();
        }
        self.settings
            .get(var)
            .cloned()
            .or_else(|| default_value(var).map(str::to_owned))
            .unwrap_or_default()
    }

    fn save(&mut self) {
        let home = home_dir();
        let result = (|| -> anyhow::Result<()> {
            fs::create_dir_all(&home)?;
            fs::write(home.join("game-path.txt"), self.game_dir.trim())?;
            fs::write(home.join("source-path.txt"), self.source_dir.trim())?;
            fs::write(home.join("install-path.txt"), self.install_dir.trim())?;
            fs::write(
                home.join("analytics-consent.txt"),
                if self.analytics_enabled { "yes" } else { "no" },
            )?;
            let mut out = String::from("# VICECORE settings. Shared with the in-game F1 menu.\n");
            for (key, value) in &self.settings {
                if key == menu::HOME_ROW || key == menu::CACHE_ROW {
                    continue;
                }
                out.push_str(key);
                out.push('=');
                out.push_str(value);
                out.push('\n');
            }
            fs::write(home.join("vicecore-settings.txt"), out)?;

            if self.folders_dirty {
                let folder_file =
                    vicecore_core::folders::file().unwrap_or_else(|| home.join("folders.txt"));
                let previous = fs::read_to_string(&folder_file).unwrap_or_default();
                let mut lines = vicecore_core::folders::parse(&previous);
                let active_home = std::env::var_os("VICECORE_HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| home.clone());
                let active_cache = std::env::var_os("VICECORE_CACHE_DIR")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| active_home.join("cache"));
                for (row, key, from, active) in [
                    (
                        menu::HOME_ROW,
                        vicecore_core::folders::HOME,
                        vicecore_core::folders::MOVE_HOME_FROM,
                        active_home,
                    ),
                    (
                        menu::CACHE_ROW,
                        vicecore_core::folders::CACHE,
                        vicecore_core::folders::MOVE_CACHE_FROM,
                        active_cache.clone(),
                    ),
                ] {
                    let value = self.folders.get(row).cloned().unwrap_or_default();
                    lines.retain(|(old, _)| old != key);
                    lines.push((key.to_owned(), value));
                    if !lines.iter().any(|(old, _)| old == from) {
                        lines.push((from.to_owned(), active.display().to_string()));
                    }
                }
                if !lines
                    .iter()
                    .any(|(key, _)| key == vicecore_core::folders::MOVE_CACHE_FROM)
                {
                    lines.push((
                        vicecore_core::folders::MOVE_CACHE_FROM.to_owned(),
                        active_cache.display().to_string(),
                    ));
                }
                let mut folder_out =
                    String::from("# The folders picked in F1 (TOOLS). Empty: the default.\r\n");
                for (key, value) in lines {
                    folder_out.push_str(&format!("{key}={value}\r\n"));
                }
                if let Some(parent) = folder_file.parent() {
                    fs::create_dir_all(parent)?;
                }
                fs::write(folder_file, folder_out)?;
            }
            Ok(())
        })();
        match result {
            Ok(()) => {
                self.dirty = false;
                self.folders_dirty = false;
                self.set_status("Settings saved", false);
            }
            Err(e) => self.set_status(format!("Could not save settings: {e:#}"), true),
        }
    }

    fn choose_game_folder(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Select game folder")
            .pick_folder()
        {
            self.game_dir = path.display().to_string();
            self.dirty = true;
            self.save();
        }
    }

    fn game_exe(&self) -> PathBuf {
        Path::new(self.game_dir.trim()).join(GAME_EXE)
    }

    fn cli_path(&self) -> Option<PathBuf> {
        Some(Path::new(self.install_dir.trim()).join("vicecore.exe"))
    }

    fn run_cli(&mut self, args: Vec<std::ffi::OsString>, label: &str) {
        self.save();
        let Some(cli) = self.cli_path().filter(|p| p.is_file()) else {
            self.set_status("vicecore.exe is missing beside the launcher", true);
            return;
        };
        let mut command = Command::new(cli);
        command.args(args);
        if !self.game_dir.trim().is_empty() {
            command.current_dir(self.game_dir.trim());
        }
        match command.spawn() {
            Ok(_) => self.set_status(format!("{label} started in a separate process"), false),
            Err(e) => self.set_status(format!("Could not start {label}: {e}"), true),
        }
    }

    fn open_bindings(&mut self) {
        let file = home_dir().join("bindings.ini");
        if !file.is_file() {
            self.set_status("bindings.ini is created after enabling Mouse and Keyboard and starting the game once", true);
            return;
        }
        match Command::new("notepad.exe").arg(file).spawn() {
            Ok(_) => self.set_status("Opened bindings.ini", false),
            Err(e) => self.set_status(format!("Could not open bindings.ini: {e}"), true),
        }
    }

    fn launch(&mut self) {
        let game = self.game_exe();
        if !game.is_file() {
            self.set_status(
                format!("Game executable not found: {}", game.display()),
                true,
            );
            return;
        }
        self.save();

        let vicecore = Path::new(self.install_dir.trim()).join("vicecore.exe");
        if !vicecore.is_file() {
            self.set_status(
                format!(
                    "vicecore.exe is missing beside the launcher: {}",
                    vicecore.display()
                ),
                true,
            );
            return;
        }
        let previous_log = latest_session_log();
        let started_at = SystemTime::now();
        match Command::new(vicecore)
            .arg("play")
            .arg(&game)
            .current_dir(Path::new(self.game_dir.trim()))
            .spawn()
        {
            Ok(child) => {
                self.session_process = Some(child);
                self.session_started = Some(Instant::now());
                self.session_started_at = Some(started_at);
                self.previous_log = previous_log;
                self.set_status("VICECORE started. Session monitoring is active.", false);
            }
            Err(e) => self.set_status(format!("Could not start VICECORE: {e}"), true),
        }
    }

    fn finish_session(
        &mut self,
        exit_code: i32,
        elapsed: std::time::Duration,
        started_at: SystemTime,
        previous_log: Option<PathBuf>,
    ) {
        if !self.analytics_enabled {
            self.set_status("Game session ended. Analytics sharing is disabled.", false);
            return;
        }
        let report =
            build_safe_telemetry_report(exit_code, elapsed, started_at, previous_log.as_deref());
        let home = home_dir().join("analytics");
        if let Err(e) = fs::create_dir_all(&home) {
            self.set_status(
                format!("Could not prepare private analytics report: {e}"),
                true,
            );
            return;
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let report_path = home.join(format!("session-{stamp}.md"));
        if let Err(e) = fs::write(&report_path, &report) {
            self.set_status(
                format!("Could not save sanitized analytics report: {e}"),
                true,
            );
            return;
        }
        let title = format!("VICECORE session report {stamp}");
        let report_path_arg = report_path.display().to_string();
        let output = Command::new("gh")
            .args([
                "issue",
                "create",
                "--repo",
                "RealEragosBilal/ViceCore-Telemetry",
                "--title",
                &title,
                "--body-file",
                &report_path_arg,
            ])
            .output();
        match output {
            Ok(result) if result.status.success() => {
                let url = String::from_utf8_lossy(&result.stdout).trim().to_owned();
                let _ = fs::remove_file(&report_path);
                self.set_status(
                    if url.is_empty() {
                        "Private analytics report uploaded successfully.".to_owned()
                    } else {
                        format!("Private analytics report uploaded: {url}")
                    },
                    false,
                );
            }
            Ok(result) => {
                let detail = String::from_utf8_lossy(&result.stderr);
                self.set_status(
                    format!(
                        "Session report saved locally. GitHub upload failed: {}",
                        detail.lines().next().unwrap_or(
                            "GitHub CLI authentication or repository access is required."
                        )
                    ),
                    true,
                );
            }
            Err(e) => self.set_status(
                format!(
                    "Session report saved locally. Install GitHub CLI and sign in to upload it: {e}"
                ),
                true,
            ),
        }
    }

    fn apply_preset(&mut self, preset: &str) {
        self.settings.insert(PRESET.to_owned(), preset.to_owned());
        if let Some((_, values)) = PRESETS.iter().find(|(name, _)| *name == preset) {
            for (key, value) in *values {
                self.settings.insert((*key).to_owned(), (*value).to_owned());
            }
        }
        self.dirty = true;
        self.save();
    }

    fn choose_install_folder(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Select VICECORE install folder")
            .pick_folder()
        {
            self.install_dir = path.display().to_string();
        }
    }

    fn choose_source_folder(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Select existing VICECORE source folder")
            .pick_folder()
        {
            self.source_dir = path.display().to_string();
        }
    }

    fn start_build(&mut self, clone_latest: bool) {
        if self.build_process.is_some() {
            self.set_status("A VICECORE setup/build task is already running", true);
            return;
        }
        let source = PathBuf::from(self.source_dir.trim());
        let install = PathBuf::from(self.install_dir.trim());
        if self.install_dir.trim().is_empty() {
            self.set_status("Select a VICECORE installation folder first", true);
            return;
        }
        if !clone_latest && !source.join("Cargo.toml").is_file() {
            self.set_status("Select a valid VICECORE source folder first", true);
            return;
        }
        self.save();
        let src = source.display().to_string().replace("'", "''");
        let dst = install.display().to_string().replace("'", "''");
        let script = if clone_latest {
            format!(
                "$ErrorActionPreference='Stop'; $src='{src}'; $dst='{dst}'; if (!(Test-Path (Join-Path $src 'Cargo.toml'))) {{ if ((Test-Path $src) -and (Get-ChildItem -Force $src | Select-Object -First 1)) {{ throw 'Source destination is not empty' }}; git clone --depth 1 https://github.com/RealEragosBilal/ViceCore.git $src; if ($LASTEXITCODE -ne 0) {{ throw 'Git clone failed' }} }}; Set-Location $src; cargo build --release --bin vicecore; if ($LASTEXITCODE -ne 0) {{ throw 'Cargo build failed' }}; New-Item -ItemType Directory -Force -Path $dst | Out-Null; Copy-Item (Join-Path $src 'target\\release\\vicecore.exe') (Join-Path $dst 'vicecore.exe') -Force"
            )
        } else {
            format!(
                "$ErrorActionPreference='Stop'; Set-Location '{src}'; cargo build --release --bin vicecore; if ($LASTEXITCODE -ne 0) {{ throw 'Cargo build failed' }}; New-Item -ItemType Directory -Force -Path '{dst}' | Out-Null; Copy-Item (Join-Path (Get-Location) 'target\\release\\vicecore.exe') (Join-Path '{dst}' 'vicecore.exe') -Force"
            )
        };
        match Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &script,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(child) => {
                self.build_process = Some(child);
                self.set_status(
                    if clone_latest {
                        "Downloading latest VICECORE source, building and installing..."
                    } else {
                        "Building VICECORE and installing vicecore.exe..."
                    },
                    false,
                );
            }
            Err(e) => self.set_status(format!("Could not start build process: {e}"), true),
        }
    }

    fn start_update_check(&mut self) {
        if self.update_check.is_some() || self.update_process.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let result = Command::new("git")
                .args(["ls-remote", CORE_REPOSITORY, "refs/heads/main"])
                .output()
                .map_err(|e| format!("Could not run Git: {e}"))
                .and_then(|output| {
                    if !output.status.success() {
                        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
                    }
                    let sha = String::from_utf8_lossy(&output.stdout)
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
                        return Err("GitHub did not return a valid main-branch commit".to_owned());
                    }
                    Ok(sha.to_ascii_lowercase())
                });
            let _ = tx.send(result);
        });
        self.update_check = Some(rx);
        self.set_status("Checking for VICECORE updates...", false);
    }

    fn start_launcher_update_check(&mut self) {
        if self.launcher_update_check.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let result = Command::new("git")
                .args(["ls-remote", LAUNCHER_REPOSITORY, "refs/heads/main"])
                .output()
                .map_err(|e| format!("Could not run Git: {e}"))
                .and_then(|output| {
                    if !output.status.success() {
                        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
                    }
                    let sha = String::from_utf8_lossy(&output.stdout)
                        .split_whitespace()
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                    if sha.len() != 40 || !sha.chars().all(|c| c.is_ascii_hexdigit()) {
                        return Err("GitHub did not return a valid launcher commit".to_owned());
                    }
                    Ok(sha.to_ascii_lowercase())
                });
            let _ = tx.send(result);
        });
        self.launcher_update_check = Some(rx);
    }

    fn start_launcher_update(&mut self) {
        if self.build_process.is_some()
            || self.update_process.is_some()
            || self.session_process.is_some()
        {
            self.set_status(
                "Close the game and finish other build/update tasks before updating the launcher",
                true,
            );
            return;
        }
        let Some(expected) = self.latest_launcher_commit.clone() else {
            self.set_status("Check for launcher updates first", true);
            return;
        };
        let exe = match std::env::current_exe() {
            Ok(path) => path,
            Err(e) => {
                self.set_status(format!("Cannot locate launcher executable: {e}"), true);
                return;
            }
        };
        let Some(install_dir) = exe.parent() else {
            self.set_status("Cannot locate launcher installation folder", true);
            return;
        };
        let home = home_dir();
        let update_root = home.join("updates");
        if let Err(e) = fs::create_dir_all(&update_root) {
            self.set_status(format!("Cannot create update folder: {e}"), true);
            return;
        }
        let src = update_root.join(format!("launcher-source-{}", &expected[..12]));
        let log_path = update_root.join(format!("launcher-update-{}.log", &expected[..12]));
        let src = src.display().to_string().replace("'", "''");
        let exe_path = exe.display().to_string().replace("'", "''");
        let install = install_dir.display().to_string().replace("'", "''");
        let marker = home
            .join("launcher-commit.txt")
            .display()
            .to_string()
            .replace("'", "''");
        let script = format!(
            r#"$ErrorActionPreference='Stop'
$src='{src}'; $exe='{exe_path}'; $install='{install}'; $expected='{expected}'; $marker='{marker}'
if (Test-Path $src) {{ Remove-Item -LiteralPath $src -Recurse -Force }}
git clone --depth 1 --branch main '{repo}' $src
if ($LASTEXITCODE -ne 0) {{ throw 'Could not download launcher source. Check GitHub access.' }}
$actual=(git -C $src rev-parse HEAD).Trim()
if ($LASTEXITCODE -ne 0 -or $actual -ne $expected) {{ throw 'Launcher main branch changed during download. Retry the update.' }}
Write-Output "Building launcher commit $actual..."
`$env:VICECORE_LAUNCHER_COMMIT=`$actual
cargo build --release -p vicecore-launcher --manifest-path (Join-Path $src 'Cargo.toml')
if ($LASTEXITCODE -ne 0) {{ throw 'Launcher build failed. Existing launcher remains unchanged.' }}
$built=Join-Path $src 'target\release\VICECORE-Launcher.exe'
if (!(Test-Path $built)) {{ throw 'Build finished but VICECORE-Launcher.exe was not found.' }}
$temp=Join-Path $install 'VICECORE-Launcher.exe.update'
Copy-Item -LiteralPath $built -Destination $temp -Force
$helper=Join-Path $env:TEMP ('vicecore-launcher-swap-' + [guid]::NewGuid().ToString('N') + '.ps1')
$helperBody=@"
param([int]`$ParentPid,[string]`$Exe,[string]`$Temp,[string]`$Marker,[string]`$Commit)
`$ErrorActionPreference='Stop'
try {{
  while (Get-Process -Id `$ParentPid -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 400 }}
  `$backup=`$Exe + '.backup-' + (Get-Date -Format 'yyyyMMdd-HHmmssfff')
  Move-Item -LiteralPath `$Exe -Destination `$backup -Force
  try {{ Move-Item -LiteralPath `$Temp -Destination `$Exe -Force }} catch {{ Move-Item -LiteralPath `$backup -Destination `$Exe -Force; throw }}
  Set-Content -LiteralPath `$Marker -Value `$Commit -NoNewline
  Start-Process -FilePath `$Exe
}} catch {{
  if (!(Test-Path `$Exe)) {{ `$b=Get-ChildItem (Split-Path `$Exe) -Filter 'VICECORE-Launcher.exe.backup-*' | Sort-Object LastWriteTime -Descending | Select-Object -First 1; if (`$b) {{ Move-Item `$b.FullName `$Exe -Force }} }}
  Add-Content -LiteralPath (Join-Path `$env:TEMP 'vicecore-launcher-update-error.log') -Value `$_.Exception.Message
}}
"@
Set-Content -LiteralPath $helper -Value $helperBody -Encoding UTF8
$logOut=Join-Path $env:TEMP 'vicecore-launcher-swap.log'
$logErr=Join-Path $env:TEMP 'vicecore-launcher-swap-error.log'
$arguments='-NoProfile -ExecutionPolicy Bypass -File "' + $helper + '" -ParentPid {pid} -Exe "' + $exe + '" -Temp "' + $temp + '" -Marker "' + $marker + '" -Commit ' + $expected
Start-Process -FilePath 'powershell.exe' -ArgumentList $arguments -WindowStyle Hidden -RedirectStandardOutput $logOut -RedirectStandardError $logErr
Write-Output 'Launcher update staged. Closing launcher so the updater can safely replace its executable.'
"#,
            repo = LAUNCHER_REPOSITORY,
            pid = std::process::id()
        );
        let log_file = match fs::File::create(&log_path) {
            Ok(file) => file,
            Err(e) => {
                self.set_status(format!("Cannot create launcher update log: {e}"), true);
                return;
            }
        };
        let stderr = match log_file.try_clone() {
            Ok(file) => file,
            Err(e) => {
                self.set_status(format!("Cannot open launcher update log: {e}"), true);
                return;
            }
        };
        let mut command = Command::new("powershell.exe");
        command
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &script,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::from(log_file))
            .stderr(Stdio::from(stderr));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        match command.spawn() {
            Ok(_) => {
                let _ = fs::write(home.join("launcher-update-pending.txt"), &expected);
                std::process::exit(0);
            }
            Err(e) => self.set_status(format!("Could not start launcher updater: {e}"), true),
        }
    }
    fn start_runtime_update(&mut self) {
        if self.update_process.is_some() || self.build_process.is_some() {
            self.set_status("Another build or update task is already running", true);
            return;
        }
        if self.session_process.is_some() {
            self.set_status("Close the game before installing a VICECORE update", true);
            return;
        }
        let Some(expected) = self.latest_commit.clone() else {
            self.set_status("Check for updates first", true);
            return;
        };
        if self.install_dir.trim().is_empty() {
            self.set_status(
                "Select the VICECORE installation folder in SETUP first",
                true,
            );
            self.page = "setup".to_owned();
            return;
        }
        let install = PathBuf::from(self.install_dir.trim());
        let home = home_dir();
        let update_root = home.join("updates");
        let log_path = update_root.join(format!("update-{}.log", &expected[..12]));
        if let Err(e) = fs::create_dir_all(&update_root) {
            self.set_status(format!("Could not prepare update folder: {e}"), true);
            return;
        }
        let src = update_root
            .join(format!("source-{}", &expected[..12]))
            .display()
            .to_string()
            .replace("'", "''");
        let dst = install.display().to_string().replace("'", "''");
        let marker = home
            .join("runtime-commit.txt")
            .display()
            .to_string()
            .replace("'", "''");
        let script = format!(
            r#"$ErrorActionPreference='Stop'
$src='{src}'; $dst='{dst}'; $expected='{expected}'; $marker='{marker}'
if (Test-Path $src) {{ Remove-Item -LiteralPath $src -Recurse -Force }}
git clone --depth 1 --branch main '{repo}' $src
if ($LASTEXITCODE -ne 0) {{ throw 'Could not download VICECORE source. Check GitHub repository access and Git credentials.' }}
$actual=(git -C $src rev-parse HEAD).Trim()
if ($LASTEXITCODE -ne 0 -or $actual -ne $expected) {{ throw 'The main branch changed during download. Check for updates and retry.' }}
Write-Output "Building VICECORE commit $actual..."
cargo build --release --bin vicecore --manifest-path (Join-Path $src 'Cargo.toml')
if ($LASTEXITCODE -ne 0) {{ throw 'VICECORE release build failed. The installed runtime was not changed.' }}
$built=Join-Path $src 'target\release\vicecore.exe'
if (!(Test-Path $built)) {{ throw 'Build finished but vicecore.exe was not found.' }}
New-Item -ItemType Directory -Force -Path $dst | Out-Null
$temp=Join-Path $dst 'vicecore.exe.update'; $runtime=Join-Path $dst 'vicecore.exe'
Copy-Item -LiteralPath $built -Destination $temp -Force
$backup=$null
if (Test-Path $runtime) {{ $backup=Join-Path $dst ('vicecore-backup-' + (Get-Date -Format 'yyyyMMdd-HHmmssfff') + '.exe'); Move-Item -LiteralPath $runtime -Destination $backup }}
try {{ Move-Item -LiteralPath $temp -Destination $runtime }} catch {{ if ($backup -and (Test-Path $backup)) {{ Move-Item -LiteralPath $backup -Destination $runtime -Force }}; throw }}
Set-Content -LiteralPath $marker -Value $actual -NoNewline
Write-Output "VICECORE updated to $actual"
if ($backup) {{ Write-Output "Rollback backup: $backup" }}
"#,
            repo = CORE_REPOSITORY
        );
        let log_file = match fs::File::create(&log_path) {
            Ok(file) => file,
            Err(e) => {
                self.set_status(format!("Could not create update log: {e}"), true);
                return;
            }
        };
        let stderr = match log_file.try_clone() {
            Ok(file) => file,
            Err(e) => {
                self.set_status(format!("Could not open update log: {e}"), true);
                return;
            }
        };
        let mut command = Command::new("powershell.exe");
        command
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-Command",
                &script,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::from(log_file))
            .stderr(Stdio::from(stderr));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        match command.spawn() {
            Ok(child) => {
                self.update_process = Some(child);
                self.update_log = Some(log_path);
                self.set_status(
                    "Downloading, building and installing the latest VICECORE runtime...",
                    false,
                );
            }
            Err(e) => self.set_status(format!("Could not start VICECORE updater: {e}"), true),
        }
    }

    fn updates_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("VICECORE UPDATER");
        ui.label("Check the latest main-branch build and safely update the installed runtime.");
        ui.add_space(16.0);
        ui.group(|ui| {
            ui.heading("Installed version");
            ui.label(format!(
                "Installed commit: {}",
                self.installed_commit
                    .as_deref()
                    .map(|s| s.chars().take(12).collect::<String>())
                    .unwrap_or_else(|| "Unknown (not tracked yet)".to_owned())
            ));
            ui.label(format!(
                "Latest commit: {}",
                self.latest_commit
                    .as_deref()
                    .map(|s| s.chars().take(12).collect::<String>())
                    .unwrap_or_else(|| if self.update_check.is_some() {
                        "Checking...".to_owned()
                    } else {
                        "Not checked".to_owned()
                    })
            ));
            let available = self
                .latest_commit
                .as_ref()
                .is_some_and(|latest| self.installed_commit.as_ref() != Some(latest));
            if available {
                ui.colored_label(
                    egui::Color32::LIGHT_GREEN,
                    "A newer or untracked VICECORE build is available.",
                );
            } else if self.latest_commit.is_some() {
                ui.colored_label(egui::Color32::LIGHT_GREEN, "VICECORE is up to date.");
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        self.update_check.is_none() && self.update_process.is_none(),
                        egui::Button::new("CHECK FOR UPDATES"),
                    )
                    .clicked()
                {
                    self.start_update_check();
                }
                if ui
                    .add_enabled(
                        available
                            && self.update_process.is_none()
                            && self.build_process.is_none()
                            && self.session_process.is_none(),
                        egui::Button::new("DOWNLOAD AND INSTALL UPDATE"),
                    )
                    .clicked()
                {
                    self.start_runtime_update();
                }
            });
        });
        ui.add_space(12.0);
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.heading("LAUNCHER SELF-UPDATE");
            ui.label("Keep VICECORE Launcher itself up to date, independently from the graphics runtime.");
            ui.label(format!("Installed launcher commit: {}", self.installed_launcher_commit.as_deref().map(|s| s.chars().take(12).collect::<String>()).unwrap_or_else(|| "Unknown".to_owned())));
            ui.label(format!("Latest launcher commit: {}", self.latest_launcher_commit.as_deref().map(|s| s.chars().take(12).collect::<String>()).unwrap_or_else(|| if self.launcher_update_check.is_some() { "Checking...".to_owned() } else { "Not checked".to_owned() })));
            let launcher_available = self.latest_launcher_commit.as_ref().is_some_and(|latest| self.installed_launcher_commit.as_ref() != Some(latest));
            if launcher_available { ui.colored_label(egui::Color32::LIGHT_GREEN, "A launcher update is available."); }
            else if self.latest_launcher_commit.is_some() { ui.colored_label(egui::Color32::LIGHT_GREEN, "Launcher is up to date."); }
            ui.horizontal(|ui| {
                if ui.add_enabled(self.launcher_update_check.is_none(), egui::Button::new("CHECK LAUNCHER UPDATES")).clicked() { self.start_launcher_update_check(); }
                if ui.add_enabled(launcher_available && self.build_process.is_none() && self.update_process.is_none() && self.session_process.is_none(), egui::Button::new("UPDATE LAUNCHER AND RESTART")).clicked() { self.start_launcher_update(); }
            });
            ui.label("The launcher downloads and builds its own latest version, then closes briefly so Windows can replace the running EXE. It automatically restarts. A timestamped backup is retained.");
            ui.label("Requires Git, Rust/Cargo and read access to the private Vicecore-Launcher repository.");
        });
        ui.group(|ui| {
            ui.heading("Safe update process");
            ui.label("The updater downloads the selected main-branch commit into a separate staging folder, builds it with Cargo, then replaces vicecore.exe only after a successful build.");
            ui.label("The previous runtime is kept as vicecore-backup-*.exe. If installation fails, the updater restores the previous executable.");
            ui.label("Your settings, game files and existing source checkout are not modified.");
            ui.label("Git and Rust/Cargo are required. Your Windows Git credentials must have access to the private VICECORE repository.");
        });
        if let Some(path) = &self.update_log {
            ui.add_space(8.0);
            ui.label(format!("Update log: {}", path.display()));
            if ui.button("Open update log").clicked() {
                let _ = Command::new("notepad.exe").arg(path).spawn();
            }
        }
    }
    fn start_dependency_install(&mut self) {
        if self.dependencies_process.is_some()
            || self.build_process.is_some()
            || self.update_process.is_some()
        {
            self.set_status(
                "Another installation or build task is already running",
                true,
            );
            return;
        }
        let log_dir = home_dir().join("logs");
        if let Err(error) = fs::create_dir_all(&log_dir) {
            self.set_status(format!("Could not prepare dependency log: {error}"), true);
            return;
        }
        let log_path = log_dir.join("dependency-install.log");
        let script = r#"
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$rustc = Join-Path $env:USERPROFILE '.cargo\bin\rustc.exe'
  if (!(Test-Path $rustc)) {
    Write-Output 'Downloading Rust installer...'
    $rustup = Join-Path $env:TEMP 'rustup-init.exe'
    Invoke-WebRequest 'https://win.rustup.rs/x86_64' -OutFile $rustup
    Start-Process -FilePath $rustup -ArgumentList @('-y','--default-host','x86_64-pc-windows-msvc','--default-toolchain','stable','--profile','minimal') -Wait
    if (!(Test-Path $rustc)) { throw 'Rust installation did not complete successfully.' }
  } else { Write-Output 'Rust is already installed.' }
  $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
  $vs = $null
  if (Test-Path $vswhere) {
    $vs = & $vswhere -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
  }
  if (!$vs -or !(Test-Path (Join-Path $vs 'VC\Auxiliary\Build\vcvars64.bat'))) {
    Write-Output 'Downloading Visual Studio 2022 Build Tools installer...'
    $vsInstaller = Join-Path $env:TEMP 'vs_BuildTools.exe'
    Invoke-WebRequest 'https://aka.ms/vs/17/release/vs_BuildTools.exe' -OutFile $vsInstaller
    Write-Output 'Launching the official Build Tools installer. Windows may request administrator approval.'
    $args = '--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
    $proc = Start-Process -FilePath $vsInstaller -ArgumentList $args -Verb RunAs -Wait -PassThru
    if ($proc.ExitCode -notin @(0, 3010)) { throw "Visual Studio Build Tools installer exited with code $($proc.ExitCode)." }
  } else { Write-Output 'MSVC C++ Build Tools are already installed.' }
  Write-Output 'Dependency installation finished. Restart VICECORE Launcher to refresh PATH and re-check the toolchain.'
"#;
        let script_path = home_dir().join("install-dependencies.ps1");
        if let Err(error) = fs::write(&script_path, script) {
            self.set_status(
                format!("Could not write dependency installer: {error}"),
                true,
            );
            return;
        }
        let log = match fs::File::create(&log_path) {
            Ok(file) => file,
            Err(error) => {
                self.set_status(format!("Could not create dependency log: {error}"), true);
                return;
            }
        };
        let stderr = match log.try_clone() {
            Ok(file) => file,
            Err(error) => {
                self.set_status(format!("Could not open dependency log: {error}"), true);
                return;
            }
        };
        let mut command = Command::new("powershell.exe");
        command
            .args([
                "-NoProfile",
                "-NonInteractive",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(&script_path)
            .stdin(Stdio::null())
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(stderr));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x08000000);
        }
        match command.spawn() {
            Ok(child) => {
                self.dependencies_process = Some(child);
                self.dependencies_log = Some(log_path);
                self.set_status("Installing missing build dependencies. This can take several minutes; approve the Windows UAC prompt if shown.", false);
            }
            Err(error) => self.set_status(
                format!("Could not start dependency installer: {error}"),
                true,
            ),
        }
    }

    fn dependencies_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("BUILD DEPENDENCIES");
        ui.label("Install the toolchain required to build VICECORE from source.");
        ui.add_space(12.0);
        let rust = rust_toolchain_installed();
        let msvc = msvc_build_tools_installed();
        let sdk = windows_sdk_installed();
        for (name, installed) in [
            ("Rust (rustc + Cargo)", rust),
            ("MSVC C++ Build Tools", msvc),
            ("Windows SDK", sdk),
        ] {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(name).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.colored_label(
                            if installed {
                                egui::Color32::LIGHT_GREEN
                            } else {
                                egui::Color32::LIGHT_YELLOW
                            },
                            if installed { "INSTALLED" } else { "MISSING" },
                        );
                    });
                });
            });
        }
        ui.add_space(10.0);
        let all_ready = rust && msvc && sdk;
        if all_ready {
            ui.colored_label(
                egui::Color32::LIGHT_GREEN,
                "All required build dependencies were detected.",
            );
        } else {
            ui.label("The installer downloads Rust and the official Visual Studio 2022 C++ Build Tools. The Windows SDK is included through the recommended components.");
        }
        ui.add_enabled_ui(self.dependencies_process.is_none(), |ui| {
            if ui
                .add_enabled(
                    !all_ready,
                    egui::Button::new("INSTALL DEPENDENCIES").min_size(egui::vec2(220.0, 42.0)),
                )
                .clicked()
            {
                self.start_dependency_install();
            }
        });
        if let Some(path) = &self.dependencies_log {
            ui.add_space(8.0);
            ui.label(format!("Installation log: {}", path.display()));
            if ui.button("Open installation log").clicked() {
                let _ = Command::new("notepad.exe").arg(path).spawn();
            }
        }
        ui.add_space(10.0);
        ui.label(egui::RichText::new("After installation, restart the launcher so Windows environment changes are picked up. These tools are only needed for building from source, not for playing a prebuilt VICECORE release.").small().color(egui::Color32::GRAY));
    }

    fn finish_setup(&mut self) {
        if !self.game_exe().is_file() {
            self.set_status(
                "Select the folder containing game_scarlett_master.exe",
                true,
            );
            return;
        }
        if !Path::new(self.install_dir.trim())
            .join("vicecore.exe")
            .is_file()
        {
            self.set_status(
                "VICECORE runtime is missing. Install or build it first.",
                true,
            );
            return;
        }
        self.save();
        let _ = fs::write(home_dir().join("setup-complete.txt"), "complete");
        self.setup_complete = true;
        self.page = "home".to_owned();
        self.set_status("Setup completed. VICECORE is ready.", false);
    }

    fn setup_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("VICECORE SETUP");
        ui.label(
            "Configure the game, install location and VICECORE source before the first launch.",
        );
        ui.add_space(16.0);
        ui.group(|ui| {
            ui.heading("1. Game path");
            ui.horizontal(|ui| {
                ui.label("Game folder");
                ui.text_edit_singleline(&mut self.game_dir);
                if ui.button("Browse...").clicked() {
                    self.choose_game_folder();
                }
            });
            let valid = self.game_exe().is_file();
            ui.colored_label(
                if valid {
                    egui::Color32::LIGHT_GREEN
                } else {
                    egui::Color32::LIGHT_YELLOW
                },
                if valid {
                    "Game executable detected"
                } else {
                    "Select the folder containing game_scarlett_master.exe"
                },
            );
        });
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.heading("2. VICECORE installation path");
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut self.install_dir);
                if ui.button("Browse...").clicked() { self.choose_install_folder(); }
            });
            ui.label("The built vicecore.exe will be copied here. For PLAY, use the same folder as VICECORE-Launcher.exe.");
        });
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.heading("3. VICECORE source");
            ui.label("Do you have the ViceCore Source installed, or do you want to install them to install automatically?");
            ui.horizontal(|ui| {
                if ui.button("I have the source").clicked() { self.choose_source_folder(); }
                if ui.button("Automatically install latest source + build").clicked() {
                    if let Some(parent) = rfd::FileDialog::new().set_title("Choose where to install VICECORE source").pick_folder() {
                        self.source_dir = parent.join("VICECORE-Source").display().to_string();
                        self.save();
                        self.start_build(true);
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Source folder");
                ui.text_edit_singleline(&mut self.source_dir);
                if ui.button("Browse...").clicked() { self.choose_source_folder(); }
            });
            let source_ok = Path::new(self.source_dir.trim()).join("Cargo.toml").is_file();
            ui.colored_label(if source_ok { egui::Color32::LIGHT_GREEN } else { egui::Color32::GRAY },
                if source_ok { "VICECORE source detected" } else { "No valid source folder selected" });
        });
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.heading("4. Build");
            ui.label("Builds the release executable from the selected source using Cargo, then copies vicecore.exe to the installation path.");
            ui.horizontal(|ui| {
                if ui.add_enabled(self.build_process.is_none() && Path::new(self.source_dir.trim()).join("Cargo.toml").is_file(), egui::Button::new("BUILD VICECORE")).clicked() {
                    self.start_build(false);
                }
                if ui.button("Finish setup").clicked() { self.finish_setup(); }
            });
        });
        ui.add_space(12.0);
        ui.group(|ui| {
            ui.heading("5. Analytics consent");
            ui.label("Would you agree to share game/hardware analytics with us?");
            ui.label("If enabled, a sanitized report is uploaded after each game session to a private VICECORE telemetry repository.");
            ui.label("No raw logs, save files, screenshots, usernames, Windows paths, IP addresses or tokens are included in the report.");
            ui.horizontal(|ui| {
                if ui.radio_value(&mut self.analytics_enabled, true, "Yes, share analytics").changed() { self.save(); }
                if ui.radio_value(&mut self.analytics_enabled, false, "No, do not share").changed() { self.save(); }
            });
            ui.label(egui::RichText::new("Uploads require GitHub CLI (gh) signed in with write access to the private telemetry repository. Only authorized repository users can view reports. If upload fails, the sanitized report stays local.").small().color(egui::Color32::GRAY));
            ui.hyperlink_to("Telemetry privacy details", "https://github.com/RealEragosBilal/Vicecore-Launcher/blob/main/PRIVACY.md");
        });
    }
    fn setting_row(&mut self, ui: &mut egui::Ui, item: &Item) {
        let current = self.selected(item.var);
        ui.horizontal(|ui| {
            ui.add_sized(
                [260.0, 26.0],
                egui::Label::new(egui::RichText::new(item.label).strong()),
            );
            let mut picked = current.clone();
            if item.var == menu::HOME_ROW || item.var == menu::CACHE_ROW {
                ui.add_sized(
                    [240.0, 28.0],
                    egui::TextEdit::singleline(&mut picked).hint_text(
                        if item.var == menu::HOME_ROW {
                            "Default VICECORE data folder"
                        } else {
                            "Default shader cache folder"
                        },
                    ),
                );
                if ui.button("Browse...").clicked() {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_title("Select folder")
                        .pick_folder()
                    {
                        picked = path.display().to_string();
                    }
                }
            } else if item.var == menu::ADAPTER {
                egui::ComboBox::from_id_salt(("setting", item.var))
                    .selected_text(
                        gpu_adapters()
                            .iter()
                            .find(|(v, _)| *v == current)
                            .map(|(_, label)| label.as_str())
                            .unwrap_or("AUTO"),
                    )
                    .width(300.0)
                    .show_ui(ui, |ui| {
                        for (value, label) in gpu_adapters() {
                            ui.selectable_value(&mut picked, value.clone(), label.as_str());
                        }
                    });
            } else {
                let id = egui::Id::new(("setting", item.var));
                egui::ComboBox::from_id_salt(id)
                    .selected_text(
                        item.values
                            .iter()
                            .find(|(v, _)| *v == current)
                            .map(|(_, label)| *label)
                            .unwrap_or(if current.is_empty() {
                                "DEFAULT"
                            } else {
                                &current
                            }),
                    )
                    .width(300.0)
                    .show_ui(ui, |ui| {
                        for (value, label) in item.values {
                            ui.selectable_value(&mut picked, (*value).to_owned(), *label);
                        }
                    });
            }
            if item.var == menu::BINDS && ui.button("Open bindings.ini").clicked() {
                self.open_bindings();
            }
            if picked != current {
                if item.var == menu::HOME_ROW || item.var == menu::CACHE_ROW {
                    self.folders.insert(item.var.to_owned(), picked);
                    self.folders_dirty = true;
                } else {
                    self.settings.insert(item.var.to_owned(), picked);
                    self.settings.insert(PRESET.to_owned(), "custom".to_owned());
                }
                self.dirty = true;
            }
            if item.live {
                ui.label(
                    egui::RichText::new("IN-GAME LIVE")
                        .small()
                        .color(egui::Color32::from_rgb(80, 190, 150)),
                );
            }
        });
        ui.separator();
    }

    fn home_page(&mut self, ui: &mut egui::Ui) {
        ui.heading("Welcome to VICECORE");
        ui.label("Configure your game and launch it with the VICECORE runtime.");
        ui.add_space(18.0);

        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.heading("Game installation");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label("Game folder");
                ui.add_sized(
                    [ui.available_width() - 105.0, 32.0],
                    egui::TextEdit::singleline(&mut self.game_dir).hint_text(r"C:\Games\YourGame"),
                );
                if ui.button("Browse...").clicked() {
                    self.choose_game_folder();
                }
            });
            let exe = self.game_exe();
            let valid = exe.is_file();
            ui.horizontal(|ui| {
                let color = if valid {
                    egui::Color32::from_rgb(80, 190, 150)
                } else {
                    egui::Color32::from_rgb(225, 155, 80)
                };
                ui.label(
                    egui::RichText::new(if valid {
                        "GAME DETECTED"
                    } else {
                        "GAME NOT FOUND"
                    })
                    .color(color)
                    .strong(),
                );
                ui.label(exe.display().to_string());
            });
        });

        ui.add_space(18.0);
        ui.group(|ui| {
            ui.set_min_width(ui.available_width());
            ui.heading("Quick settings");
            ui.add_space(8.0);
            let preset = self.selected(PRESET);
            let mut picked = preset.clone();
            ui.horizontal(|ui| {
                ui.label("Preset");
                egui::ComboBox::from_id_salt("quick-preset")
                    .selected_text(
                        PRESETS
                            .iter()
                            .find(|(name, _)| *name == preset)
                            .map(|(name, _)| *name)
                            .unwrap_or("custom"),
                    )
                    .show_ui(ui, |ui| {
                        for (name, _) in PRESETS {
                            ui.selectable_value(&mut picked, (*name).to_owned(), *name);
                        }
                    });
            });
            if picked != preset {
                self.apply_preset(&picked);
            }
            ui.label("Every option is also available in the matching category on the left.");
        });

        ui.add_space(24.0);
        ui.horizontal(|ui| {
            let can_launch = self.game_exe().is_file();
            if ui
                .add_enabled(
                    can_launch,
                    egui::Button::new(
                        egui::RichText::new("  PLAY WITH VICECORE  ")
                            .size(20.0)
                            .strong(),
                    )
                    .min_size(egui::vec2(260.0, 58.0)),
                )
                .clicked()
            {
                self.launch();
            }
            if ui.button("Save settings").clicked() {
                self.save();
            }
        });
    }

    fn settings_page(&mut self, ui: &mut egui::Ui) {
        let page_label = PAGES
            .iter()
            .find(|(key, _)| *key == self.page)
            .map(|(_, label)| *label)
            .unwrap_or("SETTINGS");
        ui.heading(page_label);
        ui.label("These values are stored in the same settings file used by the in-game F1 menu.");
        ui.add_space(14.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            let page_items: Vec<&Item> = ITEMS.iter()
                .filter(|item| item.var != PRESET && item.var != menu::PAGE && page_of(item.var) == self.page)
                .collect();
            for item in page_items {
                self.setting_row(ui, item);
            }
            if self.page == "tools" {
                ui.add_space(12.0);
                ui.heading("Crash dumps");
                ui.label("Enable Windows full-memory dumps for vicecore.exe. Windows will ask for administrator permission.");
                ui.label(egui::RichText::new("Dump folder: %LOCALAPPDATA%\\VICECORE\\Dumps").small());
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Enable crash dumps").clicked() {
                        match configure_crash_dumps(true) {
                            Ok(()) => self.set_status("Administrator approval requested. Accept the Windows UAC prompt to enable full crash dumps.", false),
                            Err(error) => self.set_status(format!("Could not request crash dump setup: {error}"), true),
                        }
                    }
                    if ui.button("Open dump folder").clicked() {
                        let folder = crash_dump_dir();
                        let _ = fs::create_dir_all(&folder);
                        if let Err(error) = Command::new("explorer.exe").arg(&folder).spawn() {
                            self.set_status(format!("Could not open dump folder: {error}"), true);
                        }
                    }
                    if ui.button("Disable crash dumps").clicked() {
                        match configure_crash_dumps(false) {
                            Ok(()) => self.set_status("Administrator approval requested to disable crash dumps.", false),
                            Err(error) => self.set_status(format!("Could not request crash dump removal: {error}"), true),
                        }
                    }
                });
                ui.add_space(12.0);
                ui.heading("Launcher actions");
                ui.label("These actions run through the same VICECORE command-line engine as the F1 menu.");
                ui.label(egui::RichText::new("Close the game before preloading, clearing the cache, or importing/exporting saves.").small().color(egui::Color32::from_rgb(220, 165, 90)));
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Preload shaders").clicked() {
                        self.run_cli(vec![std::ffi::OsString::from("preload"), std::ffi::OsString::from(self.game_dir.trim())], "Shader preload");
                    }
                    if ui.button("Clear shader cache").clicked() {
                        self.run_cli(vec![std::ffi::OsString::from("clear-shaders")], "Shader cache clear");
                    }
                    if ui.button("Export save").clicked() {
                        self.run_cli(vec![std::ffi::OsString::from("save-export"), std::ffi::OsString::from("--game"), std::ffi::OsString::from(self.game_dir.trim())], "Save export");
                    }
                    if ui.button("Import save...").clicked() {
                        if let Some(zip) = rfd::FileDialog::new().add_filter("VICECORE save", &["zip"]).pick_file() {
                            self.run_cli(vec![std::ffi::OsString::from("save-import"), zip.into_os_string(), std::ffi::OsString::from("--game"), std::ffi::OsString::from(self.game_dir.trim())], "Save import");
                        }
                    }
                    if ui.button("Reset all settings").clicked() {
                        self.settings.clear();
                        self.dirty = true;
                        self.save();
                    }
                });
            }
        });
    }
}

impl eframe::App for Launcher {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut dependency_finished = None;
        if let Some(child) = self.dependencies_process.as_mut() {
            match child.try_wait() {
                Ok(Some(status)) => dependency_finished = Some(status.success()),
                Ok(None) => ctx.request_repaint_after(std::time::Duration::from_millis(700)),
                Err(_) => dependency_finished = Some(false),
            }
        }
        if let Some(success) = dependency_finished {
            self.dependencies_process = None;
            if success {
                self.set_status("Dependency installer finished. Restart the launcher and refresh dependency status.", false);
            } else {
                let detail = self
                    .dependencies_log
                    .as_ref()
                    .and_then(|path| fs::read_to_string(path).ok())
                    .and_then(|contents| {
                        contents
                            .lines()
                            .rev()
                            .find(|line| !line.trim().is_empty())
                            .map(str::to_owned)
                    })
                    .unwrap_or_else(|| {
                        "Open the dependency installation log for details.".to_owned()
                    });
                self.set_status(format!("Dependency installation failed: {detail}"), true);
            }
        }
        let mut finished = None;
        if let Some(child) = self.build_process.as_mut() {
            if let Ok(Some(status)) = child.try_wait() {
                finished = Some(status.success());
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(500));
            }
        }
        if let Some(success) = finished {
            self.build_process = None;
            if success {
                self.set_status("VICECORE build/install completed successfully.", false);
                if self.game_exe().is_file() {
                    self.finish_setup();
                }
            } else {
                self.set_status(
                    "VICECORE build/install failed. Check Rust, Cargo, Git and the build output.",
                    true,
                );
            }
        }
        let mut check_result = None;
        if let Some(receiver) = self.update_check.as_ref() {
            match receiver.try_recv() {
                Ok(result) => check_result = Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    check_result = Some(Err("Update check stopped unexpectedly".to_owned()))
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(500))
                }
            }
        }
        if let Some(result) = check_result {
            self.update_check = None;
            match result {
                Ok(sha) => {
                    self.latest_commit = Some(sha.clone());
                    let available = self.installed_commit.as_ref() != Some(&sha);
                    self.set_status(
                        if available {
                            "VICECORE update available"
                        } else {
                            "VICECORE is up to date"
                        },
                        false,
                    );
                }
                Err(error) => self.set_status(format!("Update check failed: {error}"), true),
            }
        }
        let mut launcher_check_result = None;
        if let Some(receiver) = self.launcher_update_check.as_ref() {
            match receiver.try_recv() {
                Ok(result) => launcher_check_result = Some(result),
                Err(mpsc::TryRecvError::Disconnected) => {
                    launcher_check_result =
                        Some(Err("Launcher update check stopped unexpectedly".to_owned()))
                }
                Err(mpsc::TryRecvError::Empty) => {
                    ctx.request_repaint_after(std::time::Duration::from_millis(500))
                }
            }
        }
        if let Some(result) = launcher_check_result {
            self.launcher_update_check = None;
            match result {
                Ok(sha) => self.latest_launcher_commit = Some(sha),
                Err(error) => {
                    self.set_status(format!("Launcher update check failed: {error}"), true)
                }
            }
        }
        let mut update_finished = None;
        if let Some(child) = self.update_process.as_mut() {
            match child.try_wait() {
                Ok(Some(status)) => update_finished = Some(status.success()),
                Ok(None) => ctx.request_repaint_after(std::time::Duration::from_millis(500)),
                Err(_) => update_finished = Some(false),
            }
        }
        if let Some(success) = update_finished {
            self.update_process = None;
            if success {
                self.installed_commit = fs::read_to_string(home_dir().join("runtime-commit.txt"))
                    .ok()
                    .map(|v| v.trim().to_owned());
                self.set_status("VICECORE runtime updated successfully. Previous executable retained for rollback.", false);
            } else {
                let detail = self
                    .update_log
                    .as_ref()
                    .and_then(|p| fs::read_to_string(p).ok())
                    .and_then(|s| {
                        s.lines()
                            .rev()
                            .find(|line| !line.trim().is_empty())
                            .map(str::to_owned)
                    })
                    .unwrap_or_else(|| "Open the update log for details.".to_owned());
                self.set_status(format!("VICECORE update failed: {detail}"), true);
            }
        }
        let mut session_exit = None;
        if let Some(child) = self.session_process.as_mut() {
            match child.try_wait() {
                Ok(Some(status)) => session_exit = Some(status.code().unwrap_or(-1)),
                Ok(None) => ctx.request_repaint_after(std::time::Duration::from_secs(1)),
                Err(_) => session_exit = Some(-1),
            }
        }
        if let Some(code) = session_exit {
            self.session_process = None;
            let elapsed = self
                .session_started
                .take()
                .map(|t| t.elapsed())
                .unwrap_or_default();
            let started_at = self.session_started_at.take().unwrap_or(UNIX_EPOCH);
            let previous_log = self.previous_log.take();
            self.finish_session(code, elapsed, started_at, previous_log);
        }
        egui::TopBottomPanel::top("topbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading(
                    egui::RichText::new("V")
                        .size(30.0)
                        .strong()
                        .color(egui::Color32::from_rgb(0, 170, 220)),
                );
                ui.heading(egui::RichText::new("VICECORE").size(23.0).strong());
                ui.add_space(12.0);
                ui.label(
                    egui::RichText::new("GAME LAUNCHER")
                        .small()
                        .color(egui::Color32::GRAY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Save").clicked() {
                        self.save();
                    }
                    if self.dirty {
                        ui.label(
                            egui::RichText::new("UNSAVED CHANGES")
                                .small()
                                .color(egui::Color32::from_rgb(230, 170, 70)),
                        );
                    }
                });
            });
        });

        egui::SidePanel::left("navigation")
            .resizable(false)
            .default_width(205.0)
            .show(ctx, |ui| {
                ui.add_space(12.0);
                if ui.selectable_label(self.page == "home", "  HOME").clicked() {
                    self.page = "home".to_owned();
                }
                ui.add_space(10.0);
                if ui
                    .selectable_label(self.page == "setup", "  SETUP")
                    .clicked()
                {
                    self.page = "setup".to_owned();
                }
                if ui
                    .selectable_label(self.page == "updates", "  UPDATES")
                    .clicked()
                {
                    self.page = "updates".to_owned();
                }
                if ui
                    .selectable_label(self.page == "dependencies", "  BUILD DEPENDENCIES")
                    .clicked()
                {
                    self.page = "dependencies".to_owned();
                }
                ui.label(
                    egui::RichText::new("CONFIGURATION")
                        .small()
                        .strong()
                        .color(egui::Color32::GRAY),
                );
                for (key, label) in PAGES {
                    if ui
                        .selectable_label(self.page == *key, format!("  {label}"))
                        .clicked()
                    {
                        self.page = (*key).to_owned();
                    }
                }
                ui.add_space(20.0);
                ui.separator();
                ui.label(
                    egui::RichText::new("VICECORE | 0.1.0")
                        .small()
                        .color(egui::Color32::GRAY),
                );
            });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(10.0);
            egui::ScrollArea::vertical().show(ui, |ui| {
                if self.page == "setup" {
                    self.setup_page(ui);
                } else if self.page == "dependencies" {
                    self.dependencies_page(ui);
                } else if self.page == "updates" {
                    self.updates_page(ui);
                } else if self.page == "home" {
                    self.home_page(ui);
                } else {
                    self.settings_page(ui);
                }
            });
        });

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let color = if self.status_error {
                    egui::Color32::from_rgb(240, 110, 100)
                } else {
                    egui::Color32::from_rgb(115, 175, 205)
                };
                ui.label(egui::RichText::new(&self.status).color(color));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(
                            "Settings: %LOCALAPPDATA%\\vicecore\\vicecore-settings.txt",
                        )
                        .small()
                        .color(egui::Color32::GRAY),
                    );
                });
            });
        });

        if self.dirty {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }
}

fn rust_toolchain_installed() -> bool {
    static INSTALLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *INSTALLED.get_or_init(|| {
        let cargo_bin = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_default()
            .join(".cargo")
            .join("bin");
        cargo_bin.join("rustc.exe").is_file() && cargo_bin.join("cargo.exe").is_file()
    })
}

fn msvc_build_tools_installed() -> bool {
    static INSTALLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *INSTALLED.get_or_init(|| {
        let vswhere = PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap_or_default())
            .join("Microsoft Visual Studio")
            .join("Installer")
            .join("vswhere.exe");
        if !vswhere.is_file() {
            return false;
        }
        Command::new(vswhere)
            .args([
                "-latest",
                "-products",
                "*",
                "-requires",
                "Microsoft.VisualStudio.Component.VC.Tools.x86.x64",
                "-property",
                "installationPath",
            ])
            .output()
            .ok()
            .filter(|output| output.status.success())
            .map(|output| {
                let path = String::from_utf8_lossy(&output.stdout).trim().to_owned();
                !path.is_empty()
                    && Path::new(&path)
                        .join("VC")
                        .join("Auxiliary")
                        .join("Build")
                        .join("vcvars64.bat")
                        .is_file()
            })
            .unwrap_or(false)
    })
}

fn windows_sdk_installed() -> bool {
    static INSTALLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *INSTALLED.get_or_init(|| {
        let include = PathBuf::from(std::env::var_os("ProgramFiles(x86)").unwrap_or_default())
            .join("Windows Kits")
            .join("10")
            .join("Include");
        fs::read_dir(include)
            .ok()
            .is_some_and(|mut entries| entries.next().is_some())
    })
}

fn gpu_adapters() -> &'static [(String, String)] {
    static ALL: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = vec![(String::new(), "AUTO".to_owned())];
        #[cfg(windows)]
        {
            use windows::Win32::Graphics::Dxgi::{
                CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
            };
            // SAFETY: creates a local DXGI factory and only reads adapter descriptions.
            unsafe {
                if let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() {
                    for i in 0.. {
                        let Ok(adapter) = factory.EnumAdapters1(i) else {
                            break;
                        };
                        let Ok(desc) = adapter.GetDesc1() else {
                            continue;
                        };
                        if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0
                            || (desc.DedicatedVideoMemory as u64) < (2 << 30)
                        {
                            continue;
                        }
                        let len = desc
                            .Description
                            .iter()
                            .position(|&c| c == 0)
                            .unwrap_or(desc.Description.len());
                        let name = String::from_utf16_lossy(&desc.Description[..len])
                            .trim()
                            .to_owned();
                        if all.iter().any(|(value, _)| *value == name) {
                            continue;
                        }
                        let gb = (desc.DedicatedVideoMemory as u64 + (512 << 20)) >> 30;
                        let shown = format!(
                            "{} {gb} GB",
                            name.trim_start_matches("NVIDIA ")
                                .trim_start_matches("GeForce ")
                                .to_ascii_uppercase()
                        );
                        all.push((name, shown));
                    }
                }
            }
        }
        all
    })
    .as_slice()
}
fn latest_session_log() -> Option<PathBuf> {
    let dir = home_dir().join("logs");
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_string_lossy();
            if !name.starts_with("vicecore-play-") || !path.is_file() {
                return None;
            }
            let modified = entry.metadata().ok()?.modified().ok()?;
            Some((modified, path))
        })
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| path)
}

fn safe_telemetry_value(value: &str) -> String {
    value
        .chars()
        .filter(|c| {
            c.is_ascii_alphanumeric() || matches!(c, ' ' | '.' | '-' | '_' | '(' | ')' | '+' | '/')
        })
        .take(100)
        .collect::<String>()
        .trim()
        .to_owned()
}

fn extract_quoted<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let start = text.find(marker)? + marker.len();
    let tail = &text[start..];
    let end = tail.find('"')?;
    Some(&tail[..end])
}

fn build_safe_telemetry_report(
    exit_code: i32,
    elapsed: std::time::Duration,
    started_at: SystemTime,
    previous_log: Option<&Path>,
) -> String {
    let log_dir = home_dir().join("logs");
    let log = fs::read_dir(&log_dir)
        .ok()
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_name()?.to_string_lossy();
            if !name.starts_with("vicecore-play-")
                || !path.is_file()
                || previous_log == Some(path.as_path())
            {
                return None;
            }
            let modified = entry.metadata().ok()?.modified().ok()?;
            if modified < started_at {
                return None;
            }
            Some((modified, path))
        })
        .max_by_key(|(modified, _)| *modified)
        .map(|(_, path)| path);

    let mut report = String::from("# VICECORE opt-in session report\n\n");
    report.push_str(&format!(
        "- Session duration: {} seconds\n- Runtime exit code: {}\n",
        elapsed.as_secs(),
        exit_code
    ));
    report.push_str("- Raw runtime logs and game files are not attached.\n");
    if let Ok(threads) = std::thread::available_parallelism() {
        report.push_str(&format!("- Logical processors: {}\n", threads.get()));
    }

    let Some(path) = log else {
        report.push_str("- Runtime log: no new VICECORE play log was found for this session.\n");
        return report;
    };
    let Ok(text) = fs::read_to_string(path) else {
        report.push_str("- Runtime log: could not read the session log.\n");
        return report;
    };

    let first = text.lines().next().unwrap_or_default();
    let mut allowed = std::collections::BTreeMap::new();
    for token in first.split_whitespace() {
        if let Some((key, value)) = token.split_once('=') {
            if matches!(
                key,
                "console"
                    | "build"
                    | "version"
                    | "VICECORE_DLSS"
                    | "VICECORE_DLSS_MODE"
                    | "VICECORE_FRAMEGEN"
                    | "VICECORE_RT"
                    | "VICECORE_RES"
                    | "VICECORE_FG_TYPE"
                    | "VICECORE_FRAMEGEN_X"
            ) {
                allowed.insert(key.to_owned(), safe_telemetry_value(value));
            }
        }
    }
    for key in [
        "console",
        "build",
        "version",
        "VICECORE_DLSS",
        "VICECORE_DLSS_MODE",
        "VICECORE_FRAMEGEN",
        "VICECORE_RT",
        "VICECORE_RES",
        "VICECORE_FG_TYPE",
        "VICECORE_FRAMEGEN_X",
    ] {
        if let Some(value) = allowed.get(key) {
            report.push_str(&format!("- {key}: {value}\n"));
        }
    }

    if let Ok(output) = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", "$cpu=(Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name); $os=Get-CimInstance Win32_OperatingSystem; Write-Output $cpu; Write-Output $os.Caption; Write-Output $os.Version; Write-Output ([math]::Round($os.TotalVisibleMemorySize/1MB,1))"])
        .output()
    {
        let facts: Vec<String> = String::from_utf8_lossy(&output.stdout).lines().map(safe_telemetry_value).filter(|v| !v.is_empty()).collect();
        if let Some(cpu) = facts.first() { report.push_str(&format!("- CPU: {cpu}\n")); }
        if let Some(os) = facts.get(1) { report.push_str(&format!("- Operating system: {os}\n")); }
        if let Some(version) = facts.get(2) { report.push_str(&format!("- Windows version: {version}\n")); }
        if let Some(ram) = facts.get(3).filter(|v| v.chars().all(|c| c.is_ascii_digit() || c == '.')) { report.push_str(&format!("- System memory (GB): {ram}\n")); }
    }
    let mut driver = None;
    let mut gpu = None;
    let mut vram = None;
    let mut shader_model = None;
    let mut streamline = None;
    let mut fg_presents = None;
    let mut warnings = 0usize;
    let mut errors = 0usize;
    for line in text.lines() {
        if line.contains(" WARN ") {
            warnings += 1;
        }
        if line.contains(" ERROR ") {
            errors += 1;
        }
        if line.contains("Streamline: DLSS Super Resolution is supported") {
            if let Some(pos) = line.find("driver ") {
                let value = line[pos + 7..].split_whitespace().next().unwrap_or("");
                if value.chars().all(|c| c.is_ascii_digit() || c == '.') {
                    driver = Some(value.to_owned());
                }
            }
        }
        if line.contains("Streamline loaded") {
            gpu = extract_quoted(line, "adapter=\"").map(safe_telemetry_value);
            streamline = extract_quoted(line, "sdk=\"").map(safe_telemetry_value);
        }
        if line.contains("host device on the card") {
            if let Some(pos) = line.find("own_memory_mb=") {
                let n = line[pos + "own_memory_mb=".len()..]
                    .split_whitespace()
                    .next()
                    .unwrap_or("");
                if n.chars().all(|c| c.is_ascii_digit()) {
                    vram = Some(n.to_owned());
                }
            }
        }
        if line.contains("host shader model") {
            if let Some(pos) = line.find("model=") {
                let n = line[pos + 6..].split_whitespace().next().unwrap_or("");
                if n.chars().all(|c| c.is_ascii_digit() || c == '.') {
                    shader_model = Some(n.to_owned());
                }
            }
        }
        if line.contains("DLSS Frame Generation:") {
            if let Some((on, rest)) = line.split_once(" presents with it on, ") {
                let enabled = on.split_whitespace().last().unwrap_or("");
                let disabled = rest.split_whitespace().next().unwrap_or("");
                if enabled.chars().all(|c| c.is_ascii_digit())
                    && disabled.chars().all(|c| c.is_ascii_digit())
                {
                    fg_presents = Some(format!("{enabled} enabled, {disabled} disabled"));
                }
            }
        }
    }
    if let Some(value) = gpu {
        report.push_str(&format!("- GPU: {value}\n"));
    }
    if let Some(value) = driver {
        report.push_str(&format!("- GPU driver: {value}\n"));
    }
    if let Some(value) = vram {
        report.push_str(&format!("- Dedicated GPU memory (MB): {value}\n"));
    }
    if let Some(value) = shader_model {
        report.push_str(&format!("- DirectX shader model: {value}\n"));
    }
    if let Some(value) = streamline {
        report.push_str(&format!("- NVIDIA Streamline SDK: {value}\n"));
    }
    if let Some(value) = fg_presents {
        report.push_str(&format!("- DLSS Frame Generation presents: {value}\n"));
    }
    report.push_str(&format!(
        "- Runtime warnings: {warnings}\n- Runtime errors: {errors}\n"
    ));
    report
}
fn crash_dump_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("VICECORE")
        .join("Dumps")
}

fn configure_crash_dumps(enable: bool) -> Result<(), String> {
    let dir = crash_dump_dir();
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let script_path = home_dir().join("configure-crash-dumps.ps1");
    let script = if enable {
        format!(
            "$ErrorActionPreference='Stop'; New-Item -ItemType Directory -Force -Path '{}' | Out-Null; $key='HKLM:\\SOFTWARE\\Microsoft\\Windows\\Windows Error Reporting\\LocalDumps\\vicecore.exe'; New-Item -Path $key -Force | Out-Null; New-ItemProperty -Path $key -Name DumpFolder -PropertyType ExpandString -Value '{}' -Force | Out-Null; New-ItemProperty -Path $key -Name DumpType -PropertyType DWord -Value 2 -Force | Out-Null; New-ItemProperty -Path $key -Name DumpCount -PropertyType DWord -Value 10 -Force | Out-Null",
            dir.display(),
            dir.display()
        )
    } else {
        "$ErrorActionPreference='Stop'; $key='HKLM:\\SOFTWARE\\Microsoft\\Windows\\Windows Error Reporting\\LocalDumps\\vicecore.exe'; if (Test-Path $key) { Remove-Item -Path $key -Recurse -Force }".to_owned()
    };
    fs::write(&script_path, script).map_err(|e| e.to_string())?;
    let argument = format!(
        "Start-Process -FilePath 'powershell.exe' -Verb RunAs -ArgumentList '-NoProfile -ExecutionPolicy Bypass -File \"{}\"'",
        script_path.display()
    );
    Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", &argument])
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
fn home_dir() -> PathBuf {
    if let Some(path) = std::env::var_os("VICECORE_HOME").filter(|p| !p.is_empty()) {
        return PathBuf::from(path);
    }
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("vicecore")
}
