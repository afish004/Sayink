#![cfg(target_os = "macos")]

use crate::protocol::HotkeyEvent;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;

// macOS Virtual Keycodes (HIToolbox/Events.h)
const KVK_RIGHT_COMMAND: u16 = 0x36;
const KVK_LEFT_COMMAND: u16 = 0x37;
const KVK_CAPS_LOCK: u16 = 0x39;
const KVK_LEFT_OPTION: u16 = 0x3A;
const KVK_RIGHT_OPTION: u16 = 0x3D;
const KVK_RIGHT_CONTROL: u16 = 0x3E;
const KVK_LEFT_CONTROL: u16 = 0x3B;
const KVK_LEFT_SHIFT: u16 = 0x38;
const KVK_RIGHT_SHIFT: u16 = 0x3C;
const KVK_TAB: u16 = 0x30;
const KVK_SPACE: u16 = 0x31;
const KVK_ANSI_V: u16 = 0x09;
const KVK_ANSI_T: u16 = 0x11;
const KVK_F2: u16 = 0x78;

const KCG_EVENT_SOURCE_STATE_COMBINED_SESSION_STATE: i32 = 0;
const KCG_HID_EVENT_TAP: u32 = 0;
const KCG_EVENT_FLAG_MASK_COMMAND: u64 = 0x0010_0000;

#[repr(C)]
#[derive(Copy, Clone, Default)]
struct CGPoint {
    x: f64,
    y: f64,
}

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGEventSourceKeyState(state_id: i32, key: u16) -> bool;
    fn CGEventSourceButtonState(state_id: i32, button: u32) -> bool;
    fn CGEventCreate(source: *const c_void) -> *mut c_void;
    fn CGEventGetLocation(event: *const c_void) -> CGPoint;
    fn CGEventCreateKeyboardEvent(
        source: *const c_void,
        virtual_key: u16,
        key_down: bool,
    ) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, event: *mut c_void);
}

#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFRelease(cf: *const c_void);
}

pub fn configure_realtime_qos() {}

pub fn show_error_dialog(title: &str, message: &str) {
    let esc_t = title.replace('\\', "\\\\").replace('"', "\\\"");
    let esc_m = message
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n");
    let script = format!("display alert \"{esc_t}\" message \"{esc_m}\" as critical");
    let _ = std::process::Command::new("osascript")
        .args(["-e", &script])
        .status();
}

pub fn acquire_single_instance_lock() -> bool {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    let lock_path = std::path::PathBuf::from("/tmp/sayink.pid");
    if let Ok(raw) = std::fs::read_to_string(&lock_path) {
        if let Ok(pid) = raw.trim().parse::<i32>() {
            if pid > 1 && unsafe { kill(pid, 0) } == 0 {
                return false;
            }
        }
    }
    let _ = std::fs::write(&lock_path, std::process::id().to_string());
    true
}

pub fn hotkey_name_to_vk(name: &str) -> u32 {
    match name {
        "RightCommand" => KVK_RIGHT_COMMAND as u32,
        "RightOption" | "RightAlt" => KVK_RIGHT_OPTION as u32,
        "LeftOption" | "LeftAlt" => KVK_LEFT_OPTION as u32,
        "RightCtrl" => KVK_RIGHT_CONTROL as u32,
        "CapsLock" => KVK_CAPS_LOCK as u32,
        "F2" => KVK_F2 as u32,
        _ => KVK_RIGHT_COMMAND as u32, // Default on macOS: Right Command!
    }
}

pub fn apply_overlay_flags(_hwnd_raw: isize, _click_through: bool) {}

pub fn get_foreground_process_name() -> Option<String> {
    None
}

pub fn get_cursor_pos() -> Option<(i32, i32)> {
    unsafe {
        let ev = CGEventCreate(std::ptr::null());
        if ev.is_null() {
            return None;
        }
        let pt = CGEventGetLocation(ev);
        CFRelease(ev);
        Some((pt.x.round() as i32, pt.y.round() as i32))
    }
}

pub fn get_window_rect(_hwnd: isize) -> Option<(i32, i32, i32, i32)> {
    None
}

pub fn is_left_mouse_down() -> bool {
    unsafe { CGEventSourceButtonState(KCG_EVENT_SOURCE_STATE_COMBINED_SESSION_STATE, 0) }
}

pub fn set_window_pos_noactivate(_hwnd: isize, _x: i32, _y: i32) {}

pub fn set_click_through_raw(_hwnd: isize, _ignore: bool) {}

fn launch_agent_path() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join("Library")
            .join("LaunchAgents")
            .join("com.sayink.app.plist")
    })
}

pub fn is_autostart_enabled() -> bool {
    launch_agent_path().map(|p| p.exists()).unwrap_or(false)
}

pub fn set_autostart_enabled(enabled: bool) -> Result<(), String> {
    let plist = launch_agent_path().ok_or_else(|| "无法读取 HOME 目录".to_string())?;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        if let Some(dir) = plist.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>com.sayink.app</string>
  <key>ProgramArguments</key><array><string>{}</string></array>
  <key>RunAtLoad</key><true/>
</dict>
</plist>
"#,
            exe.to_string_lossy()
        );
        std::fs::write(&plist, xml).map_err(|e| e.to_string())
    } else {
        if plist.exists() {
            let _ = std::fs::remove_file(&plist);
        }
        Ok(())
    }
}

pub fn is_foreground_elevated_uipi_blocked() -> bool {
    false
}

/// Preserve Mac clipboard -> write transcribed text -> send Command+V via CoreGraphics -> safely restore clipboard.
pub fn paste_text_preserving_clipboard(
    text: &str,
    _fg_proc: &str,
    is_remote_desktop: bool,
    _uipi_blocked: bool,
) -> Result<bool, String> {
    let mut previous: Option<String> = None;
    let mut wrote = false;
    let mut last_err = String::new();
    for _ in 0..3 {
        match arboard::Clipboard::new() {
            Ok(mut cb) => {
                if previous.is_none() {
                    previous = cb.get_text().ok();
                }
                match cb.set_text(text.to_string()) {
                    Ok(()) => {
                        wrote = true;
                        break;
                    }
                    Err(e) => last_err = e.to_string(),
                }
            }
            Err(e) => last_err = e.to_string(),
        }
        thread::sleep(Duration::from_millis(12));
    }
    if !wrote {
        return Err(last_err);
    }

    thread::sleep(Duration::from_millis(if is_remote_desktop { 350 } else { 18 }));

    unsafe {
        let v_down = CGEventCreateKeyboardEvent(std::ptr::null(), KVK_ANSI_V, true);
        if !v_down.is_null() {
            CGEventSetFlags(v_down, KCG_EVENT_FLAG_MASK_COMMAND);
            CGEventPost(KCG_HID_EVENT_TAP, v_down);
            CFRelease(v_down);
        }
        thread::sleep(Duration::from_millis(16));
        let v_up = CGEventCreateKeyboardEvent(std::ptr::null(), KVK_ANSI_V, false);
        if !v_up.is_null() {
            CGEventSetFlags(v_up, KCG_EVENT_FLAG_MASK_COMMAND);
            CGEventPost(KCG_HID_EVENT_TAP, v_up);
            CFRelease(v_up);
        }
    }

    if !is_remote_desktop {
        thread::sleep(Duration::from_millis(320));
        if let Some(prev) = previous {
            if let Ok(mut cb_restore) = arboard::Clipboard::new() {
                if cb_restore.get_text().ok().as_deref() == Some(text) {
                    let _ = cb_restore.set_text(prev);
                }
            }
        }
    }
    Ok(true)
}

#[inline]
fn is_key_down(vk: u16) -> bool {
    unsafe { CGEventSourceKeyState(KCG_EVENT_SOURCE_STATE_COMBINED_SESSION_STATE, vk) }
}

/// Zero-hook 10ms CoreGraphics hotkey detector on macOS (default: Right Command!).
pub fn start_hotkey_hook(ptt_vk: Arc<AtomicU32>, tx: UnboundedSender<HotkeyEvent>) {
    thread::spawn(move || {
        let mut active_mode: u8 = 0;
        let mut release_ticks: u8 = 0;
        let mut cont_was_down = false;
        let mut ct_was_down = false;

        loop {
            let vk = ptt_vk.load(Ordering::Relaxed) as u16;
            let tab_down = is_key_down(KVK_TAB);
            let ptt_down = is_key_down(vk) && !tab_down;
            let ctrl = is_key_down(KVK_LEFT_CONTROL) || is_key_down(KVK_RIGHT_CONTROL);
            let shift = is_key_down(KVK_LEFT_SHIFT) || is_key_down(KVK_RIGHT_SHIFT);
            let cmd = is_key_down(KVK_LEFT_COMMAND) || is_key_down(KVK_RIGHT_COMMAND);

            if ptt_down {
                release_ticks = 0;
                if active_mode == 0 {
                    if ctrl {
                        active_mode = 2;
                        let _ = tx.send(HotkeyEvent::PromptPttDown);
                    } else {
                        active_mode = 1;
                        let _ = tx.send(HotkeyEvent::PttDown);
                    }
                }
            } else if active_mode != 0 {
                release_ticks = release_ticks.saturating_add(1);
                if release_ticks >= 4 {
                    let prev = active_mode;
                    active_mode = 0;
                    release_ticks = 0;
                    if prev == 2 {
                        let _ = tx.send(HotkeyEvent::PromptPttUp);
                    } else {
                        let _ = tx.send(HotkeyEvent::PttUp);
                    }
                }
            }

            let cont_combo = (cmd || ctrl) && shift && is_key_down(KVK_SPACE);
            if cont_combo && !cont_was_down {
                cont_was_down = true;
                let _ = tx.send(HotkeyEvent::ToggleContinuous);
            } else if !cont_combo {
                cont_was_down = false;
            }

            let ct_combo = (cmd || ctrl) && shift && is_key_down(KVK_ANSI_T);
            if ct_combo && !ct_was_down {
                ct_was_down = true;
                let _ = tx.send(HotkeyEvent::ToggleClickThrough);
            } else if !ct_combo {
                ct_was_down = false;
            }

            thread::sleep(Duration::from_millis(10));
        }
    });
}
