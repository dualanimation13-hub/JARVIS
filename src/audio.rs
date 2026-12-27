use std::path::{Path, PathBuf};
#[cfg(any(target_os = "linux", target_os = "windows"))]
use std::process::Command;
use std::thread;
use std::time::{SystemTime, UNIX_EPOCH};

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub enum SoundEvent {
    Start,
    Ok,
    Diag,
    NotFound,
    Off,
    Thanks,
    GameMode,
    Stupid,
}

const START_FILES: &[&str] = &["run.wav", "greet1.wav", "greet2.wav", "greet3.wav"];
const OK_FILES: &[&str] = &["ok1.wav", "ok2.wav", "ok3.wav", "ok4.wav", "ok5.wav"];
const DIAG_FILES: &[&str] = &["diag1.wav", "diag2.wav"];
const NOT_FOUND_FILES: &[&str] = &["not_found.wav"];
const OFF_FILES: &[&str] = &["off.wav"];
const THANKS_FILES: &[&str] = &["thanks.wav"];
const GAME_MODE_FILES: &[&str] = &["game_mode.wav"];
const STUPID_FILES: &[&str] = &["stupid.wav"];

pub fn play(event: SoundEvent) {
    thread::spawn(move || {
        play_blocking(event);
    });
}

pub fn play_blocking(event: SoundEvent) {
    let Some(filename) = pick_file(event) else {
        return;
    };

    let Some(path) = resolve_phrase_path(filename) else {
        return;
    };

    play_file(&path);
}

fn resolve_phrase_path(filename: &str) -> Option<PathBuf> {
    if let Ok(exe_path) = std::env::current_exe()
        && let Some(dir) = exe_path.parent()
    {
        let candidate = dir.join("phrases").join(filename);
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    let relative = Path::new("phrases").join(filename);
    if relative.is_file() {
        Some(relative)
    } else {
        None
    }
}

fn pick_file(event: SoundEvent) -> Option<&'static str> {
    let candidates = match event {
        SoundEvent::Start => START_FILES,
        SoundEvent::Ok => OK_FILES,
        SoundEvent::Diag => DIAG_FILES,
        SoundEvent::NotFound => NOT_FOUND_FILES,
        SoundEvent::Off => OFF_FILES,
        SoundEvent::Thanks => THANKS_FILES,
        SoundEvent::GameMode => GAME_MODE_FILES,
        SoundEvent::Stupid => STUPID_FILES,
    };

    if candidates.is_empty() {
        return None;
    }

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos() as usize);

    Some(candidates[nanos % candidates.len()])
}

#[cfg(target_os = "linux")]
fn play_file(path: &Path) {
    for player in ["pw-play", "paplay", "aplay"] {
        if let Ok(status) = Command::new(player).arg(path).status()
            && status.success()
        {
            break;
        }
    }
}

#[cfg(target_os = "windows")]
fn play_file(path: &Path) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let abs = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let clean = abs.to_string_lossy();
    let clean = clean.strip_prefix(r"\\?\").unwrap_or(&clean);
    let escaped = clean.replace('\'', "''");
    let script = format!("(New-Object System.Media.SoundPlayer '{escaped}').PlaySync()");
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
        .creation_flags(CREATE_NO_WINDOW)
        .status();
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn play_file(_path: &Path) {}
