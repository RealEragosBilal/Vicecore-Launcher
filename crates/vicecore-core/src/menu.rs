//! The settings the F1 menu shows, and the presets over them: the one table the in-game
//! menu (`vicecore_gpu::host::menu`) and the launcher (`vicecore-launcher`) read, so a
//! setting is never in one and missing from the other.

use std::path::PathBuf;

/// A setting: the variable, its name in the menu, the values it takes (`""`: not set,
/// the build's own default), and whether a change applies at once.
pub struct Item {
    pub var: &'static str,
    pub label: &'static str,
    pub values: &'static [(&'static str, &'static str)],
    pub live: bool,
}

/// The setting that turns MFG Unlocker on.
pub const MFG: &str = "VICECORE_MFG_UNLOCKER";
/// The setting that forces 3x DLSS frame generation on an RTX 40 card through MFG Unlocker.
pub const FORCE_MFG: &str = "VICECORE_FORCE_MFG_RTX40";
/// The DLSS setting.
pub const DLSS: &str = "VICECORE_MENU_DLSS";
/// Frame generation.
pub const FRAMEGEN: &str = "VICECORE_MENU_FRAMEGEN";
/// The console.
pub const CONSOLE: &str = "VICECORE_MENU_CONSOLE";
pub const X_RES: &str = "VICECORE_MENU_RES";
pub const S_RES: &str = "VICECORE_MENU_S_RES";
/// The top row: a whole set of the rows below it at once (`PRESETS`).
pub const PRESET: &str = "VICECORE_MENU_PRESET";
/// Which top corner the frame-rate line and the stats panel are in.
pub const HUD_SIDE: &str = "VICECORE_HUD_SIDE";
/// Ray tracing in one row.
pub const RT: &str = "VICECORE_MENU_RT";
/// The row under PRESETS that picks the page of rows shown ([`page_of`]).
pub const PAGE: &str = "VICECORE_MENU_PAGE";
/// The card the game runs on.
pub const ADAPTER: &str = "VICECORE_ADAPTER";
/// Sharpening after DLSS, and which filter.
pub const SHARPEN: &str = "VICECORE_SHARPEN";
pub const SHARPENER: &str = "VICECORE_SHARPENER";
pub const ON_UNSET: &[(&str, &str)] = &[("1", "ON"), ("", "OFF")];
pub const UNSET_ON: &[(&str, &str)] = &[("", "OFF"), ("1", "ON")];
/// A part of the stats panel: shown unless turned off.
pub const SHOWN_HIDDEN: &[(&str, &str)] = &[("", "SHOWN"), ("0", "HIDDEN")];
pub const STAGES: &[(&str, &str)] = &[("2", "2"), ("1", "1"), ("0", "0 OFF")];
/// The ViceCore folder (settings, saves, logs, downloads; `VICECORE_HOME`) and the shader cache
/// folder (`VICECORE_CACHE_DIR`) picked in the menu.
pub const HOME_ROW: &str = "VICECORE_MENU_HOME";
pub const CACHE_ROW: &str = "VICECORE_MENU_CACHE_DIR";
/// The line under MOUSE AND KEYBOARD that opens the list of key bindings.
pub const BINDS: &str = "VICECORE_MENU_KEY_BINDINGS";
/// The Series S scene sizes and the DLSS mode of each (the picture is 1920x1080).
pub const S_MODES: [(&str, &str); 4] = [("720", "quality"), ("626", "balanced"), ("540", "performance"), ("360", "ultraperformance")];

/// The pages, in the order the menu and the launcher show them.
pub const PAGES: &[(&str, &str)] = &[
    ("picture", "PICTURE"),
    ("lighting", "LIGHTING"),
    ("memory", "MEMORY"),
    ("framegen", "FRAME GENERATION"),
    ("display", "DISPLAY AND INFO"),
    ("stats", "STATS PANEL"),
    ("controls", "CONTROLS"),
    ("tools", "TOOLS"),
    ("advanced", "ADVANCED"),
];

/// The page a row is on (PRESETS and PAGE are on every page).
pub fn page_of(var: &str) -> &'static str {
    match var {
        X_RES | S_RES | CONSOLE | DLSS | RT | ADAPTER | "VICECORE_DLSS_PRESET" | SHARPEN | SHARPENER | "VICECORE_MENU_FPS" => "picture",
        "VICECORE_AMBIENT" | "VICECORE_SHADOW_LIFT" | "VICECORE_PROBE_NEUTRAL" | "VICECORE_AMBIENT_SPECULAR"
        | "VICECORE_AMBIENT_AIR" | "VICECORE_WATER_LIGHT" | "VICECORE_LEAVE_OUT" | "VICECORE_PAINTED_EVERY" => "lighting",
        "VICECORE_INPLACE_VIEW" | "VICECORE_VRAM_BUDGET_MB" | "VICECORE_SOFT_VIEWS" | "VICECORE_TEXTURE_NO_WAIT"
        | "VICECORE_TEXTURE_QUALITY" | "VICECORE_WC_NO_BACK" => "memory",
        FRAMEGEN | "VICECORE_MENU_FG_TYPE" | "VICECORE_MOVIE_GATE" | MFG | FORCE_MFG => "framegen",
        "VICECORE_ADVISOR" | "VICECORE_FPS_LINE" | HUD_SIDE | "VICECORE_FULLSCREEN" | "VICECORE_HDR" => "display",
        v if v == "VICECORE_PANEL" || v.starts_with("VICECORE_PANEL_") => "stats",
        "VICECORE_CONTROLS" | "VICECORE_MOUSE_CAPTURE" | "VICECORE_MNK" | BINDS | "VICECORE_VEHICLE_AUTO_CENTER"
        | "VICECORE_IME_ENGLISH" | "VICECORE_KEY_STICK_MENU" => "controls",
        HOME_ROW | CACHE_ROW => "tools",
        _ => "advanced",
    }
}

/// The value a row starts with: its first.
pub fn default_value(var: &str) -> Option<&'static str> {
    ITEMS.iter().find(|i| i.var == var).and_then(|i| i.values.first().map(|(v, _)| *v))
}

/// The label a row shows for `value` (`None`: not one of its values).
pub fn value_label(var: &str, value: &str) -> Option<&'static str> {
    ITEMS.iter().find(|i| i.var == var).and_then(|i| i.values.iter().find(|(v, _)| *v == value)).map(|(_, l)| *l)
}

/// The rows a preset sets. Water light and the two passes left out stay as the defaults
/// have them in every preset: turned on they show dark blocks underwater (#739) and smears.
pub const PRESET_ROWS: &[&str] = &[
    "VICECORE_MENU_CONSOLE",
    X_RES,
    S_RES,
    DLSS,
    RT,
    "VICECORE_AMBIENT",
    "VICECORE_AMBIENT_SPECULAR",
    "VICECORE_AMBIENT_AIR",
    "VICECORE_PAINTED_EVERY",
    "VICECORE_TEXTURE_QUALITY",
];

/// From the most frames to the best picture. ULTRA PERFORMANCE also keeps memory low and
/// turns off the gray shadow lift (apps\vicecore\src\play.rs, `ULTRA_OFF`).
#[rustfmt::skip]
pub const PRESETS: &[(&str, &[(&str, &str)])] = &[
    ("ultra", &[("VICECORE_MENU_CONSOLE", "series-s"), (S_RES, "540"), (X_RES, "1080to1440"), (DLSS, "performance"), (RT, "off"),
        ("VICECORE_AMBIENT", ""), ("VICECORE_AMBIENT_SPECULAR", ""), ("VICECORE_AMBIENT_AIR", ""), ("VICECORE_PAINTED_EVERY", ""), ("VICECORE_TEXTURE_QUALITY", "low")]),
    ("low", &[("VICECORE_MENU_CONSOLE", "series-s"), (S_RES, "540"), (X_RES, "1080to1440"), (DLSS, "performance"), (RT, "off"),
        ("VICECORE_AMBIENT", "0.8"), ("VICECORE_AMBIENT_SPECULAR", "1"), ("VICECORE_AMBIENT_AIR", "1"), ("VICECORE_PAINTED_EVERY", ""), ("VICECORE_TEXTURE_QUALITY", "half")]),
    ("medium", &[("VICECORE_MENU_CONSOLE", "series-s"), (S_RES, "720"), (X_RES, "1080to1440"), (DLSS, "quality"), (RT, "off"),
        ("VICECORE_AMBIENT", "0.8"), ("VICECORE_AMBIENT_SPECULAR", "1"), ("VICECORE_AMBIENT_AIR", "1"), ("VICECORE_PAINTED_EVERY", ""), ("VICECORE_TEXTURE_QUALITY", "half")]),
    ("high", &[("VICECORE_MENU_CONSOLE", "series-x"), (X_RES, "1080to1440"), (S_RES, "720"), (DLSS, "quality"), (RT, "off"),
        ("VICECORE_AMBIENT", "0.8"), ("VICECORE_AMBIENT_SPECULAR", "1"), ("VICECORE_AMBIENT_AIR", "1"), ("VICECORE_PAINTED_EVERY", ""), ("VICECORE_TEXTURE_QUALITY", "medium")]),
    ("veryhigh", &[("VICECORE_MENU_CONSOLE", "series-x"), (X_RES, "1440"), (S_RES, "720"), (DLSS, "dlaa"), (RT, "software"),
        ("VICECORE_AMBIENT", "0.8"), ("VICECORE_AMBIENT_SPECULAR", "1"), ("VICECORE_AMBIENT_AIR", "1"), ("VICECORE_PAINTED_EVERY", ""), ("VICECORE_TEXTURE_QUALITY", "")]),
    ("max", &[("VICECORE_MENU_CONSOLE", "series-x"), (X_RES, "4k"), (S_RES, "720"), (DLSS, "dlaa"), (RT, "hardware"),
        ("VICECORE_AMBIENT", "0.8"), ("VICECORE_AMBIENT_SPECULAR", "1"), ("VICECORE_AMBIENT_AIR", "1"), ("VICECORE_PAINTED_EVERY", "4"), ("VICECORE_TEXTURE_QUALITY", "")]),
];

/// The first value of each is what the launcher starts with.
#[rustfmt::skip]
pub const ITEMS: &[Item] = &[
    // At the very top: a preset sets the rows it names (`PRESETS`); a row changed by hand
    // after that makes it CUSTOM.
    Item { var: PRESET, label: "PRESETS", values: &[("custom", "CUSTOM"), ("ultra", "ULTRA PERFORMANCE"), ("low", "LOW"), ("medium", "MEDIUM"), ("high", "HIGH"), ("veryhigh", "VERY HIGH"), ("max", "MAX (HIGHEST QUALITY)")], live: false },
    // Which rows are shown under it (`page_of`).
    Item { var: PAGE, label: "PAGE", values: &[("picture", "PICTURE"), ("lighting", "LIGHTING"), ("memory", "MEMORY"), ("framegen", "FRAME GENERATION"), ("display", "DISPLAY AND INFO"), ("stats", "STATS PANEL"), ("controls", "CONTROLS"), ("tools", "TOOLS (SHADERS, SAVES, RESET)"), ("advanced", "ADVANCED (FOR TESTS)")], live: false },
    // The size the game draws at: the Series X sizes, or in their place the Series S ones.
    Item { var: X_RES, label: "RESOLUTION", values: &[("1440", "2560X1440"), ("1080to1440", "1920X1080 TO 2560X1440"), ("4k", "3840X2160")], live: false },
    Item { var: S_RES, label: "RESOLUTION", values: &[("720", "1280X720 (THE GAME)"), ("626", "1113X626"), ("540", "960X540"), ("360", "640X360 (ARMS FLICKER)")], live: false },
    Item { var: "VICECORE_MENU_CONSOLE", label: "CONSOLE", values: &[("series-x", "SERIES X"), ("series-s", "SERIES S (FASTER)")], live: false },
    // At the top: what holds the frame rate back, and what helps (panel.rs, `Advisor`; F2).
    Item { var: "VICECORE_ADVISOR", label: "WHAT LIMITS FPS (F2)", values: &[("0", "OFF"), ("1", "ON")], live: true },
    // The launcher's own choices.
    Item { var: "VICECORE_MENU_DLSS", label: "DLSS", values: &[("quality", "QUALITY"), ("balanced", "BALANCED"), ("performance", "PERFORMANCE"), ("ultraperformance", "ULTRA PERFORMANCE"), ("dlaa", "DLAA (NATIVE)"), ("off", "OFF")], live: false },
    Item { var: "VICECORE_MENU_FRAMEGEN", label: "FRAME GENERATION", values: &[("0", "OFF"), ("2", "2X"), ("3", "3X"), ("4", "4X"), ("5", "5X"), ("6", "6X (MOST)")], live: false },
    // DLSS Frame Generation where it runs (RTX 40 and later), else AMD's FSR 3 (2X only).
    Item { var: "VICECORE_MENU_FG_TYPE", label: "FRAME GEN TYPE", values: &[("auto", "AUTO"), ("dlss", "DLSS"), ("fsr", "FSR 3 (OLDER CARDS)"), ("fsr4", "FSR 4 (EXPERIMENTAL)")], live: false },
    // Frame generation paused while the title works a Bink movie. In the world it does that
    // about every frame, so ON leaves frame generation off for the whole game (streamline.rs).
    Item { var: "VICECORE_MOVIE_GATE", label: "FRAME GEN PAUSED IN MOVIES", values: UNSET_ON, live: false },
    // Someone else's mod (apps\vicecore\src\play.rs): downloaded at the next start, then loaded.
    Item { var: MFG, label: "MFG UNLOCKER (MOD, RTX 20/30)", values: UNSET_ON, live: false },
    Item { var: FORCE_MFG, label: "FORCE 3X ON RTX 40 (MOD)", values: UNSET_ON, live: false },
    Item { var: "VICECORE_MENU_FPS", label: "FRAME RATE CAP", values: &[("1000", "NONE"), ("120", "120"), ("60", "60"), ("30", "30 (THE GAME)")], live: false },
    Item { var: "VICECORE_FPS_LINE", label: "FPS AT THE TOP", values: &[("1", "ON"), ("0", "OFF")], live: true },
    Item { var: HUD_SIDE, label: "FPS AND STATS POSITION", values: &[("left", "TOP LEFT"), ("right", "TOP RIGHT")], live: true },
    Item { var: "VICECORE_PANEL", label: "STATS PANEL (F3)", values: &[("0", "OFF"), ("1", "ON")], live: true },
    // What the stats panel shows, and how much of the game shows through it (panel.rs).
    Item { var: "VICECORE_PANEL_SEE", label: "SEE-THROUGH", values: &[("", "OFF (SOLID)"), ("25", "25%"), ("50", "50%"), ("75", "75%")], live: true },
    Item { var: "VICECORE_PANEL_FPS", label: "FPS AND FRAME TIME", values: SHOWN_HIDDEN, live: true },
    Item { var: "VICECORE_PANEL_GAME", label: "CONSOLE AND BUILD", values: SHOWN_HIDDEN, live: true },
    Item { var: "VICECORE_PANEL_PICTURE", label: "RESOLUTION, DLSS, RAYS", values: SHOWN_HIDDEN, live: true },
    Item { var: "VICECORE_PANEL_GPU", label: "GPU TIME AND DRAWS", values: SHOWN_HIDDEN, live: true },
    Item { var: "VICECORE_PANEL_MEMORY", label: "GAME RAM AND VRAM", values: SHOWN_HIDDEN, live: true },
    Item { var: "VICECORE_PANEL_CPU", label: "CPU USE AND FREE RAM", values: SHOWN_HIDDEN, live: true },
    Item { var: "VICECORE_PANEL_SPECS", label: "PC SPECS (CPU, RAM, GPU)", values: SHOWN_HIDDEN, live: true },
    Item { var: "VICECORE_PANEL_GRAPHS", label: "GRAPHS", values: SHOWN_HIDDEN, live: true },
    Item { var: "VICECORE_PANEL_COST", label: "WHAT THE PANEL COSTS", values: UNSET_ON, live: true },
    Item { var: "VICECORE_FULLSCREEN", label: "FULLSCREEN (NO BORDER)", values: UNSET_ON, live: false },
    Item { var: "VICECORE_HDR", label: "HDR (TURN ON WINDOWS HDR)", values: UNSET_ON, live: false },
    Item { var: "VICECORE_CONTROLS", label: "CONTROLS", values: &[("", "AUTO"), ("keyboard", "KEYBOARD"), ("gamepad", "GAMEPAD"), ("dualsense", "DUALSENSE (NATIVE)")], live: false },
    Item { var: "VICECORE_MOUSE_CAPTURE", label: "MOUSE CAPTURE", values: UNSET_ON, live: false },
    // Keys and sensitivity in bindings.ini in %LOCALAPPDATA%\vicecore (apps\vicecore\src\play.rs).
    Item { var: "VICECORE_MNK", label: "MOUSE AND KEYBOARD", values: UNSET_ON, live: false },
    Item { var: BINDS, label: "KEY BINDINGS", values: &[("", "ENTER OPENS")], live: false },
    Item { var: "VICECORE_VEHICLE_AUTO_CENTER", label: "VEHICLE AUTO-CENTER", values: UNSET_ON, live: true },
    Item { var: "VICECORE_KEY_STICK_MENU", label: "MAP KEY SPEED", values: &[("0.25", "0.25"), ("0.4", "0.4"), ("", "0.5 (DEFAULT)"), ("0.75", "0.75"), ("1", "1 (FULL)")], live: true },
    Item { var: "VICECORE_IME_ENGLISH", label: "ENGLISH KEYBOARD", values: UNSET_ON, live: false },
    // The PC's cards (`adapters`): the list here is only a stand-in.
    Item { var: ADAPTER, label: "GPU", values: &[("", "AUTO")], live: false },
    // The layer's switches.
    // AUTO = what NVIDIA's own override recommends per the mode the picture
    // is actually upscaled at (M for performance, L for ultra performance,
    // K for the rest); DEFAULT is the model the game ships with.
    Item { var: "VICECORE_DLSS_PRESET", label: "DLSS MODEL", values: &[("", "DEFAULT"), ("auto", "AUTO (BY MODE)"), ("k", "K"), ("j", "J"), ("m", "M"), ("l", "L")], live: false },
    // Sharpening of the DLSS picture (crate::sharpen); nothing without DLSS.
    Item { var: SHARPEN, label: "SHARPEN AMOUNT", values: &[("0", "OFF"), ("0.05", "0.05"), ("0.1", "0.1"), ("0.15", "0.15"), ("0.2", "0.2"), ("0.25", "0.25"), ("0.3", "0.3"), ("0.35", "0.35"), ("0.4", "0.4"), ("0.45", "0.45"), ("0.5", "0.5"), ("0.55", "0.55"), ("0.6", "0.6"), ("0.65", "0.65"), ("0.7", "0.7"), ("0.75", "0.75"), ("0.8", "0.8"), ("0.85", "0.85"), ("0.9", "0.9"), ("0.95", "0.95"), ("1", "1.0"), ("1.1", "1.1"), ("1.2", "1.2"), ("1.3", "1.3"), ("1.4", "1.4"), ("1.5", "1.5"), ("1.6", "1.6"), ("1.7", "1.7"), ("1.8", "1.8"), ("1.9", "1.9"), ("2", "2.0 (MAX)")], live: true },
    Item { var: SHARPENER, label: "SHARPENER", values: &[("", "NIS"), ("cas", "CAS")], live: true },
    Item { var: "VICECORE_AMBIENT", label: "LIGHT ESTIMATE", values: &[("0.8", "0.8"), ("1", "1"), ("0.5", "0.5"), ("", "OFF")], live: false },
    Item { var: "VICECORE_SHADOW_LIFT", label: "GRAY SHADOW LIFT", values: &[("0", "0% (OFF)"), ("0.03", "10%"), ("0.06", "20%"), ("0.09", "30%"), ("0.12", "40%"), ("0.15", "50%"), ("0.18", "60%"), ("0.21", "70%"), ("0.24", "80%"), ("0.27", "90%"), ("0.3", "100% (MAX)")], live: true },
    Item { var: "VICECORE_PROBE_NEUTRAL", label: "NEUTRAL PROBE LIGHT", values: &[("0.3", "ON"), ("0", "OFF")], live: false },
    Item { var: "VICECORE_AMBIENT_SPECULAR", label: "REFLECTION ESTIMATE", values: ON_UNSET, live: false },
    Item { var: "VICECORE_AMBIENT_AIR", label: "FOG CAP", values: &[("0.5", "0.5"), ("0.6", "0.6"), ("0.75", "0.75"), ("1", "1"), ("1.5", "1.5"), ("2", "2"), ("", "NONE")], live: false },
    // Off by default; HARDWARE is being measured (crate::hwrt).
    Item { var: RT, label: "RAY TRACING", values: &[("off", "OFF"), ("software", "SOFTWARE"), ("hardware", "HARDWARE")], live: false },
    // Left out by default on 32-lane hosts to avoid dark blocks underwater (#739);
    // "1" (ON) runs them for testing.
    Item { var: "VICECORE_WATER_LIGHT", label: "WATER LIGHT", values: UNSET_ON, live: false },
    Item { var: "VICECORE_LEAVE_OUT", label: "FACE RELOCATION AND HEAT HAZE", values: &[("02384a60fda6f2d0,731a39171b568298", "LEFT OUT"), ("", "RUN (SLOWER, SMEARS)")], live: false },
    Item { var: "VICECORE_EARLY_DEPTH", label: "EARLY DEPTH TEST", values: ON_UNSET, live: false },
    Item { var: "VICECORE_WC_NO_BACK", label: "SKIP BIG COPY-BACKS", values: ON_UNSET, live: false },
    // The card reads the game's memory where it is, in place of a copy (crate::inplace).
    Item { var: "VICECORE_INPLACE_VIEW", label: "CARD READS GAME MEMORY", values: &[("", "OFF (COPIES)"), ("1", "PART"), ("2", "PART AND BUFFERS")], live: false },
    Item { var: "VICECORE_VRAM_BUDGET_MB", label: "VIDEO MEMORY LIMIT", values: &[("", "AUTO"), ("4096", "4 GB"), ("6144", "6 GB"), ("8192", "8 GB"), ("10240", "10 GB"), ("12288", "12 GB")], live: false },
    Item { var: "VICECORE_SOFT_VIEWS", label: "SOFT VIEWS (NO CUT FREEZES)", values: &[("copies", "ON"), ("", "OFF")], live: false },
    Item { var: "VICECORE_TEXTURE_NO_WAIT", label: "TEXTURE NO WAIT", values: ON_UNSET, live: false },
    // Large textures without their top level(s) on the card (crate::resource::quality).
    Item { var: "VICECORE_TEXTURE_QUALITY", label: "TEXTURE QUALITY", values: &[("", "FULL"), ("high", "HIGH (LESS VIDEO MEMORY)"), ("medium", "MEDIUM (LESS VIDEO MEMORY)"), ("half", "HALF (LESS STILL)"), ("low", "LOW (QUARTER SIZE, LEAST)")], live: false },
    Item { var: "VICECORE_PAINTED_EVERY", label: "REPAINTED TEXTURES", values: &[("", "OFF"), ("1", "EVERY FRAME"), ("4", "EVERY 4 FRAMES")], live: false },
    Item { var: "VICECORE_RELAY", label: "RELAY (SPEED, TRIANGLES)", values: STAGES, live: false },
    Item { var: "VICECORE_CARD_STEPS", label: "CARD STEPS", values: STAGES, live: false },
    Item { var: "VICECORE_PLACED_FILLS", label: "CONSTANTS AFTER PLACED COPIES", values: UNSET_ON, live: false },
    Item { var: "VICECORE_NARROW_BARRIERS", label: "NARROW GPU BARRIERS", values: UNSET_ON, live: false },
    Item { var: "VICECORE_INDIRECT_BATCH", label: "INDIRECT BATCH", values: STAGES, live: false },
    Item { var: "VICECORE_CARD_BUFFERS_MIN_KB", label: "CARD COMPARES FROM (KB)", values: &[("64", "64"), ("1024", "1024")], live: false },
    Item { var: "VICECORE_PORT_CONSTANTS", label: "CONSTANTS HEAP IN PLACE", values: UNSET_ON, live: false },
    // THIN records the title's list calls on our threads: switches for it and for what goes with it.
    // Faces without skin come from the first start, before the pipelines are made, with THIN on or off
    // (PR 66: RTX 5070, 5070 Ti and 5080); on a Ryzen 5 9600X with an RTX 5080 THIN was the faster
    // (23.6 frames a second against 21.1, warm cache). Frame generation needs the line of submissions:
    // without THIN, ASYNC SUBMIT gives it.
    Item { var: "VICECORE_THIN", label: "THIN LISTS", values: ON_UNSET, live: false },
    Item { var: "VICECORE_JOIN_PARTS", label: "JOIN PARTS", values: &[("8", "8"), ("", "1 (OFF)")], live: false },
    Item { var: "VICECORE_ASYNC_SUBMIT", label: "ASYNC SUBMIT (FRAME GEN WITHOUT THIN)", values: UNSET_ON, live: false },
    // TOOLS: where our files are kept (`folder_choices`).
    Item { var: HOME_ROW, label: "VICECORE FOLDER", values: &[("", "DEFAULT (APPDATA ON C:)")], live: false },
    Item { var: CACHE_ROW, label: "SHADER CACHE FOLDER", values: &[("", "IN THE VICECORE FOLDER")], live: false },
];
/// The `KEY=VALUE` lines of a settings file, as `vicecore play` reads them: `VICECORE_` keys
/// only, trimmed, a later line winning.
pub fn parse_settings(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
        .filter(|(k, _)| {
            k.starts_with("VICECORE_") && k.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_')
        })
        .collect()
}

/// Where the settings file is: `VICECORE_MENU_FILE`, else `vicecore-settings.txt` in
/// `VICECORE_HOME`, else in `%LOCALAPPDATA%\vicecore`.
pub fn settings_file() -> Option<PathBuf> {
    let set = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from);
    set("VICECORE_MENU_FILE")
        .or_else(|| set("VICECORE_HOME").map(|home| home.join("vicecore-settings.txt")))
        .or_else(|| set("LOCALAPPDATA").map(|base| base.join("vicecore").join("vicecore-settings.txt")))
}
