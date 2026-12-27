use serde_json::Value;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub struct TranslationResult {
    pub text: String,
    pub direction: String,
    pub ms: u64,
}

pub fn detect_direction(text: &str, source_lang: &str, pref: &str) -> &'static str {
    if pref == "zh-en" {
        return "zh-en";
    }
    if pref == "en-zh" {
        return "en-zh";
    }
    if source_lang == "zh" || source_lang == "yue" {
        return "zh-en";
    }
    if source_lang == "en" {
        return "en-zh";
    }
    let cjk = text.chars().filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c)).count();
    let ascii = text.chars().filter(|c| c.is_ascii_alphabetic()).count();
    if cjk >= 1 && cjk * 2 >= ascii {
        "zh-en"
    } else {
        "en-zh"
    }
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for b in input.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{:02X}", b));
            }
        }
    }
    out
}

fn unix_secs_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[cfg(target_os = "windows")]
fn shared_winhttp_session(use_proxy: bool) -> Option<*mut std::ffi::c_void> {
    use windows::core::PCWSTR;
    use windows::Win32::Networking::WinHttp::{
        WinHttpOpen, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_ACCESS_TYPE_NO_PROXY,
    };

    static PROXY_SESSION: OnceLock<usize> = OnceLock::new();
    static DIRECT_SESSION: OnceLock<usize> = OnceLock::new();

    let slot = if use_proxy {
        &PROXY_SESSION
    } else {
        &DIRECT_SESSION
    };
    let access_type = if use_proxy {
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
    } else {
        WINHTTP_ACCESS_TYPE_NO_PROXY
    };

    let ptr = *slot.get_or_init(|| {
        let ua: Vec<u16> = "Sayink/1.0".encode_utf16().chain(std::iter::once(0)).collect();
        let h = unsafe {
            WinHttpOpen(
                PCWSTR(ua.as_ptr()),
                access_type,
                PCWSTR::null(),
                PCWSTR::null(),
                0,
            )
        };
        h as usize
    });
    if ptr == 0 {
        None
    } else {
        Some(ptr as *mut std::ffi::c_void)
    }
}

/// Zero-RAM native Windows WinHTTP GET returning (status_code, body) with persistent Keep-Alive pooling.
/// Supports both system-proxy mode and direct no-proxy mode (bypassing shared VPN 429 rate-limits!).
#[cfg(target_os = "windows")]
fn http_get(host: &str, path_and_query: &str, timeout_ms: i32, use_proxy: bool) -> Option<(u32, String)> {
    use windows::core::PCWSTR;
    use windows::Win32::Networking::WinHttp::{
        WinHttpCloseHandle, WinHttpConnect, WinHttpOpenRequest, WinHttpQueryDataAvailable,
        WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse, WinHttpSendRequest,
        WinHttpSetTimeouts, WINHTTP_FLAG_SECURE, WINHTTP_QUERY_FLAG_NUMBER,
        WINHTTP_QUERY_STATUS_CODE,
    };

    let h_session = shared_winhttp_session(use_proxy)?;
    let to_wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let w_host = to_wide(host);
    let w_method = to_wide("GET");
    let w_path = to_wide(path_and_query);

    unsafe {
        let h_connect = WinHttpConnect(h_session, PCWSTR(w_host.as_ptr()), 443, 0);
        if h_connect.is_null() {
            return None;
        }

        let h_request = WinHttpOpenRequest(
            h_connect,
            PCWSTR(w_method.as_ptr()),
            PCWSTR(w_path.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if h_request.is_null() {
            let _ = WinHttpCloseHandle(h_connect);
            return None;
        }
        let _ = WinHttpSetTimeouts(h_request, timeout_ms, timeout_ms, timeout_ms, timeout_ms);

        let sent = WinHttpSendRequest(h_request, None, None, 0, 0, 0).is_ok()
            && WinHttpReceiveResponse(h_request, std::ptr::null_mut()).is_ok();

        let mut status: u32 = 0;
        let mut body = Vec::new();
        if sent {
            let mut status_len = std::mem::size_of::<u32>() as u32;
            let _ = WinHttpQueryHeaders(
                h_request,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                PCWSTR::null(),
                Some(&mut status as *mut u32 as *mut _),
                &mut status_len,
                std::ptr::null_mut(),
            );
            if status == 200 {
                loop {
                    let mut avail: u32 = 0;
                    if WinHttpQueryDataAvailable(h_request, &mut avail).is_err() || avail == 0 {
                        break;
                    }
                    let mut chunk = vec![0u8; avail as usize];
                    let mut read: u32 = 0;
                    if WinHttpReadData(
                        h_request,
                        chunk.as_mut_ptr() as *mut _,
                        avail,
                        &mut read,
                    )
                    .is_err()
                        || read == 0
                    {
                        break;
                    }
                    body.extend_from_slice(&chunk[..read as usize]);
                    if body.len() > 256 * 1024 {
                        break;
                    }
                }
            }
        }

        let _ = WinHttpCloseHandle(h_request);
        let _ = WinHttpCloseHandle(h_connect);

        if status == 0 {
            None
        } else {
            Some((status, String::from_utf8(body).unwrap_or_default()))
        }
    }
}

#[cfg(target_os = "macos")]
fn http_get(host: &str, path_and_query: &str, timeout_ms: i32, use_proxy: bool) -> Option<(u32, String)> {
    let url = format!("https://{host}{path_and_query}");
    let secs = ((timeout_ms as f64) / 1000.0).max(1.0);
    let mut cmd = std::process::Command::new("/usr/bin/curl");
    cmd.args(["-sS", "--max-time", &format!("{secs:.1}"), "-w", "\n%{http_code}"]);
    if !use_proxy {
        cmd.args(["--noproxy", "*"]);
    }
    let out = cmd.arg(&url).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let full = String::from_utf8(out.stdout).ok()?;
    let (body, code_str) = full.rsplit_once('\n')?;
    let code = code_str.trim().parse::<u32>().ok()?;
    Some((code, body.to_string()))
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn http_get(_host: &str, _path_and_query: &str, _timeout_ms: i32, _use_proxy: bool) -> Option<(u32, String)> {
    None
}

// 5-minute cooldown if Google GTX returns 429 so we skip straight to direct MyMemory without delay!
static GOOGLE_COOLDOWN_UNTIL: AtomicU64 = AtomicU64::new(0);

fn translate_google_gtx(text: &str, sl: &str, tl: &str) -> Option<String> {
    let now = unix_secs_now();
    if now < GOOGLE_COOLDOWN_UNTIL.load(Ordering::Relaxed) {
        return None;
    }
    let q = url_encode(text);
    let path = format!("/translate_a/single?client=gtx&sl={sl}&tl={tl}&dt=t&q={q}");
    let (status, raw) = http_get("translate.googleapis.com", &path, 1800, true)?;
    if status == 429 || status == 403 {
        GOOGLE_COOLDOWN_UNTIL.store(now.saturating_add(300), Ordering::Relaxed);
        return None;
    }
    if status != 200 || raw.is_empty() {
        return None;
    }
    let val: Value = serde_json::from_str(&raw).ok()?;
    let sentences = val.get(0)?.as_array()?;
    let mut out = String::new();
    for seg in sentences {
        if let Some(piece) = seg.get(0).and_then(|v| v.as_str()) {
            out.push_str(piece);
        }
    }
    let clean = out.trim().to_string();
    if clean.is_empty() { None } else { Some(clean) }
}

fn translate_mymemory(text: &str, sl: &str, tl: &str, use_proxy: bool) -> Option<String> {
    let q = url_encode(text);
    let path = format!("/get?q={q}&langpair={sl}|{tl}");
    let (status, raw) = http_get("api.mymemory.translated.net", &path, 2200, use_proxy)?;
    if status != 200 || raw.is_empty() {
        return None;
    }
    let val: Value = serde_json::from_str(&raw).ok()?;
    let out = val
        .get("responseData")
        .and_then(|d| d.get("translatedText"))
        .and_then(|v| v.as_str())?
        .trim()
        .to_string();
    if out.is_empty() || out.contains("MYMEMORY WARNING") {
        None
    } else {
        Some(out)
    }
}

/// Zero-RAM async bypass translation:
/// 1) Google GTX (via system proxy, auto 5-min cooldown on 429)
/// 2) MyMemory DIRECT (no-proxy broadband IP — bypasses shared VPN node 429!)
/// 3) MyMemory via system proxy (corporate proxy fallback)
pub fn translate_online_cached(
    text: &str,
    source_lang: &str,
    direction_pref: &str,
) -> Option<TranslationResult> {
    static CACHE: OnceLock<Mutex<HashMap<String, String>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));

    let clean = text.trim();
    if clean.is_empty() {
        return None;
    }

    let dir = detect_direction(clean, source_lang, direction_pref);
    let (sl, tl) = if dir == "zh-en" {
        ("zh-CN", "en")
    } else {
        ("en", "zh-CN")
    };
    let key = format!("{dir}:{clean}");

    if let Some(hit) = cache.lock().unwrap().get(&key).cloned() {
        return Some(TranslationResult {
            text: hit,
            direction: dir.to_string(),
            ms: 0,
        });
    }

    let t0 = Instant::now();
    let translated = translate_google_gtx(clean, sl, tl)
        .or_else(|| translate_mymemory(clean, sl, tl, false))
        .or_else(|| translate_mymemory(clean, sl, tl, true))?;
    let ms = t0.elapsed().as_millis() as u64;

    {
        let mut g = cache.lock().unwrap();
        if g.len() > 256 {
            g.clear();
        }
        g.insert(key, translated.clone());
    }

    Some(TranslationResult {
        text: translated,
        direction: dir.to_string(),
        ms,
    })
}
