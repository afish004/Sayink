use crate::protocol::HotkeyEvent;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;
use windows::core::PWSTR;
use windows::Win32::Foundation::{
    GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM, POINT, RECT, WPARAM,
};
use windows::Win32::System::Threading::{
    CreateMutexW, OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_CAPITAL, VK_CONTROL,
    VK_F2, VK_LBUTTON, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_RCONTROL, VK_RMENU, VK_RSHIFT,
    VK_SPACE, VK_TAB, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetGUIThreadInfo, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, PostMessageW, SetWindowLongPtrW, SetWindowPos, GUITHREADINFO,
    GUI_INMENUMODE, GUI_POPUPMENUMODE, GWL_EXSTYLE, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOSIZE, WM_CANCELMODE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    WS_EX_TRANSPARENT,
};

/// Acquire a single-instance OS mutex so double-clicking Sayink.exe NEVER spawns duplicate hotkey listeners!
/// Returns false if another instance is already running.
pub fn acquire_single_instance_lock() -> bool {
    use windows::core::PCWSTR;
    let name: Vec<u16> = "Local\\SayinkSingleInstance_v1"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let h = CreateMutexW(None, false, PCWSTR(name.as_ptr()));
        if h.is_err() {
            return true; // fail open if OS mutex unavailable
        }
        // Keep handle alive for process lifetime by intentionally not closing it
        GetLastError() != ERROR_ALREADY_EXISTS
    }
}

pub fn get_cursor_pos() -> Option<(i32, i32)> {
    unsafe {
        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_ok() {
            Some((pt.x, pt.y))
        } else {
            None
        }
    }
}

pub fn get_window_rect(hwnd_raw: isize) -> Option<(i32, i32, i32, i32)> {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
        let mut rc = RECT::default();
        if GetWindowRect(hwnd, &mut rc).is_ok() {
            Some((rc.left, rc.top, rc.right, rc.bottom))
        } else {
            None
        }
    }
}

#[inline]
pub fn is_left_mouse_down() -> bool {
    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 }
}

pub fn set_window_pos_noactivate(hwnd_raw: isize, x: i32, y: i32) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// Directly & synchronously toggle WS_EX_TRANSPARENT on the overlay HWND (0.001ms, never stuck!).
pub fn set_click_through_raw(hwnd_raw: isize, ignore: bool) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
        let mut ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        let mask = WS_EX_TRANSPARENT.0 as isize;
        if ignore {
            ex |= mask;
        } else {
            ex &= !mask;
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
    }
}

pub fn is_autostart_enabled() -> bool {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("reg")
        .args([
            "query",
            r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
            "/v",
            "Sayink",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn set_autostart_enabled(enabled: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let val = format!("\"{}\"", exe.to_string_lossy());
        let status = std::process::Command::new("reg")
            .args([
                "add",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "Sayink",
                "/t",
                "REG_SZ",
                "/d",
                &val,
                "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status()
            .map_err(|e| e.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("Failed to register startup entry".to_string())
        }
    } else {
        let _ = std::process::Command::new("reg")
            .args([
                "delete",
                r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                "/v",
                "Sayink",
                "/f",
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        Ok(())
    }
}

pub fn hotkey_name_to_vk(name: &str) -> u32 {
    match name {
        "F2" => VK_F2.0 as u32,
        "RightCtrl" => VK_RCONTROL.0 as u32,
        "CapsLock" => VK_CAPITAL.0 as u32,
        "LeftAlt" => VK_LMENU.0 as u32,
        _ => VK_RMENU.0 as u32, // Default: Right Alt
    }
}

/// Apply WS_EX_NOACTIVATE + WS_EX_TOOLWINDOW + WS_EX_TOPMOST without setting WS_EX_LAYERED
/// (WebView2 DirectComposition transparency breaks if WS_EX_LAYERED is forced without attributes;
/// click-through is handled natively by Tauri's set_ignore_cursor_events).
pub fn apply_overlay_flags(hwnd_raw: isize, _click_through: bool) {
    unsafe {
        let hwnd = HWND(hwnd_raw as *mut std::ffi::c_void);
        let mut ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        ex |= (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0 | WS_EX_TOPMOST.0) as isize;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

/// Read the executable filename (lowercase) of the current foreground window for Game Guard.
pub fn get_foreground_process_name() -> Option<String> {
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 512];
        let mut size = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buf.as_mut_ptr()),
            &mut size,
        )
        .is_ok();
        let _ = windows::Win32::Foundation::CloseHandle(handle);
        if !ok || size == 0 {
            return None;
        }
        let full = String::from_utf16_lossy(&buf[..size as usize]);
        Path::new(&full)
            .file_name()
            .map(|n| n.to_string_lossy().to_ascii_lowercase())
    }
}

fn make_key_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) as u16 };
    let mut flags = if key_up {
        KEYEVENTF_KEYUP
    } else {
        Default::default()
    };
    if vk == VK_RMENU || vk == VK_RCONTROL {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Inject Windows unassigned dummy key (0xE8, same as AutoHotkey #MenuMaskKey) while Alt is held
/// so releasing RightAlt/LeftAlt NEVER activates native Win32 Menu Bars (Sublime Text / Word / Notepad++ / Excel)!
fn send_alt_menu_mask() {
    const VK_MENU_MASK: VIRTUAL_KEY = VIRTUAL_KEY(0xE8);
    let mask = [
        make_key_input(VK_MENU_MASK, false),
        make_key_input(VK_MENU_MASK, true),
    ];
    unsafe {
        SendInput(&mask, std::mem::size_of::<INPUT>() as i32);
    }
}

/// If the foreground Win32 window (e.g. Sublime Text / Notepad++ / Word) still entered Menu Bar mode,
/// exit it cleanly via WM_CANCELMODE without sending Escape (which could dismiss dialogs or Vim modes).
fn dismiss_foreground_menu_bar_if_active() {
    unsafe {
        let fg = GetForegroundWindow();
        if fg.0.is_null() {
            return;
        }
        let tid = GetWindowThreadProcessId(fg, None);
        if tid == 0 {
            return;
        }
        let mut info = GUITHREADINFO {
            cbSize: std::mem::size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        if GetGUIThreadInfo(tid, &mut info).is_ok() {
            let in_menu = (info.flags.0 & (GUI_INMENUMODE.0 | GUI_POPUPMENUMODE.0)) != 0;
            if in_menu {
                let target = if !info.hwndFocus.0.is_null() {
                    info.hwndFocus
                } else {
                    fg
                };
                let _ = PostMessageW(target, WM_CANCELMODE, WPARAM(0), LPARAM(0));
                thread::sleep(Duration::from_millis(12));
            }
        }
    }
}

/// Preserve existing clipboard text -> write text (with 3-attempt lock retry) -> SendInput Ctrl+V -> restore original clipboard.
/// Works seamlessly across Electron (VS Code / Feishu / Chrome), native Win32 menu-bar apps (Sublime Text / Word / Notepad++),
/// and remote desktop clients (UU Remote / GameViewer / ToDesk / Sunlogin / RDP / Parsec).
pub fn paste_text_preserving_clipboard(text: &str, is_remote_desktop: bool) -> Result<(), String> {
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

    thread::sleep(Duration::from_millis(if is_remote_desktop { 450 } else { 10 }));

    // Only release Alt if physically still held (masked with 0xE8 so releasing it NEVER focuses a Win32 menu bar!)
    let ralt_down = is_vk_down(VK_RMENU.0 as u32);
    let lalt_down = is_vk_down(VK_LMENU.0 as u32);
    if ralt_down || lalt_down {
        send_alt_menu_mask();
        let mut rel = Vec::with_capacity(2);
        if ralt_down {
            rel.push(make_key_input(VK_RMENU, true));
        }
        if lalt_down {
            rel.push(make_key_input(VK_LMENU, true));
        }
        unsafe {
            SendInput(&rel, std::mem::size_of::<INPUT>() as i32);
        }
        thread::sleep(Duration::from_millis(if is_remote_desktop { 25 } else { 8 }));
    }

    if !is_remote_desktop {
        dismiss_foreground_menu_bar_if_active();
    }

    unsafe {
        let step_ms = if is_remote_desktop { 40 } else { 5 };
        let ctrl_down = [make_key_input(VK_LCONTROL, false)];
        SendInput(&ctrl_down, std::mem::size_of::<INPUT>() as i32);
        thread::sleep(Duration::from_millis(step_ms));

        let v_down = [make_key_input(VK_V, false)];
        SendInput(&v_down, std::mem::size_of::<INPUT>() as i32);
        thread::sleep(Duration::from_millis(step_ms));

        let v_up = [make_key_input(VK_V, true)];
        SendInput(&v_up, std::mem::size_of::<INPUT>() as i32);
        thread::sleep(Duration::from_millis(if is_remote_desktop { 30 } else { 5 }));

        let ctrl_up = [make_key_input(VK_LCONTROL, true)];
        SendInput(&ctrl_up, std::mem::size_of::<INPUT>() as i32);
    }

    // For remote desktop sessions, keep the newly transcribed text in the clipboard (do NOT overwrite back to old clipboard!)
    // so network clipboard sync to Mac/remote PC never races with restore!
    if !is_remote_desktop {
        thread::sleep(Duration::from_millis(135));
        if let Some(prev) = previous {
            if let Ok(mut cb_restore) = arboard::Clipboard::new() {
                let _ = cb_restore.set_text(prev);
            }
        }
    }
    Ok(())
}

#[inline]
fn is_vk_down(vk: u32) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

/// Zero-hook, anti-cheat friendly 16ms GetAsyncKeyState detector (immune to WH_KEYBOARD_LL drops).
/// - Hold PTT key alone => Normal dictation (Chinese paste + bypass English bookmark)
/// - Hold Ctrl + PTT key (or Shift + RightCtrl when PTT is RightCtrl) => Prompt Coach dictation!
pub fn start_hotkey_hook(ptt_vk: Arc<AtomicU32>, tx: UnboundedSender<HotkeyEvent>) {
    thread::spawn(move || {
        let mut active_mode: u8 = 0; // 0 = idle, 1 = ptt, 2 = prompt_ptt
        let mut release_ticks: u8 = 0; // 180ms debounce so brief keyboard/Alt flickers NEVER cut off speech!
        let mut cont_was_down = false;
        let mut ct_was_down = false;

        loop {
            let vk = ptt_vk.load(Ordering::Relaxed);
            let tab_down = is_vk_down(VK_TAB.0 as u32);
            let ptt_down = is_vk_down(vk) && !tab_down;
            let ctrl = is_vk_down(VK_CONTROL.0 as u32);
            let shift = is_vk_down(VK_LSHIFT.0 as u32) || is_vk_down(VK_RSHIFT.0 as u32);
            // If PTT key itself is RightCtrl, use Shift+RightCtrl for Prompt Coach; otherwise Ctrl+PTT!
            let prompt_mod = if vk == VK_RCONTROL.0 as u32 { shift } else { ctrl };

            if ptt_down {
                release_ticks = 0;
                if active_mode == 0 {
                    // Mask Alt press immediately so releasing RightAlt/LeftAlt NEVER activates native Win32 Menu Bars (Sublime Text / Word / Notepad++)!
                    if vk == VK_RMENU.0 as u32 || vk == VK_LMENU.0 as u32 {
                        send_alt_menu_mask();
                    }
                    if prompt_mod {
                        active_mode = 2;
                        let _ = tx.send(HotkeyEvent::PromptPttDown);
                    } else {
                        active_mode = 1;
                        let _ = tx.send(HotkeyEvent::PttDown);
                    }
                } else if active_mode == 1 && prompt_mod {
                    // Seamlessly upgrade to Prompt Coach if user pressed PTT slightly before Ctrl
                    active_mode = 2;
                    let _ = tx.send(HotkeyEvent::PromptPttDown);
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

            let cont_combo = ctrl && shift && is_vk_down(VK_SPACE.0 as u32);
            if cont_combo && !cont_was_down {
                cont_was_down = true;
                // Intentionally disabled: Ctrl+Shift+Space conflicts with Windows IME / IDE shortcuts and caused accidental 2-min background recordings!
                let _ = &tx;
            } else if !cont_combo {
                cont_was_down = false;
            }

            let ct_combo = ctrl && shift && is_vk_down(0x54); // 'T'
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
