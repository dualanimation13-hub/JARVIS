# J.A.R.V.I.S. (v2.1.2)

Кроссплатформенный голосовой ассистент на Rust для **Linux** и **Windows** с графическим интерфейсом (`eframe`/`egui`), постоянным прослушиванием wake-word **«Джарвис»**, поддержкой нескольких LLM- и TTS-провайдеров и набором системных команд.

## Возможности

- **GUI (Arc-Reactor HUD) и консоль** — по умолчанию открывается тёмный интерфейс с пульсирующей сферой, чатом пузырями и кнопкой **«В консоль»**. Также доступны флаги `--cli` / `--text` и `--voice`.
- **Постоянное прослушивание и wake-word** — микрофон слушает непрерывно (в GUI и в `--voice`) и реагирует на обращение «Джарвис» (и его частые искажения STT).
- **Улучшенный VAD** — `300 мс` pre-roll буфер (не обрезает первый слог), фильтр коротких кликов, пауза `900 мс`, запись фраз до **`60 секунд`**.
- **Выбор TTS-провайдера (`TTS_PROVIDER`)**:
  - `auto` (по умолчанию: `fish` → `piper` → `edge` → `system`)
  - `fish` — **Fish Audio API** (в т.ч. бесплатная модель `s3-pro-free` с любым голосом по `reference_id`)
  - `piper` — локальный оффлайн Piper TTS (`.onnx` в `./models/` с лёгким фильтром «интеркома»)
  - `edge` — `edge-tts`
  - `system` — `espeak-ng` / `espeak` / `spd-say` (Linux) или `System.Speech` (Windows)
  - `off` — отключить озвучку ответов
- **3 типа LLM API (`API_PROVIDER`)** с историей диалога:
  - `local` (Ollama / LM Studio / llama.cpp)
  - `deepseek` (`deepseek-chat`)
  - `routerai` (любые модели OpenRouter-совместимого каталога RouterAI)
- **Файл настроек `jarvis.json`** (опционально) — город и ссылка погоды, порог `vad_threshold`, `tts_enabled`, `history_limit`, пользовательские `custom_sites` и `custom_apps`.
- **Локальные команды и аудиореакции** — открытие приложений и сайтов (`apps.rs`, `sites.rs`), поиск и поиск из буфера (`wl-paste` / `xclip` / `Get-Clipboard`), управление медиа (`playerctl` / media keys), фоновые таймеры (`notify-send`), погода (Gismeteo), громкость, время, диагностика, скриншот, блокировка экрана.

## Быстрый старт

1. Скачайте бинарник под вашу ОС из раздела [Releases](https://github.com/dualanimation13-hub/JARVIS/releases) (`jarvis` для Linux или `jarvis.exe` для Windows).
2. Скопируйте `.env.example` в `.env` и заполните нужные ключи:
   ```env
   API_PROVIDER=routerai
   ROUTERAI_API_KEY=ваш_ключ
   API_MODEL=deepseek/deepseek-v4.1-flash

   GOOGLE_SPEECH_KEY=ваш_ключ_stt

   TTS_PROVIDER=auto
   FISH_AUDIO_API_KEY=ваш_ключ_fish
   FISH_AUDIO_VOICE_ID=reference_id_голоса
   FISH_AUDIO_MODEL=s3-pro-free
   ```
3. Положите рядом папку `phrases/` для локальных wav-реакций (опционально).
4. Запустите:
   - **GUI (по умолчанию):** `./jarvis` (или `.\jarvis.exe`)
   - **Консоль (текст):** `./jarvis --cli`
   - **Консоль (голос):** `./jarvis --voice`

### Опциональные зависимости на Linux
```bash
sudo pacman -S --needed playerctl wl-clipboard mpv espeak-ng
```

## Сборка и тесты

```bash
cargo test
cargo build --release
```
Бинарник Linux: `target/release/jarvis`

### Кросс-компиляция под Windows (с Linux)
```bash
sudo pacman -S --needed mingw-w64-gcc
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```
Бинарник Windows: `target/x86_64-pc-windows-gnu/release/jarvis.exe`

## Что нового в v2.1.2

- Постоянное прослушивание микрофона с реакцией на wake-word **«Джарвис»** в GUI и `--voice` (с переключателем на сфере и кнопке «Голос»).
- Увеличена максимальная длина голосовой фразы (`15 с` → `60 с`) и пауза тишины (`500 мс` → `900 мс`).
- Добавлены unit-тесты на `voice::match_wake_word`.
- Обновлён `README.md`.
