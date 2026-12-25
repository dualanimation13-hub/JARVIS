# JARVIS

Кроссплатформенный голосовой ассистент на Rust для **Linux** и **Windows** с быстрым распознаванием речи через Google Speech API, локальными аудиореакциями и набором системных команд.

## Возможности

- **Голосовое управление** — распознавание речи через Google Speech API (без платных подписок, ключ задаётся через `.env`).
- **Локальные аудиореакции** — асинхронное воспроизведение звуков (`pw-play` на Linux, PowerShell на Windows).
- **Умное открытие приложений и сайтов** — `открой <название>` сначала ищет программу в реестре (`apps.rs`), а если она не установлена, автоматически открывает её веб-версию или ищет в расширенном списке сайтов (`sites.rs`).
- **Поиск и буфер обмена** — `найди <запрос>` и `найди из буфера` / `загугли буфер` (`wl-paste` / `xclip` на Linux, `Get-Clipboard` на Windows).
- **Управление медиа** — `пауза`, `продолжи`, `следующий трек`, `предыдущий трек` (`playerctl` на Linux, media keys на Windows).
- **Таймеры в фоне** — `таймер <N> минут/секунд` с уведомлением в терминале, звуком и `notify-send` на Linux.
- **Погода** — `погода` / `какая погода` (быстрый запрос с Gismeteo для Владивостока).
- **Фильтр мата** — маскировка ненормативной лексики звёздочками.

## Быстрый старт (из Releases)

1. Скачайте бинарник под вашу ОС из раздела [Releases](https://github.com/dualanimation13-hub/JARVIS/releases) (`jarvis` для Linux или `jarvis.exe` для Windows).
2. Положите рядом с ним папку `phrases/` (если используете локальные аудиореакции) и файл `.env`:
   ```env
   GOOGLE_SPEECH_KEY=ваш_ключ
   ```
   *(Можно скопировать `.env.example` → `.env` и заполнить значение.)*
3. Запустите:
   - **Linux:**
     ```bash
     chmod +x jarvis
     ./jarvis --voice
     ```
   - **Windows:**
     ```powershell
     .\jarvis.exe --voice
     ```

### Опциональные зависимости на Linux
Для работы медиа-клавиш и чтения буфера обмена:
```bash
sudo pacman -S --needed playerctl wl-clipboard
```

## Сборка из исходников

### Linux
```bash
cargo build --release
```
Бинарник: `target/release/jarvis`

### Кросс-компиляция под Windows (с Linux)
```bash
sudo pacman -S --needed mingw-w64-gcc
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```
Бинарник: `target/x86_64-pc-windows-gnu/release/jarvis.exe`
