use std::collections::VecDeque;
use std::io::Cursor;
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, StreamConfig};
use hound::{WavSpec, WavWriter};
use reqwest::Client;
use serde_json::Value;

use crate::config::Config;

const TARGET_SAMPLE_RATE: u32 = 16_000;
const PRE_ROLL_SAMPLES: usize = (TARGET_SAMPLE_RATE as usize) * 300 / 1000;
const MIN_UTTERANCE_SAMPLES: usize = (TARGET_SAMPLE_RATE as usize) * 300 / 1000;
const SILENCE_TIMEOUT: Duration = Duration::from_millis(1500);
const MAX_RECORD_DURATION: Duration = Duration::from_secs(60);
const POLL_INTERVAL: Duration = Duration::from_millis(20);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

static HTTP_CLIENT: OnceLock<Client> = OnceLock::new();

fn http_client() -> &'static Client {
    HTTP_CLIENT.get_or_init(|| {
        Client::builder()
            .timeout(REQUEST_TIMEOUT)
            .tcp_keepalive(Duration::from_secs(30))
            .pool_idle_timeout(Duration::from_secs(90))
            .build()
            .unwrap_or_else(|_| Client::new())
    })
}

struct RecorderState {
    pre_roll: VecDeque<i16>,
    samples: Vec<i16>,
    vad_threshold: f32,
    speaking: bool,
    started_at: Option<Instant>,
    last_loud_at: Option<Instant>,
    finished: bool,
}

impl RecorderState {
    fn new(vad_threshold: f32) -> Self {
        Self {
            pre_roll: VecDeque::with_capacity(PRE_ROLL_SAMPLES),
            samples: Vec::new(),
            vad_threshold,
            speaking: false,
            started_at: None,
            last_loud_at: None,
            finished: false,
        }
    }

    fn push_mono(&mut self, mono: &[i16], rms: f32) {
        if self.finished {
            return;
        }

        let now = Instant::now();
        if rms >= self.vad_threshold {
            if !self.speaking {
                self.speaking = true;
                self.started_at = Some(now);
                self.samples.extend(self.pre_roll.drain(..));
            }
            self.last_loud_at = Some(now);
        }

        if self.speaking {
            self.samples.extend_from_slice(mono);

            let silence_elapsed = self
                .last_loud_at
                .is_some_and(|t| now.duration_since(t) >= SILENCE_TIMEOUT);
            let max_elapsed = self
                .started_at
                .is_some_and(|t| now.duration_since(t) >= MAX_RECORD_DURATION);

            if silence_elapsed || max_elapsed {
                self.finished = true;
            }
        } else {
            for &sample in mono {
                if self.pre_roll.len() >= PRE_ROLL_SAMPLES {
                    self.pre_roll.pop_front();
                }
                self.pre_roll.push_back(sample);
            }
        }
    }
}

pub fn record_utterance(vad_threshold: f32) -> Result<Vec<u8>> {
    let host = cpal::default_host();
    let device = host
        .default_input_device()
        .ok_or_else(|| anyhow!("Микрофон по умолчанию не найден."))?;

    let default_config = device
        .default_input_config()
        .context("Не удалось получить конфигурацию микрофона")?;

    let input_sample_rate = default_config.sample_rate().0;
    let channels = default_config.channels() as usize;
    let sample_format = default_config.sample_format();
    let stream_config: StreamConfig = default_config.into();

    let state = Arc::new(Mutex::new(RecorderState::new(vad_threshold)));
    let state_cb = Arc::clone(&state);

    let err_fn = |err| eprintln!("Ошибка аудиопотока: {err}");

    let stream = match sample_format {
        SampleFormat::I16 => device.build_input_stream(
            &stream_config,
            move |data: &[i16], _| {
                process_chunk(data, channels, input_sample_rate, &state_cb, |s| s);
            },
            err_fn,
            None,
        ),
        SampleFormat::F32 => device.build_input_stream(
            &stream_config,
            move |data: &[f32], _| {
                process_chunk(data, channels, input_sample_rate, &state_cb, |s| {
                    (s.clamp(-1.0, 1.0) * i16::MAX as f32) as i16
                });
            },
            err_fn,
            None,
        ),
        SampleFormat::U16 => device.build_input_stream(
            &stream_config,
            move |data: &[u16], _| {
                process_chunk(data, channels, input_sample_rate, &state_cb, |s| {
                    (s as i32 - 32_768) as i16
                });
            },
            err_fn,
            None,
        ),
        other => bail!("Неподдерживаемый формат аудио: {other:?}"),
    }
    .context("Не удалось открыть аудиопоток микрофона")?;

    stream
        .play()
        .context("Не удалось запустить запись с микрофона")?;

    loop {
        if let Ok(guard) = state.lock()
            && guard.finished
        {
            break;
        }
        thread::sleep(POLL_INTERVAL);
    }

    drop(stream);

    let samples = state
        .lock()
        .map_err(|_| anyhow!("Не удалось заблокировать буфер аудио"))?
        .samples
        .clone();

    if samples.len() < MIN_UTTERANCE_SAMPLES {
        return Ok(Vec::new());
    }

    encode_wav(&samples)
}

fn process_chunk<T: Copy>(
    data: &[T],
    channels: usize,
    input_sample_rate: u32,
    state: &Arc<Mutex<RecorderState>>,
    to_i16: impl Fn(T) -> i16,
) {
    if channels == 0 || data.is_empty() {
        return;
    }

    let frame_count = data.len() / channels;
    let mut mono = Vec::with_capacity(frame_count);
    for frame in 0..frame_count {
        let mut sum: i32 = 0;
        for ch in 0..channels {
            sum += i32::from(to_i16(data[frame * channels + ch]));
        }
        mono.push((sum / channels as i32) as i16);
    }

    let resampled = if input_sample_rate == TARGET_SAMPLE_RATE {
        mono
    } else {
        resample_linear(&mono, input_sample_rate, TARGET_SAMPLE_RATE)
    };

    if resampled.is_empty() {
        return;
    }

    let rms = compute_rms(&resampled);
    if let Ok(mut guard) = state.lock() {
        guard.push_mono(&resampled, rms);
    }
}

fn resample_linear(input: &[i16], from_rate: u32, to_rate: u32) -> Vec<i16> {
    if input.is_empty() || from_rate == 0 || to_rate == 0 {
        return Vec::new();
    }

    let out_len = ((input.len() as u64) * u64::from(to_rate) / u64::from(from_rate)) as usize;
    let mut out = Vec::with_capacity(out_len);
    let ratio = from_rate as f64 / to_rate as f64;

    for i in 0..out_len {
        let src_pos = i as f64 * ratio;
        let idx = src_pos.floor() as usize;
        let frac = src_pos - idx as f64;

        let s0 = f64::from(input[idx.min(input.len() - 1)]);
        let s1 = f64::from(input[(idx + 1).min(input.len() - 1)]);
        let sample = s0 + (s1 - s0) * frac;
        out.push(sample.clamp(f64::from(i16::MIN), f64::from(i16::MAX)) as i16);
    }

    out
}

fn compute_rms(samples: &[i16]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }

    let sum_sq: f64 = samples
        .iter()
        .map(|&s| {
            let norm = f64::from(s) / f64::from(i16::MAX);
            norm * norm
        })
        .sum();

    (sum_sq / samples.len() as f64).sqrt() as f32
}

fn encode_wav(samples: &[i16]) -> Result<Vec<u8>> {
    let spec = WavSpec {
        channels: 1,
        sample_rate: TARGET_SAMPLE_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };

    let mut buffer = Vec::new();
    {
        let cursor = Cursor::new(&mut buffer);
        let mut writer = WavWriter::new(cursor, spec).context("Не удалось создать WAV-буфер")?;
        for &sample in samples {
            writer
                .write_sample(sample)
                .context("Не удалось записать аудиосэмпл в WAV")?;
        }
        writer
            .finalize()
            .context("Не удалось финализировать WAV-файл")?;
    }

    Ok(buffer)
}

pub async fn recognize(config: Option<&Config>, wav_bytes: Vec<u8>) -> Result<Option<String>> {
    let api_key = config
        .and_then(|c| c.google_speech_key.as_deref())
        .map(str::to_owned)
        .or_else(|| {
            std::env::var("GOOGLE_SPEECH_KEY")
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
        })
        .ok_or_else(|| {
            anyhow!(
                "Не задан GOOGLE_SPEECH_KEY в .env (нужен для распознавания речи через Google Speech API)."
            )
        })?;

    let url = format!(
        "https://www.google.com/speech-api/v2/recognize?output=json&lang=ru-RU&key={api_key}"
    );

    let response = http_client()
        .post(&url)
        .header("Content-Type", "audio/l16; rate=16000")
        .body(wav_bytes)
        .send()
        .await
        .context("Не удалось отправить аудио в Google Speech API")?;

    let status = response.status();
    let body = response
        .text()
        .await
        .context("Не удалось прочитать ответ Google Speech API")?;

    if !status.is_success() {
        bail!("Google Speech API вернул {status}: {body}");
    }

    Ok(extract_transcript(&body))
}

fn extract_transcript(response_body: &str) -> Option<String> {
    for line in response_body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let Ok(value) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };

        if let Some(transcript) = value["result"][0]["alternative"][0]["transcript"].as_str() {
            let text = transcript.trim();
            if !text.is_empty() {
                return Some(text.to_string());
            }
        }
    }

    None
}

/// Checks whether a recognized phrase is addressed to Jarvis.
/// Returns `Some("")` if only the wake word was spoken, `Some(rest)` if a command
/// follows (or precedes) it, and `None` if no wake word was found.
pub fn match_wake_word(text: &str) -> Option<String> {
    const WAKE_NAMES: &[&str] = &[
        "джарвис",
        "джарвес",
        "джарви",
        "жарвис",
        "жармис",
        "чарвис",
        "дарвис",
        "джара",
    ];

    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }

    let lower = trimmed.to_lowercase();
    let has_wake = lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| WAKE_NAMES.contains(&word));

    if !has_wake {
        return None;
    }

    let mut current = trimmed.trim_matches([' ', ',', '.', '!', '?']);
    for name in WAKE_NAMES {
        if let Some(rest) = strip_prefix_ci(current, name) {
            let r = rest.trim_start_matches([' ', ',', '.', '!', '?']);
            if rest.len() != r.len() || r.is_empty() {
                current = r;
                break;
            }
        }
    }
    for name in WAKE_NAMES {
        if let Some(rest) = strip_suffix_ci(current, name) {
            let r = rest.trim_end_matches([' ', ',', '.', '!', '?']);
            if rest.len() != r.len() || r.is_empty() {
                current = r;
                break;
            }
        }
    }

    Some(current.trim().to_string())
}

fn strip_prefix_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let prefix_chars = prefix.chars().count();
    let split_idx = text
        .char_indices()
        .nth(prefix_chars)
        .map_or(text.len(), |(idx, _)| idx);

    if text[..split_idx].to_lowercase() == prefix.to_lowercase() {
        Some(&text[split_idx..])
    } else {
        None
    }
}

fn strip_suffix_ci<'a>(text: &'a str, suffix: &str) -> Option<&'a str> {
    let suffix_chars = suffix.chars().count();
    let total_chars = text.chars().count();
    if total_chars < suffix_chars {
        return None;
    }
    let split_idx = text
        .char_indices()
        .nth(total_chars - suffix_chars)
        .map_or(text.len(), |(idx, _)| idx);

    if text[split_idx..].to_lowercase() == suffix.to_lowercase() {
        Some(&text[..split_idx])
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::match_wake_word;

    #[test]
    fn ignores_phrases_without_wake_word() {
        assert_eq!(match_wake_word("какая сегодня погода"), None);
        assert_eq!(match_wake_word("   "), None);
    }

    #[test]
    fn detects_standalone_wake_word() {
        assert_eq!(match_wake_word("Джарвис"), Some(String::new()));
        assert_eq!(match_wake_word("жармис!"), Some(String::new()));
    }

    #[test]
    fn strips_wake_word_prefix_and_suffix() {
        assert_eq!(
            match_wake_word("Джарвис, открой браузер"),
            Some("открой браузер".to_string())
        );
        assert_eq!(
            match_wake_word("который час, джарвис?"),
            Some("который час".to_string())
        );
    }
}
