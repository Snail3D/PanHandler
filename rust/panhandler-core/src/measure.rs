//! The measurement engine: five modes, their values, and the colour each one carries.
//!
//! Port of `DimensionOverlay`'s measurement maths and `MEASUREMENT_COLORS`. The app draws
//! these on screen; this module computes them so a Rust front end and the web app agree
//! digit for digit.

use crate::format::{format_angle, format_area, format_length, format_volume, UnitSystem};
use crate::geometry::{Measurement, MeasurementMode, PixelPoint, Session};
use serde::Serialize;

/// One entry of `MEASUREMENT_COLORS`, verbatim from the app.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Palette {
    pub main: &'static str,
    pub name: &'static str,
}

/// The app's palette per mode, in the order measurements cycle through it.
pub fn palette(mode: MeasurementMode) -> &'static [Palette] {
    match mode {
        MeasurementMode::Distance => &[
            Palette { main: "#3B82F6", name: "Blue" },
            Palette { main: "#8B5CF6", name: "Purple" },
            Palette { main: "#EC4899", name: "Pink" },
            Palette { main: "#F59E0B", name: "Amber" },
            Palette { main: "#06B6D4", name: "Cyan" },
        ],
        MeasurementMode::Angle => &[
            Palette { main: "#10B981", name: "Green" },
            Palette { main: "#6366F1", name: "Indigo" },
            Palette { main: "#F43F5E", name: "Rose" },
            Palette { main: "#14B8A6", name: "Teal" },
            Palette { main: "#A855F7", name: "Violet" },
        ],
        MeasurementMode::Circle => &[
            Palette { main: "#EF4444", name: "Red" },
            Palette { main: "#F97316", name: "Orange" },
            Palette { main: "#FBBF24", name: "Yellow" },
            Palette { main: "#84CC16", name: "Lime" },
            Palette { main: "#22D3EE", name: "Sky" },
        ],
        MeasurementMode::Rectangle => &[
            Palette { main: "#DC2626", name: "Crimson" },
            Palette { main: "#DB2777", name: "Magenta" },
            Palette { main: "#9333EA", name: "Purple" },
            Palette { main: "#4F46E5", name: "Indigo" },
            Palette { main: "#0EA5E9", name: "Blue" },
        ],
        MeasurementMode::Freehand => &[
            Palette { main: "#10B981", name: "Green" },
            Palette { main: "#3B82F6", name: "Blue" },
            Palette { main: "#F59E0B", name: "Amber" },
            Palette { main: "#EC4899", name: "Pink" },
            Palette { main: "#8B5CF6", name: "Purple" },
        ],
        MeasurementMode::Polygon => &[
            Palette { main: "#F97316", name: "Orange" },
            Palette { main: "#EAB308", name: "Yellow" },
            Palette { main: "#84CC16", name: "Lime" },
            Palette { main: "#14B8A6", name: "Teal" },
            Palette { main: "#A855F7", name: "Purple" },
        ],
    }
}

/// The colour a measurement gets: its mode's palette, cycled by index.
pub fn color_for(mode: MeasurementMode, index: usize) -> Palette {
    let p = palette(mode);
    p[index % p.len()]
}

/// Everything a label needs to be drawn, computed in one place.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Reading {
    /// The text drawn on the measurement, e.g. `49.5 mm` or `⌀ 24.26 mm`.
    pub text: String,
    /// Area, when the shape encloses one.
    pub area: Option<String>,
    /// Volume, when a depth was given.
    pub volume: Option<String>,
    /// The raw value in the calibration unit, for callers that want numbers.
    pub value: f64,
    pub color: Palette,
}

/// Measures one completed measurement, formatted for display.
///
/// `index` picks the palette entry; `depth` (in the calibration unit) turns an area into a
/// volume, exactly as the app's label modal does.
pub fn read_measurement(
    session: &Session,
    m: &Measurement,
    index: usize,
    depth: Option<f64>,
) -> Option<Reading> {
    read_measurement_in(session, m, index, depth, UnitSystem::Metric)
}

/// `read_measurement` in the user's chosen unit system.
pub fn read_measurement_in(
    session: &Session,
    m: &Measurement,
    index: usize,
    depth: Option<f64>,
    system: UnitSystem,
) -> Option<Reading> {
    let unit = session.calibration.unit;
    let color = color_for(m.mode, index);

    let (text, area, value) = match m.mode {
        MeasurementMode::Distance => {
            let (a, b) = (m.points.first()?, m.points.get(1)?);
            let d = session.distance_in_units(*a, *b);
            (format_length(d, unit, system), None, d)
        }
        MeasurementMode::Angle => {
            let (a, b, c) = (m.points.first()?, m.points.get(1)?, m.points.get(2)?);
            let deg = angle_between(*a, *b, *c);
            (format_angle(deg), None, deg)
        }
        MeasurementMode::Circle => {
            let d = session.circle_diameter_in_units(m)?;
            (format!("⌀ {}", format_length(d, unit, system)), Some(std::f64::consts::PI * (d / 2.0).powi(2)), d)
        }
        MeasurementMode::Rectangle => {
            let (a, b) = (m.points.first()?, m.points.get(1)?);
            let w = (b.x - a.x).abs() / session.calibration.pixels_per_unit;
            let h = (b.y - a.y).abs() / session.calibration.pixels_per_unit;
            let area = w * h;
            (
                format!(
                    "{} × {}",
                    format_length(w, unit, system),
                    format_length(h, unit, system)
                ),
                Some(area),
                area,
            )
        }
        MeasurementMode::Freehand | MeasurementMode::Polygon => {
            let length = polyline_length(&m.points) / session.calibration.pixels_per_unit;
            let closed = m.is_closed.unwrap_or(true);
            let area = if closed { Some(session.polygon_area_in_units2(&m.points)) } else { None };
            let text = if closed {
                format!(
                    "{} (A: {})",
                    format_length(length, unit, system),
                    format_area(area.unwrap_or(0.0), unit, system)
                )
            } else {
                format_length(length, unit, system)
            };
            (text, area, length)
        }
    };

    let volume = match (area, depth) {
        (Some(a), Some(d)) if d > 0.0 => Some(format_volume(a * d, unit, system)),
        _ => None,
    };

    Some(Reading { text, area: area.map(|a| format_area(a, unit, system)), volume, value, color })
}

/// Angle at `b`, in degrees, from three image points.
fn angle_between(a: PixelPoint, b: PixelPoint, c: PixelPoint) -> f64 {
    let (v1x, v1y) = (a.x - b.x, a.y - b.y);
    let (v2x, v2y) = (c.x - b.x, c.y - b.y);
    let dot = v1x * v2x + v1y * v2y;
    let mag = (v1x * v1x + v1y * v1y).sqrt() * (v2x * v2x + v2y * v2y).sqrt();
    if mag == 0.0 {
        return 0.0;
    }
    (dot / mag).clamp(-1.0, 1.0).acos().to_degrees()
}

/// Total length of an open or closed path, in pixels.
fn polyline_length(points: &[PixelPoint]) -> f64 {
    let mut total = 0.0;
    for pair in points.windows(2) {
        total += Session::pixel_distance(pair[0], pair[1]);
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::{Calibration, Unit};

    fn session(px_per_mm: f64) -> Session {
        Session {
            image_width: 1000,
            image_height: 1000,
            calibration: Calibration { pixels_per_unit: px_per_mm, unit: Unit::Mm, calibration_type: None },
            coin_circle: None,
            measurements: Vec::new(),
            label: None,
        }
    }

    fn m(mode: MeasurementMode, points: Vec<PixelPoint>) -> Measurement {
        Measurement {
            id: "x".into(),
            points,
            mode,
            label: None,
            is_closed: Some(true),
            calibration_mode: None,
        }
    }

    #[test]
    fn distance_reads_like_the_app() {
        let s = session(10.0);
        let r = read_measurement(&s, &m(MeasurementMode::Distance, vec![PixelPoint { x: 0.0, y: 0.0 }, PixelPoint { x: 495.0, y: 0.0 }]), 0, None).unwrap();
        assert_eq!(r.text, "49.5 mm");
        assert_eq!(r.color.name, "Blue");
    }

    #[test]
    fn circle_gets_a_diameter_prefix_and_an_area() {
        let s = session(10.0);
        let r = read_measurement(&s, &m(MeasurementMode::Circle, vec![PixelPoint { x: 0.0, y: 0.0 }, PixelPoint { x: 121.3, y: 0.0 }]), 0, None).unwrap();
        assert_eq!(r.text, "⌀ 24.5 mm");
        // 462.2 mm² is under 1000, so the formatter keeps it in mm².
        assert_eq!(r.area.unwrap(), "462 mm²");
    }

    #[test]
    fn right_angle_is_ninety() {
        let s = session(1.0);
        let r = read_measurement(&s, &m(MeasurementMode::Angle, vec![PixelPoint { x: 0.0, y: 10.0 }, PixelPoint { x: 0.0, y: 0.0 }, PixelPoint { x: 10.0, y: 0.0 }]), 0, None).unwrap();
        assert_eq!(r.text, "90.0°");
    }

    #[test]
    fn rectangle_reports_both_sides() {
        let s = session(10.0);
        let r = read_measurement(&s, &m(MeasurementMode::Rectangle, vec![PixelPoint { x: 0.0, y: 0.0 }, PixelPoint { x: 600.0, y: 400.0 }]), 0, None).unwrap();
        assert_eq!(r.text, "60 mm × 40 mm");
    }

    #[test]
    fn depth_turns_area_into_volume() {
        let s = session(10.0);
        let r = read_measurement(&s, &m(MeasurementMode::Rectangle, vec![PixelPoint { x: 0.0, y: 0.0 }, PixelPoint { x: 600.0, y: 400.0 }]), 0, Some(30.0)).unwrap();
        assert_eq!(r.volume.unwrap(), "72.00 cm³");
    }

    #[test]
    fn palettes_cycle() {
        assert_eq!(color_for(MeasurementMode::Distance, 5).name, "Blue");
        assert_eq!(color_for(MeasurementMode::Circle, 1).name, "Orange");
    }
}
