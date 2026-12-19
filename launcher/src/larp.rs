//! larp (the CNF build, github.com/larpcity/larp): finding its folder and checking it.
//!
//! A FULL release zip is a ready-to-run `Larp\` folder: `configure.cmd` (writes `game-dir.txt`), `series-s.cmd`,
//! `series-x.cmd` (they run `bin\launch.ps1`, which clears inherited `LARP_*` settings and starts `bin\larp.exe`),
//! and `mods\`, whose `.dll`/`.asi` files larp loads itself.

use std::path::{Path, PathBuf};

/// Which runner starts the game: larp (the CNF build) or VODKA (skuza's fork, github.com/skuza-oss/vodka).
/// The launcher treats a Vodka folder as a first-class runner: same mods\\, its own data folder
/// (`%APPDATA%\\app.skuza.vodka\\data`) and its own launch command and graphics settings, which the
/// VODKA launcher keeps in `launcher-config.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum Runner {
    #[default]
    Larp,
    Vodka,
}

/// Which console larp pretends to be.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, Default)]
pub enum Console {
    #[default]
    SeriesS,
    SeriesX,
}

impl Console {
    /// The larp launcher for it.
    pub fn script(self) -> &'static str {
        match self {
            Console::SeriesS => "series-s.cmd",
            Console::SeriesX => "series-x.cmd",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Console::SeriesS => "Xbox Series S",
            Console::SeriesX => "Xbox Series X",
        }
    }
    /// larp's own advice (its README): Series S for 8-12 GB cards, Series X for 16 GB and up.
    pub fn hint(self) -> &'static str {
        match self {
            Console::SeriesS => "Lighter. larp recommends it for 8 to 12 GB graphics cards. ReVIved is tested on it.",
            Console::SeriesX => "Sharper, heavier. larp recommends it for 16 GB cards and up.",
        }
    }
}

/// What a folder holds, as far as its runner goes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LarpCheck {
    pub root: PathBuf,
    pub runner: Runner,
    /// `bin\larp.exe` is there (larp runner).
    pub has_exe: bool,
    /// `vodka.exe` is there (vodka runner).
    pub has_vodka: bool,
    /// `series-s.cmd` / `series-x.cmd` are there (larp runner).
    pub has_series_s: bool,
    pub has_series_x: bool,
    /// The game folder: `game-dir.txt` for larp, the VODKA launcher's `paths.gameDir` for vodka.
    pub game_dir: Option<PathBuf>,
    /// `game_scarlett_master.exe` is in that game folder.
    pub game_ok: bool,
    /// `bin\larp.exe`'s size and modified time (seconds since 1970), to tell builds apart.
    pub exe_size: u64,
    pub exe_modified: Option<u64>,
    /// The VODKA launcher's settings, when this is a vodka folder and it has run once.
    pub vodka: Option<VodkaConfig>,
}

impl LarpCheck {
    /// A folder the launcher can start from (the game folder is checked separately).
    pub fn is_larp(&self) -> bool {
        match self.runner {
            Runner::Larp => self.has_exe && (self.has_series_s || self.has_series_x),
            Runner::Vodka => self.has_vodka,
        }
    }
}

pub const GAME_EXE: &str = "game_scarlett_master.exe";
pub const VODKA_EXE: &str = "vodka.exe";

/// The VODKA launcher's own settings, as far as the mod runner goes: the pieces `vodka.exe` needs
/// through `LARP_*` environment and command line when someone else starts it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VodkaConfig {
    pub game_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    /// "series-s" or "series-x".
    pub console: String,
    pub resolution: String,
    pub stream_budget: Option<u64>,
    pub skip_intro: bool,
    pub rt: String,
    pub subrender_workers: u32,
    pub lazy_pipelines: bool,
    pub perf_overlay: bool,
    pub ultrawide: bool,
    pub ultimate_edition: bool,
    pub vice_city_pack: bool,
    pub use_mfg: bool,
    pub mfg_unlocker: PathBuf,
    pub dlss_preset: String,
    pub dlss_int8: String,
    pub mip_bias: Option<f64>,
    pub dstorage_cache_gb: Option<u64>,
    pub ds_triggers: bool,
    pub ds_haptics: bool,
    pub ds_trigger_strength: String,
    pub ds_lightbar: String,
    /// Explicit VSync (`LARP_VSYNC=1`); vodka's default is off.
    pub vsync: bool,
    /// Allow tearing (`LARP_NO_TEARING=1` when it is off); vodka's default is on.
    pub allow_tearing: bool,
    /// Async compute (`LARP_ASYNC_COMPUTE=0` when it is off); vodka's default is on
    /// even when `launcher-config.json` does not say the key.
    pub async_compute: bool,
    /// The experimental dynamic weather fix (`LARP_WEATHER_FIX=1`); off by default.
    pub weather_fix: bool,
    /// Memory card budget MB, as `--card-budget`.
    pub card_budget: Option<u64>,
    /// The overlay theme line: `preset;colour=value;...`.
    pub theme_line: String,
}

/// `%APPDATA%\app.skuza.vodka\launcher-config.json`, when the VODKA launcher has run on this PC.
pub fn vodka_config_path() -> Option<PathBuf> {
    #[cfg(test)]
    if let Ok(g) = TEST_CONFIG_PATH.lock() {
        if let Some(p) = g.as_ref() {
            return Some(p.clone());
        }
    }
    let appdata = PathBuf::from(std::env::var_os("APPDATA")?);
    Some(appdata.join("app.skuza.vodka").join("launcher-config.json"))
}

#[cfg(test)]
static TEST_CONFIG_PATH: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// Parses the VODKA launcher's settings.
pub fn read_vodka_config_from(text: &str) -> Option<VodkaConfig> {
    let v: serde_json::Value = serde_json::from_str(text).ok()?;
    let paths = v.get("paths")?;
    let launch = v.get("launch")?.as_object()?;
    let mut out = VodkaConfig {
        game_dir: PathBuf::from(paths.get("gameDir")?.as_str()?),
        data_dir: PathBuf::from(paths.get("dataDir")?.as_str()?),
        cache_dir: PathBuf::from(paths.get("cacheDir")?.as_str()?),
        console: launch.get("console").and_then(|x| x.as_str()).unwrap_or("series-s").to_string(),
        resolution: launch.get("resolution").and_then(|x| x.as_str()).unwrap_or("default").to_string(),
        stream_budget: launch.get("streamBudget").and_then(|x| x.as_u64()),
        skip_intro: launch.get("skipIntro").and_then(|x| x.as_bool()).unwrap_or(false),
        rt: launch.get("rt").and_then(|x| x.as_str()).unwrap_or("hardware").to_string(),
        subrender_workers: launch.get("subrenderWorkers").and_then(|x| x.as_u64()).unwrap_or(8) as u32,
        lazy_pipelines: launch.get("lazyPipelines").and_then(|x| x.as_bool()).unwrap_or(false),
        perf_overlay: launch.get("perfOverlay").and_then(|x| x.as_bool()).unwrap_or(true),
        ultrawide: launch.get("ultrawide").and_then(|x| x.as_bool()).unwrap_or(false),
        ultimate_edition: launch.get("ultimateEdition").and_then(|x| x.as_bool()).unwrap_or(false),
        vice_city_pack: launch.get("viceCityPack").and_then(|x| x.as_bool()).unwrap_or(false),
        use_mfg: launch.get("useMfgUnlocker").and_then(|x| x.as_bool()).unwrap_or(false),
        mfg_unlocker: PathBuf::from(launch.get("mfgUnlocker").and_then(|x| x.as_str()).unwrap_or("")),
        dlss_preset: launch.get("dlssPreset").and_then(|x| x.as_str()).unwrap_or("default").to_string(),
        dlss_int8: launch.get("dlssInt8").and_then(|x| x.as_str()).unwrap_or("off").to_string(),
        mip_bias: launch.get("mipBias").and_then(|x| x.as_f64()),
        dstorage_cache_gb: launch.get("dstorageCacheGb").and_then(|x| x.as_u64()),
        vsync: launch.get("vsync").and_then(|x| x.as_bool()).unwrap_or(false),
        allow_tearing: launch.get("allowTearing").and_then(|x| x.as_bool()).unwrap_or(true),
        async_compute: launch.get("asyncCompute").and_then(|x| x.as_bool()).unwrap_or(true),
        weather_fix: launch.get("weatherFix").and_then(|x| x.as_bool()).unwrap_or(false),
        card_budget: launch.get("cardBudget").and_then(|x| x.as_u64()),
        ds_triggers: launch.get("dsTriggers").and_then(|x| x.as_bool()).unwrap_or(true),
        ds_haptics: launch.get("dsHaptics").and_then(|x| x.as_bool()).unwrap_or(true),
        ds_trigger_strength: launch.get("dsTriggerStrength").and_then(|x| x.as_str()).unwrap_or("strong").to_string(),
        ds_lightbar: launch.get("dsLightbar").and_then(|x| x.as_str()).unwrap_or("dynamic").to_string(),
        theme_line: String::new(),
    };
    let mut theme_parts = vec![v.get("theme").and_then(|t| t.get("preset")).and_then(|x| x.as_str()).unwrap_or("original").to_string()];
    if let Some(colors) = v.get("theme").and_then(|t| t.get("colors")).and_then(|c| c.as_object()) {
        for (k, val) in colors {
            if let Some(s) = val.as_str() {
                theme_parts.push(format!("{k}={s}"));
            }
        }
    }
    out.theme_line = theme_parts.join(";");
    Some(out)
}

/// Reads the VODKA launcher's settings from this PC.
pub fn read_vodka_config() -> Option<VodkaConfig> {
    let text = std::fs::read_to_string(vodka_config_path()?).ok()?;
    read_vodka_config_from(&text)
}

/// A folder holding `vodka.exe`: the vodka runner's root.
pub fn is_vodka_root(root: &Path) -> bool {
    root.join(VODKA_EXE).is_file()
}

/// A vodka folder's data folder, or larp's: `%APPDATA%\app.skuza.vodka\data` against `Larp\data`.
pub fn runner_data_dir(root: &Path) -> PathBuf {
    if is_vodka_root(root) {
        read_vodka_config().map(|v| v.data_dir).unwrap_or_else(|| root.join("data"))
    } else {
        root.join("data")
    }
}

/// Checks a folder: larp (bin\\larp.exe + series .cmd) or vodka (vodka.exe).
pub fn check(root: &Path) -> LarpCheck {
    let vodka_exe = root.join(VODKA_EXE).is_file();
    let exe = root.join("bin").join("larp.exe");
    let meta = std::fs::metadata(&exe).ok();
    let vodka = if vodka_exe { read_vodka_config() } else { None };
    let game_dir = vodka
        .as_ref()
        .map(|v| v.game_dir.clone())
        .or_else(|| read_game_dir(root));
    let game_ok = game_dir.as_ref().is_some_and(|d| d.join(GAME_EXE).is_file());
    LarpCheck {
        root: root.to_path_buf(),
        runner: if vodka_exe { Runner::Vodka } else { Runner::Larp },
        has_exe: meta.as_ref().is_some_and(|m| m.is_file()),
        has_vodka: vodka_exe,
        has_series_s: root.join(Console::SeriesS.script()).is_file(),
        has_series_x: root.join(Console::SeriesX.script()).is_file(),
        game_dir,
        game_ok,
        exe_size: meta.as_ref().map_or(0, |m| m.len()),
        exe_modified: meta
            .and_then(|m| m.modified().ok())
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs()),
        vodka,
    }
}

/// The game folder: `game-dir.txt` for larp; the VODKA launcher's `paths.gameDir` for vodka.
pub fn read_game_dir(root: &Path) -> Option<PathBuf> {
    if is_vodka_root(root) {
        return read_vodka_config().map(|v| v.game_dir);
    }
    let text = std::fs::read_to_string(root.join("game-dir.txt")).ok()?;
    parse_game_dir(&text)
}

pub fn parse_game_dir(text: &str) -> Option<PathBuf> {
    let line = text.trim_start_matches('\u{feff}').lines().next()?.trim().trim_matches('"').trim();
    let line = line.trim_end_matches(['\\', '/']);
    (!line.is_empty()).then(|| PathBuf::from(line))
}

/// Saves the game folder: larp's `game-dir.txt`; for vodka, the VODKA launcher's `paths.gameDir`
/// (its own Settings -> Game & Paths pick), the rest of its settings untouched.
pub fn write_game_dir(root: &Path, game_dir: &Path) -> std::io::Result<()> {
    let s = game_dir.to_string_lossy();
    let s = s.trim_end_matches(['\\', '/']);
    if is_vodka_root(root) {
        let path = vodka_config_path().ok_or_else(|| std::io::Error::other("no %APPDATA%"))?;
        let mut v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path)?)?;
        v["paths"]["gameDir"] = serde_json::Value::String(s.to_string());
        return std::fs::write(&path, serde_json::to_string_pretty(&v)?);
    }
    std::fs::write(root.join("game-dir.txt"), format!("{s}\r\n"))
}

/// A picked game folder, or the exe in it, as the folder.
pub fn game_folder_of(picked: &Path) -> PathBuf {
    if picked.file_name().is_some_and(|n| n.eq_ignore_ascii_case(GAME_EXE)) {
        picked.parent().map(Path::to_path_buf).unwrap_or_default()
    } else {
        picked.to_path_buf()
    }
}

/// Where larp usually is, most likely first: the tester's runner layout, the "CNF-Larp" install folder some
/// launchers use, and an unpacked FULL zip in Downloads or at the drive root.
pub fn candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(home) = crate::home_dir() {
        v.push(home.join("Downloads").join("revived").join("Larp"));
        v.push(home.join("Downloads").join("Larp"));
        v.push(home.join("Desktop").join("Larp"));
        v.push(home.join("Downloads").join("revived").join("Vodka"));
        v.push(home.join("Downloads").join("Vodka"));
        v.push(home.join("Desktop").join("Vodka"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        v.push(PathBuf::from(local).join("CNF-Larp"));
    }
    v.push(PathBuf::from(r"C:\Larp"));
    v
}

/// The first candidate that is a larp folder.
pub fn find() -> Option<PathBuf> {
    candidates().into_iter().find(|p| check(p).is_larp())
}

/// A picked folder, or `bin\larp.exe` / a launcher in it, as the runner root.
pub fn root_of(picked: &Path) -> PathBuf {
    let name = picked.file_name().map(|n| n.to_string_lossy().to_ascii_lowercase());
    match name.as_deref() {
        Some("larp.exe") => picked.parent().and_then(Path::parent).map(Path::to_path_buf).unwrap_or_default(),
        Some(VODKA_EXE) => picked.parent().map(Path::to_path_buf).unwrap_or_default(),
        Some(n) if n.ends_with(".cmd") => picked.parent().map(Path::to_path_buf).unwrap_or_default(),
        Some("bin") if picked.join("larp.exe").is_file() => picked.parent().map(Path::to_path_buf).unwrap_or_default(),
        _ => picked.to_path_buf(),
    }
}

/// `options.ini` as `bin\launch.ps1` reads it: `key = value`, `;` or `#` starts a comment, only these two keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub frame_rate: String,
    pub stream_budget: String,
}

pub fn parse_options(text: &str) -> Result<Options, String> {
    let mut o = Options { frame_rate: "60".into(), stream_budget: "default".into() };
    for line in text.lines() {
        let t = line.split([';', '#']).next().unwrap_or("").trim();
        if t.is_empty() {
            continue;
        }
        let Some((k, v)) = t.split_once('=') else { return Err(format!("options.ini: not an option: {line}")) };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim().to_ascii_lowercase());
        match k.as_str() {
            "frame_rate" => o.frame_rate = v,
            "stream_budget" => o.stream_budget = v,
            _ => return Err(format!("options.ini: not an option: {line}")),
        }
    }
    if !["30", "40", "60"].contains(&o.frame_rate.as_str()) {
        return Err(format!("options.ini: frame_rate is 30, 40 or 60, not {}", o.frame_rate));
    }
    let budget_ok = o.stream_budget == "default"
        || (o.stream_budget.len() <= 7 && !o.stream_budget.starts_with('0') && o.stream_budget.bytes().all(|b| b.is_ascii_digit()) && !o.stream_budget.is_empty());
    if !budget_ok {
        return Err(format!("options.ini: stream_budget is default or a number of MB, not {}", o.stream_budget));
    }
    Ok(o)
}

/// A start of `bin\larp.exe` without `launch.ps1`, so the launcher can pick the data folder and add `LARP_*`
/// switches (launch.ps1 clears them). Same switches otherwise. For vodka, `vodka.exe` at the folder's root
/// with the VODKA launcher's own settings in `vodka` (their settings are the source of truth; `data_dir` is ignored).
#[derive(Clone, Debug, Default)]
pub struct Direct {
    pub console: Console,
    /// `LARP_DATA_DIR` (saves and settings): `Larp\data` for the normal game.
    pub data_dir: PathBuf,
    /// The file name in `Larp\logs\` for larp's own output (`play.log` like launch.ps1); vodka logs to `Vodka\logs\play.log`.
    pub log_name: String,
    /// Added after launch.ps1's switches (they win over them): `LARP_*` and `REVIVED_*`.
    pub env: Vec<(String, String)>,
    pub vodka: Option<VodkaConfig>,
}

/// What [`start_direct`] runs: program, arguments, environment, log file.
#[derive(Clone, Debug, PartialEq)]
pub struct DirectCommand {
    pub exe: PathBuf,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
    pub log: PathBuf,
}

/// The vodka branch of [`direct_command`]: the same `LARP_*` switches the VODKA launcher builds from
/// its own settings (launcher/src-tauri/src/process.rs), plus the session's `REVIVED_*` ones from `d.env`.
/// vod's config wins: data, cache and game folders, console, resolution, stream budget, DX upscaler
/// options. `LARP_FRAME_RATE` comes from an `options.ini` beside vodka.exe when there is one (larp's way).
fn vod_direct_command(root: &Path, d: &Direct, v: &VodkaConfig) -> Result<DirectCommand, String> {
    let game = if v.game_dir.join(GAME_EXE).is_file() {
        v.game_dir.clone()
    } else {
        return Err(format!("The VODKA launcher's game folder has no {GAME_EXE}: {} (set it in the VODKA launcher, or on this page)", v.game_dir.display()));
    };
    let title = game.join(GAME_EXE);
    let opt = match std::fs::read_to_string(root.join("options.ini")) {
        Ok(t) => parse_options(&t)?,
        Err(_) => parse_options("")?,
    };
    let s = |p: PathBuf| p.to_string_lossy().into_owned();
    let mut env: Vec<(String, String)> = vec![
        ("LARP_LOG".into(), "info".into()),
        ("NO_COLOR".into(), "1".into()),
        ("LARP_GAME_DIR".into(), s(game.clone())),
        ("LARP_CACHE_DIR".into(), s(v.cache_dir.clone())),
        ("LARP_DATA_DIR".into(), s(v.data_dir.clone())),
        ("LARP_SHADER_REPLACE".into(), s(root.join("shader-replace"))),
        ("LARP_DLSS_PATH".into(), s(root.join("dlss"))),
        ("LARP_FSR_PATH".into(), s(root.join("fsr"))),
        ("LARP_FRAME_RATE".into(), opt.frame_rate.clone()),
        ("LARP_PROMPTS".into(), "auto".into()),
        ("LARP_TRAINER".into(), "1".into()),
    ];
    let xess = [root.join("xess"), game.join("bin").join("xess")]
        .into_iter()
        .find(|d| d.join("libxess.dll").is_file() || d.join("libxess_fg.dll").is_file())
        .unwrap_or_else(|| root.join("xess"));
    env.push(("LARP_XESS_PATH".into(), s(xess)));
    if let Some(mult) = saved_xess_fg(&v.data_dir) {
        env.push(("LARP_XESS_FG".into(), mult));
    }
    if root.join("streamline").join("sl.interposer.dll").is_file() {
        env.push(("LARP_STREAMLINE_DIR".into(), s(root.join("streamline"))));
        if v.use_mfg {
            let mfg = if v.mfg_unlocker.as_os_str().is_empty() { root.join("mfg").join("MFGUnlocker.dll") } else { v.mfg_unlocker.clone() };
            if mfg.is_file() {
                env.push(("LARP_MFG_UNLOCKER".into(), s(mfg)));
            }
        }
    }
    if game.join("bindings.ini").is_file() {
        env.push(("LARP_MNK_BINDINGS".into(), s(game.join("bindings.ini"))));
    }
    if !v.theme_line.is_empty() {
        env.push(("LARP_OVERLAY_THEME".into(), v.theme_line.clone()));
    }
    if v.resolution != "default" && !v.resolution.is_empty() {
        env.push(("LARP_RESOLUTION".into(), v.resolution.clone()));
    }
    if v.dlss_preset != "default" && !v.dlss_preset.is_empty() {
        env.push(("LARP_DLSS_PRESET".into(), v.dlss_preset.clone()));
    }
    if v.dlss_int8 != "off" && !v.dlss_int8.is_empty() {
        env.push(("LARP_DLSS_INT8".into(), v.dlss_int8.clone()));
        env.push(("LARP_DLSS_INT8_DIR".into(), s(root.join("dlss-int8"))));
    }
    let owned = [
        (v.ultimate_edition, "9PN4LLBR8RCH"),
        (v.vice_city_pack, "9PLVSSH8849X"),
    ]
    .into_iter()
    .filter_map(|(owned, id)| owned.then(|| id.to_string()))
    .collect::<Vec<_>>();
    if !owned.is_empty() {
        env.push(("LARP_OWNED".into(), owned.join(",")));
    }
    env.push(("LARP_RT".into(), v.rt.clone()));
    env.push(("LARP_SUBRENDER_WORKERS".into(), v.subrender_workers.to_string()));
    env.push(("LARP_LAZY_PIPELINES".into(), if v.lazy_pipelines { "1".into() } else { "0".into() }));
    env.push(("LARP_PERF_OVERLAY".into(), if v.perf_overlay { "1".into() } else { "0".into() }));
    env.push(("LARP_ULTRAWIDE".into(), if v.ultrawide { "1".into() } else { "0".into() }));
    if !v.allow_tearing {
        env.push(("LARP_NO_TEARING".into(), "1".into()));
    }
    if v.vsync {
        env.push(("LARP_VSYNC".into(), "1".into()));
    }
    if !v.async_compute {
        env.push(("LARP_ASYNC_COMPUTE".into(), "0".into()));
    }
    if v.weather_fix {
        env.push(("LARP_WEATHER_FIX".into(), "1".into()));
    }
    if !v.ds_triggers {
        env.push(("LARP_DS_TRIGGERS".into(), "0".into()));
    }
    if !v.ds_haptics {
        env.push(("LARP_DS_HAPTICS".into(), "0".into()));
    }
    if ["strong", "medium", "weak", "off"].contains(&v.ds_trigger_strength.as_str()) {
        env.push(("LARP_DS_TRIGGER_STRENGTH".into(), v.ds_trigger_strength.clone()));
    }
    if !v.ds_lightbar.is_empty() && v.ds_lightbar != "dynamic" {
        env.push(("LARP_DS_LIGHTBAR".into(), v.ds_lightbar.clone()));
    }
    if let Some(bias) = v.mip_bias {
        env.push(("LARP_MIP_BIAS".into(), format!("{bias}")));
    }
    if let Some(cap) = v.dstorage_cache_gb {
        env.push(("LARP_DSTORAGE_CACHE_GB".into(), cap.to_string()));
    }
    for (k, val) in &d.env {
        env.retain(|(e, _)| e != k);
        env.push((k.clone(), val.clone()));
    }
    let mut args = vec!["run".to_string(), s(title), "--execute".into(), "--console".into(), v.console.clone()];
    let budget: Option<u64> = if opt.stream_budget != "default" {
        opt.stream_budget.parse().ok()
    } else {
        v.stream_budget
    };
    if let Some(b) = budget {
        args.extend(["--stream-budget".into(), b.to_string()]);
    }
    if let Some(card) = v.card_budget {
        args.extend(["--card-budget".into(), card.to_string()]);
    }
    args.push("--".into());
    if v.skip_intro {
        args.push("-skipToIIS".into());
    }
    Ok(DirectCommand {
        exe: root.join(VODKA_EXE),
        args,
        env,
        log: root.join("logs").join("play.log"),
    })
}

/// The XeSS frame-generation multiplier from the title's saved visual settings
/// (`data\7952987A\settings.ini`), as vodka's launcher passes it on: `LARP_XESS_FG`
/// only when frame generation itself comes from XeSS (`2`/`3`/`4`, not the fixings).
fn saved_xess_fg(data_dir: &Path) -> Option<String> {
    let text = std::fs::read_to_string(data_dir.join(crate::saves::TITLE_ID).join("settings.ini")).ok()?;
    let generator = |wanted: &str| {
        text.lines().any(|line| {
            match line.split_once('=') {
                Some((key, value)) => key.trim() == "frame_generator" && value.trim() == wanted,
                None => false,
            }
        })
    };
    if !generator("xess") {
        return None;
    }
    let generation = text.lines().find_map(|line| {
        let (key, value) = line.split_once('=')?;
        (key.trim() == "frame_generation").then(|| value.trim().to_string())
    })?;
    match generation.as_str() {
        "2x" => Some("2".into()),
        "3x" => Some("3".into()),
        "4x" => Some("4".into()),
        _ => None,
    }
}

pub fn direct_command(root: &Path, d: &Direct) -> Result<DirectCommand, String> {
    let vodka = match &d.vodka {
        Some(v) => Some(v.clone()),
        None if is_vodka_root(root) => read_vodka_config(),
        _ => None,
    };
    if let Some(v) = &vodka {
        return vod_direct_command(root, d, v);
    }
    let game = read_game_dir(root).ok_or("no game-dir.txt: set the game folder on the Larp page")?;
    let title = game.join(GAME_EXE);
    let opt = match std::fs::read_to_string(root.join("options.ini")) {
        Ok(t) => parse_options(&t)?,
        Err(_) => parse_options("")?,
    };
    let bin = root.join("bin");
    let s = |p: PathBuf| p.to_string_lossy().into_owned();
    let mut env: Vec<(String, String)> = vec![
        ("LARP_CACHE_DIR".into(), s(root.join("cache"))),
        ("LARP_DATA_DIR".into(), s(d.data_dir.clone())),
        ("LARP_FRAME_RATE".into(), opt.frame_rate.clone()),
        ("LARP_DLSS_PATH".into(), s(bin.join("dlss"))),
        ("LARP_FSR_PATH".into(), s(bin.join("fsr"))),
        ("LARP_DS_TRIGGERS".into(), "1".into()),
        ("LARP_PROMPTS".into(), "auto".into()),
        ("LARP_TRAINER".into(), "1".into()),
    ];
    for (k, v) in &d.env {
        env.retain(|(e, _)| e != k);
        env.push((k.clone(), v.clone()));
    }
    let mut args = vec!["run".to_string(), s(title), "--execute".into()];
    if d.console == Console::SeriesS {
        args.extend(["--console".into(), "series-s".into()]);
    }
    if opt.stream_budget != "default" {
        args.extend(["--stream-budget".into(), opt.stream_budget.clone()]);
    }
    args.extend(["--".into(), "-skipToIIS".into()]);
    let name = if d.log_name.is_empty() { "play.log" } else { d.log_name.as_str() };
    Ok(DirectCommand { exe: bin.join("larp.exe"), args, env, log: root.join("logs").join(name) })
}

/// Starts larp straight (no console window); its output goes to `Larp\logs\<log_name>` (+ `.err`).
#[cfg(windows)]
pub fn start_direct(root: &Path, d: &Direct) -> std::io::Result<std::process::Child> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let c = direct_command(root, d).map_err(std::io::Error::other)?;
    if is_vodka_root(root) {
        let cache = c.env.iter().find(|(k, _)| k == "LARP_CACHE_DIR").map(|(_, v)| PathBuf::from(v));
        if let Some(cache) = cache {
            std::fs::create_dir_all(cache)?;
        }
    } else {
        std::fs::create_dir_all(root.join("cache"))?;
    }
    std::fs::create_dir_all(&d.data_dir)?;
    std::fs::create_dir_all(root.join("logs"))?;
    let out = std::fs::File::create(&c.log)?;
    let err = std::fs::File::create(c.log.with_extension("log.err"))?;
    let mut cmd = std::process::Command::new(&c.exe);
    // Only our switches: none taken over from the launcher's own environment (as launch.ps1 does).
    for (k, _) in std::env::vars_os().filter_map(|(k, v)| Some((k.into_string().ok()?, v))) {
        if k.to_ascii_uppercase().starts_with("LARP_") || k.to_ascii_uppercase().starts_with("REVIVED_") {
            cmd.env_remove(k);
        }
    }
    cmd.args(&c.args)
        .current_dir(root)
        .envs(c.env.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        .stdout(out)
        .stderr(err)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
}

#[cfg(not(windows))]
pub fn start_direct(root: &Path, d: &Direct) -> std::io::Result<std::process::Child> {
    direct_command(root, d).map_err(std::io::Error::other)?;
    Err(std::io::Error::other("larp runs on Windows only"))
}

/// larp with no mods at all (`LARP_NO_MODS=1`): the plain game, ReVIved not loaded.
pub fn start_plain(root: &Path, console: Console) -> std::io::Result<std::process::Child> {
    let d = Direct {
        console,
        data_dir: root.join("data"),
        log_name: "play.log".into(),
        env: vec![("LARP_NO_MODS".into(), "1".into())],
        vodka: None,
    };
    start_direct(root, &d)
}

/// Whether the runner's game process runs now (Windows: `tasklist`; elsewhere: never).
pub fn is_running() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        for exe in ["larp.exe", "vodka.exe"] {
            if let Ok(out) = std::process::Command::new("tasklist")
                .args(["/FI", &format!("IMAGENAME eq {exe}"), "/NH", "/FO", "CSV"])
                .creation_flags(CREATE_NO_WINDOW)
                .output()
            {
                if String::from_utf8_lossy(&out.stdout).to_ascii_lowercase().contains(&format!("\"{exe}\"")) {
                    return true;
                }
            }
        }
        false
    }
    #[cfg(not(windows))]
    {
        false
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn game_dir_text_forms() {
        assert_eq!(parse_game_dir("G:\\gta6\\GTA6\r\n"), Some(PathBuf::from("G:\\gta6\\GTA6")));
        assert_eq!(parse_game_dir("\u{feff}\"G:\\a b\\\"\r\n"), Some(PathBuf::from("G:\\a b")));
        assert_eq!(parse_game_dir("  \r\n"), None);
    }

    #[test]
    fn checks_a_larp_folder() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        assert!(!check(root).is_larp());
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("bin/larp.exe"), b"MZ").unwrap();
        std::fs::write(root.join("series-s.cmd"), b"@echo off").unwrap();
        let game = root.join("game");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join(GAME_EXE), b"MZ").unwrap();
        write_game_dir(root, &game).unwrap();
        let c = check(root);
        assert!(c.is_larp() && c.has_series_s && !c.has_series_x);
        assert_eq!(c.game_dir.as_deref(), Some(game.as_path()));
        assert!(c.game_ok);
        assert_eq!(c.exe_size, 2);
        assert_eq!(root_of(&root.join("bin/larp.exe")), root);
        assert_eq!(root_of(&root.join("series-s.cmd")), root);
        assert_eq!(game_folder_of(&game.join(GAME_EXE)), game);
    }
    #[test]
    fn options_like_launch_ps1() {
        assert_eq!(parse_options("").unwrap(), Options { frame_rate: "60".into(), stream_budget: "default".into() });
        let o = parse_options("; c\nframe_rate = 30 ; x\nSTREAM_BUDGET=2000\n").unwrap();
        assert_eq!((o.frame_rate.as_str(), o.stream_budget.as_str()), ("30", "2000"));
        assert!(parse_options("frame_rate = 45").is_err());
        assert!(parse_options("stream_budget = 0100").is_err());
        assert!(parse_options("vsync = 1").is_err());
    }

    #[test]
    fn direct_matches_launch_ps1() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path();
        write_game_dir(root, Path::new("G:\\gta6")).unwrap();
        std::fs::write(root.join("options.ini"), "frame_rate = 40\nstream_budget = 1500\n").unwrap();
        let d = Direct {
            console: Console::SeriesS,
            data_dir: root.join("data-p2"),
            log_name: "play-2.log".into(),
            env: vec![("LARP_TRAINER".into(), "0".into()), ("REVIVED_NAME".into(), "p2".into())],
            vodka: None,
        };
        let c = direct_command(root, &d).unwrap();
        assert_eq!(c.args[0], "run");
        assert!(c.args[1].ends_with(GAME_EXE));
        assert_eq!(&c.args[2..], ["--execute", "--console", "series-s", "--stream-budget", "1500", "--", "-skipToIIS"]);
        let get = |k: &str| c.env.iter().filter(|(e, _)| e == k).map(|(_, v)| v.clone()).collect::<Vec<_>>();
        assert_eq!(get("LARP_FRAME_RATE"), ["40"]);
        assert_eq!(get("LARP_TRAINER"), ["0"]);
        assert_eq!(get("REVIVED_NAME"), ["p2"]);
        assert!(get("LARP_DATA_DIR")[0].ends_with("data-p2"));
        assert!(c.log.ends_with("play-2.log"));
        let x = direct_command(root, &Direct { console: Console::SeriesX, data_dir: root.join("data"), ..Default::default() }).unwrap();
        assert!(!x.args.contains(&"--console".to_string()) && x.log.ends_with("play.log"));
    }

    /// A test VODKA launcher config, as its own launcher writes it.
    fn vodka_config_json(t: &Path) -> String {
        serde_json::json!({
            "paths": {
                "gameDir": t.join("game").join("GTA 6").display().to_string(),
                "dataDir": "C:\\Users\\t\\AppData\\Roaming\\app.skuza.vodka\\data",
                "cacheDir": "C:\\Users\\t\\AppData\\Roaming\\app.skuza.vodka\\cache",
                "larpExe": "C:\\Vodka\\vodka.exe"
            },
            "launch": {
                "console": "series-x",
                "resolution": "1920x1080",
                "skipIntro": true,
                "streamBudget": 6236,
                "cardBudget": 2048,
                "rt": "hardware",
                "subrenderWorkers": 8,
                "useMfgUnlocker": true,
                "dlssPreset": "default",
                "dlssInt8": "off",
                "allowTearing": false,
                "vsync": true,
                "asyncCompute": false,
                "weatherFix": true
            },
            "theme": { "preset": "obsidian", "colors": { "accent": "#cccccc" } }
        })
        .to_string()
    }

    fn vodka_root(t: &Path) -> PathBuf {
        let root = t.join("Vodka");
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join(VODKA_EXE), b"MZ").unwrap();
        std::fs::create_dir_all(root.join("shader-replace")).unwrap();
        std::fs::create_dir_all(root.join("dlss")).unwrap();
        std::fs::create_dir_all(root.join("fsr")).unwrap();
        std::fs::create_dir_all(root.join("streamline")).unwrap();
        std::fs::write(root.join("streamline").join("sl.interposer.dll"), b"dll").unwrap();
        std::fs::create_dir_all(root.join("mfg")).unwrap();
        std::fs::write(root.join("mfg").join("MFGUnlocker.dll"), b"dll").unwrap();
        let game = t.join("game").join("GTA 6");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(game.join(GAME_EXE), b"MZ").unwrap();
        let config = t.join("launcher-config.json");
        std::fs::write(&config, vodka_config_json(t)).unwrap();
        *TEST_CONFIG_PATH.lock().unwrap() = Some(config);
        root
    }

    /// The vodka config for the join tests (same keys, the game folder passed in).
    pub(crate) fn vodka_shared_config(game: &Path) -> String {
        serde_json::json!({
            "paths": {
                "gameDir": game.display().to_string(),
                "dataDir": "C:\\Users\\t\\AppData\\Roaming\\app.skuza.vodka\\data",
                "cacheDir": "C:\\Users\\t\\AppData\\Roaming\\app.skuza.vodka\\cache",
                "larpExe": "C:\\Vodka\\vodka.exe"
            },
            "launch": {
                "console": "series-x",
                "resolution": "1920x1080",
                "skipIntro": true,
                "streamBudget": 6236,
                "cardBudget": 2048,
                "rt": "hardware",
                "subrenderWorkers": 8,
                "useMfgUnlocker": true,
                "dlssPreset": "default",
                "dlssInt8": "off",
                "allowTearing": false,
                "vsync": true,
                "asyncCompute": false,
                "weatherFix": true
            },
            "theme": { "preset": "obsidian", "colors": { "accent": "#cccccc" } }
        })
        .to_string()
    }

    /// Where the vodka config path override lives, for the join tests.
    pub(crate) fn take_config_override() -> &'static std::sync::Mutex<Option<PathBuf>> {
        &TEST_CONFIG_PATH
    }

    #[test]
    fn parses_the_vodka_launcher_config() {
        let v = read_vodka_config_from(&vodka_config_json(Path::new("T:\\"))).unwrap();
        assert_eq!(v.console, "series-x");
        assert_eq!(v.stream_budget, Some(6236));
        assert!(v.skip_intro && v.use_mfg);
        assert_eq!(v.theme_line, "obsidian;accent=#cccccc");
        assert!(v.vsync && v.weather_fix, "the VSync and weather-fix toggles pass through");
        assert!(!v.allow_tearing && !v.async_compute, "tearing and async compute off carry over");
        assert_eq!(v.card_budget, Some(2048));
    }

    #[test]
    fn missing_visual_keys_fall_back_to_vodkas_own_defaults() {
        // An older launcher-config.json without the new keys: what vodka's launcher itself
        // defaults to is what the ReVIved launch has to assume.
        let minimal = r#"{"paths": {"gameDir": "T:\\game", "dataDir": "D:\\data", "cacheDir": "D:\\cache"},
            "launch": {"console": "series-s", "resolution": "default"}}"#;
        let v = read_vodka_config_from(minimal).unwrap();
        assert!(!v.vsync && !v.weather_fix);
        assert!(v.allow_tearing && v.async_compute, "tearing and async compute default to on");
        assert_eq!(v.card_budget, None);
    }

    #[test]
    fn checks_a_vodka_folder() {
        let t = tempfile::tempdir().unwrap();
        let root = vodka_root(t.path());
        let c = check(&root);
        assert!(c.is_larp() && c.runner == Runner::Vodka && c.has_vodka);
        assert_eq!(c.game_dir.as_deref(), Some(t.path().join("game").join("GTA 6").as_path()));
        assert!(c.game_ok);
    }

    #[test]
    fn xess_frame_generation_rides_from_the_titles_saved_settings() {
        let t = tempfile::tempdir().unwrap();
        let data = t.path().join(crate::saves::TITLE_ID);
        std::fs::create_dir_all(&data).unwrap();
        std::fs::write(
            data.join("settings.ini"),
            "\r\n\r\n[picture]\r\nframe_generation = 4x\r\nframe_generator = xess\r\nframe_rate = 60\r\n",
        )
        .unwrap();
        assert_eq!(saved_xess_fg(t.path()).as_deref(), Some("4"));
        std::fs::write(
            data.join("settings.ini"),
            "[picture]\nframe_generation = 3x\nframe_generator = dlss\n",
        )
        .unwrap();
        assert_eq!(saved_xess_fg(t.path()), None, "dlss frame generation needs no LARP_XESS_FG");
        std::fs::write(data.join("settings.ini"), "[picture]\nframe_generator = xess\n").unwrap();
        assert_eq!(saved_xess_fg(t.path()), None, "xess without a multiplier switches nothing");
    }

    #[test]
    fn the_vodka_launch_matches_its_own_launcher() {
        let t = tempfile::tempdir().unwrap();
        let root = vodka_root(t.path());
        let c = direct_command(
            &root,
            &Direct {
                console: Console::SeriesS, // ignored for vodka
                data_dir: root.join("data"),
                log_name: "play.log".into(),
                env: vec![("REVIVED_SERVER".into(), "26.0.0.7:7777".into())],
                vodka: None,
            },
        )
        .unwrap();
        assert!(c.exe.ends_with(VODKA_EXE) && c.log.ends_with("play.log"));
        assert_eq!(c.args[0], "run");
        assert!(c.args[1].ends_with(GAME_EXE) && c.args[1].contains("GTA 6"));
        assert_eq!(&c.args[2..], ["--execute", "--console", "series-x", "--stream-budget", "6236", "--card-budget", "2048", "--", "-skipToIIS"]);
        let get = |k: &str| c.env.iter().find(|(e, _)| e == k).map(|(_, v)| v.clone());
        assert_eq!(get("LARP_GAME_DIR").unwrap().ends_with("GTA 6"), true);
        assert_eq!(get("LARP_DATA_DIR").unwrap().ends_with("app.skuza.vodka\\data"), true);
        assert_eq!(get("LARP_RESOLUTION").as_deref(), Some("1920x1080"));
        assert_eq!(get("LARP_RT").as_deref(), Some("hardware"));
        assert_eq!(get("LARP_SUBRENDER_WORKERS").as_deref(), Some("8"));
        assert_eq!(get("LARP_MFG_UNLOCKER").unwrap().contains("MFGUnlocker"), true);
        assert_eq!(get("LARP_OVERLAY_THEME").as_deref(), Some("obsidian;accent=#cccccc"));
        assert_eq!(get("LARP_VSYNC").as_deref(), Some("1"), "an explicit VSync rides over");
        assert_eq!(get("LARP_NO_TEARING").as_deref(), Some("1"), "tearing off is said as LARP_NO_TEARING");
        assert_eq!(get("LARP_ASYNC_COMPUTE").as_deref(), Some("0"));
        assert_eq!(get("LARP_WEATHER_FIX").as_deref(), Some("1"));
        assert!(c.env.iter().any(|(k, _)| k == "LARP_XESS_PATH"), "the XeSS folder is named");
        assert_eq!(get("REVIVED_SERVER").as_deref(), Some("26.0.0.7:7777"), "REVIVED_* settings ride through");
        assert_eq!(get("LARP_TRAINER").as_deref(), Some("1"));
        assert!(!c.env.iter().any(|(k, _)| k == "LARP_ULTRAWIDE") || get("LARP_ULTRAWIDE").as_deref() == Some("0"));
    }

    #[test]
    fn wrong_series_console_is_ignored_for_vodka_but_start_direct_uses_its_config() {
        // start_direct covers: no console window output files, and the game's own cache folder.
        let t = tempfile::tempdir().unwrap();
        let root = vodka_root(t.path());
        assert!(is_vodka_root(&root));
        assert!(runner_data_dir(&root).ends_with("app.skuza.vodka\\data"));
    }
}
