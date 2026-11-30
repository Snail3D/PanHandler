//! Value formatting, ported from `src/utils/unitConversion.ts`.
//!
//! The app's rules are opinionated and users notice them: millimetres round to the nearest
//! 0.5 and drop a trailing `.0`, centimetres keep one decimal, inches two, and feet print as
//! `5'3"` with whole inches. Areas pick mm² / cm² / m² by magnitude.

use crate::geometry::Unit;

/// The user's unit system, as the store holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnitSystem {
    #[default]
    Metric,
    Imperial,
}

impl UnitSystem {
    pub fn parse(s: &str) -> Self {
        if s.eq_ignore_ascii_case("imperial") {
            UnitSystem::Imperial
        } else {
            UnitSystem::Metric
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            UnitSystem::Metric => "metric",
            UnitSystem::Imperial => "imperial",
        }
    }
}

/// A value with the unit the formatter chose to display it in.
#[derive(Debug, Clone, PartialEq)]
pub struct Displayed {
    pub value: f64,
    pub unit: Unit,
}

/// Chooses the display unit for a length, preserving the scale level of `base`
/// (map-scale values stay in km/mi, workshop values stay in mm/cm/in).
pub fn display_unit(value_in_base: f64, base: Unit, system: UnitSystem) -> Displayed {
    let mm = value_in_base * base.mm_per_unit();
    let is_large = matches!(base, Unit::Km | Unit::Mi);
    let is_medium = matches!(base, Unit::M | Unit::Ft);

    match system {
        UnitSystem::Metric => {
            if is_large {
                Displayed { value: mm / 1_000_000.0, unit: Unit::Km }
            } else if is_medium {
                Displayed { value: mm / 1000.0, unit: Unit::M }
            } else if mm < 250.0 {
                Displayed { value: mm, unit: Unit::Mm }
            } else if mm < 1000.0 {
                Displayed { value: mm / 10.0, unit: Unit::Cm }
            } else if mm < 1_000_000.0 {
                Displayed { value: mm / 1000.0, unit: Unit::M }
            } else {
                Displayed { value: mm / 1_000_000.0, unit: Unit::Km }
            }
        }
        UnitSystem::Imperial => {
            if is_large {
                Displayed { value: mm / 1_609_344.0, unit: Unit::Mi }
            } else if is_medium {
                Displayed { value: mm / 304.8, unit: Unit::Ft }
            } else {
                let inches = mm / 25.4;
                if inches < 12.0 {
                    Displayed { value: inches, unit: Unit::In }
                } else if inches < 63_360.0 {
                    Displayed { value: inches / 12.0, unit: Unit::Ft }
                } else {
                    Displayed { value: mm / 1_609_344.0, unit: Unit::Mi }
                }
            }
        }
    }
}

/// `1234567.8` → `1.23M`, for the big map-scale suffixes the app uses.
fn with_suffix(value: f64, unit: &str) -> String {
    const LEVELS: [(f64, &str); 5] = [
        (1e15, "Q"),
        (1e12, "T"),
        (1e9, "B"),
        (1e6, "M"),
        (1e3, "K"),
    ];
    for (threshold, suffix) in LEVELS {
        if value >= threshold {
            return format!("{:.2}{suffix} {unit}", value / threshold);
        }
    }
    format!("{value:.2} {unit}")
}

/// The app's length format, exactly: `49 mm`, `49.5 mm`, `12.3 cm`, `1.25 in`, `5'3"`.
pub fn format_length(value_in_base: f64, base: Unit, system: UnitSystem) -> String {
    let Displayed { value, unit } = display_unit(value_in_base, base, system);
    match unit {
        Unit::Mm => {
            // Nearest 0.5 mm, and no trailing `.0`.
            let rounded = (value * 2.0).round() / 2.0;
            if rounded.fract() == 0.0 {
                format!("{} mm", rounded as i64)
            } else {
                format!("{rounded:.1} mm")
            }
        }
        Unit::Cm => format!("{value:.1} cm"),
        Unit::M => format!("{value:.2} m"),
        Unit::Km => with_suffix(value, "km"),
        Unit::In => format!("{value:.2} in"),
        Unit::Ft => {
            let total_inches = (value * 12.0).round() as i64;
            let feet = total_inches / 12;
            let inches = total_inches % 12;
            if inches == 0 {
                format!("{feet}'")
            } else {
                format!("{feet}'{inches}\"")
            }
        }
        Unit::Mi => with_suffix(value, "mi"),
    }
}

/// Areas pick their unit by magnitude in metric, and by ft²/in² in imperial.
pub fn format_area(area_in_base2: f64, base: Unit, system: UnitSystem) -> String {
    let per = base.mm_per_unit();
    let mm2 = area_in_base2 * per * per;

    if system == UnitSystem::Metric {
        if mm2 < 1000.0 {
            let rounded = (mm2 * 2.0).round() / 2.0;
            if rounded.fract() == 0.0 {
                format!("{} mm²", rounded as i64)
            } else {
                format!("{rounded:.1} mm²")
            }
        } else if mm2 < 1_000_000.0 {
            format!("{:.1} cm²", mm2 / 100.0)
        } else {
            with_suffix(mm2 / 1_000_000.0, "m²")
        }
    } else {
        let in2 = mm2 / 645.16;
        if in2 < 144.0 {
            format!("{in2:.2} in²")
        } else {
            with_suffix(in2 / 144.0, "ft²")
        }
    }
}

/// Volumes follow the same magnitude rules as areas.
pub fn format_volume(volume_in_base3: f64, base: Unit, system: UnitSystem) -> String {
    let per = base.mm_per_unit();
    let mm3 = volume_in_base3 * per * per * per;

    if system == UnitSystem::Metric {
        if mm3 < 1000.0 {
            format!("{mm3:.1} mm³")
        } else if mm3 < 1_000_000.0 {
            format!("{:.2} cm³", mm3 / 1000.0)
        } else {
            with_suffix(mm3 / 1_000_000_000.0, "m³")
        }
    } else {
        let in3 = mm3 / 16_387.064;
        format!("{in3:.2} in³")
    }
}

/// Degrees, with the precision the app shows on angle labels.
pub fn format_angle(degrees: f64) -> String {
    format!("{degrees:.1}°")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn millimetres_round_to_half_and_drop_the_decimal() {
        assert_eq!(format_length(49.0, Unit::Mm, UnitSystem::Metric), "49 mm");
        assert_eq!(format_length(49.5, Unit::Mm, UnitSystem::Metric), "49.5 mm");
        assert_eq!(format_length(49.3, Unit::Mm, UnitSystem::Metric), "49.5 mm");
        assert_eq!(format_length(49.2, Unit::Mm, UnitSystem::Metric), "49 mm");
    }

    #[test]
    fn centimetres_and_metres_keep_their_precision() {
        assert_eq!(format_length(495.0, Unit::Mm, UnitSystem::Metric), "49.5 cm");
        assert_eq!(format_length(1520.0, Unit::Mm, UnitSystem::Metric), "1.52 m");
    }

    #[test]
    fn imperial_prints_feet_and_inches_like_the_app() {
        assert_eq!(format_length(152.4, Unit::Mm, UnitSystem::Imperial), "6.00 in");
        assert_eq!(format_length(1600.2, Unit::Mm, UnitSystem::Imperial), "5'3\"");
        assert_eq!(format_length(1524.0, Unit::Mm, UnitSystem::Imperial), "5'");
    }

    #[test]
    fn areas_choose_their_unit_by_magnitude() {
        assert_eq!(format_area(250.0, Unit::Mm, UnitSystem::Metric), "250 mm²");
        assert_eq!(format_area(2500.0, Unit::Mm, UnitSystem::Metric), "25.0 cm²");
        assert_eq!(format_area(2_000_000.0, Unit::Mm, UnitSystem::Metric), "2.00 m²");
    }

    #[test]
    fn map_scale_values_keep_their_scale_level() {
        assert_eq!(format_length(5.0, Unit::Km, UnitSystem::Metric), "5.00 km");
        assert_eq!(format_length(2500.0, Unit::Km, UnitSystem::Metric), "2.50K km");
    }
}
