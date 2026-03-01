use crate::engine::LogLevel;
use crate::utils::ServiceColoring;
use crate::ui::event_list::SERVICE_COLOR_BRIGHTNESS;
use iced::widget::{checkbox, column, container, scrollable, text};
use iced::{Background, Border, Color, Element, Length};

/// UI for filter controls
pub fn filter_panel(
    selected_levels: &[LogLevel],
    available_services: &[String],
    selected_services: &[String],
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
    .padding(10)
    .spacing(5);

    let service_checkboxes: Vec<Element<_>> = available_services
        .iter()
        .map(|service| {
            let (r, g, b) = ServiceColoring::get_color(service);
            let bg_color = Color::from_rgb(r * SERVICE_COLOR_BRIGHTNESS, g * SERVICE_COLOR_BRIGHTNESS, b * SERVICE_COLOR_BRIGHTNESS);

            let chk = checkbox(
                service.clone(),
                selected_services.contains(service),
            )
            .on_toggle({
                let service = service.clone();
                move |_| crate::ui::Message::ServiceToggled(service.clone())
            });

            container(chk)
                .style(move |_theme: &iced::Theme| {
                    container::Appearance {
                        background: Some(Background::Color(bg_color)),
                        text_color: Some(Color::WHITE),
                        border: Border::default(),
                        shadow: Default::default(),
                    }
                })
                .into()
        })
        .collect();

    // wrap services in scrollable so long lists stay manageable
    let service_list = column(service_checkboxes).spacing(5);
    let service_panel = container(scrollable(service_list).height(Length::Fill))
        .padding(10);

    // stack levels above services with distinct backgrounds and a separator
    let levels_section = column(vec![
        text("Log Levels").size(16).into(),
        level_toggles.into(),
    ])
    .padding(10);

    let services_section = column(vec![
        text("Services").size(16).into(),
        service_panel.into(),
    ])
    .padding(10);

    let filter_content = column(vec![
        levels_section.into(),
        services_section.into(),
    ])
    .spacing(5)
    .padding(5);

    let filter_container = container(filter_content)
        .width(Length::Fixed(240.0))
        .padding(10);

    filter_container.into()

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_filter_panel_creation() {
        let levels = vec![LogLevel::Info, LogLevel::Error];
        let services = vec!["api".to_string(), "database".to_string()];
        let selected_services = vec!["api".to_string()];

        let _panel = filter_panel(&levels, &services, &selected_services);
        // Panel creation should not panic
    }
}
