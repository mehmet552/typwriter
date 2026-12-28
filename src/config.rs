use std::fs;
use std::path::PathBuf;

use crate::atmosphere::Atmosphere;
use crate::i18n::Language;
use crate::paper_format::PaperFormat;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub language: Language,
    pub paper_format: PaperFormat,
    pub font_size: u8,
    pub animation_enabled: bool,
    pub typing_sounds_enabled: bool,
    pub ambient_volume: f32,
    pub atmosphere: Atmosphere,
    pub focus_mode: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            language: detect_system_language(),
            paper_format: PaperFormat::A4,
            font_size: 11,
            animation_enabled: true,
            typing_sounds_enabled: true,
            ambient_volume: 1.0,
            atmosphere: Atmosphere::Silent,
            focus_mode: true,
        }
    }
}

pub fn detect_system_language() -> Language {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            let lower = val.to_lowercase();
            if lower.starts_with("tr") {
                return Language::Turkish;
            }
            if lower.starts_with("en") {
                return Language::English;
            }
        }
    }
    Language::English
}

#[cfg(not(target_os = "windows"))]
fn config_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("typwriter"));
        }
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config").join("typwriter"))
}

#[cfg(target_os = "windows")]
fn config_dir() -> Option<PathBuf> {
    if let Ok(appdata) = std::env::var("APPDATA") {
        if !appdata.is_empty() {
            return Some(PathBuf::from(appdata).join("typwriter"));
        }
    }
    std::env::var("USERPROFILE").ok().map(|p| {
        PathBuf::from(p)
            .join("AppData")
            .join("Roaming")
            .join("typwriter")
    })
}

#[cfg(not(target_os = "windows"))]
fn data_dir() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("typwriter"));
        }
    }
    std::env::var("HOME").ok().map(|h| {
        PathBuf::from(h)
            .join(".local")
            .join("share")
            .join("typwriter")
    })
}

#[cfg(target_os = "windows")]
fn data_dir() -> Option<PathBuf> {
    for var in ["LOCALAPPDATA", "APPDATA"] {
        if let Ok(val) = std::env::var(var) {
            if !val.is_empty() {
                return Some(PathBuf::from(val).join("typwriter"));
            }
        }
    }
    std::env::var("USERPROFILE").ok().map(|p| {
        PathBuf::from(p)
            .join("AppData")
            .join("Local")
            .join("typwriter")
    })
}

pub fn recovery_file_path(id: &str) -> Option<PathBuf> {
    data_dir().map(|d| d.join(format!("recovery-{id}.txt")))
}

pub fn write_recovery_file(id: &str, content: &str) {
    let Some(path) = recovery_file_path(id) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, content);
}

pub fn clear_recovery_file(id: &str) {
    if let Some(path) = recovery_file_path(id) {
        let _ = fs::remove_file(path);
    }
}

pub fn load_recovery_file() -> Option<(PathBuf, String)> {
    let dir = data_dir()?;
    let mut candidates: Vec<_> = fs::read_dir(dir)
        .ok()?
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.file_name().to_string_lossy().starts_with("recovery-")
                && entry.path().extension().is_some_and(|e| e == "txt")
        })
        .filter_map(|entry| {
            let modified = entry.metadata().ok()?.modified().ok()?;
            let content = fs::read_to_string(entry.path()).ok()?;
            (!content.is_empty()).then_some((modified, entry.path(), content))
        })
        .collect();
    candidates.sort_by_key(|(modified, _, _)| *modified);
    candidates.pop().map(|(_, path, content)| (path, content))
}

impl AppConfig {
    pub fn load() -> Self {
        let mut cfg = Self::default();
        let Some(path) = config_dir().map(|d| d.join("settings.conf")) else {
            return cfg;
        };
        let Ok(raw) = fs::read_to_string(path) else {
            return cfg;
        };
        for line in raw.lines() {
            let Some((key, val)) = line.split_once('=') else {
                continue;
            };
            let key = key.trim();
            let val = val.trim();
            match key {
                "language" => {
                    cfg.language = match val {
                        "tr" => Language::Turkish,
                        "en" => Language::English,
                        _ => cfg.language,
                    };
                }
                "paper_format" => {
                    cfg.paper_format = match val {
                        "a4" => PaperFormat::A4,
                        "a5" => PaperFormat::A5,
                        "novel" => PaperFormat::Novel,
                        _ => cfg.paper_format,
                    };
                }
                "font_size" => {
                    if let Ok(size) = val.parse::<u8>() {
                        if [10, 11, 12, 14, 16].contains(&size) {
                            cfg.font_size = size;
                        }
                    }
                }
                "animation_enabled" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.animation_enabled = b;
                    }
                }
                "typing_sounds_enabled" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.typing_sounds_enabled = b;
                    }
                }
                "ambient_volume" => {
                    if let Ok(v) = val.parse::<f32>() {
                        cfg.ambient_volume = v.clamp(0.0, 1.0);
                    }
                }
                "atmosphere" => {
                    cfg.atmosphere = match val {
                        "silent" => Atmosphere::Silent,
                        "fireplace" => Atmosphere::Fireplace,
                        "rain" => Atmosphere::Rain,
                        "night" => Atmosphere::Night,
                        "jazz" => Atmosphere::Jazz,
                        _ => cfg.atmosphere,
                    };
                }
                "focus_mode" => {
                    if let Ok(b) = val.parse::<bool>() {
                        cfg.focus_mode = b;
                    }
                }
                _ => {}
            }
        }
        cfg
    }

    pub fn save(&self) {
        let Some(dir) = config_dir() else {
            return;
        };
        if fs::create_dir_all(&dir).is_err() {
            return;
        }
        let lang_str = match self.language {
            Language::Turkish => "tr",
            Language::English => "en",
        };
        let fmt_str = match self.paper_format {
            PaperFormat::A4 => "a4",
            PaperFormat::A5 => "a5",
            PaperFormat::Novel => "novel",
        };
        let atm_str = match self.atmosphere {
            Atmosphere::Silent => "silent",
            Atmosphere::Fireplace => "fireplace",
            Atmosphere::Rain => "rain",
            Atmosphere::Night => "night",
            Atmosphere::Jazz => "jazz",
        };
        let body = format!(
            "language={}\npaper_format={}\nfont_size={}\nanimation_enabled={}\ntyping_sounds_enabled={}\nambient_volume={:.2}\natmosphere={}\nfocus_mode={}\n",
            lang_str,
            fmt_str,
            self.font_size,
            self.animation_enabled,
            self.typing_sounds_enabled,
            self.ambient_volume,
            atm_str,
            self.focus_mode
        );
        let _ = fs::write(dir.join("settings.conf"), body);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_uses_11pt_and_a4() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.font_size, 11);
        assert_eq!(cfg.paper_format, PaperFormat::A4);
        assert!((cfg.ambient_volume - 1.0).abs() < f32::EPSILON);
    }
}
