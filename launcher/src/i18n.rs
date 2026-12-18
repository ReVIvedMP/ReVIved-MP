//! The launcher's language packs. Every piece of UI text is written in English in the code and goes through
//! [`t`] (or [`t_args`] when it is built with `format!`), which looks the English original up in the chosen pack
//! and keeps it when the pack has no line for it. So a pack never has to be complete.
//!
//! A pack is one JSON file, in `locales\` beside the launcher's exe, in `%APPDATA%\ReVIved\locales`, or built in:
//!
//! ```json
//! {
//!   "language": "zh-Hans",
//!   "name": "中文（简体）",
//!   "texts": { "Settings": "设置", "Servers": "服务器" }
//! }
//! ```
//!
//! `en.json` is the original: its `texts` is empty, and English is what everything falls back to. Adding a
//! language is copying one of the built-in files to `locales\` and translating its lines: no rebuild needed.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::sync::{OnceLock, RwLock};

/// In Settings > Language: use the language Windows is in.
pub const AUTO: &str = "auto";
/// The pack everything falls back to; it holds the originals, so its `texts` may stay empty.
pub const FALLBACK: &str = "en";

#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize)]
pub struct Pack {
    /// The pack's code ("zh-Hans", "pt-BR"): the same string `Settings.language` holds.
    #[serde(default)]
    pub language: String,
    /// Its name as its own speakers write it ("中文（简体）"), shown in the picker.
    #[serde(default)]
    pub name: String,
    /// The English original → this language's line.
    #[serde(default)]
    pub texts: BTreeMap<String, String>,
}

/// The packs shipped with the launcher, in the order Settings > Language lists them.
const BUILTIN: &[(&str, &str)] = &[
    ("en", include_str!("../locales/en.json")),
    ("zh-Hans", include_str!("../locales/zh-Hans.json")),
];

fn parse(text: &str, code: &str) -> Option<Pack> {
    let mut p: Pack = serde_json::from_str(text).ok()?;
    if p.language.is_empty() {
        p.language = code.to_string();
    }
    Some(p)
}

/// Every pack the launcher can show: the built-in ones first, then one file per language from either `locales\`
/// folder (a file there replaces a built-in pack of the same code). Read once, so a new file shows up after a
/// restart.
pub fn packs() -> &'static BTreeMap<String, Pack> {
    static PACKS: OnceLock<BTreeMap<String, Pack>> = OnceLock::new();
    PACKS.get_or_init(|| {
        let mut packs = BTreeMap::new();
        for (code, text) in BUILTIN {
            if let Some(p) = parse(text, code) {
                packs.insert(p.language.clone(), p);
            }
        }
        // The launcher's own folder first, the player's after it: the player's copy wins.
        for dir in [crate::exe_dir().join("locales"), crate::config::dir().join("locales")] {
            let Ok(entries) = std::fs::read_dir(&dir) else { continue };
            for entry in entries.flatten() {
                let path = entry.path();
                let json = path.extension().is_some_and(|e| e.eq_ignore_ascii_case("json"));
                if !json || !path.is_file() {
                    continue;
                }
                let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                if stem.is_empty() {
                    continue;
                }
                if let Some(p) = std::fs::read_to_string(&path).ok().and_then(|t| parse(&t, &stem)) {
                    packs.insert(p.language.clone(), p);
                }
            }
        }
        packs
    })
}

/// The codes and native names Settings > Language offers, built-in packs first.
pub fn available() -> Vec<(String, String)> {
    let packs = packs();
    let mut list: Vec<(String, String)> = Vec::new();
    for (code, _) in BUILTIN {
        if let Some(p) = packs.get(*code) {
            list.push((p.language.clone(), if p.name.is_empty() { p.language.clone() } else { p.name.clone() }));
        }
    }
    for (code, p) in packs {
        if !list.iter().any(|(c, _)| c == code) {
            list.push((code.clone(), if p.name.is_empty() { code.clone() } else { p.name.clone() }));
        }
    }
    list
}

/// What the code stands for: `""` and "auto" mean the system's language, and a code no pack covers becomes the
/// closest one there is ("pt-BR" → "pt" → English).
pub fn resolve(code: &str) -> String {
    let want = code.trim().replace('_', "-");
    if want.is_empty() || want.eq_ignore_ascii_case(AUTO) {
        return resolve(&detect_system());
    }
    let packs = packs();
    if packs.contains_key(&want) {
        return want;
    }
    // A pack for the language without the country ("pt-BR" → "pt") still reads better than English.
    if let Some(base) = want.split('-').next().filter(|b| packs.contains_key(*b)) {
        return base.to_string();
    }
    // A pack for the other script ("zh-Hant" → "zh-Hans") beats English too.
    if let Some(script) = ["zh-Hans", "zh-Hant"].into_iter().find(|s| packs.contains_key(*s)) {
        if want.to_ascii_lowercase().starts_with("zh") {
            return script.to_string();
        }
    }
    FALLBACK.to_string()
}

struct Active {
    code: String,
    texts: BTreeMap<String, String>,
}

fn active() -> &'static RwLock<Active> {
    static ACTIVE: OnceLock<RwLock<Active>> = OnceLock::new();
    ACTIVE.get_or_init(|| RwLock::new(Active { code: FALLBACK.to_string(), texts: BTreeMap::new() }))
}

/// Picks the language the UI is drawn in (or the system's, for "auto"). The whole table is rebuilt, so this is
/// cheap to call when the player changes it.
pub fn set(code: &str) {
    let code = resolve(code);
    let packs = packs();
    let mut texts = BTreeMap::new();
    // A country's pack only has to hold what differs from the language's own ("pt-BR" on top of "pt").
    if let Some(base) = code.split('-').next().filter(|b| *b != code) {
        if let Some(p) = packs.get(base) {
            texts.extend(p.texts.iter().map(|(k, v)| (k.clone(), v.clone())));
        }
    }
    if let Some(p) = packs.get(&code) {
        texts.extend(p.texts.iter().map(|(k, v)| (k.clone(), v.clone())));
    }
    let Ok(mut a) = active().write() else { return };
    a.code = code;
    a.texts = texts;
}

/// The code in use ("en", "zh-Hans"): never "auto", so Settings can still show which one it picked.
pub fn current() -> String {
    active().read().map(|a| a.code.clone()).unwrap_or_else(|_| FALLBACK.to_string())
}

/// The line for an English original, or the original itself when this language has no line for it.
pub fn t(s: &str) -> Cow<'_, str> {
    let Ok(a) = active().read() else { return Cow::Borrowed(s) };
    match a.texts.get(s) {
        Some(line) => Cow::Owned(line.clone()),
        None => Cow::Borrowed(s),
    }
}

/// A line built with `format!` in English, with `{name}`-style holes: `t_args("Installed {v}.", &[("v", "0.0.91")])`.
/// Translators keep the holes and move them where their language needs them.
pub fn t_args(template: &str, args: &[(&str, &str)]) -> String {
    let mut out = t(template).into_owned();
    for (name, value) in args {
        out = out.replace(&format!("{{{name}}}"), value);
    }
    out
}

/// The language Windows is in, as a code ("zh-Hans", "en"): "auto" uses this.
pub fn detect_system() -> String {
    #[cfg(windows)]
    {
        // 0x0404 zh-TW, 0x0C04 zh-HK, 0x1404 zh-MO read Traditional; 0x0804 zh-CN and 0x1004 zh-SG Simplified.
        let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
        let simplified = matches!(id, 0x0804 | 0x1004);
        let primary = id & 0x03FF;
        let code = match primary {
            0x04 if simplified => "zh-Hans",
            0x04 => "zh-Hant",
            0x09 => "en",
            0x11 => "ja",
            0x12 => "ko",
            0x07 => "de",
            0x0C => "fr",
            0x0A => "es",
            0x10 => "it",
            0x16 => "pt",
            0x19 => "ru",
            0x15 => "pl",
            0x13 => "nl",
            0x1F => "tr",
            _ => FALLBACK,
        };
        return code.to_string();
    }
    #[cfg(not(windows))]
    {
        // "zh_CN.UTF-8" / "pt_BR" → "zh-CN" / "pt-BR".
        let raw = std::env::var("LC_ALL").or_else(|_| std::env::var("LANG")).unwrap_or_default();
        let code = raw.split(['.', '@']).next().unwrap_or_default().replace('_', "-");
        if code.is_empty() || code == "C" || code == "POSIX" {
            FALLBACK.to_string()
        } else {
            code
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_pack() {
        let p = parse(r#"{"language":"de","name":"Deutsch","texts":{"Servers":"Server"}}"#, "fallback").unwrap();
        assert_eq!(p.language, "de");
        assert_eq!(p.name, "Deutsch");
        assert_eq!(p.texts["Servers"], "Server");
    }

    #[test]
    fn a_pack_without_a_code_takes_its_file_name() {
        let p = parse(r#"{"texts":{}}"#, "pt-BR").unwrap();
        assert_eq!(p.language, "pt-BR");
    }

    #[test]
    fn unknown_languages_fall_back_to_english() {
        assert_eq!(resolve("tlh"), FALLBACK);
        // An empty code means the system's, whatever that is.
        assert_eq!(resolve(""), resolve(&detect_system()));
    }

    #[test]
    fn built_in_packs_parse_and_translate() {
        let packs = packs();
        assert!(packs.contains_key("en"));
        let zh = &packs["zh-Hans"];
        assert!(!zh.texts.is_empty());
        assert_eq!(zh.texts.get("Settings").map(String::as_str), Some("设置"));
    }

    #[test]
    fn t_keeps_lines_the_pack_does_not_have() {
        set("en");
        assert_eq!(t("Settings"), "Settings");
        set("zh-Hans");
        assert_eq!(t("Settings"), "设置");
        assert_eq!(t("ReVIved is a mod"), "ReVIved is a mod");
        set("en");
    }

    #[test]
    fn t_args_fills_the_holes() {
        set("en");
        assert_eq!(t_args("Installed {v}.", &[("v", "0.0.91")]), "Installed 0.0.91.");
        assert_eq!(t_args("{a} of {b}", &[("a", "2"), ("b", "5")]), "2 of 5");
    }

    #[test]
    fn auto_is_the_system_language() {
        // Whatever Windows is in, "auto" resolves to a pack that exists.
        let code = resolve(AUTO);
        assert!(packs().contains_key(&code), "{code}");
    }
}
