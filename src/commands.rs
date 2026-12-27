use std::process::{Command, Stdio};
use std::thread;
use std::time::Duration;

use crate::apps;
use crate::audio::{self, SoundEvent};
use crate::settings::{CustomApp, Settings};
use crate::sites;
use crate::tts;

pub const EXIT_MESSAGE: &str = "До свидания!";

pub fn handle_command(input: &str, settings: &Settings) -> Option<String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    let command = strip_wake_name(trimmed);
    let lower = command.to_lowercase();

    if matches_any(
        &lower,
        &[
            "пока",
            "выход",
            "выйди",
            "выключись",
            "отключайся",
            "спокойной ночи",
            "до свидания",
            "заверши работу",
        ],
    ) {
        return Some(EXIT_MESSAGE.to_string());
    }

    if matches_any(
        &lower,
        &[
            "открой браузер",
            "открыть браузер",
            "запусти браузер",
            "включи браузер",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(cmd_open_browser());
    }

    if matches_any(
        &lower,
        &[
            "закрой браузер",
            "закрыть браузер",
            "выключи браузер",
            "убей браузер",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(cmd_close_browser());
    }

    if let Some(target) = strip_any_prefix(
        command,
        &["закрой ", "закрыть ", "выключи ", "убей "],
    ) {
        return Some(cmd_close(target, settings));
    }

    if matches_any(
        &lower,
        &[
            "игровой режим",
            "режим игры",
            "гейм мод",
            "включи игровой режим",
            "запусти игровой режим",
            "погнали играть",
            "пора играть",
        ],
    ) {
        return Some(cmd_game_mode());
    }

    if let Some(site_name) = strip_any_prefix(
        command,
        &[
            "открой ",
            "открыть ",
            "запусти ",
            "запустить ",
            "включи ",
            "включить ",
        ],
    ) {
        return Some(cmd_open(site_name, settings));
    }

    if matches_any(
        &lower,
        &[
            "найди из буфера",
            "загугли буфер",
            "поищи из буфера",
            "поиск из буфера",
            "найди буфер",
            "открой из буфера",
        ],
    ) {
        return Some(cmd_search_clipboard());
    }

    if let Some(query) = strip_any_prefix(
        command,
        &[
            "найди в гугле ",
            "найди ",
            "найти ",
            "загугли ",
            "загуглить ",
            "поищи ",
            "поискать ",
            "поиск ",
        ],
    ) {
        return Some(cmd_search(query));
    }

    if matches_any(
        &lower,
        &[
            "пауза",
            "стоп",
            "продолжи",
            "продолжай",
            "играй",
            "плей",
            "возобнови",
            "поставь на паузу",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(cmd_media("play-pause"));
    }

    if matches_any(
        &lower,
        &[
            "следующий трек",
            "следующий",
            "следующая",
            "дальше",
            "переключи трек",
            "скип",
            "пропусти трек",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(cmd_media("next"));
    }

    if matches_any(
        &lower,
        &[
            "предыдущий трек",
            "предыдущий",
            "предыдущая",
            "назад",
            "прошлый трек",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(cmd_media("previous"));
    }

    if let Some(args) = strip_any_prefix(
        command,
        &["поставь таймер на ", "поставь таймер ", "таймер ", "засеки "],
    ) {
        return Some(cmd_timer(args));
    }

    if matches_any(
        &lower,
        &[
            "погода",
            "какая погода",
            "что с погодой",
            "погода сегодня",
            "какая сейчас погода",
            "погода во владивостоке",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        let reply = cmd_weather(settings);
        if settings.tts_enabled {
            tts::speak(&reply);
        }
        return Some(reply);
    }

    if matches_any(
        &lower,
        &[
            "тише",
            "потише",
            "убавь звук",
            "убавь громкость",
            "сделай тише",
            "сделай потише",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(set_volume(30));
    }

    if matches_any(
        &lower,
        &[
            "громче",
            "погромче",
            "прибавь звук",
            "прибавь громкость",
            "сделай громче",
            "сделай погромче",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(set_volume(70));
    }

    if let Some(vol_str) =
        strip_any_prefix(command, &["поставь громкость ", "громкость ", "звук "])
    {
        return Some(cmd_volume(vol_str));
    }

    if matches_any(
        &lower,
        &[
            "который час",
            "время",
            "сколько времени",
            "сколько время",
            "подскажи время",
            "скажи время",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        let reply = cmd_time();
        if settings.tts_enabled {
            tts::speak(&reply);
        }
        return Some(reply);
    }

    if matches_any(
        &lower,
        &[
            "диагностика",
            "диагностику",
            "статус",
            "статус системы",
            "проверь систему",
            "как система",
            "система",
        ],
    ) {
        audio::play(SoundEvent::Diag);
        return Some(cmd_diagnostics());
    }

    if matches_any(
        &lower,
        &[
            "скриншот",
            "скрин",
            "сделай скриншот",
            "сделай скрин",
            "снимок экрана",
            "сфоткай экран",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(cmd_screenshot());
    }

    if matches_any(
        &lower,
        &[
            "заблокируй",
            "заблокируй экран",
            "заблокировать",
            "заблокировать экран",
            "блокировка",
            "блок",
        ],
    ) {
        audio::play(SoundEvent::Ok);
        return Some(cmd_lock());
    }

    if is_greeting(&lower) {
        audio::play(SoundEvent::Start);
        return Some("Привет!".to_string());
    }

    if lower.contains("спасибо") || lower.contains("благодарю") {
        audio::play(SoundEvent::Thanks);
        return Some("Всегда пожалуйста!".to_string());
    }

    if is_insult(&lower) {
        audio::play(SoundEvent::Stupid);
        return Some("Ну вот, опять я виноват.".to_string());
    }

    None
}

fn matches_any(lower: &str, variants: &[&str]) -> bool {
    variants.contains(&lower)
}

fn strip_any_prefix<'a>(text: &'a str, prefixes: &[&str]) -> Option<&'a str> {
    prefixes
        .iter()
        .find_map(|prefix| strip_prefix_ci(text, prefix))
}

fn is_greeting(lower: &str) -> bool {
    const GREETINGS: &[&str] = &[
        "привет",
        "здорово",
        "здарова",
        "хай",
        "хэллоу",
        "салют",
        "доброе утро",
        "добрый день",
        "добрый вечер",
    ];
    GREETINGS.contains(&lower.trim_matches(|c: char| !c.is_alphanumeric()))
}

fn is_insult(lower: &str) -> bool {
    const WORDS: &[&str] = &["тупой", "дурак", "идиот", "дебил", "глупый", "нахуй", "пошёл", "пошел"];
    const PHRASES: &[&str] = &["иди на", "на х"];

    lower.contains('*')
        || PHRASES.iter().any(|p| lower.contains(p))
        || lower
            .split(|c: char| !c.is_alphanumeric())
            .any(|word| WORDS.contains(&word))
}

fn strip_wake_name(input: &str) -> &str {
    const NAMES: &[&str] = &[
        "джарвис",
        "джарвес",
        "джарви",
        "жарвис",
        "жармис",
        "чарвис",
        "дарвис",
        "джара",
    ];
    let mut current = input.trim().trim_end_matches([' ', ',', '.', '!', '?']);

    for name in NAMES {
        if let Some(rest) = strip_prefix_ci(current, name) {
            let trimmed_rest = rest.trim_start_matches([' ', ',', '.', '!', '?']);
            if rest.len() != trimmed_rest.len() || trimmed_rest.is_empty() {
                current = trimmed_rest;
                break;
            }
        }
    }

    for name in NAMES {
        if let Some(rest) = strip_suffix_ci(current, name) {
            let trimmed_rest = rest.trim_end_matches([' ', ',', '.', '!', '?']);
            if rest.len() != trimmed_rest.len() || trimmed_rest.is_empty() {
                current = trimmed_rest;
                break;
            }
        }
    }

    current.trim()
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

    let candidate = &text[split_idx..];
    if candidate.to_lowercase() == suffix.to_lowercase() {
        Some(&text[..split_idx])
    } else {
        None
    }
}

fn strip_prefix_ci<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let prefix_chars = prefix.chars().count();
    let split_idx = text
        .char_indices()
        .nth(prefix_chars)
        .map_or(text.len(), |(idx, _)| idx);

    let candidate = &text[..split_idx];
    if candidate.to_lowercase() == prefix.to_lowercase() {
        Some(&text[split_idx..])
    } else {
        None
    }
}

fn cmd_open(site_name: &str, settings: &Settings) -> String {
    let target = site_name.trim();
    let normalized = target.to_lowercase();

    if let Some(app) = settings
        .custom_apps
        .iter()
        .find(|a| a.aliases.iter().any(|al| al.to_lowercase() == normalized))
    {
        return launch_custom_app(target, app);
    }

    if let Some(app) = apps::find_app(target) {
        return launch_app(target, app);
    }

    if let Some(site) = settings
        .custom_sites
        .iter()
        .find(|s| s.names.iter().any(|n| n.to_lowercase() == normalized))
    {
        return match open_url(&site.url) {
            Ok(()) => {
                audio::play(SoundEvent::Ok);
                format!("Открываю {target} ({})", site.url)
            }
            Err(e) => format!("Не удалось открыть {target}: {e}"),
        };
    }

    if let Some(url) = sites::find_url(target) {
        match open_url(url) {
            Ok(()) => {
                audio::play(SoundEvent::Ok);
                format!("Открываю {target} ({url})")
            }
            Err(e) => format!("Не удалось открыть {target}: {e}"),
        }
    } else {
        cmd_search(target)
    }
}

fn launch_custom_app(target: &str, app: &CustomApp) -> String {
    let entry = apps::AppEntry {
        aliases: &[],
        linux_cmd: "",
        windows_cmd: "",
        fallback_url: "",
    };
    let _ = entry;

    #[cfg(target_os = "linux")]
    let spawn_result = Command::new(&app.linux_cmd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(target_os = "windows")]
    let spawn_result = Command::new(&app.windows_cmd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    let spawn_result: Result<std::process::Child, std::io::Error> = Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "ОС не поддерживается",
    ));

    match spawn_result {
        Ok(_) => {
            audio::play(SoundEvent::Ok);
            format!("Запускаю {target}.")
        }
        Err(_) if !app.fallback_url.is_empty() => match open_url(&app.fallback_url) {
            Ok(()) => {
                audio::play(SoundEvent::Ok);
                format!("Приложение не найдено, открываю сайт: {}", app.fallback_url)
            }
            Err(e) => format!(
                "Не удалось запустить {target} и открыть сайт ({}): {e}",
                app.fallback_url
            ),
        },
        Err(e) => format!("Не удалось запустить {target}: {e}"),
    }
}

fn launch_app(target: &str, app: &apps::AppEntry) -> String {
    #[cfg(target_os = "linux")]
    let spawn_result = Command::new(app.linux_cmd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(target_os = "windows")]
    let spawn_result = Command::new(app.windows_cmd)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();

    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    let spawn_result: Result<std::process::Child, std::io::Error> = Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "ОС не поддерживается",
    ));

    match spawn_result {
        Ok(_) => {
            audio::play(SoundEvent::Ok);
            format!("Запускаю {target}.")
        }
        Err(_) if !app.fallback_url.is_empty() => match open_url(app.fallback_url) {
            Ok(()) => {
                audio::play(SoundEvent::Ok);
                format!("Приложение не найдено, открываю сайт: {}", app.fallback_url)
            }
            Err(e) => format!(
                "Не удалось запустить {target} и открыть сайт ({}): {e}",
                app.fallback_url
            ),
        },
        Err(e) => format!("Не удалось запустить {target}: {e}"),
    }
}

#[cfg(target_os = "linux")]
fn cmd_open_browser() -> String {
    match open_url("https://") {
        Ok(()) => "Открываю браузер.".to_string(),
        Err(e) => format!("Не удалось открыть браузер: {e}"),
    }
}

#[cfg(target_os = "windows")]
fn cmd_open_browser() -> String {
    match Command::new("cmd")
        .args(["/C", "start", "https://"])
        .spawn()
    {
        Ok(_) => "Открываю браузер.".to_string(),
        Err(e) => format!("Не удалось открыть браузер: {e}"),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn cmd_open_browser() -> String {
    "Открытие браузера не поддерживается на этой ОС.".to_string()
}

#[cfg(target_os = "linux")]
fn cmd_close_browser() -> String {
    match Command::new("pkill")
        .args(["-f", "brave|chrome|firefox"])
        .status()
    {
        Ok(s) if s.success() => "Браузер закрыт.".to_string(),
        Ok(_) => "Браузер не запущен.".to_string(),
        Err(e) => format!("Не удалось закрыть браузер: {e}"),
    }
}

#[cfg(target_os = "windows")]
fn cmd_close_browser() -> String {
    match Command::new("taskkill")
        .args(["/IM", "chrome.exe", "/F"])
        .status()
    {
        Ok(s) if s.success() => "Браузер закрыт.".to_string(),
        Ok(_) => "Браузер не запущен.".to_string(),
        Err(e) => format!("Не удалось закрыть браузер: {e}"),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn cmd_close_browser() -> String {
    "Закрытие браузера не поддерживается на этой ОС.".to_string()
}

fn cmd_close(target: &str, settings: &Settings) -> String {
    let trimmed = target.trim();
    let normalized = trimmed.to_lowercase();

    if let Some(app) = settings
        .custom_apps
        .iter()
        .find(|a| a.aliases.iter().any(|al| al.to_lowercase() == normalized))
    {
        #[cfg(target_os = "linux")]
        return close_process(trimmed, &app.linux_cmd);
        #[cfg(target_os = "windows")]
        return close_process(trimmed, &app.windows_cmd);
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = app;
            return "Закрытие приложений не поддерживается на этой ОС.".to_string();
        }
    }

    if let Some(app) = apps::find_app(trimmed) {
        #[cfg(target_os = "linux")]
        return close_process(trimmed, app.linux_cmd);
        #[cfg(target_os = "windows")]
        return close_process(trimmed, app.windows_cmd);
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        {
            let _ = app;
            return "Закрытие приложений не поддерживается на этой ОС.".to_string();
        }
    }

    let is_known_site = settings
        .custom_sites
        .iter()
        .any(|s| s.names.iter().any(|n| n.to_lowercase() == normalized))
        || sites::find_url(trimmed).is_some();

    if is_known_site {
        audio::play(SoundEvent::NotFound);
        return format!(
            "Не могу закрыть отдельную вкладку сайта «{trimmed}» без расширения — скажи «закрой браузер», если нужно закрыть всё."
        );
    }

    close_process(trimmed, &normalized)
}

#[cfg(target_os = "linux")]
fn close_process(label: &str, cmd_name: &str) -> String {
    let exact = Command::new("pkill").args(["-x", cmd_name]).status();
    if exact.is_ok_and(|s| s.success()) {
        audio::play(SoundEvent::Ok);
        return format!("Закрыл {label}.");
    }

    match Command::new("pkill").args(["-f", cmd_name]).status() {
        Ok(s) if s.success() => {
            audio::play(SoundEvent::Ok);
            format!("Закрыл {label}.")
        }
        Ok(_) => {
            audio::play(SoundEvent::NotFound);
            format!("{label} сейчас не запущен.")
        }
        Err(e) => format!("Не удалось закрыть {label}: {e}"),
    }
}

#[cfg(target_os = "windows")]
fn close_process(label: &str, cmd_name: &str) -> String {
    let image = if cmd_name.to_lowercase().ends_with(".exe") {
        cmd_name.to_string()
    } else {
        format!("{cmd_name}.exe")
    };
    match Command::new("taskkill")
        .args(["/IM", &image, "/F"])
        .status()
    {
        Ok(s) if s.success() => {
            audio::play(SoundEvent::Ok);
            format!("Закрыл {label}.")
        }
        Ok(_) => {
            audio::play(SoundEvent::NotFound);
            format!("{label} сейчас не запущен.")
        }
        Err(e) => format!("Не удалось закрыть {label}: {e}"),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn close_process(_label: &str, _cmd_name: &str) -> String {
    "Закрытие приложений не поддерживается на этой ОС.".to_string()
}

fn cmd_game_mode() -> String {
    audio::play(SoundEvent::GameMode);
    let _ = set_volume(80);

    let mut launched = Vec::new();
    for name in ["steam", "discord"] {
        if let Some(app) = apps::find_app(name) {
            #[cfg(target_os = "linux")]
            let ok = Command::new(app.linux_cmd)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok();
            #[cfg(target_os = "windows")]
            let ok = Command::new(app.windows_cmd)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .is_ok();
            #[cfg(not(any(target_os = "linux", target_os = "windows")))]
            let ok = {
                let _ = app;
                false
            };

            if ok {
                launched.push(name);
            }
        }
    }

    if launched.is_empty() {
        "Игровой режим активирован: громкость 80%.".to_string()
    } else {
        format!(
            "Игровой режим активирован: запускаю {}, громкость 80%.",
            launched.join(" и ")
        )
    }
}

fn cmd_search(query: &str) -> String {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return "Укажите запрос для поиска.".to_string();
    }

    let url = format!("https://www.google.com/search?q={}", url_encode(trimmed));
    match open_url(&url) {
        Ok(()) => {
            audio::play(SoundEvent::Ok);
            format!("Ищу в Google: {trimmed}")
        }
        Err(e) => format!("Не удалось открыть поиск: {e}"),
    }
}

fn url_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

fn cmd_volume(value: &str) -> String {
    let cleaned = value.trim().trim_end_matches('%').trim();
    match cleaned.parse::<u8>() {
        Ok(level) if level <= 100 => {
            audio::play(SoundEvent::Ok);
            set_volume(level)
        }
        _ => "Укажите громкость числом от 0 до 100.".to_string(),
    }
}

#[cfg(target_os = "linux")]
fn open_url(url: &str) -> Result<(), String> {
    Command::new("xdg-open")
        .arg(url)
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(target_os = "windows")]
fn open_url(url: &str) -> Result<(), String> {
    Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn open_url(_url: &str) -> Result<(), String> {
    Err("Открытие ссылок не поддерживается на этой ОС.".to_string())
}

#[cfg(target_os = "linux")]
fn set_volume(percent: u8) -> String {
    let status = Command::new("wpctl")
        .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &format!("{percent}%")])
        .status();

    match status {
        Ok(s) if s.success() => format!("Громкость установлена на {percent}%"),
        Ok(s) => format!("wpctl завершился с кодом {s}"),
        Err(e) => format!("Не удалось изменить громкость: {e}"),
    }
}

#[cfg(target_os = "windows")]
fn set_volume(percent: u8) -> String {
    format!(
        "Изменение громкости до {percent}% на Windows пока не поддерживается без сторонних утилит."
    )
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn set_volume(_percent: u8) -> String {
    "Изменение громкости не поддерживается на этой ОС.".to_string()
}

#[cfg(target_os = "linux")]
fn cmd_time() -> String {
    run_and_capture("date", &["+%H:%M:%S"])
        .map(|t| format!("Сейчас {t}"))
        .unwrap_or_else(|e| format!("Не удалось получить время: {e}"))
}

#[cfg(target_os = "windows")]
fn cmd_time() -> String {
    run_and_capture("powershell", &["-NoProfile", "-Command", "Get-Date -Format HH:mm:ss"])
        .map(|t| format!("Сейчас {t}"))
        .unwrap_or_else(|e| format!("Не удалось получить время: {e}"))
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn cmd_time() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("Сейчас {h:02}:{m:02}:{s:02} UTC")
}

#[cfg(target_os = "linux")]
fn cmd_diagnostics() -> String {
    let uptime = run_and_capture("uptime", &[]).unwrap_or_else(|e| format!("ошибка: {e}"));
    let mem = run_and_capture("free", &["-h"]).unwrap_or_else(|e| format!("ошибка: {e}"));
    let disk = run_and_capture("df", &["-h", "/"]).unwrap_or_else(|e| format!("ошибка: {e}"));

    format!("Uptime:\n{uptime}\n\nПамять:\n{mem}\n\nДиск:\n{disk}")
}

#[cfg(target_os = "windows")]
fn cmd_diagnostics() -> String {
    let script = "\
        $os = Get-CimInstance Win32_OperatingSystem; \
        $free = [math]::Round($os.FreePhysicalMemory / 1MB, 2); \
        $total = [math]::Round($os.TotalVisibleMemorySize / 1MB, 2); \
        $d = Get-PSDrive C; \
        $diskFree = [math]::Round($d.Free / 1GB, 2); \
        $diskUsed = [math]::Round($d.Used / 1GB, 2); \
        Write-Output \"Память: свободно $free ГБ из $total ГБ\"; \
        Write-Output \"Диск C: занято $diskUsed ГБ, свободно $diskFree ГБ\"";

    run_and_capture("powershell", &["-NoProfile", "-Command", script])
        .unwrap_or_else(|e| format!("Не удалось выполнить диагностику: {e}"))
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn cmd_diagnostics() -> String {
    "Диагностика не поддерживается на этой ОС.".to_string()
}

#[cfg(target_os = "linux")]
fn cmd_screenshot() -> String {
    match Command::new("spectacle").args(["-b", "-n"]).spawn() {
        Ok(_) => "Скриншот создан.".to_string(),
        Err(e) => format!("Не удалось сделать скриншот: {e}"),
    }
}

#[cfg(target_os = "windows")]
fn cmd_screenshot() -> String {
    match Command::new("cmd")
        .args(["/C", "start", "ms-screenclip:"])
        .spawn()
    {
        Ok(_) => "Открыт инструмент скриншота.".to_string(),
        Err(e) => format!("Не удалось открыть скриншот: {e}"),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn cmd_screenshot() -> String {
    "Скриншот не поддерживается на этой ОС.".to_string()
}

#[cfg(target_os = "linux")]
fn cmd_lock() -> String {
    match Command::new("loginctl").arg("lock-session").status() {
        Ok(s) if s.success() => "Экран заблокирован.".to_string(),
        Ok(s) => format!("loginctl завершился с кодом {s}"),
        Err(e) => format!("Не удалось заблокировать экран: {e}"),
    }
}

#[cfg(target_os = "windows")]
fn cmd_lock() -> String {
    match Command::new("rundll32.exe")
        .arg("user32.dll,LockWorkStation")
        .status()
    {
        Ok(s) if s.success() => "Экран заблокирован.".to_string(),
        Ok(s) => format!("rundll32 завершился с кодом {s}"),
        Err(e) => format!("Не удалось заблокировать экран: {e}"),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn cmd_lock() -> String {
    "Блокировка экрана не поддерживается на этой ОС.".to_string()
}

#[cfg(target_os = "linux")]
fn cmd_media(action: &str) -> String {
    match Command::new("playerctl").arg(action).status() {
        Ok(s) if s.success() => format!("Медиа: {action}."),
        Ok(s) => format!("playerctl завершился с кодом {s}"),
        Err(e) => format!("Не удалось управлять медиа: {e}"),
    }
}

#[cfg(target_os = "windows")]
fn cmd_media(action: &str) -> String {
    let key_code = match action {
        "play-pause" => 179,
        "next" => 176,
        "previous" => 177,
        _ => return format!("Неизвестное действие медиа: {action}"),
    };
    let script = format!(
        "(New-Object -ComObject WScript.Shell).SendKeys([char]{key_code})"
    );
    match Command::new("powershell")
        .args(["-NoProfile", "-Command", &script])
        .status()
    {
        Ok(s) if s.success() => format!("Медиа: {action}."),
        Ok(s) => format!("PowerShell завершился с кодом {s}"),
        Err(e) => format!("Не удалось управлять медиа: {e}"),
    }
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn cmd_media(_action: &str) -> String {
    "Управление медиа не поддерживается на этой ОС.".to_string()
}

fn cmd_timer(args: &str) -> String {
    let parts: Vec<&str> = args.split_whitespace().collect();
    if parts.is_empty() {
        return "Укажите длительность таймера, например: «таймер 5 минут».".to_string();
    }

    let Ok(amount) = parts[0].parse::<u64>() else {
        return "Укажите длительность числом, например: «таймер 10 секунд».".to_string();
    };
    if amount == 0 {
        return "Длительность таймера должна быть больше нуля.".to_string();
    }

    let unit = parts.get(1).copied().unwrap_or("секунд").to_lowercase();
    let (duration, label) = if unit.starts_with("мин") {
        (Duration::from_secs(amount * 60), format!("{amount} мин."))
    } else if unit.starts_with("сек") {
        (Duration::from_secs(amount), format!("{amount} сек."))
    } else {
        return "Укажите единицу времени: «минут» или «секунд».".to_string();
    };

    let thread_label = label.clone();
    thread::spawn(move || {
        thread::sleep(duration);
        println!("\n[Таймер] Время вышло ({thread_label})!");
        audio::play(SoundEvent::Ok);
        notify_timer_done(&thread_label);
    });

    audio::play(SoundEvent::Ok);
    format!("Таймер запущен на {label}")
}

#[cfg(target_os = "linux")]
fn notify_timer_done(label: &str) {
    let _ = Command::new("notify-send")
        .args(["Джарвис — Таймер", &format!("Время вышло ({label})!")])
        .status();
}

#[cfg(not(target_os = "linux"))]
fn notify_timer_done(_label: &str) {}

fn cmd_weather(settings: &Settings) -> String {
    let url = settings.weather_url.as_str();
    let city = settings.weather_city.as_str();
    const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";

    let fut = async {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(5))
            .user_agent(USER_AGENT)
            .build()?;
        let response = client.get(url).send().await?;
        let status = response.status();
        let html = response.text().await?;
        if !status.is_success() {
            anyhow::bail!("HTTP {status}");
        }

        let (temp, desc) = parse_gismeteo(&html)
            .ok_or_else(|| anyhow::anyhow!("не удалось распознать структуру страницы"))?;

        let output = match desc {
            Some(d) => format!("{city}: {temp}°C, {d}"),
            None => format!("{city}: {temp}°C"),
        };
        Ok::<String, anyhow::Error>(output)
    };

    let result = match tokio::runtime::Handle::try_current() {
        Ok(handle) => tokio::task::block_in_place(|| handle.block_on(fut)),
        Err(_) => tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(anyhow::Error::from)
            .and_then(|rt| rt.block_on(fut)),
    };

    match result {
        Ok(weather) => weather,
        Err(e) => format!(
            "Не удалось получить погоду с Gismeteo ({e}). Попробуйте открыть в браузере: {url}"
        ),
    }
}

fn parse_gismeteo(html: &str) -> Option<(String, Option<String>)> {
    let scope = html
        .find("now-weather")
        .or_else(|| html.find("class=\"now\""))
        .map_or(html, |idx| &html[idx..]);

    let temp = extract_temperature(scope).or_else(|| extract_temperature(html))?;
    let desc = extract_attr_after(html, "now-desc", "title=\"")
        .or_else(|| extract_tag_text_after(html, "now-desc"))
        .or_else(|| extract_attr_after(scope, "weather-icon", "data-tooltip=\""))
        .or_else(|| extract_attr_after(scope, "weather-icon", "title=\""))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    Some((temp, desc))
}

fn extract_temperature(html: &str) -> Option<String> {
    extract_attr_after(html, "<temperature-value", "value=\"")
        .or_else(|| extract_attr_after(html, "weather-value", "value=\""))
        .or_else(|| extract_attr_after(html, "temperature-value", "data-value=\""))
        .or_else(|| extract_attr_after(html, "weather-value", "data-value=\""))
        .map(|s| s.replace('&', "").replace("minus", "-").replace("plus", "+"))
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn extract_attr_after<'a>(html: &'a str, marker: &str, attr_prefix: &str) -> Option<&'a str> {
    let start = html.find(marker)?;
    let rest = &html[start..];
    let window_end = rest.floor_char_boundary(rest.len().min(512));
    let window = &rest[..window_end];

    let attr_start = window.find(attr_prefix)? + attr_prefix.len();
    let value_rest = &window[attr_start..];
    let attr_end = value_rest.find('"')?;
    Some(&value_rest[..attr_end])
}

fn extract_tag_text_after<'a>(html: &'a str, marker: &str) -> Option<&'a str> {
    let start = html.find(marker)?;
    let rest = &html[start..];
    let gt = rest.find('>')?;
    let text_rest = &rest[gt + 1..];
    let lt = text_rest.find('<')?;
    let text = text_rest[..lt].trim();
    if text.is_empty() { None } else { Some(text) }
}

fn cmd_search_clipboard() -> String {
    match read_clipboard() {
        Ok(text) => {
            let trimmed = text.trim();
            if trimmed.is_empty() {
                "Буфер обмена пуст.".to_string()
            } else {
                cmd_search(trimmed)
            }
        }
        Err(e) => format!("Не удалось прочитать буфер обмена: {e}"),
    }
}

#[cfg(target_os = "linux")]
fn read_clipboard() -> Result<String, String> {
    if let Ok(text) = run_and_capture("wl-paste", &[]) {
        return Ok(text);
    }
    run_and_capture("xclip", &["-o", "-selection", "clipboard"])
}

#[cfg(target_os = "windows")]
fn read_clipboard() -> Result<String, String> {
    run_and_capture("powershell", &["-NoProfile", "-Command", "Get-Clipboard"])
}

#[cfg(not(any(target_os = "linux", target_os = "windows")))]
fn read_clipboard() -> Result<String, String> {
    Err("Чтение буфера обмена не поддерживается на этой ОС.".to_string())
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
fn run_and_capture(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if stderr.is_empty() {
            Err(format!("{program} завершился с кодом {}", output.status))
        } else {
            Err(stderr)
        }
    }
}
