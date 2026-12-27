#[cfg(target_os = "linux")]
use std::io::Write;
#[cfg(target_os = "linux")]
use std::path::Path;
use std::path::PathBuf;
#[cfg(target_os = "linux")]
use std::process::Stdio;
use std::process::Command;
#[cfg(target_os = "linux")]
use std::sync::Once;
use std::thread;

#[cfg(target_os = "linux")]
static WARN_ONCE: Once = Once::new();

pub fn speak(text: &str) {
    let cleaned = sanitize_for_tts(text);
    if cleaned.is_empty() {
        return;
    }

    thread::spawn(move || {
        speak_blocking(&cleaned);
    });
}

fn sanitize_for_tts(text: &str) -> String {
    let filtered: String = text
        .chars()
        .filter(|c| !matches!(c, '*' | '_' | '`' | '#' | '~' | '>' | '[' | ']'))
        .collect();

    filtered.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(target_os = "linux")]
fn speak_blocking(text: &str) {
    let provider = std::env::var("TTS_PROVIDER")
        .ok()
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_else(|| "auto".to_string());

    match provider.as_str() {
        "off" | "none" | "disabled" => return,
        "fish" | "fish_audio" | "fish-audio" => {
            if try_fish_audio(text) {
                return;
            }
        }
        "piper" => {
            if try_piper(text) {
                return;
            }
        }
        "edge" | "edge-tts" | "edge_tts" => {
            if try_edge_tts(text) {
                return;
            }
        }
        "system" | "espeak" | "espeak-ng" => {
            try_system_tts(text);
            return;
        }
        _ => {
            if try_fish_audio(text) || try_piper(text) || try_edge_tts(text) {
                return;
            }
        }
    }

    if try_system_tts(text) {
        return;
    }

    WARN_ONCE.call_once(|| {
        eprintln!(
            "Подсказка TTS: не найден движок озвучки. Задайте FISH_AUDIO_API_KEY, установите `piper-tts` (с моделью в ./models/) или `sudo pacman -S espeak-ng`."
        );
    });
}

#[cfg(target_os = "windows")]
fn speak_blocking(text: &str) {
    let provider = std::env::var("TTS_PROVIDER")
        .ok()
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_else(|| "auto".to_string());

    match provider.as_str() {
        "off" | "none" | "disabled" => return,
        "fish" | "fish_audio" | "fish-audio" => {
            if try_fish_audio(text) {
                return;
            }
        }
        "system" => {
            try_windows_sapi(text);
            return;
        }
        _ => {
            if try_fish_audio(text) {
                return;
            }
        }
    }

    try_windows_sapi(text);
}

#[cfg(target_os = "windows")]
fn try_windows_sapi(text: &str) {
    let escaped = text.replace('\'', "''");
    let script = format!(
        "Add-Type -AssemblyName System.Speech; \
         $s = New-Object System.Speech.Synthesis.SpeechSynthesizer; \
         $s.Speak('{escaped}')"
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status();
}

#[cfg(target_os = "linux")]
fn try_system_tts(text: &str) -> bool {
    let attempts: &[(&str, &[&str])] = &[
        ("espeak-ng", &["-v", "ru", text]),
        ("espeak", &["-v", "ru", text]),
        ("spd-say", &["-l", "ru", text]),
    ];

    for (cmd, args) in attempts {
        if let Ok(status) = Command::new(cmd).args(*args).status()
            && status.success()
        {
            return true;
        }
    }
    false
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn try_fish_audio(text: &str) -> bool {
    let Ok(api_key) = std::env::var("FISH_AUDIO_API_KEY") else {
        return false;
    };
    let api_key = api_key.trim();
    if api_key.is_empty() {
        return false;
    }

    let voice_id = std::env::var("FISH_AUDIO_VOICE_ID")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let model = std::env::var("FISH_AUDIO_MODEL")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "s3-pro-free".to_string());

    // Windows plays WAV natively via Media.SoundPlayer without external codecs
    let format = if cfg!(target_os = "windows") {
        "wav"
    } else {
        "mp3"
    };

    let mut body = serde_json::json!({
        "text": text,
        "format": format,
    });
    if let Some(ref vid) = voice_id {
        body["reference_id"] = serde_json::json!(vid);
    }

    let Ok(rt) = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
    else {
        return false;
    };

    let bytes = rt.block_on(async {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(15))
            .build()
            .ok()?;

        let response = client
            .post("https://api.fish.audio/v1/tts")
            .bearer_auth(api_key)
            .header("model", model)
            .json(&body)
            .send()
            .await
            .ok()?;

        if !response.status().is_success() {
            return None;
        }

        response.bytes().await.ok()
    });

    let Some(audio_bytes) = bytes else {
        return false;
    };
    if audio_bytes.is_empty() {
        return false;
    }

    let tmp_path = temp_audio_path(format);
    if std::fs::write(&tmp_path, &audio_bytes).is_err() {
        return false;
    }

    let tmp_str = tmp_path.to_string_lossy().to_string();
    let played = play_audio_file(&tmp_str);
    let _ = std::fs::remove_file(&tmp_path);
    played
}

#[cfg(target_os = "linux")]
fn try_piper(text: &str) -> bool {
    let Some(model_path) = find_piper_model() else {
        return false;
    };

    let tmp_path = temp_audio_path("wav");
    let tmp_str = tmp_path.to_string_lossy().to_string();

    let mut bins = vec!["piper".to_string()];
    if let Ok(home) = std::env::var("HOME") {
        let local_bin = format!("{home}/.local/bin/piper");
        if Path::new(&local_bin).is_file() {
            bins.insert(0, local_bin);
        }
    }

    let generated = bins.iter().any(|bin| {
        let Ok(mut child) = Command::new(bin)
            .args(["--model"])
            .arg(&model_path)
            .args([
                "--length_scale",
                "0.94",
                "--sentence_silence",
                "0.22",
                "--output_file",
                &tmp_str,
            ])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        else {
            return false;
        };

        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(text.as_bytes());
        }

        child.wait().is_ok_and(|s| s.success()) && tmp_path.is_file()
    });

    if !generated {
        let _ = std::fs::remove_file(&tmp_path);
        return false;
    }

    let played = play_audio_file_styled(&tmp_str);
    let _ = std::fs::remove_file(&tmp_path);
    played
}

#[cfg(target_os = "linux")]
fn find_piper_model() -> Option<PathBuf> {
    let mut dirs = vec![PathBuf::from("models")];
    if let Ok(home) = std::env::var("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/piper"));
    }

    for dir in dirs {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };

        let mut onnx_files: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|ext| ext == "onnx"))
            .collect();

        onnx_files.sort();

        if let Some(preferred) = onnx_files.iter().find(|p| {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            name.contains("dmitri") || name.contains("ruslan") || name.contains("denis")
        }) {
            return Some(preferred.clone());
        }

        if let Some(first) = onnx_files.into_iter().next() {
            return Some(first);
        }
    }

    None
}

#[cfg(target_os = "linux")]
fn try_edge_tts(text: &str) -> bool {
    let tmp_path = temp_audio_path("mp3");
    let tmp_str = tmp_path.to_string_lossy().to_string();

    let mut candidates = vec!["edge-tts".to_string()];
    if let Ok(home) = std::env::var("HOME") {
        let local_bin = format!("{home}/.local/bin/edge-tts");
        if Path::new(&local_bin).is_file() {
            candidates.insert(0, local_bin);
        }
    }

    let generated = candidates.iter().any(|bin| {
        Command::new(bin)
            .args([
                "--voice",
                "ru-RU-DmitryNeural",
                "--text",
                text,
                "--write-media",
                &tmp_str,
            ])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success())
    });

    if !generated {
        let _ = std::fs::remove_file(&tmp_path);
        return false;
    }

    let played = play_audio_file_styled(&tmp_str);
    let _ = std::fs::remove_file(&tmp_path);
    played
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn temp_audio_path(ext: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "jarvis_tts_{}_{}.{ext}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_nanos())
    ))
}

#[cfg(target_os = "linux")]
fn play_audio_file_styled(path: &str) -> bool {
    const FILTER: &str = "highpass=f=110,lowpass=f=7200,acompressor=threshold=-18dB:ratio=2.5:attack=10:release=120,aecho=0.8:0.4:18:0.10";
    let styled_players: &[(&str, &[&str])] = &[
        ("mpv", &["--no-video", "--really-quiet", "--af", FILTER, path]),
        (
            "ffplay",
            &["-nodisp", "-autoexit", "-loglevel", "quiet", "-af", FILTER, path],
        ),
    ];

    for (player, args) in styled_players {
        if let Ok(status) = Command::new(player)
            .args(*args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            && status.success()
        {
            return true;
        }
    }

    play_audio_file(path)
}

#[cfg(target_os = "linux")]
fn play_audio_file(path: &str) -> bool {
    let players: &[(&str, &[&str])] = &[
        ("pw-play", &[path]),
        ("paplay", &[path]),
        ("aplay", &[path]),
        ("mpv", &["--no-video", "--really-quiet", path]),
        ("ffplay", &["-nodisp", "-autoexit", "-loglevel", "quiet", path]),
    ];

    for (player, args) in players {
        if let Ok(status) = Command::new(player)
            .args(*args)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            && status.success()
        {
            return true;
        }
    }

    false
}

#[cfg(target_os = "windows")]
fn play_audio_file(path: &str) -> bool {
    let escaped = path.replace('\'', "''");
    let script = format!("(New-Object Media.SoundPlayer '{escaped}').PlaySync()");
    Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn speak_blocking(_text: &str) {}
