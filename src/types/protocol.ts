export type SkinId = "moonstone" | "stark";
export type PaletteId = "moonstone" | "champagne" | "celadon" | "blackopal";
export type MemoryTier = "full_power" | "lite";
export type IdleMode = "peek" | "hidden";
export type TranslationDirection = "auto" | "zh-en" | "en-zh";
export type VoicePhase = "idle" | "listening" | "polishing" | "optimizing" | "committed";
export type PromptStyle = "general" | "coding" | "design" | "writing";
export type PromptProvider = "ollama" | "openai_compat";

export interface OllamaModelInfo {
  name: string;
  size_gb: number;
}

export interface PromptOptimizeResult {
  original: string;
  optimized: string;
  tip: string;
  tags: string[];
  style: string;
  model: string;
  ms: number;
  fallback?: boolean;
}

export interface AppConfig {
  skin: SkinId;
  palette: PaletteId;
  eyes_enabled: boolean;
  sound_enabled: boolean;
  idle_mode: IdleMode;
  ptt_hotkey: string;
  memory_tier: MemoryTier;
  enable_translation: boolean;
  translation_direction: TranslationDirection;
  en_card_duration_ms: number;
  game_guard_enabled: boolean;
  game_processes: string[];
  click_through: boolean;
  overlay_opacity: number;
  input_device: number | null;
  prompt_provider: PromptProvider;
  prompt_ollama_url: string;
  prompt_model: string;
  prompt_style: PromptStyle;
  prompt_api_base: string;
  prompt_api_key: string;
}

export const DEFAULT_CONFIG: AppConfig = {
  skin: "moonstone",
  palette: "moonstone",
  eyes_enabled: true,
  sound_enabled: true,
  idle_mode: "peek",
  ptt_hotkey: "RightAlt",
  memory_tier: "lite",
  enable_translation: false,
  translation_direction: "auto",
  en_card_duration_ms: 3200,
  game_guard_enabled: false,
  game_processes: [
    "valorant-win64-shipping.exe",
    "cs2.exe",
    "r5apex.exe",
    "league of legends.exe",
    "yuanshen.exe",
    "genshinimpact.exe",
    "overwatch.exe",
    "tslgame.exe",
  ],
  click_through: false,
  overlay_opacity: 1.0,
  input_device: null,
  prompt_provider: "ollama",
  prompt_ollama_url: "http://127.0.0.1:11434",
  prompt_model: "qwen2.5:3b",
  prompt_style: "general",
  prompt_api_base: "",
  prompt_api_key: "",
};

export interface ModelInfo {
  id: string;
  name: string;
  size_mb: number;
  installed: boolean;
}

export interface DownloadProgress {
  id: string;
  name: string;
  status: "downloading" | "extracting" | "ready";
  percent: number;
  done_mb?: number;
  total_mb?: number;
}

export interface AudioDevice {
  id: number;
  name: string;
  sample_rate: number;
  is_default: boolean;
}

export interface HistoryItem {
  id: number;
  text: string;
  lang: string;
  asr_ms: number;
  translation: string | null;
  translate_ms: number | null;
  pasted: boolean;
  timestamp: number;
}

export interface EngineEvent {
  type: string;
  [key: string]: unknown;
}
