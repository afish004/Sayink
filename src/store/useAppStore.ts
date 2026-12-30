import { create } from "zustand";
import {
  AppConfig,
  AudioDevice,
  DEFAULT_CONFIG,
  DownloadProgress,
  EngineEvent,
  HistoryItem,
  ModelInfo,
  OllamaModelInfo,
  PromptOptimizeResult,
  VoicePhase,
} from "../types/protocol";
import { tactileSound } from "../utils/tactileSound";

interface AppStore {
  config: AppConfig;
  connected: boolean;
  phase: VoicePhase;
  recordingMode: "ptt" | "continuous" | "prompt";
  energy: number;
  spectrum: number[];
  partialText: string;
  finalText: string;
  utteranceId: number;
  lastPasted: boolean;
  lastGameBlocked: boolean;
  asrMs: number;
  translationText: string;
  translationDirection: string;
  translationMs: number;
  // Prompt Coach floating feedback
  lastMode: "dictation" | "prompt";
  promptRawText: string;
  promptTip: string;
  promptTags: string[];
  promptMs: number;
  promptModel: string;
  // Studio Prompt Optimizer state
  ollamaModels: OllamaModelInfo[];
  studioOptimizing: boolean;
  studioResult: PromptOptimizeResult | null;

  memoryMb: number;
  models: ModelInfo[];
  downloads: Record<string, DownloadProgress>;
  devices: AudioDevice[];
  history: HistoryItem[];
  lastError: string | null;

  setConfig: (cfg: AppConfig) => void;
  setConnected: (ok: boolean) => void;
  setHistory: (items: HistoryItem[]) => void;
  setStudioOptimizing: (busy: boolean) => void;
  dismissCommitted: () => void;
  handleEngineEvent: (ev: EngineEvent) => void;
}

export const useAppStore = create<AppStore>((set, get) => ({
  config: DEFAULT_CONFIG,
  connected: false,
  phase: "idle",
  recordingMode: "ptt",
  energy: 0,
  spectrum: new Array(16).fill(0.05),
  partialText: "",
  finalText: "",
  utteranceId: 0,
  lastPasted: false,
  lastGameBlocked: false,
  asrMs: 0,
  translationText: "",
  translationDirection: "zh-en",
  translationMs: 0,
  lastMode: "dictation",
  promptRawText: "",
  promptTip: "",
  promptTags: [],
  promptMs: 0,
  promptModel: "",
  ollamaModels: [],
  studioOptimizing: false,
  studioResult: null,
  memoryMb: 0,
  models: [],
  downloads: {},
  devices: [],
  history: [],
  lastError: null,

  setConfig: (cfg) => {
    tactileSound.enabled = cfg.sound_enabled;
    set({ config: cfg });
  },

  setConnected: (ok) => set({ connected: ok }),

  setHistory: (items) => set({ history: items }),

  setStudioOptimizing: (busy) => set({ studioOptimizing: busy }),

  dismissCommitted: () =>
    set({
      phase: "idle",
      partialText: "",
      translationText: "",
      promptTip: "",
      promptTags: [],
    }),

  handleEngineEvent: (ev) => {
    switch (ev.type) {
      case "engine_ready":
        set({
          connected: true,
          memoryMb: Number(ev.memory_mb ?? 0),
          models: (ev.models as ModelInfo[]) ?? [],
          devices: (ev.devices as AudioDevice[]) ?? [],
          ollamaModels: (ev.ollama_models as OllamaModelInfo[]) ?? [],
        });
        break;

      case "ollama_models":
        set({ ollamaModels: (ev.items as OllamaModelInfo[]) ?? [] });
        break;

      case "prompt_optimized": {
        tactileSound.chime();
        set({
          studioOptimizing: false,
          studioResult: {
            original: String(ev.original ?? ""),
            optimized: String(ev.optimized ?? ""),
            tip: String(ev.tip ?? ""),
            tags: (ev.tags as string[]) ?? [],
            style: String(ev.style ?? "general"),
            model: String(ev.model ?? ""),
            ms: Number(ev.ms ?? 0),
            fallback: Boolean(ev.fallback),
          },
        });
        break;
      }

      case "models_ready":
        set({
          memoryMb: Number(ev.memory_mb ?? get().memoryMb),
          models: (ev.models as ModelInfo[]) ?? get().models,
        });
        break;

      case "download_progress": {
        const dp = ev as unknown as DownloadProgress;
        set((s) => ({
          downloads: { ...s.downloads, [dp.id]: dp },
        }));
        break;
      }

      case "engine_stats":
        set({ memoryMb: Number(ev.memory_mb ?? get().memoryMb) });
        break;

      case "devices":
        set({ devices: (ev.items as AudioDevice[]) ?? [] });
        break;

      case "state": {
        const val = String(ev.value ?? "idle") as VoicePhase;
        if (val === "listening") {
          tactileSound.drop(1.18);
          set({
            phase: "listening",
            recordingMode: (ev.mode as "ptt" | "continuous" | "prompt") ?? "ptt",
            partialText: "",
            translationText: "",
            promptTip: "",
            promptTags: [],
            promptRawText: "",
            lastError: null,
          });
        } else if (val === "polishing") {
          set({ phase: "polishing" });
        } else if (val === "optimizing") {
          set({
            phase: "optimizing",
            partialText: String(ev.raw_text ?? get().partialText),
          });
        } else if (val === "idle") {
          set({ phase: "idle", energy: 0 });
        }
        break;
      }

      case "audio_level":
        set({
          energy: Number(ev.energy ?? 0),
          spectrum: (ev.spectrum as number[]) ?? get().spectrum,
        });
        break;

      case "partial_text":
        set({ partialText: String(ev.text ?? "") });
        break;

      case "final_text": {
        const id = Number(ev.id ?? Date.now());
        const text = String(ev.text ?? "");
        const lang = String(ev.lang ?? "zh");
        const asrMs = Number(ev.asr_ms ?? 0);
        const pasted = Boolean(ev.pasted);
        const gameBlocked = Boolean(ev.game_blocked);
        const isPrompt = ev.mode === "prompt";
        tactileSound.chime();
        set((s) => ({
          phase: s.phase === "listening" ? "listening" : "committed",
          utteranceId: id,
          finalText: text,
          partialText: text,
          asrMs,
          lastPasted: pasted,
          lastGameBlocked: gameBlocked,
          lastMode: isPrompt ? "prompt" : "dictation",
          promptRawText: isPrompt ? String(ev.raw_text ?? "") : "",
          promptTip: isPrompt ? String(ev.prompt_tip ?? "") : "",
          promptTags: isPrompt ? ((ev.prompt_tags as string[]) ?? []) : [],
          promptMs: isPrompt ? Number(ev.prompt_ms ?? 0) : 0,
          promptModel: isPrompt ? String(ev.prompt_model ?? "") : "",
          energy: 0,
          history: [
            {
              id,
              text,
              lang: isPrompt ? "prompt" : lang,
              asr_ms: asrMs,
              translation: isPrompt ? String(ev.prompt_tip ?? "") || null : null,
              translate_ms: isPrompt ? Number(ev.prompt_ms ?? 0) : null,
              pasted,
              timestamp: Math.floor(Date.now() / 1000),
            },
            ...s.history,
          ].slice(0, 80),
        }));
        break;
      }

      case "translation": {
        const id = Number(ev.id ?? 0);
        const trText = String(ev.text ?? "");
        const dir = String(ev.direction ?? "zh-en");
        const ms = Number(ev.ms ?? 0);
        set((s) => ({
          translationText: id === s.utteranceId || !s.utteranceId ? trText : s.translationText,
          translationDirection: dir,
          translationMs: ms,
          history: s.history.map((item) =>
            item.id === id ? { ...item, translation: trText, translate_ms: ms } : item
          ),
        }));
        break;
      }

      case "error":
        set({ lastError: String(ev.message ?? "Unknown error"), studioOptimizing: false });
        break;
    }
  },
}));
