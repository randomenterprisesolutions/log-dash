use crate::engine::Event;
use iced::widget::{button, column, container, row, scrollable, text};

/// How much to darken the service color for unselected event row backgrounds.
pub const SERVICE_COLOR_BRIGHTNESS: f32 = 0.18;
use iced::{Background, Color, Element, Length};
use iced::widget::canvas::{self, Path};
use iced::{mouse, Point, Rectangle, Renderer, Theme};
use crate::utils::ServiceColoring;

// ── Drag handle ──────────────────────────────────────────────────────────────

/// A thin horizontal bar the user can drag to resize the detail panel.
pub struct DragHandle {
    pub current_height: f32,
    pub dark_mode: bool,
}

impl canvas::Program<crate::ui::Message> for DragHandle {
    type State = Option<(f32, f32)>; // (pointer_y_at_press, height_at_press)

    fn draw(
        &self,
        _state: &Option<(f32, f32)>,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let hovered = cursor.is_over(bounds);
        let base = if self.dark_mode {
            Color::from_rgba(1.0, 1.0, 1.0, if hovered { 0.5 } else { 0.25 })
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, if hovered { 0.4 } else { 0.18 })
        };
        // Three short horizontal dots to hint draggability
        let y = bounds.height / 2.0;
        for i in 0..3u32 {
            let x = bounds.width / 2.0 - 10.0 + i as f32 * 10.0;
            frame.fill(&Path::circle(Point::new(x, y), 2.0), base);
        }
        vec![frame.into_geometry()]
    }

    fn update(
        &self,
        state: &mut Option<(f32, f32)>,
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<crate::ui::Message>) {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor.position_over(bounds) {
                    *state = Some((pos.y, self.current_height));
                    return (canvas::event::Status::Captured, None);
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some((start_y, start_h)) = *state {
                    // Moving up (negative delta) increases height
                    let delta = start_y - position.y;
                    let new_h = (start_h + delta).clamp(crate::ui::DETAIL_HEIGHT_MIN, crate::ui::DETAIL_HEIGHT_MAX);
                    return (
                        canvas::event::Status::Captured,
                        Some(crate::ui::Message::DetailResized(new_h)),
                    );
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                *state = None;
            }
            _ => {}
        }
        (canvas::event::Status::Ignored, None)
    }

    fn mouse_interaction(
        &self,
        state: &Option<(f32, f32)>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.is_some() || cursor.is_over(bounds) {
            mouse::Interaction::ResizingVertically
        } else {
            mouse::Interaction::default()
        }
    }
}

// ── Vertical drag handle (sidebar resize) ────────────────────────────────────

/// A thin vertical bar the user can drag horizontally to resize the filter sidebar.
pub struct VerticalDragHandle {
    pub current_width: f32,
    pub dark_mode: bool,
}

impl canvas::Program<crate::ui::Message> for VerticalDragHandle {
    type State = Option<(f32, f32)>; // (pointer_x_at_press, width_at_press)

    fn draw(
        &self,
        _state: &Option<(f32, f32)>,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let hovered = cursor.is_over(bounds);
        let base = if self.dark_mode {
            Color::from_rgba(1.0, 1.0, 1.0, if hovered { 0.5 } else { 0.25 })
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, if hovered { 0.4 } else { 0.18 })
        };
        // Three short vertical dots to hint draggability
        let x = bounds.width / 2.0;
        for i in 0..3u32 {
            let y = bounds.height / 2.0 - 10.0 + i as f32 * 10.0;
            frame.fill(&Path::circle(Point::new(x, y), 2.0), base);
        }
        vec![frame.into_geometry()]
    }

    fn update(
        &self,
        state: &mut Option<(f32, f32)>,
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<crate::ui::Message>) {
        match event {
            canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(pos) = cursor.position_over(bounds) {
                    *state = Some((pos.x, self.current_width));
                    return (canvas::event::Status::Captured, None);
                }
            }
            canvas::Event::Mouse(mouse::Event::CursorMoved { position }) => {
                if let Some((start_x, start_w)) = *state {
                    let delta = position.x - start_x;
                    let new_w = (start_w + delta).clamp(
                        crate::ui::SIDEBAR_WIDTH_MIN,
                        crate::ui::SIDEBAR_WIDTH_MAX,
                    );
                    return (
                        canvas::event::Status::Captured,
                        Some(crate::ui::Message::SidebarResized(new_w)),
                    );
                }
            }
            canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                *state = None;
            }
            _ => {}
        }
        (canvas::event::Status::Ignored, None)
    }

    fn mouse_interaction(
        &self,
        state: &Option<(f32, f32)>,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.is_some() || cursor.is_over(bounds) {
            mouse::Interaction::ResizingHorizontally
        } else {
            mouse::Interaction::default()
        }
    }
}

/// Create a vertical resize handle for the filter sidebar.
/// Place this between the left panel and the right panel in a `row`.
pub fn sidebar_drag_handle(current_width: f32, dark_mode: bool) -> Element<'static, crate::ui::Message> {
    canvas::Canvas::new(VerticalDragHandle { current_width, dark_mode })
        .width(Length::Fixed(12.0))
        .height(Length::Fill)
        .into()
}

/// Display a list of events with service color coding and timestamps
pub fn event_list_panel(
    events: &[Event],
    selected_event_id: &Option<String>,
    dark_mode: bool,
) -> Element<'static, crate::ui::Message> {
    if events.is_empty() {
        return container(text("No events to display")).into();
    }

    let event_rows: Vec<Element<_>> = events
        .iter()
        .map(|event| {
            let is_selected = selected_event_id.as_ref() == Some(&event.id);
            let (r, g, b) = ServiceColoring::get_color(&event.service);

            let (bg_color, text_color) = if is_selected {
                if dark_mode {
                    (Color::from_rgb(0.15, 0.20, 0.42), Color::from_rgb(1.0, 1.0, 1.0))
                } else {
                    (Color::from_rgb(0.80, 0.87, 1.0), Color::from_rgb(0.05, 0.05, 0.20))
                }
            } else if dark_mode {
                // blend service color at 25% into a dark base (0.07)
                (
                    Color::from_rgb(0.07 + r * 0.22, 0.07 + g * 0.22, 0.07 + b * 0.22),
                    Color::from_rgb(0.88, 0.88, 0.90),
                )
            } else {
                // alpha-blend service color at 15% over white
                (
                    Color::from_rgb((0.85 + r * 0.15).min(1.0), (0.85 + g * 0.15).min(1.0), (0.85 + b * 0.15).min(1.0)),
                    Color::from_rgb(0.08, 0.08, 0.12),
                )
            };

            let accent_color = Color::from_rgb(r, g, b);

            // Format timestamp
            let timestamp_str = event.timestamp.format("%H:%M:%S%.3f").to_string();

            let event_text = text(format!(
                "{}  [{}]  {}  —  {}",
                timestamp_str, event.level, event.service, event.message
            ))
            .size(12)
            .width(Length::Fill);

            let event_id = event.id.clone();

            // Inner row bg, offset 4px left to reveal accent color behind it
            let inner = container(event_text)
                .padding([7, 10])
                .width(Length::Fill)
                .style(move |_theme: &iced::Theme| container::Appearance {
                    text_color: Some(text_color),
                    background: Some(Background::Color(bg_color)),
                    border: Default::default(),
                    shadow: Default::default(),
                });

            // Outer container in accent color with 4px left padding = accent bar effect
            let outer = container(
                container(inner).padding([0, 0, 0, 4]).width(Length::Fill)
            )
            .width(Length::Fill)
            .style(move |_theme: &iced::Theme| container::Appearance {
                background: Some(Background::Color(accent_color)),
                text_color: None,
                border: Default::default(),
                shadow: Default::default(),
            });

            button(outer)
                .on_press(crate::ui::Message::EventSelected(event_id))
                .width(Length::Fill)
                .padding(0)
                .into()
        })
        .collect();

    let content = column(event_rows).padding(6).spacing(2);

    scrollable(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

/// Display details of a selected event with theme support and resizable height.
pub fn event_detail_panel(
    event: &Event,
    dark_mode: bool,
    height: f32,
) -> Element<'static, crate::ui::Message> {
    let (bg_r, bg_g, bg_b, text_r, text_g, text_b, border_color) = if dark_mode {
        (0.11, 0.11, 0.15, 0.90, 0.90, 0.92, iced::Color::from_rgba(1.0, 1.0, 1.0, 0.08))
    } else {
        (0.95, 0.95, 0.98, 0.08, 0.08, 0.12, iced::Color::from_rgba(0.0, 0.0, 0.0, 0.10))
    };

    let close_button = button(text("x").size(14))
        .on_press(crate::ui::Message::EventDeselected)
        .padding([4, 12])
        .style(iced::theme::Button::Secondary);

    // use an empty container as spacer instead of a transparent button to avoid stray styling
    let close_bar = row(vec![
        container(text(""))
            .width(Length::Fill)
            .into(),
        close_button.into(),
    ])
    .width(Length::Fill);

    // Pretty-print the raw JSON
    let json_str = serde_json::to_string_pretty(&event.raw)
        .unwrap_or_else(|_| "Unable to format JSON".to_string());

    let json_display = text(json_str)
        .size(14)
        .width(Length::Fill);

    let content_items = vec![
        close_bar.into(),
        scrollable(json_display)
            .height(Length::Fill)
            .into(),
    ];

    let content = column(content_items)
        .padding(10)
        .spacing(4)
        .height(Length::Fill);

    // Drag handle above the panel
    let drag_handle = canvas::Canvas::new(DragHandle { current_height: height, dark_mode })
        .width(Length::Fill)
        .height(10);

    let panel = container(content)
        .padding(10)
        .width(Length::Fill)
        .height(Length::Fixed(height))
        .style(move |_theme: &iced::Theme| {
            container::Appearance {
                text_color: Some(Color::from_rgb(text_r, text_g, text_b)),
                background: Some(Background::Color(Color::from_rgb(bg_r, bg_g, bg_b))),
                border: iced::Border {
                    color: border_color,
                    width: 1.0,
                    radius: 8.0.into(),
                },
                shadow: Default::default(),
            }
        });

    column(vec![drag_handle.into(), panel.into()])
        .width(Length::Fill)
        .into()
}
