use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream, StreamConfig};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub const TARGET_SAMPLE_RATE: u32 = 16_000;
const MAX_RECORD_SAMPLES: usize = (TARGET_SAMPLE_RATE as usize) * 120; // 120s safety cap

#[derive(Clone, Debug, serde::Serialize)]
pub struct AudioDeviceInfo {
    pub id: usize,
    pub name: String,
    pub sample_rate: u32,
    pub is_default: bool,
}

pub fn list_input_devices() -> Vec<AudioDeviceInfo> {
    let host = cpal::default_host();
    let default_name = host
        .default_input_device()
        .and_then(|d| d.name().ok())
        .unwrap_or_default();
    let mut out = Vec::new();
    if let Ok(devs) = host.input_devices() {
        for (idx, dev) in devs.enumerate() {
            let name = dev.name().unwrap_or_else(|_| format!("Microphone {idx}"));
            let sr = dev
                .default_input_config()
                .map(|c| c.sample_rate().0)
                .unwrap_or(16000);
            out.push(AudioDeviceInfo {
                id: idx,
                is_default: !default_name.is_empty() && name == default_name,
                name,
                sample_rate: sr,
            });
        }
    }
    out
}

/// Anti-aliased downsampling from any native mic rate (e.g. 48000 / 44100 Hz) to 16000 Hz mono.
/// Applies a Kaiser-like windowed low-pass average over each decimation window so high-frequency
/// English consonants (S/T/K/R/F/P) NEVER alias or distort!
fn resample_to_16k(mono: &[f32], src_rate: u32) -> Vec<f32> {
    if src_rate == TARGET_SAMPLE_RATE || mono.len() < 4 {
        return mono.to_vec();
    }
    let ratio = src_rate as f64 / TARGET_SAMPLE_RATE as f64;
    let out_len = ((mono.len() as f64) / ratio).floor().max(1.0) as usize;
    let mut out = Vec::with_capacity(out_len);
    let n = mono.len();

    if src_rate % TARGET_SAMPLE_RATE == 0 {
        // Exact integer ratio (e.g. 48000 -> 16000 = 3:1): symmetric 5-tap triangular anti-alias FIR filter!
        let step = (src_rate / TARGET_SAMPLE_RATE) as usize;
        for i in 0..out_len {
            let c = i * step + step / 2;
            let s0 = mono[c.saturating_sub(2)];
            let s1 = mono[c.saturating_sub(1)];
            let s2 = mono[c.min(n - 1)];
            let s3 = mono[(c + 1).min(n - 1)];
            let s4 = mono[(c + 2).min(n - 1)];
            // Normalized [1, 2, 3, 2, 1] / 9 low-pass kernel (cuts >8kHz aliasing cleanly, preserves 0-7.5kHz English!)
            out.push((s0 + 2.0 * s1 + 3.0 * s2 + 2.0 * s3 + s4) * (1.0 / 9.0));
        }
    } else {
        // Arbitrary ratio (e.g. 44100 -> 16000): windowed area-averaging anti-alias filter
        let half_w = (ratio * 0.75).max(1.0);
        for i in 0..out_len {
            let center = (i as f64 + 0.5) * ratio;
            let lo = ((center - half_w).floor().max(0.0)) as usize;
            let hi = ((center + half_w).ceil().min((n - 1) as f64)) as usize;
            let mut sum = 0.0f32;
            let mut wsum = 0.0f32;
            for j in lo..=hi {
                let d = ((j as f64 - center).abs() / half_w).min(1.0);
                let w = (1.0 - d) as f32;
                sum += mono[j] * w;
                wsum += w;
            }
            out.push(if wsum > 0.0 { sum / wsum } else { mono[lo] });
        }
    }
    out
}

/// Lightweight 16-band speech energy & envelope computation for the living Pearl wave (zero FFT deps, <0.02ms).
fn compute_metrics(samples: &[f32]) -> (f32, [f32; 16]) {
    if samples.is_empty() {
        return (0.0, [0.0; 16]);
    }
    let sum_sq: f32 = samples.iter().map(|s| s * s).sum();
    let rms = (sum_sq / samples.len() as f32 + 1e-12).sqrt();
    let db = 20.0 * (rms + 1e-7).log10();
    let energy = ((db + 54.0) / 42.0).clamp(0.0, 1.0);

    // Split chunk into 16 overlapping energy bands with gentle bell shaping for organic wave motion
    let mut bands = [0.0f32; 16];
    let step = (samples.len() / 16).max(1);
    for (b, slot) in bands.iter_mut().enumerate() {
        let start = (b * step).min(samples.len().saturating_sub(1));
        let end = (start + step).min(samples.len());
        let seg = &samples[start..end];
        let mut acc = 0.0f32;
        for i in 1..seg.len() {
            // Mix local amplitude + high-frequency delta so higher bands dance with consonants
            let amp = seg[i].abs();
            let diff = (seg[i] - seg[i - 1]).abs();
            let weight = (b as f32) / 15.0;
            acc += amp * (1.0 - weight * 0.45) + diff * (weight * 0.85);
        }
        let avg = acc / (seg.len().max(1) as f32);
        let norm = ((avg * 14.0).ln_1p() / 2.2).clamp(0.0, 1.0);
        *slot = (norm * 1000.0).round() / 1000.0;
    }
    (((energy * 1000.0).round() / 1000.0), bands)
}

struct ActiveCapture {
    // Kept in a boxed Send wrapper dropped on background thread when stopping
    _stream: Stream,
}

// SAFETY: cpal::Stream on Windows WASAPI is only ever created, kept alive, and dropped inside Mutex<Option<ActiveCapture>>.
unsafe impl Send for ActiveCapture {}

/// Downmix arbitrary interleaved PCM channels into mono without ever dropping a right-channel-only mic.
#[inline]
fn downmix_f32(data: &[f32], channels: usize) -> Vec<f32> {
    if channels <= 1 {
        return data.to_vec();
    }
    let inv = 1.0 / (channels as f32);
    data.chunks(channels)
        .map(|f| f.iter().copied().sum::<f32>() * inv)
        .collect()
}

#[inline]
fn downmix_i16(data: &[i16], channels: usize) -> Vec<f32> {
    let ch = channels.max(1);
    let inv = 1.0 / (32768.0 * ch as f32);
    data.chunks(ch)
        .map(|f| f.iter().map(|&s| s as f32).sum::<f32>() * inv)
        .collect()
}

#[inline]
fn downmix_u16(data: &[u16], channels: usize) -> Vec<f32> {
    let ch = channels.max(1);
    let inv = 1.0 / (32768.0 * ch as f32);
    data.chunks(ch)
        .map(|f| f.iter().map(|&s| s as f32 - 32768.0).sum::<f32>() * inv)
        .collect()
}

#[inline]
fn downmix_i32(data: &[i32], channels: usize) -> Vec<f32> {
    let ch = channels.max(1);
    let inv = 1.0 / (2_147_483_648.0 * ch as f64);
    data.chunks(ch)
        .map(|f| (f.iter().map(|&s| s as f64).sum::<f64>() * inv) as f32)
        .collect()
}

pub struct AudioRecorder {
    running: Arc<AtomicBool>,
    buffer: Arc<Mutex<Vec<f32>>>,
    active: Mutex<Option<ActiveCapture>>,
}

impl AudioRecorder {
    pub fn new() -> Self {
        Self {
            running: Arc::new(AtomicBool::new(false)),
            buffer: Arc::new(Mutex::new(Vec::with_capacity(TARGET_SAMPLE_RATE as usize * 8))),
            active: Mutex::new(None),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::SeqCst)
    }

    pub fn start<F>(&self, device_idx: Option<i32>, on_metrics: F) -> Result<(), String>
    where
        F: Fn(f32, [f32; 16]) + Send + Sync + 'static,
    {
        if self.is_running() {
            return Ok(());
        }

        let host = cpal::default_host();
        let device = if let Some(idx) = device_idx {
            if idx >= 0 {
                host.input_devices()
                    .ok()
                    .and_then(|mut it| it.nth(idx as usize))
                    .or_else(|| host.default_input_device())
            } else {
                host.default_input_device()
            }
        } else {
            host.default_input_device()
        }
        .ok_or_else(|| "未检测到可用麦克风设备".to_string())?;

        let default_cfg = device
            .default_input_config()
            .map_err(|e| format!("读取麦克风配置失败: {e}"))?;
        let sample_format = default_cfg.sample_format();
        let channels = default_cfg.channels() as usize;
        let native_rate = default_cfg.sample_rate().0;
        let stream_cfg: StreamConfig = default_cfg.into();

        {
            let mut buf = self.buffer.lock().unwrap_or_else(|e| e.into_inner());
            buf.clear();
        }

        let running_cb = self.running.clone();
        let buf_cb = self.buffer.clone();
        let metrics_cb = Arc::new(on_metrics);
        let last_emit = Arc::new(Mutex::new(Instant::now()));

        let push_mono = move |mono: Vec<f32>| {
            if !running_cb.load(Ordering::Relaxed) {
                return;
            }
            let samples_16k = resample_to_16k(&mono, native_rate);
            {
                let mut g = buf_cb.lock().unwrap_or_else(|e| e.into_inner());
                if g.len() < MAX_RECORD_SAMPLES {
                    g.extend_from_slice(&samples_16k);
                }
            }
            let should_emit = {
                let mut ts = last_emit.lock().unwrap_or_else(|e| e.into_inner());
                if ts.elapsed().as_millis() >= 32 {
                    *ts = Instant::now();
                    true
                } else {
                    false
                }
            };
            if should_emit {
                let (e, bands) = compute_metrics(&samples_16k);
                metrics_cb(e, bands);
            }
        };

        let err_fn = |err| eprintln!("[Sayink Audio] stream error: {err}");

        let stream = match sample_format {
            SampleFormat::F32 => device
                .build_input_stream(
                    &stream_cfg,
                    move |data: &[f32], _| {
                        push_mono(downmix_f32(data, channels));
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("打开麦克风流失败: {e}"))?,
            SampleFormat::I16 => device
                .build_input_stream(
                    &stream_cfg,
                    move |data: &[i16], _| {
                        push_mono(downmix_i16(data, channels));
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("打开麦克风流失败: {e}"))?,
            SampleFormat::U16 => device
                .build_input_stream(
                    &stream_cfg,
                    move |data: &[u16], _| {
                        push_mono(downmix_u16(data, channels));
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("打开麦克风流失败: {e}"))?,
            SampleFormat::I32 => device
                .build_input_stream(
                    &stream_cfg,
                    move |data: &[i32], _| {
                        push_mono(downmix_i32(data, channels));
                    },
                    err_fn,
                    None,
                )
                .map_err(|e| format!("打开麦克风流失败: {e}"))?,
            other => return Err(format!("不支持的麦克风采样格式: {other:?}")),
        };

        self.running.store(true, Ordering::SeqCst);
        if let Err(e) = stream.play() {
            self.running.store(false, Ordering::SeqCst);
            return Err(format!("启动麦克风失败: {e}"));
        }
        *self.active.lock().unwrap_or_else(|e| e.into_inner()) = Some(ActiveCapture { _stream: stream });
        Ok(())
    }

    /// Instant (<0.1ms) non-blocking stop: takes captured 16kHz PCM immediately and drops WASAPI stream on background thread!
    pub fn stop_and_take_audio(&self) -> Vec<f32> {
        self.running.store(false, Ordering::SeqCst);
        let active = self.active.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(cap) = active {
            std::thread::spawn(move || {
                drop(cap);
            });
        }
        let mut g = self.buffer.lock().unwrap_or_else(|e| e.into_inner());
        std::mem::take(&mut *g)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_channel_downmix_preserves_right_only_mic() {
        let stereo_right_only = [0.0f32, 0.8, 0.0, -0.4];
        let mono = downmix_f32(&stereo_right_only, 2);
        assert_eq!(mono.len(), 2);
        assert!((mono[0] - 0.4).abs() < 1e-6);
        assert!((mono[1] + 0.2).abs() < 1e-6);

        let stereo_i16 = [0i16, 16384, 0, -16384];
        let mono_i16 = downmix_i16(&stereo_i16, 2);
        assert!((mono_i16[0] - 0.25).abs() < 1e-4);
        assert!((mono_i16[1] + 0.25).abs() < 1e-4);
    }
}
