mod apps;
mod audio;
mod commands;
mod config;
mod llm;
mod sites;
mod voice;

use std::io::{self, BufRead, Write};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let voice_mode = parse_voice_mode();

    let cfg = match config::Config::from_env() {
        Ok(cfg) => Some(cfg),
        Err(err) => {
            eprintln!(
                "Предупреждение: конфигурация LLM не загружена ({err}). Доступны только локальные команды."
            );
            None
        }
    };

    audio::play(audio::SoundEvent::Start);

    if voice_mode {
        run_voice_loop(cfg.as_ref()).await?;
    } else {
        run_text_loop(cfg.as_ref()).await?;
    }

    Ok(())
}

fn parse_voice_mode() -> bool {
    for arg in std::env::args().skip(1) {
        if arg == "--voice" {
            return true;
        }
        if arg == "--text" {
            return false;
        }
    }
    false
}

async fn run_text_loop(cfg: Option<&config::Config>) -> anyhow::Result<()> {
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

        if handle_input(line.trim(), cfg).await {
            break;
        }
    }

    Ok(())
}

async fn run_voice_loop(cfg: Option<&config::Config>) -> anyhow::Result<()> {
    println!("Голосовой режим активен. Говорите (Ctrl+C для выхода)...");

    loop {
        let wav_bytes = match tokio::task::spawn_blocking(voice::record_utterance).await {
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

        let text = match voice::recognize(cfg, wav_bytes).await {
            Ok(Some(text)) => text,
            Ok(None) => continue,
            Err(err) => {
                eprintln!("Ошибка распознавания речи: {err}");
                continue;
            }
        };

        println!("Вы: {text}");
        if handle_input(&text, cfg).await {
            break;
        }
    }

    Ok(())
}

async fn handle_input(input: &str, cfg: Option<&config::Config>) -> bool {
    if input.is_empty() {
        return false;
    }

    if let Some(response) = commands::handle_command(input) {
        println!("{response}");
        if response == commands::EXIT_MESSAGE {
            audio::play_blocking(audio::SoundEvent::Off);
            return true;
        }
    } else if let Some(cfg) = cfg {
        match llm::ask(cfg, input).await {
            Ok(answer) => println!("{answer}"),
            Err(err) => eprintln!("Ошибка LLM: {err}"),
        }
    } else {
        audio::play(audio::SoundEvent::NotFound);
        println!("Команда не распознана, а LLM не настроен.");
    }

    false
}
