use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_void};
use std::path::{Path, PathBuf};
use std::time::Instant;

const SAMPLE_RATE: i32 = 16_000;

// =========================================================================
// Byte-exact #[repr(C)] bindings for sherpa-onnx v2.0.4 C-API (c-api.h)
// =========================================================================

#[repr(C)]
struct SherpaOnnxFeatureConfig {
    sample_rate: i32,
    feature_dim: i32,
}

#[repr(C)]
struct SherpaOnnxOfflineTransducerModelConfig {
    encoder: *const c_char,
    decoder: *const c_char,
    joiner: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineParaformerModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineNemoEncDecCtcModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineWhisperModelConfig {
    encoder: *const c_char,
    decoder: *const c_char,
    language: *const c_char,
    task: *const c_char,
    tail_paddings: i32,
    enable_token_timestamps: i32,
    enable_segment_timestamps: i32,
}

#[repr(C)]
struct SherpaOnnxOfflineCanaryModelConfig {
    encoder: *const c_char,
    decoder: *const c_char,
    src_lang: *const c_char,
    tgt_lang: *const c_char,
    use_pnc: i32,
}

#[repr(C)]
struct SherpaOnnxOfflineCohereTranscribeModelConfig {
    encoder: *const c_char,
    decoder: *const c_char,
    language: *const c_char,
    use_punct: i32,
    use_itn: i32,
}

#[repr(C)]
struct SherpaOnnxOfflineFireRedAsrModelConfig {
    encoder: *const c_char,
    decoder: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineFireRedAsrCtcModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineW2vBertCtcModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineMoonshineModelConfig {
    preprocessor: *const c_char,
    encoder: *const c_char,
    uncached_decoder: *const c_char,
    cached_decoder: *const c_char,
    merged_decoder: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineTdnnModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineLMConfig {
    model: *const c_char,
    scale: f32,
}

#[repr(C)]
struct SherpaOnnxOfflineSenseVoiceModelConfig {
    model: *const c_char,
    language: *const c_char,
    use_itn: i32,
}

#[repr(C)]
struct SherpaOnnxOfflineDolphinModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineZipformerCtcModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineWenetCtcModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineOmnilingualAsrCtcModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineMedAsrCtcModelConfig {
    model: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineFunASRNanoModelConfig {
    encoder_adaptor: *const c_char,
    llm: *const c_char,
    embedding: *const c_char,
    tokenizer: *const c_char,
    system_prompt: *const c_char,
    user_prompt: *const c_char,
    max_new_tokens: i32,
    temperature: f32,
    top_p: f32,
    seed: i32,
    language: *const c_char,
    itn: i32,
    hotwords: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineQwen3ASRModelConfig {
    conv_frontend: *const c_char,
    encoder: *const c_char,
    decoder: *const c_char,
    tokenizer: *const c_char,
    max_total_len: i32,
    max_new_tokens: i32,
    temperature: f32,
    top_p: f32,
    seed: i32,
    hotwords: *const c_char,
}

#[repr(C)]
struct SherpaOnnxKaldiModelConfig {
    model_dir: *const c_char,
}

#[repr(C)]
struct SherpaOnnxHomophoneReplacerConfig {
    dict_dir: *const c_char,
    lexicon: *const c_char,
    rule_fsts: *const c_char,
}

#[repr(C)]
struct SherpaOnnxOfflineCtcFstDecoderConfig {
    graph: *const c_char,
    max_active: i32,
}

#[repr(C)]
struct SherpaOnnxOfflineModelConfig {
    transducer: SherpaOnnxOfflineTransducerModelConfig,
    paraformer: SherpaOnnxOfflineParaformerModelConfig,
    nemo_ctc: SherpaOnnxOfflineNemoEncDecCtcModelConfig,
    whisper: SherpaOnnxOfflineWhisperModelConfig,
    tdnn: SherpaOnnxOfflineTdnnModelConfig,
    tokens: *const c_char,
    num_threads: i32,
    debug: i32,
    provider: *const c_char,
    model_type: *const c_char,
    modeling_unit: *const c_char,
    bpe_vocab: *const c_char,
    telespeech_ctc: *const c_char,
    sense_voice: SherpaOnnxOfflineSenseVoiceModelConfig,
    moonshine: SherpaOnnxOfflineMoonshineModelConfig,
    fire_red_asr: SherpaOnnxOfflineFireRedAsrModelConfig,
    dolphin: SherpaOnnxOfflineDolphinModelConfig,
    zipformer_ctc: SherpaOnnxOfflineZipformerCtcModelConfig,
    canary: SherpaOnnxOfflineCanaryModelConfig,
    wenet_ctc: SherpaOnnxOfflineWenetCtcModelConfig,
    omnilingual: SherpaOnnxOfflineOmnilingualAsrCtcModelConfig,
    medasr: SherpaOnnxOfflineMedAsrCtcModelConfig,
    funasr_nano: SherpaOnnxOfflineFunASRNanoModelConfig,
    fire_red_asr_ctc: SherpaOnnxOfflineFireRedAsrCtcModelConfig,
    qwen3_asr: SherpaOnnxOfflineQwen3ASRModelConfig,
    cohere_transcribe: SherpaOnnxOfflineCohereTranscribeModelConfig,
    w2v_bert_ctc: SherpaOnnxOfflineW2vBertCtcModelConfig,
    kaldi: SherpaOnnxKaldiModelConfig,
}

#[repr(C)]
struct SherpaOnnxOfflineRecognizerConfig {
    feat_config: SherpaOnnxFeatureConfig,
    model_config: SherpaOnnxOfflineModelConfig,
    lm_config: SherpaOnnxOfflineLMConfig,
    decoding_method: *const c_char,
    max_active_paths: i32,
    hotwords_file: *const c_char,
    hotwords_score: f32,
    rule_fsts: *const c_char,
    rule_fars: *const c_char,
    blank_penalty: f32,
    hr: SherpaOnnxHomophoneReplacerConfig,
    ctc_fst_decoder_config: SherpaOnnxOfflineCtcFstDecoderConfig,
}

#[repr(C)]
struct SherpaOnnxOfflineRecognizerResult {
    text: *const c_char,
    timestamps: *mut f32,
    count: i32,
    tokens: *const c_char,
    tokens_arr: *const *const c_char,
    json: *const c_char,
    lang: *const c_char,
    emotion: *const c_char,
    event: *const c_char,
    durations: *mut f32,
    ys_log_probs: *mut f32,
    segment_timestamps: *const f32,
    segment_durations: *const f32,
    segment_texts: *const c_char,
    segment_texts_arr: *const *const c_char,
    segment_count: i32,
}

type FnCreateOfflineRecognizer =
    unsafe extern "C" fn(*const SherpaOnnxOfflineRecognizerConfig) -> *const c_void;
type FnDestroyOfflineRecognizer = unsafe extern "C" fn(*const c_void);
type FnCreateOfflineStream = unsafe extern "C" fn(*const c_void) -> *const c_void;
type FnDestroyOfflineStream = unsafe extern "C" fn(*const c_void);
type FnAcceptWaveformOffline = unsafe extern "C" fn(*const c_void, i32, *const f32, i32);
type FnDecodeOfflineStream = unsafe extern "C" fn(*const c_void, *const c_void);
type FnGetOfflineStreamResult =
    unsafe extern "C" fn(*const c_void) -> *const SherpaOnnxOfflineRecognizerResult;
type FnDestroyOfflineRecognizerResult =
    unsafe extern "C" fn(*const SherpaOnnxOfflineRecognizerResult);

struct SherpaApi {
    create_recognizer: FnCreateOfflineRecognizer,
    destroy_recognizer: FnDestroyOfflineRecognizer,
    create_stream: FnCreateOfflineStream,
    destroy_stream: FnDestroyOfflineStream,
    accept_waveform: FnAcceptWaveformOffline,
    decode_stream: FnDecodeOfflineStream,
    get_result: FnGetOfflineStreamResult,
    destroy_result: FnDestroyOfflineRecognizerResult,
}

#[cfg(target_os = "windows")]
fn load_sherpa_api(root_dir: &Path) -> Result<SherpaApi, String> {
    use windows::core::{PCSTR, PCWSTR};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    let to_wide = |p: &Path| -> Vec<u16> {
        p.as_os_str()
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect()
    };

    // Stop OpenMP/ONNX Runtime from busy-spinning CPU cores at idle
    std::env::set_var("OMP_WAIT_POLICY", "PASSIVE");
    std::env::set_var("OMP_NUM_THREADS", "4");

    // Preload onnxruntime.dll from app root (or fallback to engine/.venv)
    let ort_candidates = [
        root_dir.join("onnxruntime.dll"),
        root_dir.join("engine/.venv/Lib/site-packages/sherpa_onnx/lib/onnxruntime.dll"),
    ];
    for p in &ort_candidates {
        if p.exists() {
            let w = to_wide(p);
            let _ = unsafe { LoadLibraryW(PCWSTR(w.as_ptr())) };
            break;
        }
    }

    let c_api_candidates = [
        root_dir.join("sherpa-onnx-c-api.dll"),
        root_dir.join("engine/.venv/Lib/site-packages/sherpa_onnx/lib/sherpa-onnx-c-api.dll"),
    ];
    let dll_path = c_api_candidates
        .iter()
        .find(|p| p.exists())
        .ok_or_else(|| "缺少 sherpa-onnx-c-api.dll，请确认它与主程序在同一目录".to_string())?;

    let w_dll = to_wide(dll_path);
    let hmod = unsafe { LoadLibraryW(PCWSTR(w_dll.as_ptr())) }
        .map_err(|e| format!("加载 sherpa-onnx-c-api.dll 失败: {e}"))?;

    macro_rules! load_sym {
        ($name:literal, $ty:ty) => {{
            let cname = concat!($name, "\0");
            let ptr = unsafe { GetProcAddress(hmod, PCSTR(cname.as_ptr())) }
                .ok_or_else(|| format!("DLL 缺少导出符号: {}", $name))?;
            unsafe { std::mem::transmute::<_, $ty>(ptr) }
        }};
    }

    Ok(SherpaApi {
        create_recognizer: load_sym!("SherpaOnnxCreateOfflineRecognizer", FnCreateOfflineRecognizer),
        destroy_recognizer: load_sym!("SherpaOnnxDestroyOfflineRecognizer", FnDestroyOfflineRecognizer),
        create_stream: load_sym!("SherpaOnnxCreateOfflineStream", FnCreateOfflineStream),
        destroy_stream: load_sym!("SherpaOnnxDestroyOfflineStream", FnDestroyOfflineStream),
        accept_waveform: load_sym!("SherpaOnnxAcceptWaveformOffline", FnAcceptWaveformOffline),
        decode_stream: load_sym!("SherpaOnnxDecodeOfflineStream", FnDecodeOfflineStream),
        get_result: load_sym!("SherpaOnnxGetOfflineStreamResult", FnGetOfflineStreamResult),
        destroy_result: load_sym!("SherpaOnnxDestroyOfflineRecognizerResult", FnDestroyOfflineRecognizerResult),
    })
}

#[cfg(target_os = "macos")]
fn load_sherpa_api(root_dir: &Path) -> Result<SherpaApi, String> {
    const RTLD_NOW: i32 = 2;
    const RTLD_GLOBAL: i32 = 8;

    extern "C" {
        fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
    }

    std::env::set_var("OMP_WAIT_POLICY", "PASSIVE");
    std::env::set_var("OMP_NUM_THREADS", "4");

    // Search root_dir, exe_dir (Contents/MacOS), Contents/Frameworks, and lib/
    let mut search_dirs: Vec<PathBuf> = vec![
        root_dir.to_path_buf(),
        root_dir.join("../Frameworks"),
        root_dir.join("lib"),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            search_dirs.push(dir.to_path_buf());
            search_dirs.push(dir.join("../Frameworks"));
        }
    }

    // Preload libonnxruntime*.dylib (handles both libonnxruntime.dylib and versioned libonnxruntime.1.*.dylib)
    let mut ort_loaded = false;
    for dir in &search_dirs {
        let exact = dir.join("libonnxruntime.dylib");
        if exact.exists() {
            if let Ok(c) = CString::new(exact.to_string_lossy().as_bytes()) {
                unsafe { dlopen(c.as_ptr(), RTLD_NOW | RTLD_GLOBAL) };
                ort_loaded = true;
                break;
            }
        }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.starts_with("libonnxruntime") && name.ends_with(".dylib") {
                    if let Ok(c) = CString::new(entry.path().to_string_lossy().as_bytes()) {
                        unsafe { dlopen(c.as_ptr(), RTLD_NOW | RTLD_GLOBAL) };
                        ort_loaded = true;
                        break;
                    }
                }
            }
        }
        if ort_loaded {
            break;
        }
    }

    let dylib_path = search_dirs
        .iter()
        .map(|d| d.join("libsherpa-onnx-c-api.dylib"))
        .find(|p| p.exists())
        .ok_or_else(|| "缺少 libsherpa-onnx-c-api.dylib".to_string())?;
    let c_path = CString::new(dylib_path.to_string_lossy().as_bytes())
        .map_err(|e| format!("无效路径: {e}"))?;
    let handle = unsafe { dlopen(c_path.as_ptr(), RTLD_NOW | RTLD_GLOBAL) };
    if handle.is_null() {
        return Err(format!("加载 {} 失败", dylib_path.display()));
    }

    macro_rules! load_sym {
        ($name:literal, $ty:ty) => {{
            let cname = concat!($name, "\0");
            let ptr = unsafe { dlsym(handle, cname.as_ptr() as *const c_char) };
            if ptr.is_null() {
                return Err(format!("dylib 缺少导出符号: {}", $name));
            }
            unsafe { std::mem::transmute::<_, $ty>(ptr) }
        }};
    }

    Ok(SherpaApi {
        create_recognizer: load_sym!("SherpaOnnxCreateOfflineRecognizer", FnCreateOfflineRecognizer),
        destroy_recognizer: load_sym!("SherpaOnnxDestroyOfflineRecognizer", FnDestroyOfflineRecognizer),
        create_stream: load_sym!("SherpaOnnxCreateOfflineStream", FnCreateOfflineStream),
        destroy_stream: load_sym!("SherpaOnnxDestroyOfflineStream", FnDestroyOfflineStream),
        accept_waveform: load_sym!("SherpaOnnxAcceptWaveformOffline", FnAcceptWaveformOffline),
        decode_stream: load_sym!("SherpaOnnxDecodeOfflineStream", FnDecodeOfflineStream),
        get_result: load_sym!("SherpaOnnxGetOfflineStreamResult", FnGetOfflineStreamResult),
        destroy_result: load_sym!("SherpaOnnxDestroyOfflineRecognizerResult", FnDestroyOfflineRecognizerResult),
    })
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn load_sherpa_api(_root_dir: &Path) -> Result<SherpaApi, String> {
    Err("Native sherpa-onnx loader not yet configured on this OS".to_string())
}

pub struct SenseVoiceEngine {
    api: SherpaApi,
    recognizer: *const c_void,
}

// SAFETY: SenseVoiceEngine is protected by a Mutex and SherpaOnnxOfflineRecognizer supports single-threaded decode calls.
unsafe impl Send for SenseVoiceEngine {}

impl Drop for SenseVoiceEngine {
    fn drop(&mut self) {
        if !self.recognizer.is_null() {
            unsafe { (self.api.destroy_recognizer)(self.recognizer) };
        }
    }
}

pub fn locate_app_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            if dir.join("models").join("sense-voice").exists() {
                return dir.to_path_buf();
            }
            // macOS .app bundle: Contents/MacOS/Sayink -> Contents/Resources/
            if let Some(contents) = dir.parent() {
                let res = contents.join("Resources");
                if res.join("models").join("sense-voice").exists() {
                    return res;
                }
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("models").join("sense-voice").exists() {
            return cwd;
        }
        if let Some(p) = cwd.parent() {
            if p.join("models").join("sense-voice").exists() {
                return p.to_path_buf();
            }
        }
    }
    PathBuf::from(".")
}

/// Trim unused OS working-set pages back to Windows so resident RAM stays ultra-lean.
pub fn trim_os_memory() {
    #[cfg(target_os = "windows")]
    unsafe {
        use windows::Win32::System::Threading::{GetCurrentProcess, SetProcessWorkingSetSize};
        let _ = SetProcessWorkingSetSize(GetCurrentProcess(), usize::MAX, usize::MAX);
    }
}

/// Studio acoustic front-end: DC removal + 80Hz high-pass (kills laptop fan rumble) + soft-knee RMS normalization.
fn studio_dsp(samples: &[f32]) -> Vec<f32> {
    if samples.len() < 64 {
        return samples.to_vec();
    }
    let n = samples.len();
    let mean = samples.iter().sum::<f32>() / (n as f32);
    let mut x: Vec<f32> = samples.iter().map(|&s| s - mean).collect();

    // 6ms moving-average high-pass (~80Hz)
    let win = ((SAMPLE_RATE as f32) * 0.006).round().max(16.0) as usize;
    if n > win * 2 {
        let mut csum = Vec::with_capacity(n + 1);
        csum.push(0.0f64);
        let mut acc = 0.0f64;
        for &v in &x {
            acc += v as f64;
            csum.push(acc);
        }
        let low_len = n - win + 1;
        let pad_l = win / 2;
        let inv_win = 1.0 / (win as f64);
        let mut filtered = Vec::with_capacity(n);
        for i in 0..n {
            let low_idx = if i < pad_l {
                0
            } else {
                (i - pad_l).min(low_len - 1)
            };
            let low = ((csum[low_idx + win] - csum[low_idx]) * inv_win) as f32;
            filtered.push(x[i] - 0.85 * low);
        }
        x = filtered;
    }

    // Adaptive loudness normalization (target RMS 0.11, max gain 3.8x, soft tanh peak limiter)
    let rms = (x.iter().map(|v| v * v).sum::<f32>() / (n as f32) + 1e-12).sqrt();
    if rms > 0.002 {
        let gain = (0.11 / rms).clamp(0.65, 3.8);
        let mut peak = 0.0f32;
        for v in &mut x {
            *v *= gain;
            let a = v.abs();
            if a > peak {
                peak = a;
            }
        }
        if peak > 0.92 {
            let scale = (0.92 / peak) * 1.15;
            for v in &mut x {
                *v = (*v * scale).tanh() * 0.92;
            }
        }
    }
    x
}

/// Trim dead leading/trailing silence (220ms breathing pad, 0.0032 floor so soft English F/S/R/H never clip).
fn trim_silence(samples: &[f32]) -> &[f32] {
    let frame = (SAMPLE_RATE as usize) / 50; // 20ms frames (320 samples)
    if samples.len() <= frame * 16 {
        return samples;
    }
    let n_frames = samples.len() / frame;
    let mut rms_list = Vec::with_capacity(n_frames);
    for f in 0..n_frames {
        let slice = &samples[f * frame..(f + 1) * frame];
        let sq: f32 = slice.iter().map(|v| v * v).sum();
        rms_list.push((sq / (frame as f32) + 1e-12).sqrt());
    }
    let mut sorted = rms_list.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let floor = sorted[(n_frames as f32 * 0.15) as usize];
    let thresh = (floor * 2.2).clamp(0.0032, 0.020);

    let first = rms_list.iter().position(|&r| r > thresh);
    let last = rms_list.iter().rposition(|&r| r > thresh);
    match (first, last) {
        (Some(f), Some(l)) => {
            let pad = 11usize; // 220ms
            let start = f.saturating_sub(pad) * frame;
            let end = ((l + 1 + pad) * frame).min(samples.len());
            &samples[start..end]
        }
        _ => samples,
    }
}

fn parse_sense_voice_tags(raw_text: &str, raw_lang: &str) -> (String, String) {
    let mut lang = "zh".to_string();
    let check_tag = |t: &str| -> Option<&'static str> {
        let low = t.trim_matches(['<', '|', '>']).to_ascii_lowercase();
        match low.as_str() {
            "zh" => Some("zh"),
            "en" => Some("en"),
            "ja" => Some("ja"),
            "ko" => Some("ko"),
            "yue" => Some("yue"),
            _ => None,
        }
    };
    if let Some(l) = check_tag(raw_lang) {
        lang = l.to_string();
    }
    // Strip any <|...|> tags from text
    let mut cleaned = String::with_capacity(raw_text.len());
    let mut rest = raw_text;
    while let Some(s) = rest.find("<|") {
        cleaned.push_str(&rest[..s]);
        if let Some(e) = rest[s..].find("|>") {
            let tag = &rest[s + 2..s + e];
            if let Some(l) = check_tag(tag) {
                lang = l.to_string();
            }
            rest = &rest[s + e + 2..];
        } else {
            cleaned.push_str(&rest[s..]);
            break;
        }
    }
    cleaned.push_str(rest);
    (cleaned.trim().to_string(), lang)
}

impl SenseVoiceEngine {
    pub fn load(root_dir: &Path) -> Result<Self, String> {
        let api = load_sherpa_api(root_dir)?;
        let sv_dir = root_dir.join("models").join("sense-voice");
        let model_path = sv_dir.join("model.int8.onnx");
        let tokens_path = sv_dir.join("tokens.txt");
        if !model_path.exists() || !tokens_path.exists() {
            return Err(format!("找不到 SenseVoice 模型文件: {}", sv_dir.display()));
        }

        // Note: sherpa-onnx C API on Windows expects UTF-8 paths (or relative paths for non-ASCII dirs).
        // Set CWD to root_dir and pass clean relative ASCII paths "models/sense-voice/..." so C++ fopen NEVER fails on Chinese folders!
        let _ = std::env::set_current_dir(root_dir);
        let c_model = CString::new("models/sense-voice/model.int8.onnx").unwrap();
        let c_tokens = CString::new("models/sense-voice/tokens.txt").unwrap();
        let c_provider = CString::new("cpu").unwrap();
        let c_lang = CString::new("auto").unwrap();
        let c_decoding = CString::new("greedy_search").unwrap();
        let c_empty = CString::new("").unwrap();

        // Cap intra-op threads to 2..3 so ONNX Runtime never starves foreground apps or spins laptop fans!
        let num_threads = std::thread::available_parallelism()
            .map(|n| if n.get() >= 12 { 3 } else { 2 })
            .unwrap_or(2);

        let mut cfg: SherpaOnnxOfflineRecognizerConfig = unsafe { std::mem::zeroed() };
        cfg.feat_config.sample_rate = SAMPLE_RATE;
        cfg.feat_config.feature_dim = 80;
        cfg.model_config.sense_voice.model = c_model.as_ptr();
        cfg.model_config.sense_voice.language = c_lang.as_ptr();
        cfg.model_config.sense_voice.use_itn = 1;
        cfg.model_config.tokens = c_tokens.as_ptr();
        cfg.model_config.num_threads = num_threads;
        cfg.model_config.debug = 0;
        cfg.model_config.provider = c_provider.as_ptr();
        cfg.model_config.model_type = c_empty.as_ptr();
        cfg.decoding_method = c_decoding.as_ptr();

        let recognizer = unsafe { (api.create_recognizer)(&cfg) };
        if recognizer.is_null() {
            return Err("初始化 SenseVoice 引擎失败（SherpaOnnxCreateOfflineRecognizer 返回 NULL）".to_string());
        }

        let engine = Self { api, recognizer };
        // Pre-warm ONNX AVX2 kernels with 0.35s silence so the very first utterance is ~100ms!
        let dummy = vec![0.0f32; (SAMPLE_RATE as usize) * 35 / 100];
        let _ = engine.decode_single_chunk(&dummy);
        trim_os_memory();
        Ok(engine)
    }

    fn decode_single_chunk(&self, samples: &[f32]) -> (String, String) {
        if samples.is_empty() || self.recognizer.is_null() {
            return (String::new(), "zh".to_string());
        }
        unsafe {
            let stream = (self.api.create_stream)(self.recognizer);
            if stream.is_null() {
                return (String::new(), "zh".to_string());
            }
            (self.api.accept_waveform)(stream, SAMPLE_RATE, samples.as_ptr(), samples.len() as i32);
            (self.api.decode_stream)(self.recognizer, stream);
            let res = (self.api.get_result)(stream);
            let out = if !res.is_null() {
                let raw_text = if !(*res).text.is_null() {
                    CStr::from_ptr((*res).text).to_string_lossy().into_owned()
                } else {
                    String::new()
                };
                let raw_lang = if !(*res).lang.is_null() {
                    CStr::from_ptr((*res).lang).to_string_lossy().into_owned()
                } else {
                    String::new()
                };
                (self.api.destroy_result)(res);
                parse_sense_voice_tags(&raw_text, &raw_lang)
            } else {
                (String::new(), "zh".to_string())
            };
            (self.api.destroy_stream)(stream);
            out
        }
    }

    /// Full offline transcription: silence trim + studio DSP + >24s silence-boundary chunking.
    pub fn transcribe(&self, raw_audio: &[f32]) -> (String, String, u64) {
        if raw_audio.len() < (SAMPLE_RATE as usize) * 18 / 100 {
            return (String::new(), "zh".to_string(), 0);
        }
        let peak = raw_audio.iter().map(|v| v.abs()).fold(0.0f32, f32::max);
        if peak < 0.005 {
            return (String::new(), "zh".to_string(), 0);
        }

        let trimmed = trim_silence(raw_audio);
        let clean = studio_dsp(trimmed);

        let t0 = Instant::now();
        let max_samples = (SAMPLE_RATE as usize) * 24;
        let (text, lang) = if clean.len() <= max_samples {
            self.decode_single_chunk(&clean)
        } else {
            let mut parts = Vec::new();
            let mut detected_lang = "zh".to_string();
            let mut pos = 0usize;
            while pos < clean.len() {
                let mut end = (pos + max_samples).min(clean.len());
                if end < clean.len() {
                    // Split cleanly at quietest 160ms pocket between 18s and 24s
                    let win_start = pos + (SAMPLE_RATE as usize) * 18;
                    let step = (SAMPLE_RATE as usize) * 16 / 100;
                    let mut best_split = end;
                    let mut best_rms = f32::MAX;
                    let mut cand = win_start;
                    while cand + step < end {
                        let seg = &clean[cand..cand + step];
                        let rms = (seg.iter().map(|v| v * v).sum::<f32>() / (step as f32)).sqrt();
                        if rms < best_rms {
                            best_rms = rms;
                            best_split = cand + step / 2;
                        }
                        cand += step;
                    }
                    end = best_split;
                }
                let chunk = &clean[pos..end];
                if chunk.len() >= (SAMPLE_RATE as usize) * 18 / 100 {
                    let (t, l) = self.decode_single_chunk(chunk);
                    if !t.is_empty() {
                        parts.push(t);
                        detected_lang = l;
                    }
                }
                pos = end;
            }
            (parts.join(""), detected_lang)
        };
        let ms = t0.elapsed().as_millis() as u64;
        (text, lang, ms)
    }
}
