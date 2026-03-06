pub mod filters;
pub mod event_list;

pub use iced::widget::text_editor;

/// Minimum height of the event detail panel in pixels.
pub const DETAIL_HEIGHT_MIN: f32 = 80.0;
/// Maximum height of the event detail panel in pixels.
pub const DETAIL_HEIGHT_MAX: f32 = 600.0;

/// Minimum width of the left sidebar (filter panel) in pixels.
pub const SIDEBAR_WIDTH_MIN: f32 = 140.0;
/// Maximum width of the left sidebar (filter panel) in pixels.
pub const SIDEBAR_WIDTH_MAX: f32 = 420.0;
/// Default width of the left sidebar in pixels.
pub const SIDEBAR_WIDTH_DEFAULT: f32 = 220.0;

/// UI message types
#[derive(Debug, Clone)]
pub enum Message {
    EventSelected(String), // event ID
    EventDeselected,
    ServiceToggled(String),
    LoadFileRequested,
    OpenFolderRequested,
    LevelToggled(crate::engine::LogLevel),
    SearchChanged(String),
    ToggleDarkMode,
    DetailResized(f32),
    SidebarResized(f32),
    TextEditorAction(text_editor::Action),
}

/// UI state for the dashboard
pub struct DashboardState {
    pub(crate) active_filters: crate::engine::filters::FilterCriteria,
    pub(crate) selected_event: Option<String>,
    pub(crate) error_message: Option<String>,
    pub(crate) dark_mode: bool,
    pub(crate) detail_height: f32,
    pub(crate) sidebar_width: f32,
    pub(crate) detail_content: text_editor::Content,
}

impl DashboardState {
    pub fn new() -> Self {
        Self {
            active_filters: crate::engine::filters::FilterCriteria::new(),
            selected_event: None,
            error_message: None,
            dark_mode: false,
            detail_height: 220.0,
            sidebar_width: SIDEBAR_WIDTH_DEFAULT,
            detail_content: text_editor::Content::new(),
        }
    }

    /// Text currently shown in the search input, derived from the active filter.
    pub(crate) fn search_text(&self) -> &str {
        self.active_filters.search_text.as_deref().unwrap_or("")
    }

    /// Currently selected service names, derived directly from the active filter.
    pub(crate) fn selected_services(&self) -> &[String] {
        self.active_filters.services.as_deref().unwrap_or_default()
    }

    /// Handle UI-specific message updates
    pub fn update(&mut self, message: Message) {
        match message {
            Message::ServiceToggled(service) => {
                let services = self.active_filters.services.get_or_insert_with(Vec::new);
                if let Some(pos) = services.iter().position(|s| s == &service) {
                    services.remove(pos);
                } else {
                    services.push(service);
                }
                // Clear the filter entirely when nothing is selected (= show all)
                if self.active_filters.services.as_ref().map_or(false, |s| s.is_empty()) {
                    self.active_filters.services = None;
                }
            }
            Message::LevelToggled(level) => {
                // Toggle level in filter
                if let Some(ref mut levels) = self.active_filters.levels {
                    if let Some(pos) = levels.iter().position(|l| *l == level) {
                        levels.remove(pos);
                    } else {
                        levels.push(level);
                    }
                } else {
                    self.active_filters.levels = Some(vec![level]);
                }
                // If all levels deselected, clear the filter to show all
                if let Some(ref levels) = self.active_filters.levels {
                    if levels.is_empty() {
                        self.active_filters.levels = None;
                    }
                }
            }
            Message::SearchChanged(text) => {
                self.active_filters.search_text = if text.is_empty() { None } else { Some(text) };
            }
            Message::ToggleDarkMode => {
                self.dark_mode = !self.dark_mode;
            }
            Message::DetailResized(new_h) => {
                self.detail_height = new_h.clamp(DETAIL_HEIGHT_MIN, DETAIL_HEIGHT_MAX);
            }
            Message::SidebarResized(new_w) => {
                self.sidebar_width = new_w.clamp(SIDEBAR_WIDTH_MIN, SIDEBAR_WIDTH_MAX);
            }
            Message::TextEditorAction(action) => {
                // Allow cursor movement, selection, and scrolling but not edits.
                if !action.is_edit() {
                    self.detail_content.perform(action);
                }
            }
            Message::EventSelected(event_id) => {
                // Toggle: clicking the already-selected event deselects it.
                if self.selected_event.as_ref() == Some(&event_id) {
                    self.selected_event = None;
                } else {
                    self.selected_event = Some(event_id);
                }
            }
            Message::EventDeselected => {
                self.selected_event = None;
            }
            Message::LoadFileRequested | Message::OpenFolderRequested => {
                unreachable!("file I/O messages are handled by LogDashboard, not DashboardState")
            }
        }
    }
}

impl Default for DashboardState {
    fn default() -> Self {
        Self::new()
    }
}
