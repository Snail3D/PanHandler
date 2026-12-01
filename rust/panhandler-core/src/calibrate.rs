//! Calibration sources, from `CameraScreen` and `DimensionOverlay`.
//!
//! Three ways the app establishes scale:
//!
//! * **Coin** — the user matches a known coin to a reference circle (or taps it, in this
//!   port). Pixels-per-mm comes from the coin's real diameter.
//! * **Verbal / map scale** — "this much on screen is that much in the world", using the
//!   phone's physical width. Distances are reported in km/mi, not mm.
//! * **Blueprint** — a distance on a drawing labelled with a real distance.
//!
//! Ported so the web build can offer all three, with the app's constants.

use crate::geometry::Unit;
use serde::Serialize;

/// The app's assumed phone screen width, used to turn screen distance into real distance.
pub const SCREEN_WIDTH_CM: f64 = 10.8;
pub const SCREEN_WIDTH_IN: f64 = 4.25;
/// The app assumes a 2× display when converting screen points to image pixels.
pub const PIXEL_DENSITY: f64 = 2.0;

/// A map-scale calibration: how much screen distance stands for how much real distance.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct VerbalScale {
    pub screen_distance: f64,
    /// `cm` or `in`.
    pub screen_unit: Unit,
    pub real_distance: f64,
    /// `km`, `mi`, `m` or `ft`.
    pub real_unit: Unit,
}

impl VerbalScale {
    /// Pixels per millimetre for this scale, using the app's screen width.
    ///
    /// Mirrors `calculatePixelsPerUnitFromScale`: the photo's width is
    /// `screen_width * PIXEL_DENSITY`, the on-screen distance is that width divided by the
    /// phone's physical width, and the result is divided by the real distance in mm.
    pub fn pixels_per_mm(self, image_width: f64) -> f64 {
        let physical = if self.screen_unit == Unit::In { SCREEN_WIDTH_IN } else { SCREEN_WIDTH_CM };
        let pixels_per_screen_unit = image_width / physical;
        let screen_pixels = self.screen_distance * pixels_per_screen_unit;
        let real_mm = self.real_distance * self.real_unit.mm_per_unit();
        if real_mm <= 0.0 {
            return 0.0;
        }
        screen_pixels / real_mm
    }

    /// A pixel distance in map units (km/mi/m/ft), as `convertToMapScale` returns.
    pub fn map_distance(self, pixel_distance: f64, screen_width_points: f64) -> f64 {
        if self.screen_distance <= 0.0 {
            return 0.0;
        }
        let image_width = screen_width_points * PIXEL_DENSITY;
        let physical = if self.screen_unit == Unit::In { SCREEN_WIDTH_IN } else { SCREEN_WIDTH_CM };
        let pixels_per_screen_unit = image_width / physical;
        let screen_units = pixel_distance / pixels_per_screen_unit;
        screen_units * (self.real_distance / self.screen_distance)
    }
}

/// A blueprint calibration: `drawing_distance` on the sheet equals `real_distance`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BlueprintScale {
    pub drawing_distance: f64,
    pub real_distance: f64,
    pub unit: Unit,
}

impl BlueprintScale {
    /// Pixels per unit for a known pixel length that spans `drawing_distance`.
    pub fn pixels_per_unit(self, pixel_length: f64) -> f64 {
        if self.drawing_distance <= 0.0 {
            return 0.0;
        }
        pixel_length / self.drawing_distance
    }

    /// The ratio to print on an export ("1:24").
    pub fn ratio(self) -> f64 {
        if self.drawing_distance <= 0.0 {
            return 0.0;
        }
        self.real_distance / self.drawing_distance
    }
}

/// The map-scale distance format, with the app's K/M/B suffixes.
pub fn format_map_distance(value: f64, unit: Unit) -> String {
    const LEVELS: [(f64, &str); 5] = [
        (1e15, "Q"),
        (1e12, "T"),
        (1e9, "B"),
        (1e6, "M"),
        (1e3, "K"),
    ];
    let name = match unit {
        Unit::Km => "km",
        Unit::Mi => "mi",
        Unit::M => "m",
        Unit::Ft => "ft",
        _ => "mm",
    };
    for (threshold, suffix) in LEVELS {
        if value >= threshold {
            return format!("{:.2}{suffix} {name}", value / threshold);
        }
    }
    if matches!(unit, Unit::Km | Unit::Mi) {
        format!("{value:.2} {name}")
    } else {
        format!("{value:.0} {name}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verbal_scale_matches_the_apps_arithmetic() {
        // 10 cm on screen is 1 km in the world, on a 780 pt wide photo.
        let s = VerbalScale {
            screen_distance: 10.0,
            screen_unit: Unit::Cm,
            real_distance: 1.0,
            real_unit: Unit::Km,
        };
        let image_width = 780.0;
        let px_per_mm = s.pixels_per_mm(image_width);
        // 780 / 10.8 = 72.22 px per cm; 10 cm = 722.2 px; 1 km = 1e6 mm.
        assert!((px_per_mm - 722.22 / 1_000_000.0).abs() < 1e-6, "{px_per_mm}");
    }

    #[test]
    fn map_distance_scales_with_the_ratio() {
        let s = VerbalScale {
            screen_distance: 10.0,
            screen_unit: Unit::Cm,
            real_distance: 1.0,
            real_unit: Unit::Km,
        };
        // The same 722.2 px that represents 10 cm on screen is 1 km in the world.
        let d = s.map_distance(722.22, 390.0);
        assert!((d - 1.0).abs() < 1e-3, "{d}");
    }

    #[test]
    fn blueprint_ratio_is_real_over_drawing() {
        let b = BlueprintScale { drawing_distance: 50.0, real_distance: 1200.0, unit: Unit::Mm };
        assert!((b.ratio() - 24.0).abs() < 1e-9);
        assert!((b.pixels_per_unit(250.0) - 5.0).abs() < 1e-9);
    }

    #[test]
    fn map_format_uses_the_apps_suffixes() {
        assert_eq!(format_map_distance(5.0, Unit::Km), "5.00 km");
        assert_eq!(format_map_distance(2500.0, Unit::Km), "2.50K km");
        assert_eq!(format_map_distance(1_500_000.0, Unit::Mi), "1.50M mi");
        assert_eq!(format_map_distance(42.0, Unit::M), "42 m");
    }

    #[test]
    fn a_zero_span_is_not_a_division_by_zero() {
        let s = VerbalScale {
            screen_distance: 0.0,
            screen_unit: Unit::Cm,
            real_distance: 1.0,
            real_unit: Unit::Km,
        };
        assert_eq!(s.map_distance(100.0, 390.0), 0.0);
    }
}
