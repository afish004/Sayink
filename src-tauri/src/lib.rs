mod asr;
mod audio;
mod config;
mod engine_manager;
mod platform;
mod polish;
mod protocol;
mod translator;

use config::AppConfig;
use engine_manager::EngineManager;
use protocol::{HistoryItem, HotkeyEvent};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, State};
use tokio::sync::mpsc;

#[derive(Clone, Debug, Deserialize)]
struct HitRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    #[serde(default)]
    is_circle: bool,
}

impl HitRect {
    fn contains(&self, lx: f64, ly: f64) -> bool {
        if self.is_circle {
            let cx = self.x + self.w * 0.5;
            let cy = self.y + self.h * 0.5;
            let rad = self.w.max(self.h) * 0.5 + 4.0;
            let dx = lx - cx;
            let dy = ly - cy;
            dx * dx + dy * dy <= rad * rad
        } else {
            lx >= self.x - 4.0
                && lx <= self.x + self.w + 4.0
                && ly >= self.y - 4.0
                && ly <= self.y + self.h + 4.0
        }
    }
}

struct AppState {
    config: Arc<Mutex<AppConfig>>,
    config_path: PathBuf,
    history: Arc<Mutex<Vec<HistoryItem>>>,
    engine: EngineManager,
    ptt_vk: Arc<AtomicU32>,
    _continuous_active: Arc<AtomicBool>,
    hit_rects: Arc<Mutex<Vec<HitRect>>>,
    tray_copy_last: MenuItem<tauri::Wry>,
    tray_history_items: Vec<MenuItem<tauri::Wry>>,
}

pub fn refresh_tray_history(app: &AppHandle) {
    let st = app.state::<AppState>();
    let snap: Vec<String> = st
        .history
        .lock()
        .map(|h| h.iter().take(5).map(|x| x.text.clone()).collect())
        .unwrap_or_default();

    let _ = st.tray_copy_last.set_enabled(!snap.is_empty());
    let _ = st.tray_copy_last.set_text("复制上一句");

    for (i, item) in st.tray_history_items.iter().enumerate() {
        if let Some(txt) = snap.get(i) {
            let preview = truncate_preview(txt, 16);
            let _ = item.set_text(format!("{}. {preview}", i + 1));
            let _ = item.set_enabled(true);
        } else {
            let _ = item.set_text(format!("{}. 空", i + 1));
            let _ = item.set_enabled(false);
        }
    }
}

fn truncate_preview(s: &str, max_chars: usize) -> String {
    let clean = s.replace(['\r', '\n'], " ");
    let mut out = String::new();
    for (idx, ch) in clean.chars().enumerate() {
        if idx >= max_chars {
            out.push('…');
            break;
        }
        out.push(ch);
    }
    out
}

fn open_hotwords_file() {
    let path = config::resolve_user_file("hotwords.txt");
    if !path.exists() {
        let template = "# Sayink 专属词库（保存即刻生效，无需重启，0 内存占用）\n# 格式：每行一条  听错的词=正确的词\n# 示例：\n# 街巴=结巴\n# 悠悠远程=UU 远程\n";
        let _ = std::fs::write(&path, template);
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("notepad.exe").arg(&path).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(&path).spawn();
    }
}

fn sync_overlay_window(app: &AppHandle, click_through: bool) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.set_ignore_cursor_events(click_through);
        #[cfg(target_os = "windows")]
        if let Ok(hwnd) = win.hwnd() {
            platform::apply_overlay_flags(hwnd.0 as isize, click_through);
        }
    }
}

fn show_settings_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("overlay") {
        let _ = win.show();
        let _ = win.emit("toggle-control-bar", ());
    }
}

#[tauri::command]
fn get_config(state: State<'_, AppState>) -> AppConfig {
    state.config.lock().unwrap().clone()
}

#[tauri::command]
fn save_config(app: AppHandle, state: State<'_, AppState>, mut cfg: AppConfig) -> Result<(), String> {
    let ptt_vk = platform::hotkey_name_to_vk(&cfg.ptt_hotkey);
    state.ptt_vk.store(ptt_vk, Ordering::Relaxed);
    sync_overlay_window(&app, cfg.click_through);

    state.engine.send(json!({
        "type": "update_config",
        "memory_tier": cfg.memory_tier,
        "enable_translation": cfg.enable_translation,
        "translation_direction": cfg.translation_direction,
        "input_device": cfg.input_device,
        "prompt_provider": cfg.prompt_provider,
        "prompt_ollama_url": cfg.prompt_ollama_url,
        "prompt_model": cfg.prompt_model,
        "prompt_style": cfg.prompt_style,
        "prompt_api_base": cfg.prompt_api_base,
        "prompt_api_key": cfg.prompt_api_key,
    }));

    {
        let mut guard = state.config.lock().unwrap();
        if cfg.overlay_x.is_none() {
            cfg.overlay_x = guard.overlay_x;
        }
        if cfg.overlay_y.is_none() {
            cfg.overlay_y = guard.overlay_y;
        }
        *guard = cfg.clone();
    }
    cfg.save(&state.config_path)?;
    let _ = app.emit("config-updated", cfg);
    Ok(())
}

#[tauri::command]
fn set_click_through(app: AppHandle, state: State<'_, AppState>, enabled: bool) -> Result<(), String> {
    let updated = {
        let mut guard = state.config.lock().unwrap();
        guard.click_through = enabled;
        guard.clone()
    };
    let _ = updated.save(&state.config_path);
    sync_overlay_window(&app, enabled);
    let _ = app.emit("config-updated", updated);
    Ok(())
}

#[tauri::command]
fn set_hit_rects(state: State<'_, AppState>, rects: Vec<HitRect>) {
    if rects.is_empty() {
        return;
    }
    if let Ok(mut g) = state.hit_rects.lock() {
        *g = rects;
    }
}

#[tauri::command]
fn open_settings(app: AppHandle) {
    show_settings_window(&app);
}

#[tauri::command]
fn engine_command(state: State<'_, AppState>, payload: Value) {
    state.engine.send(payload);
}

#[tauri::command]
fn copy_to_clipboard(text: String) -> Result<(), String> {
    let mut cb = arboard::Clipboard::new().map_err(|e| e.to_string())?;
    cb.set_text(text).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_history(state: State<'_, AppState>) -> Vec<HistoryItem> {
    state.history.lock().unwrap().clone()
}

#[tauri::command]
fn clear_history(state: State<'_, AppState>) {
    state.history.lock().unwrap().clear();
}

#[tauri::command]
fn get_autostart() -> bool {
    platform::is_autostart_enabled()
}

#[tauri::command]
fn set_autostart(enabled: bool) -> Result<(), String> {
    platform::set_autostart_enabled(enabled)
}

#[tauri::command]
fn emit_demo_preview(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let _ = app.emit("engine-event", json!({ "type": "state", "value": "listening", "mode": "ptt" }));
        let chunks = [
            "帮我把",
            "帮我把这份",
            "帮我把这份高定",
            "帮我把这份高定设计",
            "帮我把这份高定设计方案发给团队。",
        ];
        for (i, text) in chunks.iter().enumerate() {
            let energy = 0.35 + ((i % 3) as f64) * 0.22;
            let _ = app.emit("engine-event", json!({
                "type": "audio_level",
                "energy": energy,
                "spectrum": [0.3, 0.5, 0.7, 0.85, 0.9, 0.75, 0.6, 0.45, 0.55, 0.7, 0.8, 0.65, 0.5, 0.4, 0.3, 0.2]
            }));
            let _ = app.emit("engine-event", json!({ "type": "partial_text", "text": text }));
            tokio::time::sleep(std::time::Duration::from_millis(240)).await;
        }
        let id = 999999u64;
        let _ = app.emit("engine-event", json!({
            "type": "final_text",
            "id": id,
            "text": "帮我把这份高定设计方案发给团队确认。",
            "lang": "zh",
            "asr_ms": 168,
            "pasted": false,
            "game_blocked": false
        }));
        tokio::time::sleep(std::time::Duration::from_millis(70)).await;
        let _ = app.emit("engine-event", json!({
            "type": "translation",
            "id": id,
            "text": "Please send this bespoke design proposal to the team for confirmation.",
            "direction": "zh-en",
            "ms": 52
        }));
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if !platform::acquire_single_instance_lock() {
        eprintln!("[Sayink] Another instance is already running; exiting cleanly.");
        return;
    }
    platform::configure_realtime_qos();
    tauri::Builder::default()
        .setup(|app| {
            let cfg_path = app
                .path()
                .app_config_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join("config.json");
            let initial_cfg = AppConfig::load(&cfg_path);
            let ptt_vk = Arc::new(AtomicU32::new(platform::hotkey_name_to_vk(
                &initial_cfg.ptt_hotkey,
            )));
            let config = Arc::new(Mutex::new(initial_cfg.clone()));
            let history = Arc::new(Mutex::new(Vec::<HistoryItem>::new()));
            let continuous_active = Arc::new(AtomicBool::new(false));
            // Pixel-accurate hit-test regions in logical px (fixed Pearl anchor: center 73, 145; 84px circle)
            let hit_rects = Arc::new(Mutex::new(vec![HitRect {
                x: 31.0,
                y: 103.0,
                w: 84.0,
                h: 84.0,
                is_circle: true,
            }]));
            // Cached overlay top-left, center & scale for zero-overhead hit-test + gaze tracking
            let overlay_x_px = Arc::new(AtomicI32::new(660));
            let overlay_y_px = Arc::new(AtomicI32::new(755));
            let overlay_cx = Arc::new(AtomicI32::new(960));
            let overlay_cy = Arc::new(AtomicI32::new(900));
            let overlay_scale_x1000 = Arc::new(AtomicU32::new(1000));

            // Restore saved Pearl position (if still on an active monitor), else default bottom-center
            if let Some(win) = app.get_webview_window("overlay") {
                let mut restored = false;
                if let (Some(sx), Some(sy)) = (initial_cfg.overlay_x, initial_cfg.overlay_y) {
                    if let Ok(monitors) = win.available_monitors() {
                        let on_any = monitors.iter().any(|m| {
                            let pos = m.position();
                            let sz = m.size();
                            sx >= pos.x - 180
                                && sx <= pos.x + sz.width as i32 - 80
                                && sy >= pos.y - 60
                                && sy <= pos.y + sz.height as i32 - 80
                        });
                        if on_any {
                            let _ = win.set_position(PhysicalPosition::new(sx, sy));
                            restored = true;
                        }
                    }
                }
                if !restored {
                    if let Ok(Some(mon)) = win.primary_monitor() {
                        let size = mon.size();
                        let scale = mon.scale_factor();
                        let w_px = (600.0 * scale) as i32;
                        let h_px = (290.0 * scale) as i32;
                        let x = (size.width as i32 - w_px) / 2;
                        let y = size.height as i32 - h_px - (56.0 * scale) as i32;
                        let _ = win.set_position(PhysicalPosition::new(x, y));
                    }
                }
                if let (Ok(pos), Ok(sz)) = (win.outer_position(), win.outer_size()) {
                    overlay_x_px.store(pos.x, Ordering::Relaxed);
                    overlay_y_px.store(pos.y, Ordering::Relaxed);
                    overlay_cx.store(pos.x + (sz.width as i32) / 2, Ordering::Relaxed);
                    overlay_cy.store(pos.y + (sz.height as i32) / 2, Ordering::Relaxed);
                }
                if let Ok(sf) = win.scale_factor() {
                    overlay_scale_x1000.store((sf * 1000.0).round() as u32, Ordering::Relaxed);
                }
                // Start click-through by default; dynamic hit-tester unlocks only when cursor hovers visible Pearl/Bar/Slip!
                sync_overlay_window(app.handle(), true);

                // Persist overlay position & refresh cached bounds whenever user drags the Pearl
                let cfg_pos = config.clone();
                let cfg_path_pos = cfg_path.clone();
                let save_seq = Arc::new(AtomicU32::new(0));
                let ox_move = overlay_x_px.clone();
                let oy_move = overlay_y_px.clone();
                let cx_move = overlay_cx.clone();
                let cy_move = overlay_cy.clone();
                let sf_move = overlay_scale_x1000.clone();
                win.on_window_event(move |ev| {
                    match ev {
                        tauri::WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                            sf_move.store((*scale_factor * 1000.0).round() as u32, Ordering::Relaxed);
                        }
                        tauri::WindowEvent::Moved(pos) => {
                            let cur_scale =
                                (sf_move.load(Ordering::Relaxed).max(500) as f64) / 1000.0;
                            let half_w = (300.0 * cur_scale).round() as i32;
                            let half_h = (145.0 * cur_scale).round() as i32;
                            ox_move.store(pos.x, Ordering::Relaxed);
                            oy_move.store(pos.y, Ordering::Relaxed);
                            cx_move.store(pos.x + half_w, Ordering::Relaxed);
                            cy_move.store(pos.y + half_h, Ordering::Relaxed);
                            let seq = save_seq.fetch_add(1, Ordering::SeqCst).wrapping_add(1);
                            let seq_ref = save_seq.clone();
                            let cfg_c = cfg_pos.clone();
                            let path_c = cfg_path_pos.clone();
                            let px = pos.x;
                            let py = pos.y;
                            tauri::async_runtime::spawn(async move {
                                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                                if seq_ref.load(Ordering::SeqCst) == seq {
                                    let updated = {
                                        let mut g = cfg_c.lock().unwrap();
                                        if g.overlay_x == Some(px) && g.overlay_y == Some(py) {
                                            return;
                                        }
                                        g.overlay_x = Some(px);
                                        g.overlay_y = Some(py);
                                        g.clone()
                                    };
                                    let _ = updated.save(&path_c);
                                }
                            });
                        }
                        _ => {}
                    }
                });
            }

            // Start local AI Engine manager
            let engine = EngineManager::start(app.handle().clone(), config.clone(), history.clone());

            // Global Windows Low-Level Hotkey Hook
            let (hk_tx, mut hk_rx) = mpsc::unbounded_channel::<HotkeyEvent>();
            platform::start_hotkey_hook(ptt_vk.clone(), hk_tx);

            let app_hk = app.handle().clone();
            let cfg_hk = config.clone();
            let cfg_path_hk = cfg_path.clone();
            let cont_hk = continuous_active.clone();
            let cmd_tx_hk = engine.cmd_tx.clone();

            tauri::async_runtime::spawn(async move {
                while let Some(ev) = hk_rx.recv().await {
                    match ev {
                        HotkeyEvent::PttDown => {
                            cont_hk.store(false, Ordering::SeqCst);
                            let _ = cmd_tx_hk.send(json!({ "type": "start_recording", "mode": "ptt" }));
                        }
                        HotkeyEvent::PttUp => {
                            let _ = cmd_tx_hk.send(json!({ "type": "stop_recording" }));
                        }
                        HotkeyEvent::PromptPttDown => {
                            cont_hk.store(false, Ordering::SeqCst);
                            let _ = cmd_tx_hk.send(json!({ "type": "start_recording", "mode": "prompt" }));
                        }
                        HotkeyEvent::PromptPttUp => {
                            let _ = cmd_tx_hk.send(json!({ "type": "stop_recording" }));
                        }
                        HotkeyEvent::ToggleContinuous => {
                            let next = !cont_hk.load(Ordering::SeqCst);
                            cont_hk.store(next, Ordering::SeqCst);
                            if next {
                                let _ = cmd_tx_hk.send(json!({ "type": "start_recording", "mode": "continuous" }));
                            } else {
                                let _ = cmd_tx_hk.send(json!({ "type": "stop_recording" }));
                            }
                        }
                        HotkeyEvent::ToggleClickThrough => {
                            let updated = {
                                let mut g = cfg_hk.lock().unwrap();
                                g.click_through = !g.click_through;
                                g.clone()
                            };
                            let _ = updated.save(&cfg_path_hk);
                            sync_overlay_window(&app_hk, updated.click_through);
                            let _ = app_hk.emit("config-updated", updated);
                        }
                    }
                }
            });

            // Dynamic Pixel-Accurate Click-Through + Native 120Hz Pearl Drag + Throttled Global Cursor Tracker (8ms)
            // - Outside visible Pearl/Bar/Slip -> ALWAYS 100% click-through (never blocks underlying buttons!)
            // - Pressing left-click inside Pearl circle -> Native Win32 SetWindowPos drag (100% reliable, never drops, never steals focus!)
            // - Holding left-click from outside (e.g. text selection in another app) -> stays click-through when sweeping over Pearl!
            let app_cursor = app.handle().clone();
            let cfg_cursor = config.clone();
            let cfg_path_drag = cfg_path.clone();
            let rects_cursor = hit_rects.clone();
            let ox_track = overlay_x_px.clone();
            let oy_track = overlay_y_px.clone();
            let sf_track = overlay_scale_x1000.clone();
            tauri::async_runtime::spawn(async move {
                let mut last_sent = (0i32, 0i32);
                let mut last_ignored = true;
                let mut was_lbtn = false;
                // Native drag state: (start_cx, start_cy, start_win_left, start_win_top, dragging_active)
                let mut drag_state: Option<(i32, i32, i32, i32, bool)> = None;
                let mut last_move_at = std::time::Instant::now()
                    .checked_sub(std::time::Duration::from_secs(10))
                    .unwrap_or_else(std::time::Instant::now);
                let mut last_emit_at = last_move_at;
                let mut cached_hwnd: Option<isize> = None;
                loop {
                    let mut poll_ms = 50u64;
                    if let Some((cx, cy)) = platform::get_cursor_pos() {
                        if let Some(win) = app_cursor.get_webview_window("overlay") {
                            #[cfg(target_os = "windows")]
                            let hwnd_opt = match cached_hwnd {
                                Some(h) => Some(h),
                                None => {
                                    cached_hwnd = win.hwnd().ok().map(|h| h.0 as isize);
                                    cached_hwnd
                                }
                            };
                            #[cfg(not(target_os = "windows"))]
                            let hwnd_opt: Option<isize> = {
                                let _ = &cached_hwnd;
                                None
                            };

                            let live_rect = hwnd_opt.and_then(platform::get_window_rect);

                            let (win_left, win_top, scale) = if let Some((l, t, r, _b)) = live_rect {
                                let w_px = (r - l).max(1) as f64;
                                let s = (w_px / 600.0).clamp(0.5, 4.0);
                                (l, t, s)
                            } else {
                                let s = (sf_track.load(Ordering::Relaxed).max(500) as f64) / 1000.0;
                                let l = ox_track.load(Ordering::Relaxed);
                                let t = oy_track.load(Ordering::Relaxed);
                                (l, t, s)
                            };

                            let force_ct = cfg_cursor.lock().map(|g| g.click_through).unwrap_or(false);
                            let lbtn = platform::is_left_mouse_down();
                            let just_pressed = lbtn && !was_lbtn;
                            let just_released = !lbtn && was_lbtn;

                            // Windows GetCursorPos is physical px; macOS CGEventGetLocation is logical points!
                            #[cfg(target_os = "macos")]
                            let (lx, ly, win_cx, win_cy) = {
                                let wl_log = (win_left as f64) / scale;
                                let wt_log = (win_top as f64) / scale;
                                (
                                    cx as f64 - wl_log,
                                    cy as f64 - wt_log,
                                    wl_log + 73.0,
                                    wt_log + 145.0,
                                )
                            };
                            #[cfg(not(target_os = "macos"))]
                            let (lx, ly, win_cx, win_cy) = (
                                (cx - win_left) as f64 / scale,
                                (cy - win_top) as f64 / scale,
                                win_left as f64 + 73.0 * scale,
                                win_top as f64 + 145.0 * scale,
                            );
                            let (over_ui, over_pearl) = rects_cursor
                                .lock()
                                .map(|rs| {
                                    let ui = rs.iter().any(|r| r.contains(lx, ly));
                                    let pearl = rs.iter().any(|r| r.is_circle && r.contains(lx, ly));
                                    (ui, pearl)
                                })
                                .unwrap_or((false, false));

                            // Native Win32 Pearl drag: starts the instant user presses left button inside the Pearl circle!
                            if !force_ct && just_pressed && over_pearl {
                                drag_state = Some((cx, cy, win_left, win_top, false));
                            } else if !lbtn {
                                if let Some((sx, sy, wl, wt, true)) = drag_state.take() {
                                    let final_x = wl + (cx - sx);
                                    let final_y = wt + (cy - sy);
                                    ox_track.store(final_x, Ordering::Relaxed);
                                    oy_track.store(final_y, Ordering::Relaxed);
                                    let cfg_c = cfg_cursor.clone();
                                    let path_c = cfg_path_drag.clone();
                                    tauri::async_runtime::spawn(async move {
                                        let updated = {
                                            let mut g = cfg_c.lock().unwrap();
                                            g.overlay_x = Some(final_x);
                                            g.overlay_y = Some(final_y);
                                            g.clone()
                                        };
                                        let _ = updated.save(&path_c);
                                    });
                                } else {
                                    drag_state = None;
                                }
                            } else if let Some((sx, sy, wl, wt, ref mut active)) = drag_state {
                                let dx = cx - sx;
                                let dy = cy - sy;
                                if !*active && (dx * dx + dy * dy) >= 25 {
                                    *active = true;
                                }
                                if *active {
                                    if let Some(hwnd) = hwnd_opt {
                                        platform::set_window_pos_noactivate(hwnd, wl + dx, wt + dy);
                                    }
                                }
                            }

                            let should_ignore = if force_ct {
                                true
                            } else if drag_state.is_some() {
                                // Actively holding/dragging the Pearl -> ALWAYS interactive!
                                false
                            } else if lbtn && was_lbtn && last_ignored {
                                // User was already dragging/selecting in an underlying app -> never hijack!
                                true
                            } else if lbtn && was_lbtn && !last_ignored {
                                // Holding click on control bar / slip -> stay interactive until release
                                false
                            } else {
                                !over_ui
                            };

                            if should_ignore != last_ignored {
                                last_ignored = should_ignore;
                                if let Some(hwnd) = hwnd_opt {
                                    platform::set_click_through_raw(hwnd, should_ignore);
                                } else {
                                    let _ = win.set_ignore_cursor_events(should_ignore);
                                }
                            }
                            if just_released {
                                // Re-sync immediately on release in case cursor moved off-UI
                                let next_ig = force_ct || !over_ui;
                                if next_ig != last_ignored {
                                    last_ignored = next_ig;
                                    if let Some(hwnd) = hwnd_opt {
                                        platform::set_click_through_raw(hwnd, next_ig);
                                    } else {
                                        let _ = win.set_ignore_cursor_events(next_ig);
                                    }
                                }
                            }
                            was_lbtn = lbtn;

                            let raw_dx = cx as f64 - win_cx;
                            let raw_dy = cy as f64 - win_cy;
                            let dist = (raw_dx * raw_dx + raw_dy * raw_dy).sqrt();
                            let moved_px = (cx - last_sent.0).abs() >= 2 || (cy - last_sent.1).abs() >= 2;
                            let now_inst = std::time::Instant::now();
                            if moved_px {
                                last_move_at = now_inst;
                            }

                            // Dynamic 60Hz gaze tracking whenever mouse moves (anywhere on screen),
                            // and 0 IPC + 50ms sleep as soon as mouse stops for 300ms (silent fan!).
                            if moved_px && now_inst.duration_since(last_emit_at).as_millis() >= 15 {
                                last_sent = (cx, cy);
                                last_emit_at = now_inst;
                                let dx = (raw_dx / 380.0).tanh();
                                let dy = (raw_dy / 260.0).tanh();
                                let angle = raw_dy.atan2(raw_dx);
                                let _ = win.emit(
                                    "global-cursor",
                                    json!({ "dx": dx, "dy": dy, "angle": angle, "dist": dist }),
                                );
                            }
                            if drag_state.is_some() || over_ui || dist <= 220.0 {
                                poll_ms = 8;
                            } else if now_inst.duration_since(last_move_at).as_millis() < 300 {
                                poll_ms = 16;
                            }
                        }
                    }
                    tokio::time::sleep(std::time::Duration::from_millis(poll_ms)).await;
                }
            });

            // Build ultra-clean, plain-language System Tray menu
            let item_copy_last = MenuItem::with_id(app, "copy_last", "复制上一句", false, None::<&str>)?;
            let hist_0 = MenuItem::with_id(app, "hist_0", "1. 空", false, None::<&str>)?;
            let hist_1 = MenuItem::with_id(app, "hist_1", "2. 空", false, None::<&str>)?;
            let hist_2 = MenuItem::with_id(app, "hist_2", "3. 空", false, None::<&str>)?;
            let hist_3 = MenuItem::with_id(app, "hist_3", "4. 空", false, None::<&str>)?;
            let hist_4 = MenuItem::with_id(app, "hist_4", "5. 空", false, None::<&str>)?;
            let history_sub = Submenu::with_items(
                app,
                "历史记录",
                true,
                &[&hist_0, &hist_1, &hist_2, &hist_3, &hist_4],
            )?;
            let sep_1 = PredefinedMenuItem::separator(app)?;
            let item_hotwords = MenuItem::with_id(app, "open_hotwords", "自定义词库", true, None::<&str>)?;
            let item_settings = MenuItem::with_id(app, "settings", "设置", true, None::<&str>)?;
            let sep_2 = PredefinedMenuItem::separator(app)?;
            let item_quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(
                app,
                &[
                    &item_copy_last,
                    &history_sub,
                    &sep_1,
                    &item_hotwords,
                    &item_settings,
                    &sep_2,
                    &item_quit,
                ],
            )?;

            let tray_icon = app.default_window_icon().cloned();
            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("Sayink · 离线语音转文字")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "copy_last" => {
                        let st = app.state::<AppState>();
                        if let Some(text) = st.history.lock().ok().and_then(|h| h.first().map(|x| x.text.clone())) {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                let _ = cb.set_text(text);
                            }
                        }
                    }
                    "hist_0" | "hist_1" | "hist_2" | "hist_3" | "hist_4" => {
                        if let Ok(idx) = event.id.as_ref().trim_start_matches("hist_").parse::<usize>() {
                            let st = app.state::<AppState>();
                            if let Some(text) = st.history.lock().ok().and_then(|h| h.get(idx).map(|x| x.text.clone())) {
                                if let Ok(mut cb) = arboard::Clipboard::new() {
                                    let _ = cb.set_text(text);
                                }
                            }
                        }
                    }
                    "open_hotwords" => open_hotwords_file(),
                    "settings" => show_settings_window(app),
                    "toggle_autostart" => {
                        let next = !platform::is_autostart_enabled();
                        let _ = platform::set_autostart_enabled(next);
                    }
                    "toggle_skin" => {
                        let st = app.state::<AppState>();
                        let updated = {
                            let mut g = st.config.lock().unwrap();
                            g.skin = if g.skin == "moonstone" {
                                "stark".to_string()
                            } else {
                                "moonstone".to_string()
                            };
                            g.clone()
                        };
                        let _ = updated.save(&st.config_path);
                        let _ = app.emit("config-updated", updated);
                    }
                    "toggle_ct" => {
                        let st = app.state::<AppState>();
                        let updated = {
                            let mut g = st.config.lock().unwrap();
                            g.click_through = !g.click_through;
                            g.clone()
                        };
                        let _ = updated.save(&st.config_path);
                        sync_overlay_window(app, updated.click_through);
                        let _ = app.emit("config-updated", updated);
                    }
                    "quit" => {
                        let st = app.state::<AppState>();
                        st.engine.shutdown();
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_settings_window(tray.app_handle());
                    }
                });

            if let Some(icon) = tray_icon {
                tray_builder = tray_builder.icon(icon);
            }
            let _ = tray_builder.build(app)?;

            app.manage(AppState {
                config,
                config_path: cfg_path,
                history,
                engine,
                ptt_vk,
                _continuous_active: continuous_active,
                hit_rects,
                tray_copy_last: item_copy_last,
                tray_history_items: vec![hist_0, hist_1, hist_2, hist_3, hist_4],
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_config,
            save_config,
            set_click_through,
            set_hit_rects,
            open_settings,
            engine_command,
            copy_to_clipboard,
            get_history,
            clear_history,
            get_autostart,
            set_autostart,
            emit_demo_preview
        ])
        .build(tauri::generate_context!())
        .expect("error while building Sayink")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                let st = app.state::<AppState>();
                st.engine.shutdown();
            }
        });
}
