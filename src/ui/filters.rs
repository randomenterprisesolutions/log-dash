use crate::engine::LogLevel;
use crate::utils::ServiceColoring;

use iced::widget::{checkbox, column, container, row, scrollable, text};
use iced::{Background, Border, Color, Element, Length};

fn section_header(label: &str) -> Element<'static, crate::ui::Message> {
    let separator = container(text(""))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(|_theme: &iced::Theme| container::Appearance {
            background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.15))),
            text_color: None,
            border: Border::default(),
            shadow: Default::default(),
        });

    column(vec![
        text(label.to_string())
            .size(13)
            .style(Color::from_rgb(0.35, 0.35, 0.42))
            .into(),
        separator.into(),
    ])
    .spacing(4)
    .into()
}

/// UI for filter controls
pub fn filter_panel(
    selected_levels: &[LogLevel],
    available_services: &[String],
    selected_services: &[String],
    dark_mode: bool,
) -> Element<'static, crate::ui::Message> {
    let level_toggles = column(vec![
        checkbox("TRACE", selected_levels.contains(&LogLevel::Trace))
            .on_toggle(|_| crate::ui::Message::LevelToggled(LogLevel::Trace))
            .into(),
        checkbox("DEBUG", selected_levels.contains(&LogLevel::Debug))
            .on_toggle(|_| crate::ui::Message::LevelToggled(LogLevel::Debug))
            .into(),
        checkbox("INFO", selected_levels.contains(&LogLevel::Info))
            .on_toggle(|_| crate::ui::Message::LevelToggled(LogLevel::Info))
            .into(),
        checkbox("WARN", selected_levels.contains(&LogLevel::Warn))
            .on_toggle(|_| crate::ui::Message::LevelToggled(LogLevel::Warn))
            .into(),
        checkbox("ERROR", selected_levels.contains(&LogLevel::Error))
            .on_toggle(|_| crate::ui::Message::LevelToggled(LogLevel::Error))
            .into(),
        checkbox("FATAL", selected_levels.contains(&LogLevel::Fatal))
            .on_toggle(|_| crate::ui::Message::LevelToggled(LogLevel::Fatal))
            .into(),
    ])
    .padding([6, 0, 0, 0])
    .spacing(5);

    let service_checkboxes: Vec<Element<_>> = available_services
        .iter()
        .map(|service| {
            let (r, g, b) = ServiceColoring::get_color(service);
            let accent_color = Color::from_rgb(r, g, b);

            let chk = checkbox(
                service.clone(),
                selected_services.contains(service),
            )
            .on_toggle({
                let service = service.clone();
                move |_| crate::ui::Message::ServiceToggled(service.clone())
            });

            let accent = container(text(""))
                .width(Length::Fixed(4.0))
                .height(Length::Fixed(30.0))
                .style(move |_theme: &iced::Theme| container::Appearance {
                    background: Some(Background::Color(accent_color)),
                    text_color: None,
                    border: Border::default(),
                    shadow: Default::default(),
                });

            let chk_container = container(chk)
                .padding([4, 8])
                .width(Length::Fill)
                .style(|_theme: &iced::Theme| container::Appearance {
                    background: None,
                    text_color: None,
                    border: Border::default(),
                    shadow: Default::default(),
                });

            row(vec![accent.into(), chk_container.into()])
                .spacing(0)
                .align_items(iced::Alignment::Center)
                .into()
        })
        .collect();

    let service_list = column(service_checkboxes).spacing(5);
    let service_scroll = container(scrollable(service_list).height(Length::Fill))
        .padding([6, 0, 0, 0]);

    // Card style — subtle bg + border + rounded corners
    let (card_bg, card_border) = if dark_mode {
        (
            Color::from_rgb(0.14, 0.14, 0.18),
            Color::from_rgba(1.0, 1.0, 1.0, 0.06),
        )
    } else {
        (
            Color::from_rgb(0.92, 0.92, 0.96),
            Color::from_rgba(0.0, 0.0, 0.0, 0.09),
        )
    };

    let card_style = move |_theme: &iced::Theme| container::Appearance {
        background: Some(Background::Color(card_bg)),
        text_color: None,
        border: Border {
            color: card_border,
            width: 1.0,
            radius: 8.0.into(),
        },
        shadow: Default::default(),
    };

    let levels_card = container(
        column(vec![section_header("LOG LEVELS"), level_toggles.into()])
            .padding(12)
    )
    .width(Length::Fill)
    .style(card_style);

    let services_card = container(
        column(vec![section_header("SERVICES"), service_scroll.into()])
            .padding(12)
            .height(Length::Fill)
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(card_style);

    column(vec![levels_card.into(), services_card.into()])
        .spacing(8)
        .padding(8)
        .height(Length::Fill)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_panel_creation() {
        let levels = vec![LogLevel::Info, LogLevel::Error];
        let services = vec!["api".to_string(), "database".to_string()];
        let selected_services = vec!["api".to_string()];

        let _panel = filter_panel(&levels, &services, &selected_services, false);
        // Panel creation should not panic
    }
}
