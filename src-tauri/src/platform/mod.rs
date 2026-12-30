#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "windows")]
pub use self::windows::*;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "macos")]
pub use self::macos::*;

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod fallback {
    use crate::protocol::HotkeyEvent;
    use std::sync::atomic::AtomicU32;
    use std::sync::Arc;
    use tokio::sync::mpsc::UnboundedSender;

    pub fn configure_realtime_qos() {}
    pub fn show_error_dialog(title: &str, message: &str) {
        eprintln!("[{title}] {message}");
    }
    pub fn acquire_single_instance_lock() -> bool {
        true
    }
    pub fn hotkey_name_to_vk(_name: &str) -> u32 {
        0
    }
    pub fn apply_overlay_flags(_hwnd: isize, _click_through: bool) {}
    pub fn get_foreground_process_name() -> Option<String> {
        None
    }
    pub fn get_cursor_pos() -> Option<(i32, i32)> {
        None
    }
    pub fn get_window_rect(_hwnd: isize) -> Option<(i32, i32, i32, i32)> {
        None
    }
    pub fn is_left_mouse_down() -> bool {
        false
    }
    pub fn set_window_pos_noactivate(_hwnd: isize, _x: i32, _y: i32) {}
    pub fn set_click_through_raw(_hwnd: isize, _ignore: bool) {}
    pub fn is_autostart_enabled() -> bool {
        false
    }
    pub fn set_autostart_enabled(_enabled: bool) -> Result<(), String> {
        Ok(())
    }
    pub fn is_foreground_elevated_uipi_blocked() -> bool {
        false
    }
    pub fn paste_text_preserving_clipboard(
        _text: &str,
        _fg_proc: &str,
        _is_remote_desktop: bool,
        _uipi_blocked: bool,
    ) -> Result<bool, String> {
        Ok(true)
    }
    pub fn start_hotkey_hook(_ptt_vk: Arc<AtomicU32>, _tx: UnboundedSender<HotkeyEvent>) {}
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub use self::fallback::*;
