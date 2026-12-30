use crate::protocol::HotkeyEvent;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use tokio::sync::mpsc::UnboundedSender;
use windows::core::PWSTR;
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, HWND, LPARAM, POINT, RECT, WPARAM,
};
use windows::Win32::Security::{GetTokenInformation, TokenElevation, TOKEN_ELEVATION, TOKEN_QUERY};
use windows::Win32::System::Threading::{
    CreateMutexW, GetCurrentProcess, OpenProcess, OpenProcessToken, QueryFullProcessImageNameW,
    SetPriorityClass, SetProcessInformation, ProcessPowerThrottling,
    ABOVE_NORMAL_PRIORITY_CLASS, PROCESS_NAME_WIN32, PROCESS_POWER_THROTTLING_CURRENT_VERSION,
    PROCESS_POWER_THROTTLING_EXECUTION_SPEED, PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
    PROCESS_POWER_THROTTLING_STATE, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, MapVirtualKeyW, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, MAPVK_VK_TO_VSC, VIRTUAL_KEY, VK_CAPITAL, VK_CONTROL,
    VK_F2, VK_INSERT, VK_LBUTTON, VK_LCONTROL, VK_LMENU, VK_LSHIFT, VK_RCONTROL, VK_RMENU,
    VK_RSHIFT, VK_TAB, VK_V,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetForegroundWindow, GetGUIThreadInfo, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, MessageBoxW, PostMessageW, SetWindowLongPtrW, SetWindowPos,
    GUITHREADINFO, GUI_INMENUMODE, GUI_POPUPMENUMODE, GWL_EXSTYLE, HWND_TOPMOST, MB_ICONERROR,
    MB_OK, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WM_CANCELMODE,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT,
};

/// Show a native Win32 error alert so missing DLLs/models never fail silently without a console window.
pub fn show_error_dialog(title: &str, message: &str) {
    use windows::core::PCWSTR;
    let w_title: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
    let w_msg: Vec<u16> = message.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let _ = MessageBoxW(
            HWND::default(),
            PCWSTR(w_msg.as_ptr()),
            PCWSTR(w_title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

/// Opt out of Windows 11 Background EcoQoS / Intel Hybrid E-Core demotion & timer coalescing.
/// Because Sayink uses WS_EX_NOACTIVATE (never takes foreground focus), Windows 11 Thread Director
/// otherwise demotes it to slow E-cores behind browsers/IDEs/Wallpaper Engine after boot/idle.
/// Uses 0% CPU at idle while guaranteeing instant P-core preemption during the ~100ms ASR burst.
pub fn configure_realtime_qos() {
    unsafe {
        let proc = GetCurrentProcess();
        let _ = SetPriorityClass(proc, ABOVE_NORMAL_PRIORITY_CLASS);
        let state = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED
                | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
            StateMask: 0,
        };
        let _ = SetProcessInformation(
            proc,
            ProcessPowerThrottling,
            &state as *const _ as *const std::ffi::c_void,
            std::mem::size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32,
        );
    }
}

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

fn is_token_elevated(process_handle: HANDLE) -> Option<bool> {
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(process_handle, TOKEN_QUERY, &mut token).is_err() {
            return None;
        }
        let mut elev = TOKEN_ELEVATION::default();
        let mut ret_len: u32 = 0;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some(&mut elev as *mut _ as *mut std::ffi::c_void),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut ret_len,
        )
        .is_ok();
        let _ = CloseHandle(token);
        if ok {
            Some(elev.TokenIsElevated != 0)
        } else {
            None
        }
    }
}

fn is_self_elevated() -> bool {
    static SELF_ELEV: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *SELF_ELEV.get_or_init(|| unsafe { is_token_elevated(GetCurrentProcess()).unwrap_or(false) })
}

/// Detect whether Windows UIPI will silently block SendInput to the current foreground window
/// (foreground app is running as Administrator while Sayink is running as normal user).
pub fn is_foreground_elevated_uipi_blocked() -> bool {
    if is_self_elevated() {
        return false;
    }
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return false;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 || pid == std::process::id() {
            return false;
        }
        match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            Ok(handle) => {
                // If we cannot query its token or its token is elevated -> UIPI blocks SendInput!
                let blocked = is_token_elevated(handle).unwrap_or(true);
                let _ = CloseHandle(handle);
                blocked
            }
            Err(_) => true, // ERROR_ACCESS_DENIED -> higher integrity / elevated process
        }
    }
}

/// Terminals where Ctrl+V prints literal `^V` instead of pasting; Shift+Insert works universally across all of them!
pub fn is_terminal_process(proc_name: &str) -> bool {
    let low = proc_name.trim().to_ascii_lowercase();
    matches!(
        low.as_str(),
        "cmd.exe"
            | "powershell.exe"
            | "pwsh.exe"
            | "windowsterminal.exe"
            | "mintty.exe"
            | "putty.exe"
            | "xshell.exe"
            | "xshellcore.exe"
            | "mobaxterm.exe"
            | "alacritty.exe"
            | "wezterm-gui.exe"
            | "conemu.exe"
            | "conemu64.exe"
            | "securecrt.exe"
            | "tabby.exe"
            | "hyper.exe"
            | "kitty.exe"
            | "cmder.exe"
    )
}

fn make_key_input(vk: VIRTUAL_KEY, key_up: bool) -> INPUT {
    let scan = unsafe { MapVirtualKeyW(vk.0 as u32, MAPVK_VK_TO_VSC) as u16 };
    let mut flags = if key_up {
        KEYEVENTF_KEYUP
    } else {
        Default::default()
    };
    if vk == VK_RMENU || vk == VK_RCONTROL || vk == VK_INSERT {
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

/// Preserve existing clipboard text -> write text (with 3-attempt lock retry) -> paste -> safely restore original clipboard.
/// Universal compatibility across:
/// - Standard Electron / Chromium / Office / IDE / native Win32 menu-bar apps (Sublime Text / Word / Notepad++ / JetBrains): masked Alt + WM_CANCELMODE + stepped Ctrl+V;
/// - Terminals (Windows Terminal / Git Bash / mintty / CMD / PowerShell / PuTTY / Xshell / Alacritty / WezTerm): Shift+Insert (never prints `^V`!);
/// - Remote desktop clients (UU Remote / GameViewer / ToDesk / Sunlogin / RDP / Parsec): 450ms sync wait + stepped hardware-scancode Ctrl+V + keep clipboard;
/// - Elevated Administrator targets (UIPI blocked): preserves text in clipboard (no restore clobber!) so user can press Ctrl+V directly.
pub fn paste_text_preserving_clipboard(
    text: &str,
    fg_proc: &str,
    is_remote_desktop: bool,
    uipi_blocked: bool,
) -> Result<bool, String> {
    let use_shift_insert = !is_remote_desktop && is_terminal_process(fg_proc);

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

    // If foreground window is Administrator and Sayink is normal user, UIPI would drop SendInput silently.
    // Keep transcribed text safely in clipboard so user never loses their speech!
    if uipi_blocked {
        return Ok(false);
    }

    thread::sleep(Duration::from_millis(if is_remote_desktop { 450 } else { 3 }));

    // Release any stray physically held modifiers so AltGr/Shift/Alt never corrupt Ctrl+V into Ctrl+Shift+V or Ctrl+Alt+V!
    let ralt_down = is_vk_down(VK_RMENU.0 as u32);
    let lalt_down = is_vk_down(VK_LMENU.0 as u32);
    let lshift_down = is_vk_down(VK_LSHIFT.0 as u32);
    let rshift_down = is_vk_down(VK_RSHIFT.0 as u32);
    let lctrl_down = is_vk_down(VK_LCONTROL.0 as u32);
    let rctrl_down = is_vk_down(VK_RCONTROL.0 as u32);
    if ralt_down || lalt_down || lshift_down || rshift_down || lctrl_down || rctrl_down {
        if ralt_down || lalt_down {
            send_alt_menu_mask();
        }
        let mut rel = Vec::with_capacity(6);
        if ralt_down {
            rel.push(make_key_input(VK_RMENU, true));
        }
        if lalt_down {
            rel.push(make_key_input(VK_LMENU, true));
        }
        if lshift_down {
            rel.push(make_key_input(VK_LSHIFT, true));
        }
        if rshift_down {
            rel.push(make_key_input(VK_RSHIFT, true));
        }
        if lctrl_down {
            rel.push(make_key_input(VK_LCONTROL, true));
        }
        if rctrl_down {
            rel.push(make_key_input(VK_RCONTROL, true));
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
        let step_ms = if is_remote_desktop { 40 } else { 3 };
        let (mod_vk, key_vk) = if use_shift_insert {
            (VK_LSHIFT, VK_INSERT)
        } else {
            (VK_LCONTROL, VK_V)
        };

        let mod_down = [make_key_input(mod_vk, false)];
        SendInput(&mod_down, std::mem::size_of::<INPUT>() as i32);
        thread::sleep(Duration::from_millis(step_ms));

        let k_down = [make_key_input(key_vk, false)];
        SendInput(&k_down, std::mem::size_of::<INPUT>() as i32);
        thread::sleep(Duration::from_millis(step_ms));

        let k_up = [make_key_input(key_vk, true)];
        SendInput(&k_up, std::mem::size_of::<INPUT>() as i32);
        thread::sleep(Duration::from_millis(if is_remote_desktop { 30 } else { 3 }));

        let mod_up = [make_key_input(mod_vk, true)];
        SendInput(&mod_up, std::mem::size_of::<INPUT>() as i32);
    }

    // For local sessions, wait 320ms (safe for heavy JVM/JetBrains/Word/Notion apps!) and restore ONLY if clipboard still holds our text.
    // For remote desktop sessions, keep newly transcribed text in clipboard so network clipboard sync never races with restore.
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
fn is_vk_down(vk: u32) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

/// Zero-hook, anti-cheat friendly 16ms GetAsyncKeyState detector (immune to WH_KEYBOARD_LL drops).
/// - Hold PTT key alone => Normal dictation (Chinese paste + bypass English bookmark)
/// - Hold Ctrl + PTT key (or Shift + RightCtrl when PTT is RightCtrl) => Prompt Coach dictation!
pub fn start_hotkey_hook(ptt_vk: Arc<AtomicU32>, tx: UnboundedSender<HotkeyEvent>) {
    thread::spawn(move || {
        let mut active_mode: u8 = 0; // 0 = idle, 1 = ptt
        let mut release_ticks: u8 = 0; // 40ms debounce so brief keyboard/Alt flickers NEVER cut off speech!
        let mut ct_was_down = false;

        loop {
            let vk = ptt_vk.load(Ordering::Relaxed);
            let tab_down = is_vk_down(VK_TAB.0 as u32);
            let ptt_down = is_vk_down(vk) && !tab_down;
            let ctrl = is_vk_down(VK_CONTROL.0 as u32);
            let shift = is_vk_down(VK_LSHIFT.0 as u32) || is_vk_down(VK_RSHIFT.0 as u32);

            if ptt_down {
                release_ticks = 0;
                if active_mode == 0 {
                    // Mask Alt press immediately so releasing RightAlt/LeftAlt NEVER activates native Win32 Menu Bars (Sublime Text / Word / Notepad++)!
                    // Works identically on international AltGr keyboard layouts (where RightAlt also signals LeftCtrl).
                    if vk == VK_RMENU.0 as u32 || vk == VK_LMENU.0 as u32 {
                        send_alt_menu_mask();
                    }
                    active_mode = 1;
                    let _ = tx.send(HotkeyEvent::PttDown);
                }
            } else if active_mode != 0 {
                release_ticks = release_ticks.saturating_add(1);
                if release_ticks >= 2 {
                    active_mode = 0;
                    release_ticks = 0;
                    let _ = tx.send(HotkeyEvent::PttUp);
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_detection_routes_shift_insert_accurately() {
        assert!(is_terminal_process("WindowsTerminal.exe"));
        assert!(is_terminal_process("mintty.exe"));
        assert!(is_terminal_process("CMD.EXE"));
        assert!(is_terminal_process("powershell.exe"));
        assert!(is_terminal_process("alacritty.exe"));
        assert!(is_terminal_process("xshell.exe"));
        assert!(!is_terminal_process("sublime_text.exe"));
        assert!(!is_terminal_process("Code.exe"));
        assert!(!is_terminal_process("WINWORD.EXE"));
        assert!(!is_terminal_process("WeChat.exe"));
    }
}
