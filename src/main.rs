use log_dash::LogDashboard;

/// Raw RGBA bytes (256×256) produced by build.rs from assets/icon.svg.
const ICON_RGBA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icon.rgba"));

fn main() -> iced::Result {
    LogDashboard::launch(ICON_RGBA.to_vec())
}
