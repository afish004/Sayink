use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub skin: String,                  // "moonstone" | "stark"
    pub palette: String,               // "moonstone" | "champagne" | "celadon" | "blackopal"
    pub eyes_enabled: bool,
    pub sound_enabled: bool,
    pub idle_mode: String,             // "peek" | "hidden"
    pub ptt_hotkey: String,            // "RightAlt" | "F2" | "RightCtrl" | "CapsLock"
    pub memory_tier: String,           // "full_power" | "lite"
    pub enable_translation: bool,
    pub translation_direction: String, // "auto" | "zh-en" | "en-zh"
    pub en_card_duration_ms: u64,
    pub game_guard_enabled: bool,
    pub game_processes: Vec<String>,
    pub click_through: bool,
    pub overlay_opacity: f32,
    pub overlay_x: Option<i32>,
    pub overlay_y: Option<i32>,
    pub input_device: Option<i32>,
    pub prompt_provider: String,       // "ollama" | "openai_compat"
    pub prompt_ollama_url: String,
    pub prompt_model: String,          // default "qwen2.5:3b"
    pub prompt_style: String,          // "general" | "coding" | "design" | "writing"
    pub prompt_api_base: String,
    pub prompt_api_key: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            skin: "moonstone".to_string(),
            palette: "moonstone".to_string(),
            eyes_enabled: true,
            sound_enabled: true,
            idle_mode: "peek".to_string(),
            ptt_hotkey: if cfg!(target_os = "macos") {
                "RightCommand".to_string()
            } else {
                "RightAlt".to_string()
            },
            memory_tier: "lite".to_string(),
            enable_translation: false,
            translation_direction: "auto".to_string(),
            en_card_duration_ms: 3200,
            game_guard_enabled: false,
            game_processes: vec![
                "valorant-win64-shipping.exe".to_string(),
                "cs2.exe".to_string(),
                "csgo.exe".to_string(),
                "r5apex.exe".to_string(),
                "league of legends.exe".to_string(),
                "yuanshen.exe".to_string(),
                "genshinimpact.exe".to_string(),
                "starrail.exe".to_string(),
                "client-win64-shipping.exe".to_string(),
                "deltaforceclient-win64-shipping.exe".to_string(),
                "narakabladepoint.exe".to_string(),
                "dota2.exe".to_string(),
                "overwatch.exe".to_string(),
                "tslgame.exe".to_string(),
                "b1-win64-shipping.exe".to_string(),
                "eldenring.exe".to_string(),
                "cyberpunk2077.exe".to_string(),
            ],
            click_through: false,
            overlay_opacity: 1.0,
            overlay_x: None,
            overlay_y: None,
            input_device: None,
            prompt_provider: "ollama".to_string(),
            prompt_ollama_url: "http://127.0.0.1:11434".to_string(),
            prompt_model: "qwen2.5:3b".to_string(),
            prompt_style: "general".to_string(),
            prompt_api_base: String::new(),
            prompt_api_key: String::new(),
        }
    }
}

impl AppConfig {
    pub fn load(path: &PathBuf) -> Self {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(cfg) = serde_json::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self, path: &PathBuf) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let raw = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        fs::write(path, raw).map_err(|e| e.to_string())
    }
}

pub fn resolve_user_file(filename: &str) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(filename);
            if candidate.exists() {
                return candidate;
            }
            let dir_str = dir.to_string_lossy();
            let in_mac_bundle = cfg!(target_os = "macos") && dir_str.contains(".app/Contents/");
            let in_prog_files =
                cfg!(target_os = "windows") && dir_str.to_ascii_lowercase().contains("program files");
            if !in_mac_bundle && !in_prog_files {
                return candidate;
            }
        }
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        let dir = PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Sayink");
        let _ = fs::create_dir_all(&dir);
        return dir.join(filename);
    }
    #[cfg(target_os = "windows")]
    if let Some(appdata) = std::env::var_os("APPDATA") {
        let dir = PathBuf::from(appdata).join("Sayink");
        let _ = fs::create_dir_all(&dir);
        return dir.join(filename);
    }
    PathBuf::from(filename)
}

pub fn matches_game_process(proc_name: &str, list: &[String]) -> bool {
    let low = proc_name.trim().to_ascii_lowercase();
    if low.is_empty() {
        return false;
    }
    list.iter().any(|item| item.trim().to_ascii_lowercase() == low)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_roundtrip() {
        let cfg = AppConfig::default();
        let json = serde_json::to_string(&cfg).unwrap();
        let parsed: AppConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.skin, "moonstone");
        assert_eq!(parsed.memory_tier, "lite");
        assert!(!parsed.enable_translation);
        assert!(!parsed.game_guard_enabled);
    }

    #[test]
    fn game_guard_matching_is_case_insensitive() {
        let cfg = AppConfig::default();
        assert!(matches_game_process(
            "VALORANT-Win64-Shipping.exe",
            &cfg.game_processes
        ));
        assert!(matches_game_process("CS2.EXE", &cfg.game_processes));
        assert!(!matches_game_process("Code.exe", &cfg.game_processes));
    }
}
