use crate::engine::Event;
use iced::widget::{button, column, container, row, scrollable, text, Container};

/// How much to darken the service color for unselected event row backgrounds.
pub const SERVICE_COLOR_BRIGHTNESS: f32 = 0.4;
use iced::{Background, Color, Element, Length};
use iced::widget::canvas::{self, Path};
use iced::{mouse, Point, Rectangle, Renderer, Theme};
use crate::utils::ServiceColoring;

// ── Drag handle ──────────────────────────────────────────────────────────────

/// A thin horizontal bar the user can drag to resize the detail panel.
pub struct DragHandle {
    pub current_height: f32,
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
        let color = if hovered {
            Color::from_rgba(1.0, 1.0, 1.0, 0.5)
        } else {
            Color::from_rgba(1.0, 1.0, 1.0, 0.2)
        };
        // Three short horizontal dots to hint draggability
        let y = bounds.height / 2.0;
        for i in 0..3u32 {
            let x = bounds.width / 2.0 - 10.0 + i as f32 * 10.0;
            frame.fill(&Path::circle(Point::new(x, y), 2.0), color);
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

/// Display a list of events with service color coding and timestamps
pub fn event_list_panel(
    events: &[Event],
    selected_event_id: &Option<String>,
) -> Element<'static, crate::ui::Message> {
    if events.is_empty() {
        return container(text("No events to display")).into();
    }

    let event_rows: Vec<Element<_>> = events
        .iter()
        .map(|event| {
            let is_selected = selected_event_id.as_ref() == Some(&event.id);
            
            // Get service color
            let (r, g, b) = ServiceColoring::get_color(&event.service);
            
            let bg_color = if is_selected {
                Color::from_rgb(0.2, 0.2, 0.4)
            } else {
                Color::from_rgb(r * SERVICE_COLOR_BRIGHTNESS, g * SERVICE_COLOR_BRIGHTNESS, b * SERVICE_COLOR_BRIGHTNESS)
            };

            // Format timestamp
            let timestamp_str = event.timestamp.format("%H:%M:%S%.3f").to_string();

            let event_text = text(format!(
                "{} [{}] {} - {}",
                timestamp_str, event.level, event.service, event.message
            ))
            .size(11)
            .width(Length::Fill);

            let event_id = event.id.clone();
            let styled_container: Container<'_, crate::ui::Message> = 
                container(event_text)
                    .padding(6)
                    .width(Length::Fill)
                    .style(move |_theme: &iced::Theme| {
                        container::Appearance {
                            text_color: Some(Color::from_rgb(1.0, 1.0, 1.0)),
                            background: Some(Background::Color(bg_color)),
                            border: Default::default(),
                            shadow: Default::default(),
                        }
                    });

            button(styled_container)
                .on_press(crate::ui::Message::EventSelected(event_id))
                .width(Length::Fill)
                .padding(0)
                .into()
        })
        .collect();

    let content = column(event_rows).padding(5).spacing(2);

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
    let (bg_r, bg_g, bg_b, text_r, text_g, text_b) = if dark_mode {
        (0.12, 0.12, 0.12, 1.0, 1.0, 1.0)
    } else {
        (0.88, 0.88, 0.88, 0.05, 0.05, 0.05)
    };

    let close_button = button("Close")
        .on_press(crate::ui::Message::EventDeselected)
        .padding(4);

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
    let drag_handle = canvas::Canvas::new(DragHandle { current_height: height })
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
                border: Default::default(),
                shadow: Default::default(),
            }
        });

    column(vec![drag_handle.into(), panel.into()])
        .width(Length::Fill)
        .into()
}
