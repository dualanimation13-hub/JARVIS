use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;

use eframe::egui::{
    self, Align, Color32, FontId, Frame, Layout, Margin, RichText, Rounding, Stroke, Vec2,
};

use crate::audio::{self, SoundEvent};
use crate::commands;
use crate::config::Config;
use crate::llm::Conversation;
use crate::settings::Settings;
use crate::tts;
use crate::voice;

const BG_DARK: Color32 = Color32::from_rgb(7, 11, 20);
const PANEL_BG: Color32 = Color32::from_rgb(12, 19, 34);
const CARD_USER: Color32 = Color32::from_rgb(16, 48, 72);
const CARD_BOT: Color32 = Color32::from_rgb(14, 24, 42);
const ACCENT: Color32 = Color32::from_rgb(0, 212, 255);
const ACCENT_DIM: Color32 = Color32::from_rgb(0, 110, 145);
const TEXT_MAIN: Color32 = Color32::from_rgb(228, 240, 250);
const TEXT_MUTED: Color32 = Color32::from_rgb(120, 150, 175);
const LISTENING_RED: Color32 = Color32::from_rgb(255, 85, 110);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    User,
    Jarvis,
    System,
}

struct ChatMessage {
    role: Role,
    text: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum UiState {
    Idle,
    Listening,
    Thinking,
}

enum WorkerEvent {
    UserTranscript(String),
    Reply(String),
    Error(String),
    State(UiState),
    ExitApp,
}

enum WorkerCmd {
    Text(String),
    UpdateSettings(Settings),
}

pub fn run(
    cfg: Option<Config>,
    settings: Settings,
    conversation: Conversation,
) -> anyhow::Result<bool> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([520.0, 720.0])
            .with_min_inner_size([400.0, 520.0])
            .with_title("J.A.R.V.I.S."),
        ..Default::default()
    };

    let (cmd_tx, cmd_rx) = mpsc::channel::<WorkerCmd>();
    let (evt_tx, evt_rx) = mpsc::channel::<WorkerEvent>();

    let provider_label = cfg
        .as_ref()
        .map(|c| c.provider.as_str().to_string())
        .unwrap_or_else(|| "offline".to_string());

    let always_listen = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let listen_flag_worker = std::sync::Arc::clone(&always_listen);
    let listen_flag_ui = std::sync::Arc::clone(&always_listen);

    let require_wake =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(settings.require_wake_word));
    let wake_flag_worker = std::sync::Arc::clone(&require_wake);
    let wake_flag_ui = std::sync::Arc::clone(&require_wake);

    let draft_settings = settings.clone();

    let rt_handle = tokio::runtime::Handle::current();
    std::thread::spawn(move || {
        worker_loop(
            rt_handle,
            cmd_rx,
            evt_tx,
            cfg,
            settings,
            conversation,
            listen_flag_worker,
            wake_flag_worker,
        );
    });

    let switch_to_cli = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let switch_flag = std::sync::Arc::clone(&switch_to_cli);

    eframe::run_native(
        "J.A.R.V.I.S.",
        options,
        Box::new(move |cc| {
            setup_theme(&cc.egui_ctx);
            Ok(Box::new(JarvisApp {
                cmd_tx,
                evt_rx,
                messages: vec![ChatMessage {
                    role: Role::Jarvis,
                    text: "Системы в сети. Скажи «Джарвис, ...» — я слушаю.".to_string(),
                }],
                input: String::new(),
                state: UiState::Listening,
                provider_label,
                started_at: Instant::now(),
                switch_flag,
                listen_flag: listen_flag_ui,
                wake_flag: wake_flag_ui,
                show_settings: false,
                settings_draft: draft_settings,
            }))
        }),
    )
    .map_err(|e| anyhow::anyhow!("Ошибка запуска GUI: {e}"))?;

    Ok(switch_to_cli.load(std::sync::atomic::Ordering::Relaxed))
}

fn setup_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG_DARK;
    visuals.window_fill = PANEL_BG;
    visuals.extreme_bg_color = Color32::from_rgb(5, 8, 15);
    visuals.widgets.inactive.bg_fill = PANEL_BG;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_MAIN);
    visuals.widgets.hovered.bg_fill = CARD_USER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT);
    visuals.widgets.active.bg_fill = ACCENT_DIM;
    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(0, 212, 255, 70);
    ctx.set_visuals(visuals);
}

#[allow(clippy::too_many_arguments)]
fn worker_loop(
    handle: tokio::runtime::Handle,
    cmd_rx: Receiver<WorkerCmd>,
    evt_tx: Sender<WorkerEvent>,
    cfg: Option<Config>,
    mut settings: Settings,
    mut conversation: Conversation,
    always_listen: std::sync::Arc<std::sync::atomic::AtomicBool>,
    require_wake: std::sync::Arc<std::sync::atomic::AtomicBool>,
) {
    loop {
        let user_text = match cmd_rx.try_recv() {
            Ok(WorkerCmd::Text(t)) => t,
            Ok(WorkerCmd::UpdateSettings(new_settings)) => {
                require_wake.store(
                    new_settings.require_wake_word,
                    std::sync::atomic::Ordering::Relaxed,
                );
                settings = new_settings;
                continue;
            }
            Err(mpsc::TryRecvError::Disconnected) => break,
            Err(mpsc::TryRecvError::Empty) => {
                if always_listen.load(std::sync::atomic::Ordering::Relaxed) {
                    let wake = require_wake.load(std::sync::atomic::Ordering::Relaxed);
                    match listen_and_recognize(&handle, &evt_tx, cfg.as_ref(), &settings, wake) {
                        Some(text) if !text.is_empty() => text,
                        _ => continue,
                    }
                } else {
                    let _ = evt_tx.send(WorkerEvent::State(UiState::Idle));
                    std::thread::sleep(std::time::Duration::from_millis(80));
                    continue;
                }
            }
        };

        let _ = evt_tx.send(WorkerEvent::State(UiState::Thinking));

        if let Some(response) = commands::handle_command(&user_text, &settings) {
            let is_exit = response == commands::EXIT_MESSAGE;
            let _ = evt_tx.send(WorkerEvent::Reply(response));
            if is_exit {
                audio::play_blocking(SoundEvent::Off);
                let _ = evt_tx.send(WorkerEvent::ExitApp);
                break;
            }
        } else if let Some(ref cfg) = cfg {
            match handle.block_on(conversation.ask(cfg, &user_text)) {
                Ok(answer) => {
                    if settings.tts_enabled {
                        tts::speak(&answer);
                    }
                    let _ = evt_tx.send(WorkerEvent::Reply(answer));
                }
                Err(err) => {
                    let _ = evt_tx.send(WorkerEvent::Error(format!("LLM: {err}")));
                }
            }
        } else {
            audio::play(SoundEvent::NotFound);
            let _ = evt_tx.send(WorkerEvent::Reply(
                "Команда не распознана, а LLM не настроен.".to_string(),
            ));
        }

        let _ = evt_tx.send(WorkerEvent::State(
            if always_listen.load(std::sync::atomic::Ordering::Relaxed) {
                UiState::Listening
            } else {
                UiState::Idle
            },
        ));
    }
}

fn listen_and_recognize(
    handle: &tokio::runtime::Handle,
    evt_tx: &Sender<WorkerEvent>,
    cfg: Option<&Config>,
    settings: &Settings,
    require_wake: bool,
) -> Option<String> {
    let _ = evt_tx.send(WorkerEvent::State(UiState::Listening));
    let wav = match voice::record_utterance(settings.vad_threshold) {
        Ok(bytes) if !bytes.is_empty() => bytes,
        Ok(_) => return None,
        Err(err) => {
            let _ = evt_tx.send(WorkerEvent::Error(format!("Микрофон: {err}")));
            return None;
        }
    };

    let _ = evt_tx.send(WorkerEvent::State(UiState::Thinking));
    let text = match handle.block_on(voice::recognize(cfg, wav)) {
        Ok(Some(text)) => text,
        Ok(None) => return None,
        Err(err) => {
            let _ = evt_tx.send(WorkerEvent::Error(format!("STT: {err}")));
            return None;
        }
    };

    if !require_wake {
        let _ = evt_tx.send(WorkerEvent::UserTranscript(text.clone()));
        return Some(text);
    }

    let command = voice::match_wake_word(&text)?;
    let _ = evt_tx.send(WorkerEvent::UserTranscript(text));

    if command.is_empty() {
        audio::play(SoundEvent::Start);
        let _ = evt_tx.send(WorkerEvent::Reply("Слушаю!".to_string()));
        return None;
    }

    Some(command)
}

struct JarvisApp {
    cmd_tx: Sender<WorkerCmd>,
    evt_rx: Receiver<WorkerEvent>,
    messages: Vec<ChatMessage>,
    input: String,
    state: UiState,
    provider_label: String,
    started_at: Instant,
    switch_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    listen_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    wake_flag: std::sync::Arc<std::sync::atomic::AtomicBool>,
    show_settings: bool,
    settings_draft: Settings,
}

impl JarvisApp {
    fn send_text(&mut self) {
        let trimmed = self.input.trim().to_string();
        if trimmed.is_empty() {
            return;
        }
        self.input.clear();
        self.messages.push(ChatMessage {
            role: Role::User,
            text: trimmed.clone(),
        });
        let _ = self.cmd_tx.send(WorkerCmd::Text(trimmed));
    }

    fn drain_events(&mut self, ctx: &egui::Context) {
        while let Ok(evt) = self.evt_rx.try_recv() {
            match evt {
                WorkerEvent::UserTranscript(text) => self.messages.push(ChatMessage {
                    role: Role::User,
                    text,
                }),
                WorkerEvent::Reply(text) => self.messages.push(ChatMessage {
                    role: Role::Jarvis,
                    text,
                }),
                WorkerEvent::Error(err) => self.messages.push(ChatMessage {
                    role: Role::System,
                    text: err,
                }),
                WorkerEvent::State(state) => self.state = state,
                WorkerEvent::ExitApp => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            }
        }
    }

    fn draw_orb(&mut self, ui: &mut egui::Ui) {
        let time = self.started_at.elapsed().as_secs_f32();
        let (rect, response) = ui.allocate_exact_size(Vec2::new(140.0, 140.0), egui::Sense::click());
        let center = rect.center();
        let painter = ui.painter_at(rect);

        let (base_color, pulse_speed, status_text) = match self.state {
            UiState::Idle => (ACCENT, 1.8, "Нажми, чтобы говорить"),
            UiState::Listening => (LISTENING_RED, 5.5, "Слушаю..."),
            UiState::Thinking => (Color32::from_rgb(80, 255, 190), 4.0, "Думаю..."),
        };

        let pulse = (time * pulse_speed).sin() * 0.5 + 0.5;
        let outer_r = 46.0 + pulse * 14.0;
        let mid_r = 34.0 + pulse * 6.0;

        painter.circle_filled(
            center,
            outer_r,
            Color32::from_rgba_unmultiplied(
                base_color.r(),
                base_color.g(),
                base_color.b(),
                (22.0 + pulse * 28.0) as u8,
            ),
        );
        painter.circle_stroke(
            center,
            mid_r,
            Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(base_color.r(), base_color.g(), base_color.b(), 160)),
        );
        painter.circle_filled(center, 22.0, PANEL_BG);
        painter.circle_stroke(center, 22.0, Stroke::new(2.5_f32, base_color));
        painter.circle_filled(center, 8.0 + pulse * 2.5, base_color);

        if response.clicked() {
            let cur = self.listen_flag.load(std::sync::atomic::Ordering::Relaxed);
            self.listen_flag
                .store(!cur, std::sync::atomic::Ordering::Relaxed);
            if cur {
                self.state = UiState::Idle;
            }
        }

        ui.add_space(4.0);
        ui.label(RichText::new(status_text).color(TEXT_MUTED).size(12.5));
    }
}

impl eframe::App for JarvisApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.drain_events(ctx);
        ctx.request_repaint_after(std::time::Duration::from_millis(33));

        // Header
        egui::TopBottomPanel::top("header")
            .frame(
                Frame::none()
                    .fill(PANEL_BG)
                    .inner_margin(Margin::symmetric(16.0, 10.0))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(20, 42, 68))),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("◉ J.A.R.V.I.S.")
                            .color(ACCENT)
                            .font(FontId::proportional(19.0))
                            .strong(),
                    );
                    ui.add_space(8.0);
                    Frame::none()
                        .fill(Color32::from_rgb(16, 36, 58))
                        .rounding(Rounding::same(6.0))
                        .inner_margin(Margin::symmetric(8.0, 2.0))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(&self.provider_label)
                                    .color(ACCENT)
                                    .size(11.5),
                            );
                        });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui
                            .button(RichText::new("В консоль").color(TEXT_MUTED).size(12.0))
                            .clicked()
                        {
                            self.switch_flag
                                .store(true, std::sync::atomic::Ordering::Relaxed);
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        if ui
                            .button(RichText::new("Настройки").color(TEXT_MUTED).size(12.0))
                            .clicked()
                        {
                            self.show_settings = !self.show_settings;
                        }

                        let mut wake = self.wake_flag.load(std::sync::atomic::Ordering::Relaxed);
                        if ui
                            .checkbox(&mut wake, RichText::new("Wake-word").color(TEXT_MUTED).size(11.5))
                            .changed()
                        {
                            self.wake_flag
                                .store(wake, std::sync::atomic::Ordering::Relaxed);
                            self.settings_draft.require_wake_word = wake;
                        }
                    });
                });
            });

        if self.show_settings {
            let mut open = self.show_settings;
            egui::Window::new("Настройки (jarvis.json)")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .default_width(360.0)
                .show(ctx, |ui| {
                    ui.label(RichText::new("Город погоды:").color(TEXT_MUTED).size(12.0));
                    ui.text_edit_singleline(&mut self.settings_draft.weather_city);
                    ui.add_space(4.0);

                    ui.label(RichText::new("URL Gismeteo:").color(TEXT_MUTED).size(12.0));
                    ui.text_edit_singleline(&mut self.settings_draft.weather_url);
                    ui.add_space(6.0);

                    ui.add(
                        egui::Slider::new(&mut self.settings_draft.vad_threshold, 0.005..=0.080)
                            .text("Порог VAD"),
                    );
                    ui.add(
                        egui::Slider::new(&mut self.settings_draft.history_limit, 0..=50)
                            .text("Память диалога"),
                    );
                    ui.checkbox(&mut self.settings_draft.tts_enabled, "Озвучка ответов (TTS)");
                    ui.checkbox(
                        &mut self.settings_draft.require_wake_word,
                        "Требовать wake-word «Джарвис»",
                    );
                    ui.add_space(8.0);

                    if ui
                        .button(RichText::new("Сохранить").color(ACCENT).strong())
                        .clicked()
                    {
                        match self.settings_draft.save() {
                            Ok(()) => {
                                self.wake_flag.store(
                                    self.settings_draft.require_wake_word,
                                    std::sync::atomic::Ordering::Relaxed,
                                );
                                let _ = self
                                    .cmd_tx
                                    .send(WorkerCmd::UpdateSettings(self.settings_draft.clone()));
                                self.messages.push(ChatMessage {
                                    role: Role::System,
                                    text: "Настройки сохранены в jarvis.json.".to_string(),
                                });
                            }
                            Err(err) => {
                                self.messages.push(ChatMessage {
                                    role: Role::System,
                                    text: format!("Не удалось сохранить jarvis.json: {err}"),
                                });
                            }
                        }
                    }
                });
            self.show_settings = open;
        }

        // Bottom input bar
        egui::TopBottomPanel::bottom("input_bar")
            .frame(
                Frame::none()
                    .fill(PANEL_BG)
                    .inner_margin(Margin::symmetric(12.0, 10.0))
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgb(20, 42, 68))),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let text_edit = egui::TextEdit::singleline(&mut self.input)
                        .hint_text("Напиши команду или вопрос...")
                        .desired_width(ui.available_width() - 120.0)
                        .margin(Margin::symmetric(10.0, 8.0));

                    let resp = ui.add(text_edit);
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        self.send_text();
                        resp.request_focus();
                    }

                    if ui
                        .add_sized(
                            [46.0, 32.0],
                            egui::Button::new(RichText::new("▶").color(ACCENT).size(15.0)),
                        )
                        .clicked()
                    {
                        self.send_text();
                    }

                    let listening_on = self.listen_flag.load(std::sync::atomic::Ordering::Relaxed);
                    let mic_color = if listening_on {
                        LISTENING_RED
                    } else {
                        ACCENT
                    };
                    if ui
                        .add_sized(
                            [56.0, 32.0],
                            egui::Button::new(RichText::new("Голос").color(mic_color).size(12.5)),
                        )
                        .clicked()
                    {
                        self.listen_flag
                            .store(!listening_on, std::sync::atomic::Ordering::Relaxed);
                        if listening_on {
                            self.state = UiState::Idle;
                        }
                    }
                });
            });

        // Central area: orb + chat
        egui::CentralPanel::default()
            .frame(Frame::none().fill(BG_DARK).inner_margin(Margin::same(14.0)))
            .show(ctx, |ui| {
                ui.vertical_centered(|ui| {
                    self.draw_orb(ui);
                });

                ui.add_space(10.0);
                ui.separator();
                ui.add_space(8.0);

                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .stick_to_bottom(true)
                    .show(ui, |ui| {
                        for msg in &self.messages {
                            let (align, fill, stroke_col, label_col, prefix) = match msg.role {
                                Role::User => (
                                    Align::Max,
                                    CARD_USER,
                                    ACCENT_DIM,
                                    TEXT_MAIN,
                                    "Ты",
                                ),
                                Role::Jarvis => (
                                    Align::Min,
                                    CARD_BOT,
                                    Color32::from_rgb(0, 145, 185),
                                    TEXT_MAIN,
                                    "Джарвис",
                                ),
                                Role::System => (
                                    Align::Center,
                                    Color32::from_rgb(45, 22, 28),
                                    LISTENING_RED,
                                    LISTENING_RED,
                                    "Система",
                                ),
                            };

                            ui.with_layout(Layout::top_down(align), |ui| {
                                Frame::none()
                                    .fill(fill)
                                    .stroke(Stroke::new(1.0_f32, stroke_col))
                                    .rounding(Rounding::same(10.0))
                                    .inner_margin(Margin::symmetric(12.0, 8.0))
                                    .show(ui, |ui| {
                                        ui.set_max_width(ui.available_width() * 0.85);
                                        ui.label(
                                            RichText::new(prefix).color(TEXT_MUTED).size(10.5),
                                        );
                                        ui.label(
                                            RichText::new(&msg.text).color(label_col).size(13.5),
                                        );
                                    });
                            });
                            ui.add_space(6.0);
                        }
                    });
            });
    }
}
