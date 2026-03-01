/// Service coloring strategy
pub struct ServiceColoring;

impl ServiceColoring {
    /// Return a deterministic RGB color (0.0–1.0 per channel) for a service name.
    pub fn get_color(service_name: &str) -> (f32, f32, f32) {
        let mut hash = 0u32;
        for byte in service_name.as_bytes() {
            hash = hash.wrapping_mul(31).wrapping_add(*byte as u32);
        }
        let hue = (hash % 360) as f32;
        Self::hsl_to_rgb(hue, 70.0, 50.0)
    }

    /// Convert HSL (hue 0–360, saturation/lightness 0–100) to linear RGB (0.0–1.0).
    fn hsl_to_rgb(hue: f32, saturation: f32, lightness: f32) -> (f32, f32, f32) {
        let h = hue / 60.0;
        let s = saturation / 100.0;
        let l = lightness / 100.0;
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
        let m = l - c / 2.0;
        let (r, g, b) = match h as i32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            5 => (c, 0.0, x),
            _ => (0.0, 0.0, 0.0),
        };
        (r + m, g + m, b + m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_service_coloring() {
        let color1 = ServiceColoring::get_color("api");
        let color2 = ServiceColoring::get_color("database");

        // Different services should produce different colors
        assert_ne!(color1, color2);

        // Same service should always get the same color (deterministic)
        assert_eq!(color1, ServiceColoring::get_color("api"));

        // All channels should be in 0.0–1.0 range
        let (r, g, b) = color1;
        assert!((0.0..=1.0).contains(&r));
        assert!((0.0..=1.0).contains(&g));
        assert!((0.0..=1.0).contains(&b));
    }
}
