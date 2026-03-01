use iced::widget::canvas::{self, Path};
use iced::{mouse, Color, Point, Rectangle, Renderer, Size, Theme};

// Dimensions of the pill track
const W: f32 = 44.0;
const H: f32 = 24.0;
const KNOB_R: f32 = 9.0;
const PAD: f32 = 3.0;

/// A pill-shaped sliding toggle switch.
pub struct ToggleSwitch {
    pub is_on: bool,
}

impl canvas::Program<crate::ui::Message> for ToggleSwitch {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        // --- track (pill shape: two semicircle caps + rect body) ---
        let track_color = if self.is_on {
            Color::from_rgb(0.25, 0.55, 1.0) // blue
        } else {
            Color::from_rgb(0.45, 0.45, 0.45) // grey
        };
        let r = H / 2.0;
        // Centre rectangle
        frame.fill_rectangle(Point::new(r, 0.0), Size::new(W - 2.0 * r, H), track_color);
        // Left cap
        let left_cap = Path::circle(Point::new(r, r), r);
        frame.fill(&left_cap, track_color);
        // Right cap
        let right_cap = Path::circle(Point::new(W - r, r), r);
        frame.fill(&right_cap, track_color);

        // --- knob (rounded square instead of full circle) ---
        let knob_x = if self.is_on {
            W - PAD - KNOB_R
        } else {
            PAD + KNOB_R
        };
        // Draw knob as a rounded-square: large circle with slight squish via a
        // clipped rect — approximate with a circle plus corner-softening rect.
        let kr = KNOB_R - 1.5; // inner radius for rounding
        let kx = knob_x;
        let ky = H / 2.0;
        // Horizontal bar
        frame.fill_rectangle(
            Point::new(kx - KNOB_R, ky - kr),
            Size::new(KNOB_R * 2.0, kr * 2.0),
            Color::WHITE,
        );
        // Vertical bar
        frame.fill_rectangle(
            Point::new(kx - kr, ky - KNOB_R),
            Size::new(kr * 2.0, KNOB_R * 2.0),
            Color::WHITE,
        );
        // Four rounded corners
        for &(cx, cy) in &[
            (kx - kr, ky - kr),
            (kx + kr, ky - kr),
            (kx - kr, ky + kr),
            (kx + kr, ky + kr),
        ] {
            let corner = Path::circle(Point::new(cx, cy), 1.5);
            frame.fill(&corner, Color::WHITE);
        }

        // --- icon inside knob (☀ / ☾ rendered as tiny geometry) ---
        if self.is_on {
            // Moon crescent: a filled circle with a blue circle offset to cut out
            let moon = Path::circle(Point::new(knob_x - 1.5, H / 2.0 - 1.5), 4.0);
            frame.fill(&moon, Color::from_rgb(0.25, 0.55, 1.0));
            let moon_cut = Path::circle(Point::new(knob_x + 1.0, H / 2.0 - 2.5), 3.2);
            frame.fill(&moon_cut, Color::WHITE);
        } else {
            // Sun dot
            let sun = Path::circle(Point::new(knob_x, H / 2.0), 4.5);
            frame.fill(&sun, Color::from_rgb(1.0, 0.80, 0.15));
        }

        vec![frame.into_geometry()]
    }

    fn update(
        &self,
        _state: &mut (),
        event: canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> (canvas::event::Status, Option<crate::ui::Message>) {
        if let canvas::Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) = event {
            if cursor.is_over(bounds) {
                return (
                    canvas::event::Status::Captured,
                    Some(crate::ui::Message::ToggleDarkMode),
                );
            }
        }
        (canvas::event::Status::Ignored, None)
    }

    fn mouse_interaction(
        &self,
        _state: &(),
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}
