//! Pure brightness calculation, overlay alpha mapping, and persistent config.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::i18n::Lang;

pub const MIN_BRIGHTNESS: u8 = 0;
pub const MAX_BRIGHTNESS: u8 = 100;
pub const DEFAULT_BRIGHTNESS: u8 = 100;
pub const DEFAULT_NIGHT_BRIGHTNESS: u8 = 40;
pub const BRIGHTNESS_STEP: i16 = 10;
pub const NIGHT_BRIGHTNESS_STEP: i16 = 1;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppConfig {
    pub levels: BTreeMap<String, u8>,
    pub lang: Option<Lang>,
    pub sync_all: bool,
    pub night_brightness: u8,
    pub last_update_check_ts: u64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            levels: BTreeMap::new(),
            lang: None,
            sync_all: false,
            night_brightness: DEFAULT_NIGHT_BRIGHTNESS,
            last_update_check_ts: 0,
        }
    }
}

/// Clamps brightness percentage into `[0, 100]`.
pub fn clamp_brightness(value: i16) -> u8 {
    value.clamp(MIN_BRIGHTNESS as i16, MAX_BRIGHTNESS as i16) as u8
}

/// Adjusts brightness by `delta` (e.g. +10 or -10), clamped to `[0, 100]`.
pub fn step_brightness(current: u8, delta: i16) -> u8 {
    clamp_brightness(current as i16 + delta)
}

/// Adjusts configurable night-mode brightness by `delta` (e.g. +1 or -1), clamped to `[0, 100]`.
pub fn step_night_brightness(current: u8, delta: i16) -> u8 {
    clamp_brightness(current as i16 + delta)
}

/// Converts brightness percentage (`0..=100`) into black overlay alpha (`0..=255`).
/// `100%` -> `0` (fully transparent, overlay hidden), `0%` -> `255` (full darkness).
pub fn brightness_to_overlay_alpha(brightness: u8) -> u8 {
    let clamped = clamp_brightness(brightness as i16);
    let darkness = (MAX_BRIGHTNESS - clamped) as u16;
    ((darkness * 255) / 100) as u8
}

/// Toggles between normal (`100%`) and configurable night mode (`night_level`, `0..=100`).
pub fn toggle_night_mode(current: u8, night_level: u8) -> u8 {
    let target = clamp_brightness(night_level as i16);
    if current < MAX_BRIGHTNESS && current <= target.saturating_add(5) {
        MAX_BRIGHTNESS
    } else {
        target
    }
}

/// Cycles the active monitor index by `delta` (`-1` or `+1`) with wrap-around.
pub fn cycle_monitor_index(current: usize, count: usize, delta: isize) -> usize {
    if count == 0 {
        return 0;
    }
    let cur = (current % count) as isize;
    (cur + delta).rem_euclid(count as isize) as usize
}

pub fn config_file_path() -> Option<PathBuf> {
    env::var("APPDATA")
        .ok()
        .map(|dir| PathBuf::from(dir).join("multi-monitor-tray-dimmer").join("config.ini"))
}

pub fn parse_config(raw: &str) -> AppConfig {
    let mut cfg = AppConfig::default();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, val)) = trimmed.split_once('=') {
            let k = key.trim();
            let v = val.trim();
            if k.eq_ignore_ascii_case("lang") {
                cfg.lang = Lang::from_code(v);
            } else if k.eq_ignore_ascii_case("sync") {
                cfg.sync_all = matches!(v.to_ascii_lowercase().as_str(), "1" | "true" | "yes" | "on");
            } else if k.eq_ignore_ascii_case("night") {
                if let Ok(pct) = v.parse::<i16>() {
                    cfg.night_brightness = clamp_brightness(pct);
                }
            } else if k.eq_ignore_ascii_case("last_update_check") {
                if let Ok(ts) = v.parse::<u64>() {
                    cfg.last_update_check_ts = ts;
                }
            } else if let Ok(pct) = v.parse::<i16>() {
                cfg.levels.insert(k.to_string(), clamp_brightness(pct));
            }
        }
    }
    cfg
}

pub fn serialize_config(cfg: &AppConfig) -> String {
    let mut out = String::new();
    if let Some(lang) = cfg.lang {
        out.push_str(&format!("lang={}\n", lang.as_code()));
    }
    out.push_str(&format!("sync={}\n", if cfg.sync_all { 1 } else { 0 }));
    out.push_str(&format!("night={}\n", clamp_brightness(cfg.night_brightness as i16)));
    out.push_str(&format!("last_update_check={}\n", cfg.last_update_check_ts));
    for (k, v) in &cfg.levels {
        out.push_str(&format!("{k}={}\n", clamp_brightness(*v as i16)));
    }
    out
}

pub fn load_config(path: &Path) -> AppConfig {
    fs::read_to_string(path)
        .map(|s| parse_config(&s))
        .unwrap_or_default()
}

pub fn save_config(path: &Path, cfg: &AppConfig) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, serialize_config(cfg));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_and_steps_brightness() {
        assert_eq!(clamp_brightness(150), 100);
        assert_eq!(clamp_brightness(-5), 0);
        assert_eq!(clamp_brightness(5), 5);
        assert_eq!(step_brightness(100, -10), 90);
        assert_eq!(step_brightness(5, -10), 0);
        assert_eq!(step_brightness(95, 10), 100);
        assert_eq!(step_night_brightness(15, -1), 14);
        assert_eq!(step_night_brightness(0, -1), 0);
        assert_eq!(step_night_brightness(100, 1), 100);
    }

    #[test]
    fn maps_brightness_to_overlay_alpha() {
        assert_eq!(brightness_to_overlay_alpha(100), 0);
        assert_eq!(brightness_to_overlay_alpha(60), 102);
        assert_eq!(brightness_to_overlay_alpha(20), 204);
        assert_eq!(brightness_to_overlay_alpha(10), 229);
        assert_eq!(brightness_to_overlay_alpha(0), 255);
    }

    #[test]
    fn toggles_night_mode_cleanly() {
        assert_eq!(toggle_night_mode(100, 40), 40);
        assert_eq!(toggle_night_mode(40, 40), 100);
        assert_eq!(toggle_night_mode(30, 40), 100);
        assert_eq!(toggle_night_mode(100, 12), 12);
        assert_eq!(toggle_night_mode(12, 12), 100);
        assert_eq!(toggle_night_mode(100, 0), 0);
        assert_eq!(toggle_night_mode(0, 0), 100);
    }

    #[test]
    fn cycles_monitor_index_with_wraparound() {
        assert_eq!(cycle_monitor_index(0, 0, 1), 0);
        assert_eq!(cycle_monitor_index(0, 1, 1), 0);
        assert_eq!(cycle_monitor_index(0, 3, 1), 1);
        assert_eq!(cycle_monitor_index(2, 3, 1), 0);
        assert_eq!(cycle_monitor_index(0, 3, -1), 2);
        assert_eq!(cycle_monitor_index(1, 3, -1), 0);
    }

    #[test]
    fn roundtrips_monitor_config_and_lang() {
        let mut cfg = AppConfig::default();
        assert_eq!(cfg.night_brightness, 40);
        cfg.lang = Some(Lang::En);
        cfg.sync_all = true;
        cfg.night_brightness = 15;
        cfg.last_update_check_ts = 1_700_000_000;
        cfg.levels.insert("DISPLAY1".to_string(), 70);
        cfg.levels.insert("DISPLAY2".to_string(), 8);
        let serialized = serialize_config(&cfg);
        let parsed = parse_config(&serialized);
        assert_eq!(parsed.lang, Some(Lang::En));
        assert!(parsed.sync_all);
        assert_eq!(parsed.night_brightness, 15);
        assert_eq!(parsed.last_update_check_ts, 1_700_000_000);
        assert_eq!(parsed.levels.get("DISPLAY1"), Some(&70));
        assert_eq!(parsed.levels.get("DISPLAY2"), Some(&8));
    }
}
