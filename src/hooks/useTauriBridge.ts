import { useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useAppStore } from "../store/useAppStore";
import { AppConfig, EngineEvent, HistoryItem } from "../types/protocol";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function saveConfigToHost(patch: Partial<AppConfig>): Promise<void> {
  const current = useAppStore.getState().config;
  const next: AppConfig = { ...current, ...patch };
  useAppStore.getState().setConfig(next);
  if (isTauriRuntime()) {
    await invoke("save_config", { cfg: next });
  }
}

export async function copyTextNoFocus(text: string): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("copy_to_clipboard", { text });
  } else if (navigator.clipboard) {
    await navigator.clipboard.writeText(text);
  }
}

export async function openSettingsWindow(): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("open_settings");
  }
}

export async function sendEngineCommand(payload: Record<string, unknown>): Promise<void> {
  if (isTauriRuntime()) {
    await invoke("engine_command", { payload });
  }
}

export async function startWindowDrag(): Promise<void> {
  if (isTauriRuntime()) {
    try {
      await getCurrentWindow().startDragging();
    } catch {
      // Ignore if click-through active
    }
  }
}

export async function clearHostHistory(): Promise<void> {
  useAppStore.getState().setHistory([]);
  if (isTauriRuntime()) {
    await invoke("clear_history");
  }
}

export function useTauriBridge(): void {
  const setConfig = useAppStore((s) => s.setConfig);
  const setConnected = useAppStore((s) => s.setConnected);
  const setHistory = useAppStore((s) => s.setHistory);
  const handleEngineEvent = useAppStore((s) => s.handleEngineEvent);

  useEffect(() => {
    if (!isTauriRuntime()) return;

    let unlistenConfig: (() => void) | undefined;
    let unlistenEngine: (() => void) | undefined;
    let unlistenConn: (() => void) | undefined;

    (async () => {
      try {
        const cfg = await invoke<AppConfig>("get_config");
        setConfig(cfg);
      } catch {
        // fallback to default
      }
      try {
        const hist = await invoke<HistoryItem[]>("get_history");
        setHistory(hist);
      } catch {
        // ignore
      }

      unlistenConfig = await listen<AppConfig>("config-updated", (e) => {
        setConfig(e.payload);
      });
      unlistenEngine = await listen<EngineEvent>("engine-event", (e) => {
        handleEngineEvent(e.payload);
      });
      unlistenConn = await listen<boolean>("engine-connected", (e) => {
        setConnected(e.payload);
      });
    })();

    return () => {
      unlistenConfig?.();
      unlistenEngine?.();
      unlistenConn?.();
    };
  }, [setConfig, setConnected, setHistory, handleEngineEvent]);
}
