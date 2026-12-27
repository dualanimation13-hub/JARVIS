pub struct AppEntry {
    pub aliases: &'static [&'static str],
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub linux_cmd: &'static str,
    #[cfg_attr(not(target_os = "windows"), allow(dead_code))]
    pub windows_cmd: &'static str,
    pub fallback_url: &'static str,
}

const APPS: &[AppEntry] = &[
    AppEntry {
        aliases: &["discord", "дискорд", "дс"],
        linux_cmd: "discord",
        windows_cmd: "discord",
        fallback_url: "https://discord.com/app",
    },
    AppEntry {
        aliases: &["telegram", "телеграм", "телега", "тг", "tg"],
        linux_cmd: "telegram-desktop",
        windows_cmd: "telegram",
        fallback_url: "https://web.telegram.org",
    },
    AppEntry {
        aliases: &["steam", "стим"],
        linux_cmd: "steam",
        windows_cmd: "steam",
        fallback_url: "https://store.steampowered.com",
    },
    AppEntry {
        aliases: &["spotify", "спотифай"],
        linux_cmd: "spotify",
        windows_cmd: "spotify",
        fallback_url: "https://open.spotify.com",
    },
    AppEntry {
        aliases: &["vscode", "vs code", "вс код", "вскод", "code", "код"],
        linux_cmd: "code",
        windows_cmd: "code",
        fallback_url: "https://vscode.dev",
    },
    AppEntry {
        aliases: &["krita", "крита"],
        linux_cmd: "krita",
        windows_cmd: "krita",
        fallback_url: "https://krita.org",
    },
    AppEntry {
        aliases: &["obs", "obs studio", "обс"],
        linux_cmd: "obs",
        windows_cmd: "obs64",
        fallback_url: "https://obsproject.com",
    },
    AppEntry {
        aliases: &["aseprite", "асепрайт", "эсепрайт"],
        linux_cmd: "aseprite",
        windows_cmd: "aseprite",
        fallback_url: "https://www.aseprite.org",
    },
    AppEntry {
        aliases: &["godot", "godot4", "годот"],
        linux_cmd: "godot4",
        windows_cmd: "godot",
        fallback_url: "https://godotengine.org",
    },
    AppEntry {
        aliases: &["aimp", "аимп"],
        linux_cmd: "aimp",
        windows_cmd: "aimp",
        fallback_url: "https://www.aimp.ru",
    },
    AppEntry {
        aliases: &["brave", "брейв", "брэйв"],
        linux_cmd: "brave",
        windows_cmd: "brave",
        fallback_url: "https://brave.com",
    },
    AppEntry {
        aliases: &["firefox", "файрфокс", "лиса", "мозила"],
        linux_cmd: "firefox",
        windows_cmd: "firefox",
        fallback_url: "https://www.mozilla.org/firefox",
    },
    AppEntry {
        aliases: &["терминал", "terminal", "консоль", "console", "konsole"],
        linux_cmd: "konsole",
        windows_cmd: "wt",
        fallback_url: "",
    },
    AppEntry {
        aliases: &[
            "проводник",
            "файлы",
            "файловый менеджер",
            "explorer",
            "files",
            "dolphin",
        ],
        linux_cmd: "dolphin",
        windows_cmd: "explorer",
        fallback_url: "",
    },
    AppEntry {
        aliases: &["калькулятор", "calc", "calculator", "kcalc"],
        linux_cmd: "kcalc",
        windows_cmd: "calc",
        fallback_url: "",
    },
    AppEntry {
        aliases: &["vlc", "влц", "видеоплеер"],
        linux_cmd: "vlc",
        windows_cmd: "vlc",
        fallback_url: "https://www.videolan.org/vlc/",
    },
    AppEntry {
        aliases: &["mpv", "мпв"],
        linux_cmd: "mpv",
        windows_cmd: "mpv",
        fallback_url: "https://mpv.io",
    },
    AppEntry {
        aliases: &["blender", "блендер"],
        linux_cmd: "blender",
        windows_cmd: "blender",
        fallback_url: "https://www.blender.org",
    },
    AppEntry {
        aliases: &["gimp", "гимп"],
        linux_cmd: "gimp",
        windows_cmd: "gimp",
        fallback_url: "https://www.gimp.org",
    },
    AppEntry {
        aliases: &["inkscape", "инкскейп"],
        linux_cmd: "inkscape",
        windows_cmd: "inkscape",
        fallback_url: "https://inkscape.org",
    },
    AppEntry {
        aliases: &["obsidian", "обсидиан", "заметки"],
        linux_cmd: "obsidian",
        windows_cmd: "obsidian",
        fallback_url: "https://obsidian.md",
    },
    AppEntry {
        aliases: &["qbittorrent", "торрент", "qbit", "кьюбит"],
        linux_cmd: "qbittorrent",
        windows_cmd: "qbittorrent",
        fallback_url: "https://www.qbittorrent.org",
    },
    AppEntry {
        aliases: &["libreoffice", "офис", "ворд", "документы"],
        linux_cmd: "libreoffice",
        windows_cmd: "soffice",
        fallback_url: "https://www.libreoffice.org",
    },
    AppEntry {
        aliases: &["chrome", "хром", "google chrome", "гугл хром"],
        linux_cmd: "google-chrome-stable",
        windows_cmd: "chrome",
        fallback_url: "https://www.google.com/chrome/",
    },
    AppEntry {
        aliases: &["zed", "зед"],
        linux_cmd: "zed",
        windows_cmd: "zed",
        fallback_url: "https://zed.dev",
    },
    AppEntry {
        aliases: &["minecraft", "майнкрафт", "майн", "prism", "призм"],
        linux_cmd: "prismlauncher",
        windows_cmd: "prismlauncher",
        fallback_url: "https://prismlauncher.org",
    },
    AppEntry {
        aliases: &["epic", "epic games", "эпик", "эпик геймс", "heroic"],
        linux_cmd: "heroic",
        windows_cmd: "EpicGamesLauncher",
        fallback_url: "https://store.epicgames.com",
    },
    AppEntry {
        aliases: &["lutris", "лутрис"],
        linux_cmd: "lutris",
        windows_cmd: "lutris",
        fallback_url: "https://lutris.net",
    },
    AppEntry {
        aliases: &["audacity", "аудасити", "аудиоредактор"],
        linux_cmd: "audacity",
        windows_cmd: "audacity",
        fallback_url: "https://www.audacityteam.org",
    },
    AppEntry {
        aliases: &["kdenlive", "кденлайв", "видеоредактор", "монтаж"],
        linux_cmd: "kdenlive",
        windows_cmd: "kdenlive",
        fallback_url: "https://kdenlive.org",
    },
    AppEntry {
        aliases: &["systemmonitor", "диспетчер задач", "диспетчер", "монитор системы"],
        linux_cmd: "plasma-systemmonitor",
        windows_cmd: "taskmgr",
        fallback_url: "",
    },
    AppEntry {
        aliases: &["настройки", "параметры", "settings"],
        linux_cmd: "systemsettings",
        windows_cmd: "ms-settings:",
        fallback_url: "",
    },
    AppEntry {
        aliases: &["kate", "блокнот", "текстовый редактор", "notepad"],
        linux_cmd: "kate",
        windows_cmd: "notepad",
        fallback_url: "",
    },
];

pub fn find_app(query: &str) -> Option<&'static AppEntry> {
    let normalized = query.trim().to_lowercase();
    if normalized.is_empty() {
        return None;
    }

    APPS.iter()
        .find(|app| app.aliases.contains(&normalized.as_str()))
}
