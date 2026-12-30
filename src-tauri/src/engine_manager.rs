use crate::asr::{self, SenseVoiceEngine};
use crate::audio::{self, AudioRecorder};
use crate::config::{matches_game_process, AppConfig};
use crate::platform;
use crate::polish::polish_spoken_text;
use crate::protocol::HistoryItem;
use crate::translator;
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tokio::sync::mpsc::{self, UnboundedSender};

pub struct EngineManager {
    pub cmd_tx: UnboundedSender<Value>,
}

impl EngineManager {
    pub fn start(
        app: AppHandle,
        config: Arc<Mutex<AppConfig>>,
        history: Arc<Mutex<Vec<HistoryItem>>>,
    ) -> Self {
        let (cmd_tx, mut cmd_rx) = mpsc::unbounded_channel::<Value>();

        let recorder = Arc::new(AudioRecorder::new());
        let asr_engine: Arc<Mutex<Option<SenseVoiceEngine>>> = Arc::new(Mutex::new(None));

        // 1. Load offline SenseVoice-Small int8 engine directly in-process (zero Python, <1s cold start!)
        // Keep model weights hot in OS page cache (do NOT force-evict working set every 20s, which caused 88k+ page faults per utterance!).
        let asr_init = asr_engine.clone();
        let app_init = app.clone();
        let cfg_init = config.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let root = asr::locate_app_root();
            match SenseVoiceEngine::load(&root) {
                Ok(engine) => {
                    *asr_init.lock().unwrap() = Some(engine);
                    let _ = app_init.emit("engine-connected", true);
                    let (tier, en_tr) = {
                        let c = cfg_init.lock().unwrap();
                        (c.memory_tier.clone(), c.enable_translation)
                    };
                    let _ = app_init.emit(
                        "engine-event",
                        json!({
                            "type": "engine_ready",
                            "memory_tier": tier,
                            "enable_translation": en_tr,
                            "devices": audio::list_input_devices(),
                            "models": [{ "id": "sense-voice", "name": "SenseVoice-Small (Pure Rust)", "size_mb": 228.5, "installed": true }],
                        }),
                    );
                }
                Err(err) => {
                    eprintln!("[Sayink ASR] Failed to load SenseVoice: {err}");
                    let _ = app_init.emit("engine-connected", false);
                    let _ = app_init.emit("engine-event", json!({ "type": "error", "message": err }));
                    let alert_msg = format!(
                        "语音引擎初始化失败：\n{err}\n\n请确认已完整解压压缩包（包含 Sayink.exe、DLL 文件与 models/sense-voice 目录）。"
                    );
                    std::thread::spawn(move || {
                        platform::show_error_dialog("Sayink 启动失败", &alert_msg);
                    });
                }
            }
        });

        // 2. Direct in-process command loop (non-blocking async mic open + utterance sequence guard)
        let app_cmd = app.clone();
        let cfg_cmd = config.clone();
        let hist_cmd = history.clone();
        let recording_desired = Arc::new(AtomicBool::new(false));
        let mic_starting = Arc::new(AtomicBool::new(false));
        let utterance_seq = Arc::new(AtomicU64::new(0));
        tauri::async_runtime::spawn(async move {
            while let Some(cmd) = cmd_rx.recv().await {
                let kind = cmd.get("type").and_then(|v| v.as_str()).unwrap_or("");
                match kind {
                    "start_recording" => {
                        let mode = cmd
                            .get("mode")
                            .and_then(|v| v.as_str())
                            .unwrap_or("ptt")
                            .to_string();
                        recording_desired.store(true, Ordering::SeqCst);
                        if recorder.is_running() || mic_starting.swap(true, Ordering::SeqCst) {
                            continue;
                        }
                        let my_seq = utterance_seq.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
                        let input_dev = cfg_cmd.lock().unwrap_or_else(|e| e.into_inner()).input_device;
                        let rec_start = recorder.clone();
                        let app_start = app_cmd.clone();
                        let desired_start = recording_desired.clone();
                        let starting_flag = mic_starting.clone();
                        let seq_start = utterance_seq.clone();

                        // Open WASAPI/CoreAudio stream on a blocking worker so slow Bluetooth HFP headsets NEVER freeze stop_recording!
                        tauri::async_runtime::spawn_blocking(move || {
                            let app_m = app_start.clone();
                            let res = rec_start.start(input_dev, move |energy, bands| {
                                let _ = app_m.emit(
                                    "engine-event",
                                    json!({
                                        "type": "audio_level",
                                        "energy": energy,
                                        "spectrum": bands,
                                    }),
                                );
                            });
                            starting_flag.store(false, Ordering::SeqCst);
                            match res {
                                Ok(()) => {
                                    if !desired_start.load(Ordering::SeqCst)
                                        || seq_start.load(Ordering::SeqCst) != my_seq
                                    {
                                        // User already released the hotkey while mic was waking up: cleanly drop stream!
                                        let _ = rec_start.stop_and_take_audio();
                                        if !desired_start.load(Ordering::SeqCst) {
                                            let _ = app_start.emit(
                                                "engine-event",
                                                json!({ "type": "state", "value": "idle" }),
                                            );
                                        }
                                        return;
                                    }
                                    let _ = app_start.emit(
                                        "engine-event",
                                        json!({ "type": "state", "value": "listening", "mode": mode }),
                                    );
                                }
                                Err(err) => {
                                    desired_start.store(false, Ordering::SeqCst);
                                    let _ = app_start.emit(
                                        "engine-event",
                                        json!({ "type": "error", "message": err }),
                                    );
                                    let _ = app_start.emit(
                                        "engine-event",
                                        json!({ "type": "state", "value": "idle" }),
                                    );
                                }
                            }
                        });
                    }
                    "stop_recording" => {
                        recording_desired.store(false, Ordering::SeqCst);
                        if !recorder.is_running() {
                            if !mic_starting.load(Ordering::SeqCst) {
                                let _ = app_cmd.emit(
                                    "engine-event",
                                    json!({ "type": "state", "value": "idle" }),
                                );
                            }
                            continue;
                        }
                        let my_seq = utterance_seq.load(Ordering::SeqCst);
                        let samples = recorder.stop_and_take_audio();
                        let _ = app_cmd.emit(
                            "engine-event",
                            json!({ "type": "state", "value": "polishing" }),
                        );

                        let asr_ref = asr_engine.clone();
                        let app_fin = app_cmd.clone();
                        let cfg_fin = cfg_cmd.clone();
                        let hist_fin = hist_cmd.clone();
                        let seq_fin = utterance_seq.clone();
                        let desired_fin = recording_desired.clone();

                        tauri::async_runtime::spawn_blocking(move || {
                            let (raw_text, lang, asr_ms) = {
                                let guard = asr_ref.lock().unwrap_or_else(|e| e.into_inner());
                                match guard.as_ref() {
                                    Some(eng) => eng.transcribe(&samples),
                                    None => (String::new(), "zh".to_string(), 0),
                                }
                            };
                            let text = polish_spoken_text(&raw_text, &lang);
                            if text.is_empty() {
                                // Only reset UI to idle if user has NOT started speaking a newer utterance!
                                if seq_fin.load(Ordering::SeqCst) == my_seq
                                    && !desired_fin.load(Ordering::SeqCst)
                                {
                                    let _ = app_fin.emit(
                                        "engine-event",
                                        json!({ "type": "state", "value": "idle" }),
                                    );
                                }
                                return;
                            }

                            let id = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_millis() as u64)
                                .unwrap_or(0);
                            let ts = id / 1000;

                            let (game_guard, games, click_through, enable_tr, tr_dir) = {
                                let c = cfg_fin.lock().unwrap();
                                (
                                    c.game_guard_enabled,
                                    c.game_processes.clone(),
                                    c.click_through,
                                    c.enable_translation,
                                    c.translation_direction.clone(),
                                )
                            };

                            let fg_proc = platform::get_foreground_process_name().unwrap_or_default();
                            let blocked_by_game = game_guard && matches_game_process(&fg_proc, &games);
                            let is_remote = is_remote_desktop_process(&fg_proc);
                            let uipi_elevated = !is_remote && platform::is_foreground_elevated_uipi_blocked();
                            let should_paste = !blocked_by_game && !click_through && !text.is_empty();
                            let reported_pasted = should_paste && !uipi_elevated;

                            // Fire paste IMMEDIATELY before tray/history updates for absolute minimum release-to-paste latency!
                            if should_paste {
                                let paste_txt = text.clone();
                                let fg_for_paste = fg_proc.clone();
                                std::thread::spawn(move || {
                                    if let Err(err) = platform::paste_text_preserving_clipboard(
                                        &paste_txt,
                                        &fg_for_paste,
                                        is_remote,
                                        uipi_elevated,
                                    ) {
                                        eprintln!("[Sayink] Paste error: {err}");
                                    }
                                });
                            }

                            // Emit final_text immediately for zero-delay UI feedback
                            let _ = app_fin.emit(
                                "engine-event",
                                json!({
                                    "type": "final_text",
                                    "id": id,
                                    "text": text,
                                    "lang": lang,
                                    "asr_ms": asr_ms,
                                    "pasted": reported_pasted,
                                    "game_blocked": blocked_by_game,
                                    "foreground_process": fg_proc,
                                }),
                            );

                            if let Ok(mut hist) = hist_fin.lock() {
                                hist.insert(
                                    0,
                                    HistoryItem {
                                        id,
                                        text: text.clone(),
                                        lang: lang.clone(),
                                        asr_ms,
                                        translation: None,
                                        translate_ms: None,
                                        pasted: reported_pasted,
                                        timestamp: ts,
                                    },
                                );
                                if hist.len() > 80 {
                                    hist.truncate(80);
                                }
                            }
                            crate::refresh_tray_history(&app_fin);

                            // Async zero-RAM bypass translation (runs strictly after paste, never blocks!)
                            if enable_tr {
                                let app_tr = app_fin.clone();
                                let hist_tr = hist_fin.clone();
                                std::thread::spawn(move || {
                                    if let Some(tr) =
                                        translator::translate_online_cached(&text, &lang, &tr_dir)
                                    {
                                        if let Ok(mut hist) = hist_tr.lock() {
                                            if let Some(item) = hist.iter_mut().find(|h| h.id == id) {
                                                item.translation = Some(tr.text.clone());
                                                item.translate_ms = Some(tr.ms);
                                            }
                                        }
                                        let _ = app_tr.emit(
                                            "engine-event",
                                            json!({
                                                "type": "translation",
                                                "id": id,
                                                "text": tr.text,
                                                "direction": tr.direction,
                                                "ms": tr.ms,
                                            }),
                                        );
                                    }
                                });
                            }
                        });
                    }
                    "list_devices" => {
                        let _ = app_cmd.emit(
                            "engine-event",
                            json!({ "type": "devices", "items": audio::list_input_devices() }),
                        );
                    }
                    _ => {}
                }
            }
        });

        Self { cmd_tx }
    }

    pub fn send(&self, cmd: Value) {
        let _ = self.cmd_tx.send(cmd);
    }

    pub fn shutdown(&self) {
        // Pure-Rust in-process engine: zero external child processes to kill!
    }
}

fn is_remote_desktop_process(proc_name: &str) -> bool {
    let low = proc_name.trim().to_ascii_lowercase();
    low.starts_with("gameviewer")
        || matches!(
            low.as_str(),
            "uuremote.exe"
                | "todesk.exe"
                | "sunloginclient.exe"
                | "mstsc.exe"
                | "rustdesk.exe"
                | "anydesk.exe"
                | "teamviewer.exe"
                | "parsecd.exe"
                | "moonlight.exe"
        )
}
