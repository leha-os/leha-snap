//! Persistent configuration, customizable 9-hotkey parser/formatter, strict validation, and JSON backup/restore.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub const HK_MOD_ALT: u32 = 0x0001;
pub const HK_MOD_CONTROL: u32 = 0x0002;
pub const HK_MOD_SHIFT: u32 = 0x0004;
pub const HK_MOD_WIN: u32 = 0x0008;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HotkeySpec {
    pub modifiers: u32,
    pub vk: u32,
}

impl HotkeySpec {
    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
            return None;
        }
        let mut modifiers = 0u32;
        let mut vk = 0u32;
        for token in trimmed.split('+').map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let up = token.to_ascii_uppercase();
            match up.as_str() {
                "CTRL" | "CONTROL" => modifiers |= HK_MOD_CONTROL,
                "ALT" => modifiers |= HK_MOD_ALT,
                "SHIFT" => modifiers |= HK_MOD_SHIFT,
                "WIN" | "SUPER" => modifiers |= HK_MOD_WIN,
                _ => {
                    vk = parse_vk_token(&up)?;
                }
            }
        }
        if vk == 0 {
            return None;
        }
        Some(Self { modifiers, vk })
    }

    pub fn format_display(self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if (self.modifiers & HK_MOD_CONTROL) != 0 {
            parts.push("Ctrl".to_string());
        }
        if (self.modifiers & HK_MOD_ALT) != 0 {
            parts.push("Alt".to_string());
        }
        if (self.modifiers & HK_MOD_SHIFT) != 0 {
            parts.push("Shift".to_string());
        }
        if (self.modifiers & HK_MOD_WIN) != 0 {
            parts.push("Win".to_string());
        }
        if let Some(key) = vk_to_name(self.vk) {
            parts.push(key);
        }
        parts.join("+")
    }
}

pub fn vk_to_name(vk: u32) -> Option<String> {
    if (0x41..=0x5A).contains(&vk) {
        return Some(((vk as u8) as char).to_string());
    }
    if (0x30..=0x39).contains(&vk) {
        return Some(((vk as u8) as char).to_string());
    }
    if (0x70..=0x7B).contains(&vk) {
        return Some(format!("F{}", vk - 0x70 + 1));
    }
    let name = match vk {
        0x2C => "PrintScreen",
        0x2D => "Insert",
        0x2E => "Delete",
        0x24 => "Home",
        0x23 => "End",
        0x21 => "PageUp",
        0x22 => "PageDown",
        0x20 => "Space",
        0xC0 => "Tilde",
        _ => return None,
    };
    Some(name.to_string())
}

fn parse_vk_token(up: &str) -> Option<u32> {
    if up.len() == 1 {
        let b = up.as_bytes()[0];
        if b.is_ascii_uppercase() || b.is_ascii_digit() {
            return Some(b as u32);
        }
    }
    if let Some(rest) = up.strip_prefix('F') {
        if let Ok(n) = rest.parse::<u32>() {
            if (1..=12).contains(&n) {
                return Some(0x70 + n - 1);
            }
        }
    }
    match up {
        "PRINTSCREEN" | "PRTSC" | "SNAPSHOT" => Some(0x2C),
        "INSERT" | "INS" => Some(0x2D),
        "DELETE" | "DEL" => Some(0x2E),
        "HOME" => Some(0x24),
        "END" => Some(0x23),
        "PAGEUP" | "PGUP" => Some(0x21),
        "PAGEDOWN" | "PGDN" => Some(0x22),
        "SPACE" => Some(0x20),
        "TILDE" => Some(0xC0),
        _ => None,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppConfig {
    pub version: String,
    pub language: String,
    pub default_color_index: usize,
    pub default_stroke_index: usize,
    pub toolbar_scale_pct: u32,
    pub text_size_px: u32,
    pub badge_size_px: u32,
    pub stroke_width_px: u32,
    pub mosaic_block_size: u32,
    pub auto_copy_on_enter: bool,
    pub check_updates_on_startup: bool,
    pub dark_toolbar: bool,
    pub show_magnifier: bool,
    pub batch_paste_files: bool,
    pub start_with_windows: bool,
    pub hide_tray_icon: bool,
    pub show_notifications: bool,
    // Ordered 1..9 hotkeys
    pub hk_region_quick: String,
    pub hk_region_edit: String,
    pub hk_window_quick: String,
    pub hk_window_edit: String,
    pub hk_full_quick: String,
    pub hk_full_edit: String,
    pub hk_scroll_capture: String,
    pub hk_batch_toggle: String,
    pub hk_ocr_region: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: crate::version::APP_VERSION.to_string(),
            language: "vi".to_string(),
            default_color_index: 0,
            default_stroke_index: 1,
            toolbar_scale_pct: 100,
            text_size_px: 22,
            badge_size_px: 16,
            stroke_width_px: 4,
            mosaic_block_size: 12,
            auto_copy_on_enter: true,
            check_updates_on_startup: false,
            dark_toolbar: true,
            show_magnifier: true,
            batch_paste_files: true,
            start_with_windows: true,
            hide_tray_icon: false,
            show_notifications: true,
            hk_region_quick: "Alt+F8".to_string(),
            hk_region_edit: "Ctrl+Alt+F8".to_string(),
            hk_window_quick: "Alt+F7".to_string(),
            hk_window_edit: "Ctrl+Alt+F7".to_string(),
            hk_full_quick: "Alt+F6".to_string(),
            hk_full_edit: "Ctrl+Alt+F6".to_string(),
            hk_scroll_capture: "Alt+F9".to_string(),
            hk_batch_toggle: "Alt+F10".to_string(),
            hk_ocr_region: "Alt+O".to_string(),
        }
    }
}

impl AppConfig {
    pub fn validate(&mut self) {
        if !self.language.eq_ignore_ascii_case("en") && !self.language.eq_ignore_ascii_case("vi") {
            self.language = "vi".to_string();
        } else {
            self.language = self.language.to_ascii_lowercase();
        }
        if self.default_color_index > 6 {
            self.default_color_index = 0;
        }
        if self.default_stroke_index > 2 {
            self.default_stroke_index = 1;
        }
        self.toolbar_scale_pct = self.toolbar_scale_pct.clamp(70, 160);
        self.text_size_px = self.text_size_px.clamp(12, 72);
        self.badge_size_px = self.badge_size_px.clamp(10, 42);
        self.stroke_width_px = self.stroke_width_px.clamp(1, 20);
        self.mosaic_block_size = self.mosaic_block_size.clamp(4, 48);

        if self.version.trim().is_empty() {
            self.version = crate::version::APP_VERSION.to_string();
        }
        normalize_hotkey_field(&mut self.hk_region_quick);
        normalize_hotkey_field(&mut self.hk_region_edit);
        normalize_hotkey_field(&mut self.hk_window_quick);
        normalize_hotkey_field(&mut self.hk_window_edit);
        normalize_hotkey_field(&mut self.hk_full_quick);
        normalize_hotkey_field(&mut self.hk_full_edit);
        normalize_hotkey_field(&mut self.hk_scroll_capture);
        normalize_hotkey_field(&mut self.hk_batch_toggle);
        normalize_hotkey_field(&mut self.hk_ocr_region);
    }

    pub fn config_path() -> PathBuf {
        if let Ok(appdata) = env::var("APPDATA") {
            return PathBuf::from(appdata).join("LEHA-Snap").join("settings.json");
        }
        if let Ok(home) = env::var("HOME") {
            return PathBuf::from(home)
                .join(".config")
                .join("leha-snap")
                .join("settings.json");
        }
        PathBuf::from("leha-snap-settings.json")
    }

    pub fn load_default() -> Self {
        let path = Self::config_path();
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(mut cfg) = Self::from_json(&content) {
                cfg.validate();
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save_default(&self) -> Result<(), String> {
        let path = Self::config_path();
        self.export_backup(&path)
    }

    pub fn export_backup(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create settings directory: {}", e))?;
            }
        }
        let mut copy = self.clone();
        copy.validate();
        let json = copy.to_json();
        fs::write(path, json).map_err(|e| format!("Failed to write settings file: {}", e))
    }

    pub fn import_backup(path: &Path) -> Result<Self, String> {
        let raw = fs::read_to_string(path)
            .map_err(|e| format!("Failed to read settings backup: {}", e))?;
        let mut cfg = Self::from_json(&raw)?;
        cfg.validate();
        Ok(cfg)
    }

    pub fn to_json(&self) -> String {
        format!(
            "{{\n  \"app\": \"{}\",\n  \"version\": \"{}\",\n  \"language\": \"{}\",\n  \"default_color_index\": {},\n  \"default_stroke_index\": {},\n  \"toolbar_scale_pct\": {},\n  \"text_size_px\": {},\n  \"badge_size_px\": {},\n  \"stroke_width_px\": {},\n  \"mosaic_block_size\": {},\n  \"auto_copy_on_enter\": {},\n  \"check_updates_on_startup\": {},\n  \"dark_toolbar\": {},\n  \"show_magnifier\": {},\n  \"batch_paste_files\": {},\n  \"start_with_windows\": {},\n  \"hide_tray_icon\": {},\n  \"show_notifications\": {},\n  \"hk_region_quick\": \"{}\",\n  \"hk_region_edit\": \"{}\",\n  \"hk_window_quick\": \"{}\",\n  \"hk_window_edit\": \"{}\",\n  \"hk_full_quick\": \"{}\",\n  \"hk_full_edit\": \"{}\",\n  \"hk_scroll_capture\": \"{}\",\n  \"hk_batch_toggle\": \"{}\",\n  \"hk_ocr_region\": \"{}\"\n}}\n",
            escape_json(crate::version::APP_NAME),
            escape_json(&self.version),
            escape_json(&self.language),
            self.default_color_index,
            self.default_stroke_index,
            self.toolbar_scale_pct,
            self.text_size_px,
            self.badge_size_px,
            self.stroke_width_px,
            self.mosaic_block_size,
            self.auto_copy_on_enter,
            self.check_updates_on_startup,
            self.dark_toolbar,
            self.show_magnifier,
            self.batch_paste_files,
            self.start_with_windows,
            self.hide_tray_icon,
            self.show_notifications,
            escape_json(&self.hk_region_quick),
            escape_json(&self.hk_region_edit),
            escape_json(&self.hk_window_quick),
            escape_json(&self.hk_window_edit),
            escape_json(&self.hk_full_quick),
            escape_json(&self.hk_full_edit),
            escape_json(&self.hk_scroll_capture),
            escape_json(&self.hk_batch_toggle),
            escape_json(&self.hk_ocr_region)
        )
    }

    pub fn from_json(input: &str) -> Result<Self, String> {
        let trimmed = input.trim();
        if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
            return Err("Invalid settings JSON object".to_string());
        }

        let mut cfg = Self::default();
        if let Some(v) = extract_json_string(trimmed, "language") {
            cfg.language = v;
        }
        if let Some(v) = extract_json_usize(trimmed, "default_color_index") {
            cfg.default_color_index = v;
        }
        if let Some(v) = extract_json_usize(trimmed, "default_stroke_index") {
            cfg.default_stroke_index = v;
        }
        if let Some(v) = extract_json_usize(trimmed, "toolbar_scale_pct") {
            cfg.toolbar_scale_pct = v as u32;
        }
        if let Some(v) = extract_json_usize(trimmed, "text_size_px") {
            cfg.text_size_px = v as u32;
        }
        if let Some(v) = extract_json_usize(trimmed, "badge_size_px") {
            cfg.badge_size_px = v as u32;
        }
        if let Some(v) = extract_json_usize(trimmed, "stroke_width_px") {
            cfg.stroke_width_px = v as u32;
        }
        if let Some(v) = extract_json_usize(trimmed, "mosaic_block_size") {
            cfg.mosaic_block_size = v as u32;
        }
        if let Some(v) = extract_json_bool(trimmed, "auto_copy_on_enter") {
            cfg.auto_copy_on_enter = v;
        }
        if let Some(v) = extract_json_bool(trimmed, "check_updates_on_startup") {
            cfg.check_updates_on_startup = v;
        }
        if let Some(v) = extract_json_bool(trimmed, "dark_toolbar") {
            cfg.dark_toolbar = v;
        }
        if let Some(v) = extract_json_bool(trimmed, "show_magnifier") {
            cfg.show_magnifier = v;
        }
        if let Some(v) = extract_json_bool(trimmed, "batch_paste_files") {
            cfg.batch_paste_files = v;
        }
        if let Some(v) = extract_json_bool(trimmed, "start_with_windows") {
            cfg.start_with_windows = v;
        }
        if let Some(v) = extract_json_bool(trimmed, "hide_tray_icon") {
            cfg.hide_tray_icon = v;
        }
        if let Some(v) = extract_json_bool(trimmed, "show_notifications") {
            cfg.show_notifications = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_region_quick") {
            cfg.hk_region_quick = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_region_edit") {
            cfg.hk_region_edit = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_window_quick") {
            cfg.hk_window_quick = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_window_edit") {
            cfg.hk_window_edit = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_full_quick") {
            cfg.hk_full_quick = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_full_edit") {
            cfg.hk_full_edit = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_scroll_capture") {
            cfg.hk_scroll_capture = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_batch_toggle") {
            cfg.hk_batch_toggle = v;
        }
        if let Some(v) = extract_json_string(trimmed, "hk_ocr_region") {
            cfg.hk_ocr_region = v;
        }
        cfg.validate();
        Ok(cfg)
    }
}

fn normalize_hotkey_field(s: &mut String) {
    if let Some(spec) = HotkeySpec::parse(s) {
        *s = spec.format_display();
    } else {
        s.clear();
    }
}

fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(c),
        }
    }
    out
}

fn find_json_value<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let idx = json.find(&needle)?;
    let rest = &json[idx + needle.len()..];
    let colon = rest.find(':')?;
    Some(rest[colon + 1..].trim_start())
}

fn extract_json_usize(json: &str, key: &str) -> Option<usize> {
    let rest = find_json_value(json, key)?;
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    if digits.is_empty() {
        return None;
    }
    digits.parse::<usize>().ok()
}

fn extract_json_bool(json: &str, key: &str) -> Option<bool> {
    let rest = find_json_value(json, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let rest = find_json_value(json, key)?;
    if !rest.starts_with('"') {
        return None;
    }
    let mut out = String::new();
    let mut chars = rest[1..].chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next()? {
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'n' => out.push('\n'),
                'r' => out.push('\r'),
                't' => out.push('\t'),
                other => out.push(other),
            },
            '"' => return Some(out),
            _ => out.push(c),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_custom_hotkeys_and_roundtrips_config() {
        let hk = HotkeySpec::parse("ctrl + alt + F8").expect("valid hotkey");
        assert_eq!(hk.modifiers, HK_MOD_CONTROL | HK_MOD_ALT);
        assert_eq!(hk.vk, 0x77);
        assert_eq!(hk.format_display(), "Ctrl+Alt+F8");

        let mut cfg = AppConfig {
            version: "1.3.0".to_string(),
            language: "EN".to_string(),
            default_color_index: 99,
            default_stroke_index: 2,
            toolbar_scale_pct: 220,
            text_size_px: 99,
            badge_size_px: 4,
            stroke_width_px: 0,
            mosaic_block_size: 2,
            auto_copy_on_enter: false,
            check_updates_on_startup: true,
            dark_toolbar: true,
            show_magnifier: false,
            batch_paste_files: false,
            start_with_windows: true,
            hide_tray_icon: true,
            show_notifications: false,
            hk_region_quick: "Alt+F8".to_string(),
            hk_region_edit: "Ctrl+Alt+F8".to_string(),
            hk_window_quick: "Alt+F7".to_string(),
            hk_window_edit: "Ctrl+Alt+F7".to_string(),
            hk_full_quick: "Alt+F6".to_string(),
            hk_full_edit: "Ctrl+Alt+F6".to_string(),
            hk_scroll_capture: "Alt+F9".to_string(),
            hk_batch_toggle: "Alt+F10".to_string(),
            hk_ocr_region: "Alt+O".to_string(),
        };
        cfg.validate();
        assert_eq!(cfg.language, "en");
        assert_eq!(cfg.default_color_index, 0);
        assert_eq!(cfg.toolbar_scale_pct, 160);
        assert_eq!(cfg.text_size_px, 72);
        assert_eq!(cfg.badge_size_px, 10);
        assert_eq!(cfg.stroke_width_px, 1);
        assert_eq!(cfg.mosaic_block_size, 4);

        let json = cfg.to_json();
        let parsed = AppConfig::from_json(&json).expect("valid json");
        assert_eq!(parsed, cfg);
    }
}
