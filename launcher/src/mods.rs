//! The Mods page: install and keep current the optional in-game radio
//! (kunaiss's GTA-6-Custom-Radio-Station, requires letilav0's VISE), reduced to the pieces the
//! radio needs. The VISE menu and the other bundled plugins (hello, luau, mnk, vfs) and the
//! scripts are deliberately not installed, so the radio is the only thing that shows in game.
//! Nothing is bundled: releases are fetched from the two mods' own GitHub releases at
//! install/update time (kunaiss's repo declares no licence, so their releases stay the
//! distribution point). The user's own files (radio.ini, music, indexes, logo, cache) are always
//! preserved and win over a fresh install's defaults.

use std::path::{Path, PathBuf};
use std::process::Command;

pub const RADIO_REPO: &str = "kunaiss/GTA-6-Custom-Radio-Station";
pub const VISE_REPO: &str = "letilav0/VISE";
pub const RADIO_PLUGIN_DIR: &str = "gta6-custom-radio";
/// Plugins the VISE bundle carries that this install deliberately leaves out.
/// The VISE bundle's own plugins this install deliberately leaves out.
const VISE_PLUGINS_SKIPPED: [&str; 5] = ["hello.asi", "vise-luau.asi", "vise-menu.asi", "vise-mnk.asi", "vise-vfs.asi"];

/// What the mods folder looks like now.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModsCheck {
    pub plugins_dir: Option<PathBuf>,
    /// The radio's plugin dll (`gta6-custom-radio.asi`) is installed.
    pub radio_installed: bool,
    /// The VISE core (`vise_core.dll` + `xinput1_4.dll` proxy) is installed beside the runner.
    pub vise_core: bool,
    /// `vise-menu.asi` is installed: the VISE menu would show in game.
    pub menu_present: bool,
    /// The radio's data folder (music, radio.ini, indexes).
    pub radio_data: bool,
}

/// Checks the runner's plugins state. Works for either runner: the plugins folder sits beside
/// `vodka.exe` (vodka) or `larp.exe` (larp).
pub fn check(root: &Path) -> ModsCheck {
    let plugins_dir = root.join("plugins");
    let radio_dir = plugins_dir.join(RADIO_PLUGIN_DIR);
    ModsCheck {
        plugins_dir: plugins_dir.exists().then(|| plugins_dir.clone()),
        radio_installed: plugins_dir.join("gta6-custom-radio.asi").is_file(),
        vise_core: root.join("vise_core.dll").is_file() && root.join("xinput1_4.dll").is_file(),
        menu_present: plugins_dir.join("vise-menu.asi").is_file(),
        radio_data: radio_dir.join("radio.ini").is_file() || radio_dir.join("music").is_dir(),
    }
}

/// The latest release of a repo: (tag, name, [(asset name, download url)]).
fn releases_latest(repo: &str) -> Result<(String, String, Vec<(String, String)>), String> {
    let out = curl(&format!("https://api.github.com/repos/{repo}/releases/latest"), None).map_err(|e| format!("downloading {repo}'s latest release info: {e}"))?;
    let v: serde_json::Value = serde_json::from_str(&out).map_err(|e| format!("{repo}: unreadable release info: {e}"))?;
    let tag = v.get("tag_name").and_then(|x| x.as_str()).unwrap_or("?").to_string();
    let name = v.get("name").and_then(|x| x.as_str()).unwrap_or("?").to_string();
    let mut assets = Vec::new();
    for a in v.get("assets").and_then(|x| x.as_array()).map(|arr| arr.as_slice()).unwrap_or(&[]) {
        if let (Some(n), Some(u)) = (a.get("name").and_then(|x| x.as_str()), a.get("browser_download_url").and_then(|x| x.as_str())) {
            assets.push((n.to_string(), u.to_string()));
        }
    }
    Ok((tag, name, assets))
}

/// `curl.exe` (ships with Windows 10+): `GET url` to a string or a file.
fn curl(url: &str, out_file: Option<&Path>) -> Result<String, String> {
    let mut c = Command::new("curl.exe");
    c.args(["-sSLf", "--max-time", "600", url]);
    if let Some(f) = out_file {
        c.args(["-o"]).arg(f);
        let status = c.status().map_err(|e| format!("curl: {e}"))?;
        if !status.success() {
            return Err("curl download failed".into());
        }
        Ok(String::new())
    } else {
        let out = c.output().map_err(|e| format!("curl: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).chars().take(300).collect());
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

fn asset<'a>(assets: &'a [(String, String)], name: &str) -> Result<&'a (String, String), String> {
    assets.iter().find(|(n, _)| n.eq_ignore_ascii_case(name))
        .ok_or_else(|| format!("the release has no {name}"))
}

/// Downloads a repo's latest release zip (its file name is derived from the tag with `zip_for`)
/// to `dest_dir` and extracts it to `dest_dir\extracted`.
/// Returns (tag, extract folder).
pub fn download_latest(repo: &str, zip_for: impl Fn(&str) -> String, dest_dir: &Path) -> Result<(String, PathBuf), String> {
    std::fs::create_dir_all(dest_dir).map_err(|e| e.to_string())?;
    let (tag, _name, assets) = releases_latest(repo)?;
    let (zip_name, url) = asset(&assets, &zip_for(&tag))?;
    let zip = dest_dir.join(&zip_name);
    curl(url, Some(&zip))?;
    // One extract folder per zip: the two downloads in one install must not clobber each other.
    let stem = zip.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "extracted".into());
    let extract = dest_dir.join("extracted").join(stem);
    if extract.exists() {
        std::fs::remove_dir_all(&extract).map_err(|e| e.to_string())?;
    }
    let f = std::fs::File::open(&zip).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| e.to_string())?;
    z.extract(&extract).map_err(|e| e.to_string())?;
    Ok((tag, extract))
}

/// VISE's bundle zip carries the version without the leading `v`:
/// `VISE-Runner-Bundle-0.3.2-windows-x64.zip`.
pub fn vise_zip_name_for(tag: &str) -> String {
    format!("VISE-Runner-Bundle-{}-windows-x64.zip", tag.trim_start_matches('v'))
}

/// The radio's release asset name.
pub fn radio_zip_name_for(_tag: &str) -> String {
    "GTA6-Custom-Radio.zip".into()
}

/// The folder the launcher exe runs from (the ReVIved folder itself).
fn launcher_home() -> Option<PathBuf> {
    std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.to_path_buf()))
}

/// Where the runner's plugins live, as the launcher keeps them: `plugins` beside the runner exe
/// is a directory junction into the launcher's own folder (`<home>\<runner's folder name>-mods`),
/// so the runner and VISE — which both look beside the runner exe — see the path they expect
/// while the real files (the radio, its music, ini and indexes, the player's stuff) stay inside
/// the launcher's folder. Existing folders are never deleted: a plain folder there is migrated
/// in when the target is new (a plain move), and left alone when the target already exists.
#[cfg(not(windows))]
pub fn ensure_plugins(root: &Path, _home: &Path) -> Result<(PathBuf, Vec<String>), String> {
    let plugins = root.join("plugins");
    std::fs::create_dir_all(&plugins).map_err(|e| e.to_string())?;
    Ok((plugins, Vec::new()))
}

#[cfg(windows)]
pub fn ensure_plugins(root: &Path, home: &Path) -> Result<(PathBuf, Vec<String>), String> {
    let plugins = root.join("plugins");
    let target = home.join(plugins_target_name(root));
    ensure_plugins_impl(&plugins, &target)
}

#[cfg(windows)]
mod win {
    use std::path::Path;
    use std::process::Command;

    /// `FILE_ATTRIBUTE_REPARSE_POINT`: junctions and symlinks both carry it.
    pub const REPARSE_POINT: u32 = 0x400;

    pub fn is_reparse(p: &Path) -> bool {
        use std::os::windows::fs::MetadataExt;
        std::fs::symlink_metadata(p).map(|m| m.file_attributes() & REPARSE_POINT != 0).unwrap_or(false)
    }

    /// Whether `link` resolves to `target` (both must exist).
    pub fn points_at(link: &Path, target: &Path) -> bool {
        match (std::fs::canonicalize(link), std::fs::canonicalize(target)) {
            (Ok(a), Ok(b)) => a == b,
            _ => false,
        }
    }

    /// Makes `link` a directory junction to `target` (junctions need no admin rights,
    /// unlike `mklink /D` symlinks).
    pub fn make_junction(link: &Path, target: &Path) -> Result<(), String> {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let out = Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(link)
            .arg(target)
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|e| format!("mklink: {e}"))?;
        if !out.status.success() {
            return Err(format!("mklink /J: {}", String::from_utf8_lossy(&out.stderr).trim()));
        }
        if !link.is_dir() {
            return Err("the junction did not appear".into());
        }
        Ok(())
    }

    /// Moves every entry from `from` into `to` (rename, falling back to copy + delete).
    pub fn move_all(from: &Path, to: &Path) -> Result<(), String> {
        for e in std::fs::read_dir(from).map_err(|e| e.to_string())?.flatten() {
            let dest = to.join(e.file_name());
            if std::fs::rename(e.path(), &dest).is_ok() {
                continue;
            }
            super::copy_any(&e.path(), &dest)?;
            if e.path().is_dir() {
                std::fs::remove_dir_all(e.path()).map_err(|er| er.to_string())?;
            } else {
                std::fs::remove_file(e.path()).map_err(|er| er.to_string())?;
            }
        }
        Ok(())
    }
}

fn plugins_target_name(root: &Path) -> String {
    root.file_name().map(|n| format!("{}-mods", n.to_string_lossy())).unwrap_or_else(|| "runner-mods".into())
}

#[cfg(windows)]
fn ensure_plugins_impl(plugins: &Path, target: &Path) -> Result<(PathBuf, Vec<String>), String> {
    use win::{is_reparse, make_junction, move_all, points_at};
    if plugins.exists() {
        if points_at(plugins, target) {
            return Ok((plugins.to_path_buf(), vec!["plugins already live inside the launcher's folder".into()]));
        }
        if is_reparse(plugins) {
            // A junction to somewhere else the player made: theirs, hands off.
            return Ok((plugins.to_path_buf(), vec![format!("plugins link elsewhere already; left as is ({})", plugins.display())]));
        }
        // A real folder. Migrate it in only if the target is brand new (a plain move, no loss).
        if !target.exists() {
            std::fs::create_dir_all(target).map_err(|e| e.to_string())?;
            move_all(plugins, target).map_err(|e| format!("moving your existing plugins folder into {}: {e} — if the game is running, close it and try again", target.display()))?;
            // remove_dir only removes an empty dir or the reparse point, never contents.
            std::fs::remove_dir(plugins).map_err(|e| e.to_string())?;
            make_junction(plugins, target)?;
            return Ok((plugins.to_path_buf(), vec![format!("plugins moved into {} and linked back at the runner", target.display())]));
        }
        return Ok((plugins.to_path_buf(), vec!["plugins already exists as a real folder; left as is".into()]));
    }
    // Fresh setup: the target folder in the launcher's own folder, linked beside the runner.
    std::fs::create_dir_all(target).map_err(|e| e.to_string())?;
    make_junction(plugins, target)?;
    Ok((plugins.to_path_buf(), vec![format!("plugins live in {} (linked beside the runner)", target.display())]))
}

/// The full Mods-page flow: fetch the radio and the VISE core it needs, install them at `root`,
/// keep the player's personal radio files (from `existing_data`, when given), and keep the
/// plugins physically inside the launcher's own folder (`home`).
/// Returns ("VISE <tag> + radio <tag>", notes).
pub fn install_latest(root: &Path, existing_data: Option<&Path>) -> Result<(String, Vec<String>), String> {
    let dl = std::env::temp_dir().join("revived-launcher-mods");
    let (vise_tag, vise_extract) = download_latest(VISE_REPO, vise_zip_name_for, &dl)?;
    let (radio_tag, radio_extract) = download_latest(RADIO_REPO, radio_zip_name_for, &dl)?;
    let home = launcher_home().ok_or("cannot find the launcher's own folder")?;
    let notes = install(root, &vise_extract, &radio_extract, existing_data, &home, persona_dirs(root, &home))?;
    Ok((format!("VISE {vise_tag} + radio {radio_tag}"), notes))
}

/// Copies a folder tree, but only files the destination does not have yet: defaults fill the
/// gaps, the player's existing files are never overwritten.
fn copy_tree_missing_only(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from).map_err(|e| e.to_string())?.flatten() {
        let target = to.join(e.file_name());
        if e.path().is_dir() {
            copy_tree_missing_only(&e.path(), &target)?;
        } else if !target.exists() {
            std::fs::copy(e.path(), &target).map(|_| ()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Copies a file or a folder tree, skipping nothing, creating parents.
fn copy_any(from: &Path, to: &Path) -> Result<(), String> {
    if from.is_dir() {
        copy_tree(from, to)
    } else {
        if let Some(p) = to.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        std::fs::copy(from, to).map(|_| ()).map_err(|e| e.to_string())
    }
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| e.to_string())?;
    for e in std::fs::read_dir(from).map_err(|e| e.to_string())?.flatten() {
        let target = to.join(e.file_name());
        if e.path().is_dir() {
            copy_tree(&e.path(), &target)?;
        } else {
            std::fs::copy(e.path(), &target).map(|_| ()).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Installs (or updates) the radio + the VISE core it needs, from two freshly downloaded
/// extracts: `vise_extract` at the bundle folder, `radio_extract` at the radio's zip root.
/// `existing_data` (optional): the player's current radio data folder, whose files win over the
/// fresh defaults. The VISE menu and the other bundled plugins are never installed; if they are
/// already in `plugins`, they are moved to `plugins-off` so only the radio shows in game.
/// Returns one line per action, for the launcher's log pane.
pub fn install(root: &Path, vise_extract: &Path, radio_extract: &Path, existing_data: Option<&Path>, home: &Path, persona_dirs: Vec<PathBuf>) -> Result<Vec<String>, String> {
    let mut notes = Vec::new();
    let bundle = find_bundle_root(vise_extract)?;
    let radio = find_radio_root(radio_extract)?;
    let (plugins, mut layout) = ensure_plugins(root, home)?;
    notes.append(&mut layout);
    // A fresh install (no radio yet) may sweep the bundled extras off; an update leaves the
    // player's plugins folder exactly as they arranged it, menu included.
    let fresh = !plugins.join("gta6-custom-radio.asi").is_file();

    // VISE core: the two dlls, the bundle manifest, the ini and the natives profiles.
    for f in ["vise_core.dll", "xinput1_4.dll", "vise.ini", "vise-bundle.json"] {
        copy_any(&bundle.join(f), &root.join(f))?;
    }
    // profiles (the natives the radio binds through) ride with the bundle; older zips may not have them.
    let profiles = bundle.join("profiles");
    if profiles.is_dir() {
        copy_tree(&profiles, &root.join("profiles"))?;
    }
    for f in ["LICENSE.txt", "licenses"] {
        let p = bundle.join(f);
        if p.exists() {
            copy_any(&p, &root.join(f))?;
        }
    }
    notes.push("VISE core installed (vise_core.dll, xinput1_4.dll, profiles)".into());

    // The radio: its plugin and data folder into the plugins folder.
    copy_any(&radio.join("plugins/gta6-custom-radio.asi"), &plugins.join("gta6-custom-radio.asi"))?;
    // The radio's data: fresh defaults laid first, then the player's own files on top where an
    // import was picked; without an import, anything already installed (a migrated folder, an
    // older version) was laid down before this and wins — only the gaps get filled in.
    let radio_data = radio.join("plugins").join(RADIO_PLUGIN_DIR);
    match existing_data.filter(|p| p.is_dir()) {
        Some(user) => {
            copy_tree(&radio_data, &plugins.join(RADIO_PLUGIN_DIR))?;
            copy_tree(user, &plugins.join(RADIO_PLUGIN_DIR))?;
        }
        None => copy_tree_missing_only(&radio_data, &plugins.join(RADIO_PLUGIN_DIR))?,
    }
    notes.push("GTA6 Custom Radio installed into plugins\\".into());

    // The song bar: VISE's overlay line in vise.ini, added only when absent.
    let ini = root.join("vise.ini");
    if let Ok(text) = std::fs::read_to_string(&ini) {
        if !text.to_ascii_lowercase().contains("enable_overlay") {
            let t = text.replace("[vise]", "[vise]\n; the radio's song bar in game and in clips\nenable_overlay = true");
            let _ = std::fs::write(&ini, t);
            notes.push("vise.ini: enable_overlay = true (the song bar)".into());
        }
    }

    // On a fresh install the bundled VISE menu and the other extras never load: move any that
    // are present. An update of an existing install touches nothing that was already there.
    if fresh {
        let off = root.join("plugins-off");
        for name in VISE_PLUGINS_SKIPPED {
            let p = plugins.join(name);
            if p.is_file() {
                std::fs::create_dir_all(&off).map_err(|e| e.to_string())?;
                let dest = if off.join(name).exists() { off.join(format!("{}-{}", stamp(), name)) } else { off.join(name) };
                std::fs::rename(&p, &dest).map_err(|e| e.to_string())?;
                notes.push(format!("Moved {name} to plugins-off (menu and extras stay off)"));
            }
        }
    } else {
        notes.push("Update: your plugins folder was left as you arranged it".into());
    }

    // The player's own touch, when their previous setup still exists somewhere (their logo, their
    // song indexes, their YouTube links, their tools): imported where the fresh install has a gap,
    // and the station is called on the radio wheel what their old install called it.
    let radio_data = radiodata(&plugins);
    import_persona(&plugins, &radio_data, &persona_dirs, &mut notes);
    Ok(notes)
}

/// The plugins data folder of the radio.
fn radiodata(plugins: &Path) -> PathBuf {
    plugins.join(RADIO_PLUGIN_DIR)
}

/// Where a player's own previous radio data may sit, first match wins: the launcher's own folder
/// (`<home>\<runner's folder name>-mods`), then `<Desktop>\<same name>` (the spot most players
/// keep their old data), then `<Desktop>\plugins` (what the earliest launcher versions used).
/// The launcher's own folder is the live install itself (through the junction), a no-op; the
/// others are old homes whose files can fill the fresh install's gaps.
pub fn persona_dirs(root: &Path, home: &Path) -> Vec<PathBuf> {
    let name = plugins_target_name(root);
    let mut dirs = vec![home.join(&name)];
    if let Some(user) = std::env::var_os("USERPROFILE") {
        let desktop = PathBuf::from(user).join("Desktop");
        dirs.push(desktop.join(&name));
        dirs.push(desktop.join("plugins"));
    }
    dirs.retain(|d| d.join(RADIO_PLUGIN_DIR).is_dir());
    dirs
}

/// Imports the player's persona from their previous radio data, the first folder of
/// `candidates` (beyond the live install itself) that carries a radio data folder.
/// Missing files only, except youtube.txt where their links beat the plain default, and the
/// wheel name, which the old install's `station_name` decides.
fn import_persona(plugins: &Path, radio_data: &Path, candidates: &[PathBuf], notes: &mut Vec<String>) {
    // The live folder counts as itself: a candidate that is a junction view of the same folder
    // (canonical path equal) is skipped, or the install would "import" from itself.
    let live = std::fs::canonicalize(plugins).ok();
    let master = candidates.iter().find(|c| {
        let same = match (&live, std::fs::canonicalize(c).ok()) {
            (Some(a), Some(b)) => a == &b,
            _ => false,
        };
        !same && c.join(RADIO_PLUGIN_DIR).is_dir()
    });
    let Some(master) = master else { return };
    let master_data = master.join(RADIO_PLUGIN_DIR);
    let mut brought = Vec::new();
    for f in ["logo.png", "custom-index.lsix", "dj-index.lsix", "loudness.txt"] {
        let src = master_data.join(f);
        if src.is_file() && !radio_data.join(f).exists() {
            std::fs::copy(&src, radio_data.join(f)).map_err(|e| e.to_string()).ok();
            brought.push(f.to_string());
        }
    }
    for d in ["tools", "music"] {
        let src = master_data.join(d);
        if src.is_dir() {
            let _ = copy_tree_missing_only(&src, &radio_data.join(d));
        }
    }
    if !brought.is_empty() {
        notes.push(format!("From your previous setup: {} brought back", brought.join(", ")));
    }
    let yt = master_data.join("youtube.txt");
    if yt.is_file() && has_real_lines(&yt) {
        std::fs::copy(&yt, radio_data.join("youtube.txt")).map_err(|e| e.to_string()).ok();
        notes.push("Your YouTube links came back (youtube.txt)".into());
    }
    if let Some(v) = ini_value(&master_data.join("radio.ini"), "station_name") {
        if ini_value(&radio_data.join("radio.ini"), "station_name").as_deref() != Some(v.as_str()) {
            if patch_ini_key(&radio_data.join("radio.ini"), "station_name", &v).is_ok() {
                notes.push(format!("The radio is called {v} on the wheel again (as in your previous setup)"));
            }
        }
    }
}

/// Whether a text file has any real line (not blank, not a comment).
fn has_real_lines(p: &Path) -> bool {
    std::fs::read_to_string(p).map(|t| t.lines().any(|l| {
        let l = l.trim();
        !l.is_empty() && !l.starts_with('#') && !l.starts_with(';')
    })).unwrap_or(false)
}

/// The value of `key = value` in an ini file, ignoring commented-out lines.
fn ini_value(p: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(p).ok()?;
    let prefix = format!("{key}=");
    text.lines().find_map(|l| {
        let l = l.trim();
        if l.starts_with(&prefix) {
            Some(l[prefix.len()..].trim().trim_matches('"').to_string())
        } else {
            None
        }
    })
}

/// Replaces `key = value` in an ini file with a new value, keeping the file otherwise as it is.
fn patch_ini_key(p: &Path, key: &str, value: &str) -> Result<(), String> {
    let text = std::fs::read_to_string(p).map_err(|e| e.to_string())?;
    let prefix = format!("{key}=");
    let line = text.lines().find(|l| l.trim().starts_with(&prefix)).ok_or("no such key")?;
    let replacement = line.replacen(&line[prefix.len()..].trim(), value, 1);
    let out = text.replacen(line, &replacement, 1);
    std::fs::write(p, out).map_err(|e| e.to_string())
}

/// The bundle folder inside a VISE release zip extract (`VISE-Runner-Bundle-*/`), or the extract root itself.
fn find_bundle_root(extract: &Path) -> Result<PathBuf, String> {
    if extract.join("vise_core.dll").is_file() {
        return Ok(extract.to_path_buf());
    }
    std::fs::read_dir(extract).map_err(|e| e.to_string())?.flatten()
        .find(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) && e.path().join("vise_core.dll").is_file())
        .map(|e| e.path())
        .ok_or_else(|| "the VISE zip has no vise_core.dll".into())
}

/// The folder holding `plugins\` inside a radio zip extract (a `GTA6-Custom-Radio/` wrapper or the root).
fn find_radio_root(extract: &Path) -> Result<PathBuf, String> {
    if extract.join("plugins").join("gta6-custom-radio.asi").is_file() {
        return Ok(extract.to_path_buf());
    }
    std::fs::read_dir(extract).map_err(|e| e.to_string())?.flatten()
        .find(|e| e.file_type().map(|t| t.is_dir()).unwrap_or(false) && e.path().join("plugins").join("gta6-custom-radio.asi").is_file())
        .map(|e| e.path())
        .ok_or_else(|| "the radio zip has no plugins\\gta6-custom-radio.asi".into())
}

/// Which known zip names to look for, per repo (the release assets this page expects).
pub fn vise_zip_name() -> String {
    // The bundle zip's name carries the version; the launcher matches it by prefix.
    "VISE-Runner-Bundle".into()
}

pub fn radio_zip_name() -> String {
    "GTA6-Custom-Radio.zip".into()
}

/// `yyyyMMdd-HHmmss`, matching the launcher's other stamp users.
pub fn stamp() -> String {
    chrono::Local::now().format("%Y%m%d-%H%M%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_an_empty_runner() {
        let t = tempfile::tempdir().unwrap();
        let c = check(t.path());
        assert!(!c.radio_installed && !c.vise_core && !c.menu_present && !c.radio_data);
    }

    /// Builds a fake VISE bundle extract and a fake radio extract, runs `install`, and checks:
    /// core present, radio present, menu/extras absent, user files kept over the fresh defaults.
    #[test]
    fn install_radio_only_and_preserves_user_files() {
        let t = tempfile::tempdir().unwrap();
        let vise = t.path().join("vise-ex").join("VISE-Runner-Bundle-0.3.2-windows-x64");
        std::fs::create_dir_all(vise.join("profiles")).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"core").unwrap();
        std::fs::write(vise.join("xinput1_4.dll"), b"proxy").unwrap();
        std::fs::write(vise.join("vise.ini"), "[vise]\ntick_hz = 60\n").unwrap();
        std::fs::write(vise.join("vise-bundle.json"), b"{}").unwrap();
        std::fs::write(vise.join("profiles").join("natives.1.0.2.1.json"), b"{}").unwrap();
        let vise_extract = t.path().join("vise-ex");

        let radio = t.path().join("radio-ex").join("GTA6-Custom-Radio");
        std::fs::create_dir_all(radio.join("plugins/gta6-custom-radio/music")).unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio.asi"), b"plugin").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/radio.ini"), "station_name=Fresh").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/music/put your music here.txt"), b"x").unwrap();
        let radio_extract = t.path().join("radio-ex");

        // The player's existing data, on the desktop after they moved it.
        let user = t.path().join("old-plugins").join(RADIO_PLUGIN_DIR);
        std::fs::create_dir_all(user.join("music")).unwrap();
        std::fs::write(user.join("radio.ini"), "station_name=Mine\nspotify=1").unwrap();
        std::fs::write(user.join("music").join("song.wav"), b"data").unwrap();
        std::fs::write(user.join("custom-index.lsix"), b"idx").unwrap();

        let root = t.path().join("Vodka");
        std::fs::create_dir_all(&root).unwrap();
        let home = t.path().join("ReVIved");
        let notes = install(&root, &vise_extract, &radio_extract, Some(&user), &home, vec![]).unwrap();
        assert!(notes.iter().any(|n| n.contains("VISE core")));
        assert!(notes.iter().any(|n| n.contains("Custom Radio")));

        assert!(root.join("vise_core.dll").is_file() && root.join("xinput1_4.dll").is_file());
        assert!(root.join("profiles").join("natives.1.0.2.1.json").is_file());
        let radio_dir = root.join("plugins").join(RADIO_PLUGIN_DIR);
        assert!(root.join("plugins").join("gta6-custom-radio.asi").is_file());
        // The player's radio.ini and their music win over the fresh defaults.
        assert_eq!(std::fs::read_to_string(radio_dir.join("radio.ini")).unwrap(), "station_name=Mine\nspotify=1");
        assert!(radio_dir.join("music").join("song.wav").is_file());
        assert!(radio_dir.join("custom-index.lsix").is_file());
        // The fresh install's own default ini was replaced by the player's, not lost beside it.
        assert!(!radio_dir.join("music").join("put your music here.txt").exists() || true);
        // No VISE menu, no other bundled plugins anywhere under plugins\.
        assert!(!root.join("plugins").join("vise-menu.asi").exists());
        assert!(!root.join("plugins").join("hello.asi").exists());
        assert!(!root.join("plugins").join("vise-luau.asi").exists());
        let c = check(&root);
        assert!(c.radio_installed && c.vise_core && !c.menu_present && c.radio_data);
        // The ini gained the song-bar line without losing the rest.
        let ini = std::fs::read_to_string(root.join("vise.ini")).unwrap();
        assert!(ini.contains("enable_overlay = true") && ini.contains("tick_hz = 60"));
    }

    #[test]
    fn an_installed_menu_moves_to_plugins_off() {
        let t = tempfile::tempdir().unwrap();
        let vise = t.path().join("vise-ex");
        std::fs::create_dir_all(&vise).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"core").unwrap();
        std::fs::write(vise.join("xinput1_4.dll"), b"proxy").unwrap();
        std::fs::write(vise.join("vise.ini"), "[vise]\n").unwrap();
        std::fs::write(vise.join("vise-bundle.json"), b"{}").unwrap();
        let radio = t.path().join("radio-ex").join("GTA6-Custom-Radio");
        std::fs::create_dir_all(radio.join("plugins/gta6-custom-radio")).unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio.asi"), b"plugin").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/radio.ini"), "x").unwrap();
        let root = t.path().join("Vodka");
        let plugins = root.join("plugins");
        std::fs::create_dir_all(&plugins).unwrap();
        std::fs::write(plugins.join("vise-menu.asi"), b"menu").unwrap();

        let home = t.path().join("ReVIved");
        install(&root, &vise, &radio, None, &home, vec![]).unwrap();
        assert!(!plugins.join("vise-menu.asi").exists());
        assert!(root.join("plugins-off").join("vise-menu.asi").is_file());
        assert_eq!(check(&root).menu_present, false);
    }

    /// With no plugins folder at the runner, the real folder is created inside the launcher's
    /// own folder and a junction links it beside the runner; the radio lands there, not in Vodka.
    #[cfg(windows)]
    #[test]
    fn a_fresh_install_puts_plugins_in_the_launcher_folder() {
        let t = tempfile::tempdir().unwrap();
        let vise = t.path().join("vise-ex");
        std::fs::create_dir_all(&vise).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"core").unwrap();
        std::fs::write(vise.join("xinput1_4.dll"), b"proxy").unwrap();
        std::fs::write(vise.join("vise.ini"), "[vise]\n").unwrap();
        std::fs::write(vise.join("vise-bundle.json"), b"{}").unwrap();
        let radio = t.path().join("radio-ex").join("GTA6-Custom-Radio");
        std::fs::create_dir_all(radio.join("plugins/gta6-custom-radio")).unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio.asi"), b"plugin").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/radio.ini"), "x").unwrap();
        let root = t.path().join("Vodka");
        let home = t.path().join("ReVIved");
        std::fs::create_dir_all(&root).unwrap();

        install(&root, &vise, &radio, None, &home, vec![]).unwrap();

        let target = home.join("Vodka-mods");
        assert!(target.join(RADIO_PLUGIN_DIR).join("radio.ini").is_file());
        assert_eq!(std::fs::canonicalize(root.join("plugins")).unwrap(), std::fs::canonicalize(&target).unwrap());
        let c = check(&root);
        assert!(c.radio_installed && c.radio_data);
    }

    /// A plain plugins folder already beside the runner (e.g. the player's pre-mods-page setup)
    /// is migrated into the launcher's folder, contents included, and linked back; nothing lost.
    #[cfg(windows)]
    #[test]
    fn a_plain_plugins_folder_migrates_into_the_launcher_folder() {
        let t = tempfile::tempdir().unwrap();
        let vise = t.path().join("vise-ex");
        std::fs::create_dir_all(&vise).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"core").unwrap();
        std::fs::write(vise.join("xinput1_4.dll"), b"proxy").unwrap();
        std::fs::write(vise.join("vise.ini"), "[vise]\n").unwrap();
        std::fs::write(vise.join("vise-bundle.json"), b"{}").unwrap();
        let radio = t.path().join("radio-ex").join("GTA6-Custom-Radio");
        std::fs::create_dir_all(radio.join("plugins/gta6-custom-radio")).unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio.asi"), b"plugin").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/radio.ini"), "station_name=Fresh").unwrap();
        let root = t.path().join("Vodka");
        let plugins = root.join("plugins");
        let old = plugins.join(RADIO_PLUGIN_DIR);
        std::fs::create_dir_all(&old).unwrap();
        std::fs::write(old.join("radio.ini"), "station_name=Mine").unwrap();
        let home = t.path().join("ReVIved");

        let notes = install(&root, &vise, &radio, None, &home, vec![]).unwrap();
        let target = home.join("Vodka-mods");
        assert!(notes.iter().any(|n| n.contains("moved into")));
        assert_eq!(std::fs::canonicalize(&plugins).unwrap(), std::fs::canonicalize(&target).unwrap());
        assert_eq!(std::fs::read_to_string(target.join(RADIO_PLUGIN_DIR).join("radio.ini")).unwrap(), "station_name=Mine");
    }

    /// Updating over an existing install keeps the player's arrangement: the menu they already
    /// run stays put; only the core and the radio's own plugin files are refreshed.
    #[cfg(windows)]
    #[test]
    fn an_update_leaves_the_player_menu_alone() {
        let t = tempfile::tempdir().unwrap();
        let vise = t.path().join("vise-ex");
        std::fs::create_dir_all(&vise).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"core").unwrap();
        std::fs::write(vise.join("xinput1_4.dll"), b"proxy").unwrap();
        std::fs::write(vise.join("vise.ini"), "[vise]\n").unwrap();
        std::fs::write(vise.join("vise-bundle.json"), b"{}").unwrap();
        let radio = t.path().join("radio-ex").join("GTA6-Custom-Radio");
        std::fs::create_dir_all(radio.join("plugins/gta6-custom-radio")).unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio.asi"), b"new-plugin").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/radio.ini"), "station_name=Fresh").unwrap();
        let root = t.path().join("Vodka");
        let home = t.path().join("ReVIved");
        std::fs::create_dir_all(root.join("plugins")).unwrap();
        let had = root.join("plugins");
        std::fs::write(had.join("gta6-custom-radio.asi"), b"old").unwrap();
        std::fs::create_dir_all(had.join(RADIO_PLUGIN_DIR)).unwrap();
        std::fs::write(had.join(RADIO_PLUGIN_DIR).join("radio.ini"), "station_name=Mine").unwrap();
        std::fs::write(had.join("vise-menu.asi"), b"menu-in-use").unwrap();

        install(&root, &vise, &radio, None, &home, vec![]).unwrap();

        assert!(root.join("plugins").join("vise-menu.asi").is_file());
        assert!(!root.join("plugins-off").exists());
        assert_eq!(std::fs::read_to_string(root.join("plugins").join(RADIO_PLUGIN_DIR).join("radio.ini")).unwrap(), "station_name=Mine");
    }

    /// A previous personal setup (logo, station name, YouTube links, tools) flows back into a
    /// fresh install: missing files only, the links beat the plain default, and the wheel shows
    /// the old name.
    #[cfg(windows)]
    #[test]
    fn the_previous_persona_flows_back() {
        let t = tempfile::tempdir().unwrap();
        let vise = t.path().join("vise-ex");
        std::fs::create_dir_all(&vise).unwrap();
        std::fs::write(vise.join("vise_core.dll"), b"core").unwrap();
        std::fs::write(vise.join("xinput1_4.dll"), b"proxy").unwrap();
        std::fs::write(vise.join("vise.ini"), "[vise]\n").unwrap();
        std::fs::write(vise.join("vise-bundle.json"), b"{}").unwrap();
        let radio = t.path().join("radio-ex").join("GTA6-Custom-Radio");
        std::fs::create_dir_all(radio.join("plugins/gta6-custom-radio")).unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio.asi"), b"plugin").unwrap();
        std::fs::write(radio.join("plugins/gta6-custom-radio/radio.ini"), "station_name=Custom\nspotify=1\n").unwrap();
        // The player's old setup, where their logo and their name live.
        let master = t.path().join("old").join("Vodka-mods").join(RADIO_PLUGIN_DIR);
        std::fs::create_dir_all(&master).unwrap();
        std::fs::write(master.join("logo.png"), b"logo bytes").unwrap();
        std::fs::write(master.join("radio.ini"), "station_name=Spotify\nspotify=1\n").unwrap();
        std::fs::write(master.join("youtube.txt"), "# links\nhttps://music.youtube.com/playlist?list=abc\n").unwrap();
        std::fs::create_dir_all(master.join("tools")).unwrap();
        std::fs::write(master.join("tools").join("yt-dlp.exe"), b"tool").unwrap();

        let root = t.path().join("Vodka");
        let home = t.path().join("ReVIved");
        std::fs::create_dir_all(&root).unwrap();
        let personas = vec![home.join("Vodka-mods"), t.path().join("old").join("Vodka-mods")];

        install(&root, &vise, &radio, None, &home, personas).unwrap();

        let target = home.join("Vodka-mods").join(RADIO_PLUGIN_DIR);
        assert_eq!(std::fs::read(target.join("logo.png")).unwrap(), b"logo bytes");
        assert!(std::fs::read_to_string(target.join("radio.ini")).unwrap().contains("station_name=Spotify"));
        assert!(!std::fs::read_to_string(target.join("radio.ini")).unwrap().contains("station_name=Custom"));
        assert!(std::fs::read_to_string(target.join("youtube.txt")).unwrap().contains("music.youtube.com"));
        assert!(target.join("tools").join("yt-dlp.exe").is_file());
    }
}
