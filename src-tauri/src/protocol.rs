use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: u64,
    pub text: String,
    pub lang: String,
    pub asr_ms: u64,
    pub translation: Option<String>,
    pub translate_ms: Option<u64>,
    pub pasted: bool,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum HotkeyEvent {
    PttDown,
    PttUp,
    PromptPttDown,
    PromptPttUp,
    ToggleContinuous,
    ToggleClickThrough,
}
