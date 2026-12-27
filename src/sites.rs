pub struct Site {
    pub names: &'static [&'static str],
    pub url: &'static str,
}

const SITES: &[Site] = &[
    Site {
        names: &["youtube", "ютуб", "ютюб", "yt"],
        url: "https://www.youtube.com",
    },
    Site {
        names: &["twitch", "твич"],
        url: "https://www.twitch.tv",
    },
    Site {
        names: &["google", "гугл"],
        url: "https://www.google.com",
    },
    Site {
        names: &["yandex", "яндекс", "ya"],
        url: "https://ya.ru",
    },
    Site {
        names: &["github", "гитхаб", "гит"],
        url: "https://github.com",
    },
    Site {
        names: &["gmail", "почта", "джимейл", "гмейл"],
        url: "https://mail.google.com",
    },
    Site {
        names: &["google drive", "drive", "гугл диск", "диск"],
        url: "https://drive.google.com",
    },
    Site {
        names: &[
            "переводчик",
            "translate",
            "google translate",
            "гугл переводчик",
        ],
        url: "https://translate.google.com",
    },
    Site {
        names: &["chatgpt", "чатгпт", "гпт", "gpt", "openai"],
        url: "https://chatgpt.com",
    },
    Site {
        names: &["spotify", "спотифай", "музыка"],
        url: "https://open.spotify.com",
    },
    Site {
        names: &["habr", "хабр"],
        url: "https://habr.com",
    },
    Site {
        names: &["reddit", "реддит"],
        url: "https://www.reddit.com",
    },
    Site {
        names: &["telegram web", "telegram", "телеграм", "телега", "тг", "tg"],
        url: "https://web.telegram.org",
    },
    Site {
        names: &["discord", "дискорд", "дс"],
        url: "https://discord.com/app",
    },
    Site {
        names: &["twitter", "твиттер", "x"],
        url: "https://x.com",
    },
    Site {
        names: &[
            "stackoverflow",
            "stack overflow",
            "стековерфлоу",
            "стек",
            "so",
        ],
        url: "https://stackoverflow.com",
    },
    Site {
        names: &["wikipedia", "википедия", "вики", "wiki"],
        url: "https://ru.wikipedia.org",
    },
    Site {
        names: &["vk", "вк", "вконтакте"],
        url: "https://vk.com",
    },
    Site {
        names: &["кинопоиск", "kinopoisk"],
        url: "https://www.kinopoisk.ru",
    },
    Site {
        names: &["карты", "google maps", "maps", "гугл карты"],
        url: "https://maps.google.com",
    },
    Site {
        names: &["яндекс карты", "yandex maps"],
        url: "https://yandex.ru/maps",
    },
    Site {
        names: &["deepl", "дипл"],
        url: "https://www.deepl.com/translator",
    },
    Site {
        names: &["boosty", "бусти"],
        url: "https://boosty.to",
    },
    Site {
        names: &["lichess", "личесс", "личес"],
        url: "https://lichess.org",
    },
    Site {
        names: &["chess.com", "chess", "чесс", "шахматы"],
        url: "https://www.chess.com",
    },
    Site {
        names: &["faceit", "фейсит"],
        url: "https://www.faceit.com",
    },
    Site {
        names: &["notion", "ноушн", "ношен"],
        url: "https://www.notion.so",
    },
    Site {
        names: &["figma", "фигма"],
        url: "https://www.figma.com",
    },
    Site {
        names: &["gemini", "джемини", "гемини"],
        url: "https://gemini.google.com",
    },
    Site {
        names: &["gismeteo", "гисметео"],
        url: "https://www.gismeteo.ru",
    },
    Site {
        names: &["mail", "mail.ru", "мейл", "мэйл"],
        url: "https://mail.ru",
    },
    Site {
        names: &["youtube music", "yt music", "ютуб музыка", "ютюб музыка"],
        url: "https://music.youtube.com",
    },
    Site {
        names: &["deepseek", "дипсик"],
        url: "https://chat.deepseek.com",
    },
    Site {
        names: &["claude", "клод"],
        url: "https://claude.ai",
    },
    Site {
        names: &["perplexity", "перплексити"],
        url: "https://www.perplexity.ai",
    },
    Site {
        names: &["routerai", "роутер аи", "роутераи"],
        url: "https://routerai.ru",
    },
    Site {
        names: &["fish audio", "фиш аудио"],
        url: "https://fish.audio",
    },
    Site {
        names: &["huggingface", "хаггинг фейс", "хаггингфейс"],
        url: "https://huggingface.co",
    },
    Site {
        names: &["gitlab", "гитлаб"],
        url: "https://gitlab.com",
    },
    Site {
        names: &["ozon", "озон"],
        url: "https://www.ozon.ru",
    },
    Site {
        names: &["wildberries", "вб", "вайлдберриз", "вайлдбериз"],
        url: "https://www.wildberries.ru",
    },
    Site {
        names: &["avito", "авито"],
        url: "https://www.avito.ru",
    },
    Site {
        names: &["dns", "днс"],
        url: "https://www.dns-shop.ru",
    },
    Site {
        names: &["яндекс музыка", "yandex music"],
        url: "https://music.yandex.ru",
    },
    Site {
        names: &["soundcloud", "саундклауд"],
        url: "https://soundcloud.com",
    },
    Site {
        names: &["netflix", "нетфликс"],
        url: "https://www.netflix.com",
    },
    Site {
        names: &["rutube", "рутуб"],
        url: "https://rutube.ru",
    },
    Site {
        names: &["pikabu", "пикабу"],
        url: "https://pikabu.ru",
    },
    Site {
        names: &["dtf", "дтф"],
        url: "https://dtf.ru",
    },
    Site {
        names: &["2gis", "2гис", "дубльгис"],
        url: "https://2gis.ru",
    },
    Site {
        names: &["speedtest", "спидтест", "скорость интернета"],
        url: "https://www.speedtest.net",
    },
    Site {
        names: &["miro", "миро"],
        url: "https://miro.com",
    },
    Site {
        names: &["canva", "канва"],
        url: "https://www.canva.com",
    },
    Site {
        names: &["crates.io", "крейтс"],
        url: "https://crates.io",
    },
    Site {
        names: &["docs.rs", "докс"],
        url: "https://docs.rs",
    },
];

pub fn find_url(query: &str) -> Option<&'static str> {
    let normalized = query.trim().to_lowercase();
    if normalized.is_empty() {
        return None;
    }

    SITES
        .iter()
        .find(|site| site.names.contains(&normalized.as_str()))
        .map(|site| site.url)
}
