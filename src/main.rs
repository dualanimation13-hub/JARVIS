mod apps;
mod audio;
mod commands;
mod config;
mod gui;
mod llm;
mod settings;
mod sites;
mod tts;
mod voice;

use std::io::{self, BufRead, Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let mode = parse_mode();
    let app_settings = settings::Settings::load();

    let cfg = match config::Config::from_env() {
        Ok(cfg) => {
            println!("LLM провайдер: {} ({})", cfg.provider.as_str(), cfg.api_url);
            Some(cfg)
        }
        Err(err) => {
            eprintln!(
                "Предупреждение: конфигурация LLM не загружена ({err}). Доступны только локальные команды."
            );
            None
        }
    };

    audio::play(audio::SoundEvent::Start);

    match mode {
        RunMode::Gui => {
            let conversation = llm::Conversation::new(app_settings.history_limit);
            let switch_to_cli = gui::run(cfg.clone(), app_settings.clone(), conversation)?;
            if switch_to_cli {
                let mut cli_conv = llm::Conversation::new(app_settings.history_limit);
                run_text_loop(cfg.as_ref(), &app_settings, &mut cli_conv).await?;
            }
        }
        RunMode::VoiceCli => {
            let mut conversation = llm::Conversation::new(app_settings.history_limit);
            run_voice_loop(cfg.as_ref(), &app_settings, &mut conversation).await?;
        }
        RunMode::TextCli => {
            let mut conversation = llm::Conversation::new(app_settings.history_limit);
            run_text_loop(cfg.as_ref(), &app_settings, &mut conversation).await?;
        }
    }

    Ok(())
}

enum RunMode {
    Gui,
    TextCli,
    VoiceCli,
}

fn parse_mode() -> RunMode {
    for arg in std::env::args().skip(1) {
        if arg == "--voice" {
            return RunMode::VoiceCli;
        }
        if arg == "--text" || arg == "--cli" {
            return RunMode::TextCli;
        }
        if arg == "--gui" {
            return RunMode::Gui;
        }
    }
    RunMode::Gui
}

async fn run_text_loop(
    cfg: Option<&config::Config>,
    app_settings: &settings::Settings,
    conversation: &mut llm::Conversation,
) -> anyhow::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    loop {
        print!("> ");
        stdout.flush()?;

        let mut line = String::new();
        let bytes_read = stdin.lock().read_line(&mut line)?;
        if bytes_read == 0 {
            break;
        }

        if handle_input(line.trim(), cfg, app_settings, conversation).await {
            break;
        }
    }

    Ok(())
}

async fn run_voice_loop(
    cfg: Option<&config::Config>,
    app_settings: &settings::Settings,
    conversation: &mut llm::Conversation,
) -> anyhow::Result<()> {
    println!("Голосовой режим активен. Говорите (Ctrl+C для выхода)...");

    loop {
        let vad_threshold = app_settings.vad_threshold;
        let wav_bytes = match tokio::task::spawn_blocking(move || {
            voice::record_utterance(vad_threshold)
        })
        .await
        {
            Ok(Ok(bytes)) => bytes,
            Ok(Err(err)) => {
                eprintln!("Ошибка записи с микрофона: {err}");
                break;
            }
            Err(err) => {
                eprintln!("Ошибка задачи записи: {err}");
                break;
            }
        };

        if wav_bytes.is_empty() {
            continue;
        }

        let text = match voice::recognize(cfg, wav_bytes).await {
            Ok(Some(text)) => text,
            Ok(None) => continue,
            Err(err) => {
                eprintln!("Ошибка распознавания речи: {err}");
                continue;
            }
        };

        let command_text = if app_settings.require_wake_word {
            let Some(rest) = voice::match_wake_word(&text) else {
                continue;
            };
            rest
        } else {
            text.clone()
        };

        println!("Вы: {text}");
        if command_text.is_empty() {
            audio::play(audio::SoundEvent::Start);
            println!("Слушаю!");
            continue;
        }

        if handle_input(&command_text, cfg, app_settings, conversation).await {
            break;
        }
    }

    Ok(())
}

async fn handle_input(
    input: &str,
    cfg: Option<&config::Config>,
    app_settings: &settings::Settings,
    conversation: &mut llm::Conversation,
) -> bool {
    if input.is_empty() {
        return false;
    }

    if let Some(response) = commands::handle_command(input, app_settings) {
        println!("{response}");
        if response == commands::EXIT_MESSAGE {
            audio::play_blocking(audio::SoundEvent::Off);
            return true;
        }
    } else if let Some(cfg) = cfg {
        match conversation.ask(cfg, input).await {
            Ok(answer) => {
                println!("{answer}");
                if app_settings.tts_enabled {
                    tts::speak(&answer);
                }
            }
            Err(err) => eprintln!("Ошибка LLM: {err}"),
        }
    } else {
        audio::play(audio::SoundEvent::NotFound);
        println!("Команда не распознана, а LLM не настроен.");
    }

    false
}
