pub mod engine;
pub mod parsers;
pub mod ui;
pub mod utils;

use iced::widget::{button, column, container, row, text, text_input};
use iced::{Element, Length, Sandbox, Settings};
use std::path::PathBuf;

/// Pill-shaped button (fully rounded ends). Good for standalone controls like the theme toggle.
fn btn_pill(label: &str, msg: crate::ui::Message) -> iced::widget::Button<'static, crate::ui::Message> {
    button(text(label.to_string()).size(13))
        .on_press(msg)
        .padding([7, 18])
        .style(iced::theme::Button::Secondary)
}

/// Flat-grouped button — used for Open Files / Open Folder so they read as one control.
fn btn_group(label: &str, msg: crate::ui::Message) -> iced::widget::Button<'static, crate::ui::Message> {
    button(text(label.to_string()).size(13))
        .on_press(msg)
        .padding([7, 14])
        .style(iced::theme::Button::Secondary)
}

/// Theme color configuration
#[derive(Clone, Copy)]
struct ThemeColors {
    bg_main: iced::Color,
    bg_left: iced::Color,
    bg_right: iced::Color,
    bg_error: iced::Color,
    text: iced::Color,
    text_error: iced::Color,
}

/// Main application state
pub struct LogDashboard {
    engine: engine::LogEngine,
    ui_state: ui::DashboardState,
}

impl Sandbox for LogDashboard {
    type Message = ui::Message;

    fn new() -> Self {
        Self {
            engine: engine::LogEngine::new(),
            ui_state: ui::DashboardState::new(),
        }
    }

    fn title(&self) -> String {
        "Log Dashboard".to_string()
    }

    fn theme(&self) -> iced::Theme {
        if self.ui_state.dark_mode {
            iced::Theme::Dark
        } else {
            iced::Theme::Light
        }
    }

    fn update(&mut self, message: Self::Message) {
        match message {
            ui::Message::LoadFileRequested => {
                let picked = rfd::FileDialog::new()
                    .set_title("Open Log File(s)")
                    .pick_files();
                if let Some(paths) = picked {
                    self.load_files(paths);
                }
            }
            ui::Message::OpenFolderRequested => {
                let picked = rfd::FileDialog::new()
                    .set_title("Open Log Folder(s)")
                    .pick_folders();
                if let Some(paths) = picked {
                    self.load_files(paths);
                }
            }
            ui::Message::EventSelected(event_id) => {
                self.ui_state.update(ui::Message::EventSelected(event_id));
                self.sync_detail_content();
            }
            ui::Message::EventDeselected => {
                self.ui_state.update(ui::Message::EventDeselected);
                self.ui_state.detail_content = iced::widget::text_editor::Content::new();
            }
            // All other messages are pure UI state — delegate to DashboardState.
            msg => self.ui_state.update(msg),
        }
    }

    fn view(&self) -> Element<'_, Self::Message> {
        let services = self.engine.get_services();
        let colors = self.get_colors();
        let all_events = self.engine.events();
        let filtered_events = self.ui_state.active_filters.apply(all_events);

        let mut sections: Vec<Element<_>> = vec![
            self.build_toolbar(filtered_events.len(), all_events.len(), services.len()),
            self.build_main_content(colors, &services, &filtered_events),
        ];
        if let Some(banner) = self.build_error_banner(colors) {
            sections.insert(0, banner);
        }

        let bg_main = colors.bg_main;
        let text_color = colors.text;
        container(column(sections).spacing(10))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(10)
            .style(move |_theme: &iced::Theme| container::Appearance {
                text_color: Some(text_color),
                background: Some(iced::Background::Color(bg_main)),
                border: Default::default(),
                shadow: Default::default(),
            })
            .into()
    }
}

impl LogDashboard {
    pub fn launch(icon_rgba: Vec<u8>) -> iced::Result {
        let icon = iced::window::icon::from_rgba(icon_rgba, 256, 256)
            .expect("Failed to create window icon from assets/icon.svg");

        Self::run(Settings {
            window: iced::window::Settings {
                icon: Some(icon),
                ..Default::default()
            },
            ..Default::default()
        })
    }

    fn load_files(&mut self, files: Vec<PathBuf>) {
        // Clear all previous state so loading a new file/folder starts fresh.
        self.engine.clear();
        self.ui_state.active_filters = crate::engine::filters::FilterCriteria::new();
        self.ui_state.selected_event = None;
        self.ui_state.error_message = None;
        self.ui_state.detail_content = iced::widget::text_editor::Content::new();

        for file_path in files {
            if file_path.is_dir() {
                self.load_directory(&file_path);
            } else {
                self.load_file(&file_path);
            }
        }
    }

    fn load_directory(&mut self, dir_path: &std::path::Path) {
        use walkdir::WalkDir;

        for entry in WalkDir::new(dir_path)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|e| e.path().is_file())
        {
            self.load_file(entry.path());
        }
    }

    fn load_file(&mut self, file_path: &std::path::Path) {
        // Detect format, sniffing content for ambiguous extensions (.log, .txt)
        // Returns None for unknown extensions or empty/unreadable files — skip silently.
        if let Some(format) = engine::ParserDetector::detect_format_for_file(file_path) {
            if let Some(parser) = parsers::ParserRegistry::get_parser(&format) {
                match parser.parse_file(file_path) {
                    Ok(events) => {
                        self.engine.add_events(events);
                        self.ui_state.error_message = None;
                    }
                    Err(e) => {
                        let error_msg =
                            format!("Failed to parse {}: {}", file_path.display(), e);
                        eprintln!("{}", error_msg);
                        self.ui_state.error_message = Some(error_msg);
                    }
                }
            }
        }
    }

    /// Synchronise `detail_content` with the currently selected event.
    fn sync_detail_content(&mut self) {
        match &self.ui_state.selected_event {
            Some(selected_id) => {
                let json_str = self
                    .engine
                    .events()
                    .iter()
                    .find(|e| &e.id == selected_id)
                    .and_then(|e| serde_json::to_string_pretty(&e.raw).ok())
                    .unwrap_or_else(|| "Unable to format JSON".to_string());
                self.ui_state.detail_content =
                    iced::widget::text_editor::Content::with_text(&json_str);
            }
            None => {
                self.ui_state.detail_content = iced::widget::text_editor::Content::new();
            }
        }
    }

    fn get_colors(&self) -> ThemeColors {
        if self.ui_state.dark_mode {
            ThemeColors {
                bg_main: iced::Color::from_rgb(0.08, 0.08, 0.10),
                bg_left: iced::Color::from_rgb(0.11, 0.11, 0.14),
                bg_right: iced::Color::from_rgb(0.09, 0.09, 0.11),
                bg_error: iced::Color::from_rgb(0.3, 0.1, 0.1),
                text: iced::Color::from_rgb(0.92, 0.92, 0.94),
                text_error: iced::Color::from_rgb(1.0, 0.4, 0.4),
            }
        } else {
            ThemeColors {
                bg_main: iced::Color::from_rgb(0.94, 0.94, 0.96),
                bg_left: iced::Color::from_rgb(0.88, 0.88, 0.92),
                bg_right: iced::Color::from_rgb(1.0, 1.0, 1.0),
                bg_error: iced::Color::from_rgb(1.0, 0.88, 0.88),
                text: iced::Color::from_rgb(0.08, 0.08, 0.12),
                text_error: iced::Color::from_rgb(0.75, 0.15, 0.15),
            }
        }
    }

    // ── View sub-functions ────────────────────────────────────────────────────

    fn build_toolbar(
        &self,
        filtered_count: usize,
        total_count: usize,
        service_count: usize,
    ) -> Element<'_, ui::Message> {
        // Show the mode you'll switch TO (not the current mode)
        let theme_button_text = if self.ui_state.dark_mode { "Light" } else { "Dark" };

        let search_input = text_input("Search message or service...", self.ui_state.search_text())
            .on_input(ui::Message::SearchChanged)
            .padding(8)
            .width(Length::Fill);

        let stats = row(vec![
            text(format!("Events: {} / {}", filtered_count, total_count)).size(12).into(),
            text(format!("Services: {}", service_count)).size(12).into(),
        ])
        .spacing(14);

        row(vec![
            row(vec![
                btn_group("Open Files",  ui::Message::LoadFileRequested).into(),
                btn_group("Open Folder", ui::Message::OpenFolderRequested).into(),
            ]).spacing(1).into(),
            container(search_input).width(Length::Fill).into(),
            container(stats).padding([0, 16]).center_y().into(),
            btn_pill(theme_button_text, ui::Message::ToggleDarkMode).into(),
        ])
        .spacing(8)
        .padding(10)
        .align_items(iced::Alignment::Center)
        .into()
    }

    fn build_main_content(
        &self,
        colors: ThemeColors,
        services: &[String],
        filtered_events: &[engine::Event],
    ) -> Element<'_, ui::Message> {
        let left_panel = ui::filters::filter_panel(
            self.ui_state.active_filters.levels.as_deref().unwrap_or_default(),
            services,
            self.ui_state.selected_services(),
            self.ui_state.dark_mode,
        );
        let right_panel = self.build_right_panel(filtered_events);

        let left_container = container(left_panel)
            .width(Length::Fixed(self.ui_state.sidebar_width));

        let drag_handle = ui::event_list::sidebar_drag_handle(
            self.ui_state.sidebar_width,
            self.ui_state.dark_mode,
        );

        let bg_right = colors.bg_right;
        let right_container = container(right_panel)
            .width(Length::Fill)
            .style(move |_theme: &iced::Theme| container::Appearance {
                text_color: None,
                background: Some(iced::Background::Color(bg_right)),
                border: iced::Border {
                    color: iced::Color::from_rgba(0.0, 0.0, 0.0, 0.08),
                    width: 1.0,
                    radius: 8.0.into(),
                },
                shadow: Default::default(),
            });

        row(vec![left_container.into(), drag_handle, right_container.into()])
            .spacing(10)
            .padding(10)
            .into()
    }

    fn build_right_panel(&self, filtered_events: &[engine::Event]) -> Element<'_, ui::Message> {
        let event_list = ui::event_list::event_list_panel(
            filtered_events,
            &self.ui_state.selected_event,
            self.ui_state.dark_mode,
        );

        if let Some(selected_id) = &self.ui_state.selected_event {
            if filtered_events.iter().any(|e| &e.id == selected_id) {
                let detail_view = ui::event_list::event_detail_panel(
                    self.ui_state.dark_mode,
                    self.ui_state.detail_height,
                    &self.ui_state.detail_content,
                );
                return column(vec![event_list.into(), detail_view.into()])
                    .height(Length::Fill)
                    .into();
            }
        }
        event_list
    }

    fn build_error_banner(&self, colors: ThemeColors) -> Option<Element<'static, ui::Message>> {
        let error = self.ui_state.error_message.as_deref()?.trim();
        if error.is_empty() {
            return None;
        }
        let err_bg = colors.bg_error;
        let error_text = text(format!("⚠ Error: {}", error))
            .size(12)
            .style(colors.text_error);
        Some(
            container(error_text)
                .padding(16)
                .width(Length::Fill)
                .style(move |_theme: &iced::Theme| container::Appearance {
                    text_color: None,
                    background: Some(iced::Background::Color(err_bg)),
                    border: Default::default(),
                    shadow: Default::default(),
                })
                .into(),
        )
    }
}
