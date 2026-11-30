//! Measurement session model: the parts of `src/state/measurementStore.ts` that carry
//! geometry, plus the conversions PanHandler performs on every measurement.
//!
//! Deliberately excludes UI state (session counters, donor badges, tutorial flags): a port
//! needs the numbers, not the nudges.

use serde::{Deserialize, Serialize};

/// Length unit used by a calibration. Mirrors the app's `MeasurementUnit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    Mm,
    Cm,
    In,
    M,
    Ft,
    Km,
    Mi,
}

impl Unit {
    /// Millimetres per unit, as `TO_MM` in `unitConversion.ts`.
    pub const fn mm_per_unit(self) -> f64 {
        match self {
            Unit::Mm => 1.0,
            Unit::Cm => 10.0,
            Unit::In => 25.4,
            Unit::M => 1000.0,
            Unit::Ft => 304.8,
            Unit::Km => 1_000_000.0,
            Unit::Mi => 1_609_344.0,
        }
    }

    /// Parses the app's unit strings; unknown text is millimetres.
    pub fn from_str_lossy(s: &str) -> Self {
        match s {
            "cm" => Unit::Cm,
            "in" => Unit::In,
            "m" => Unit::M,
            "ft" => Unit::Ft,
            "km" => Unit::Km,
            "mi" => Unit::Mi,
            _ => Unit::Mm,
        }
    }
}

/// A point in original image pixels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PixelPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MeasurementMode {
    Distance,
    Angle,
    Circle,
    Rectangle,
    Freehand,
    Polygon,
}

/// A completed measurement, as `CompletedMeasurement` holds it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub id: String,
    pub points: Vec<PixelPoint>,
    pub mode: MeasurementMode,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub is_closed: Option<bool>,
    /// `Some("map")` means a map-scale calibration: not a physical part.
    #[serde(default)]
    pub calibration_mode: Option<String>,
}

impl Measurement {
    /// True when this measurement should appear in a SolidCraft export.
    pub fn is_part_geometry(&self) -> bool {
        self.calibration_mode.as_deref() != Some("map")
    }
}

/// The coin used to calibrate, in original image pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CoinCircle {
    pub center_x: f64,
    pub center_y: f64,
    pub radius: f64,
    pub coin_name: String,
    /// The coin's real diameter, mm.
    pub coin_diameter_mm: f64,
}

/// Scale for one session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Calibration {
    /// Image pixels per `unit`.
    pub pixels_per_unit: f64,
    pub unit: Unit,
    /// `coin`, `verbal` (map scale) or `blueprint`.
    #[serde(default)]
    pub calibration_type: Option<String>,
}

impl Calibration {
    /// Millimetres per image pixel.
    pub fn mm_per_pixel(&self) -> f64 {
        self.unit.mm_per_unit() / self.pixels_per_unit
    }
}

/// One measurement session: photo size, calibration, coin and measurements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Session {
    pub image_width: u32,
    pub image_height: u32,
    pub calibration: Calibration,
    #[serde(default)]
    pub coin_circle: Option<CoinCircle>,
    #[serde(default)]
    pub measurements: Vec<Measurement>,
    #[serde(default)]
    pub label: Option<String>,
}

impl Session {
    /// Pixel distance between two points.
    pub fn pixel_distance(a: PixelPoint, b: PixelPoint) -> f64 {
        ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt()
    }

    /// A distance measurement's real length, in the calibration's unit.
    pub fn distance_in_units(&self, a: PixelPoint, b: PixelPoint) -> f64 {
        Self::pixel_distance(a, b) / self.calibration.pixels_per_unit
    }

    /// A circle's real diameter, in the calibration's unit (the app's circle mode:
    /// points[0] is the centre, points[1] a point on the rim).
    pub fn circle_diameter_in_units(&self, m: &Measurement) -> Option<f64> {
        let (a, b) = (m.points.first()?, m.points.get(1)?);
        Some(Self::pixel_distance(*a, *b) * 2.0 / self.calibration.pixels_per_unit)
    }

    /// Polygon area by the shoelace formula, in square units.
    pub fn polygon_area_in_units2(&self, points: &[PixelPoint]) -> f64 {
        if points.len() < 3 {
            return 0.0;
        }
        let mut sum = 0.0;
        for i in 0..points.len() {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            sum += a.x * b.y - b.x * a.y;
        }
        let px2 = (sum / 2.0).abs();
        let k = self.calibration.pixels_per_unit;
        px2 / (k * k)
    }

    /// Every measurement of a kind, in order.
    pub fn of_mode(&self, mode: MeasurementMode) -> impl Iterator<Item = &Measurement> {
        self.measurements.iter().filter(move |m| m.mode == mode)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(px_per_mm: f64) -> Session {
        Session {
            image_width: 1200,
            image_height: 900,
            calibration: Calibration { pixels_per_unit: px_per_mm, unit: Unit::Mm, calibration_type: Some("coin".into()) },
            coin_circle: None,
            measurements: Vec::new(),
            label: None,
        }
    }

    #[test]
    fn distances_scale_with_calibration() {
        let s = session(7.8318); // the quarter fixture
        let d = s.distance_in_units(PixelPoint { x: 0.0, y: 0.0 }, PixelPoint { x: 783.18, y: 0.0 });
        assert!((d - 100.0).abs() < 0.01, "{d}");
    }

    #[test]
    fn circle_diameter_uses_both_points() {
        let s = session(10.0);
        let m = Measurement {
            id: "1".into(),
            points: vec![PixelPoint { x: 100.0, y: 100.0 }, PixelPoint { x: 140.0, y: 100.0 }],
            mode: MeasurementMode::Circle,
            label: None,
            is_closed: None,
            calibration_mode: None,
        };
        assert!((s.circle_diameter_in_units(&m).unwrap() - 8.0).abs() < 1e-9);
    }

    #[test]
    fn polygon_area_is_shoelace() {
        let s = session(1.0);
        let square = [
            PixelPoint { x: 0.0, y: 0.0 },
            PixelPoint { x: 10.0, y: 0.0 },
            PixelPoint { x: 10.0, y: 10.0 },
            PixelPoint { x: 0.0, y: 10.0 },
        ];
        assert!((s.polygon_area_in_units2(&square) - 100.0).abs() < 1e-9);
    }

    #[test]
    fn map_sessions_are_not_part_geometry() {
        let mut s = session(1.0);
        s.measurements.push(Measurement {
            id: "m".into(),
            points: vec![],
            mode: MeasurementMode::Distance,
            label: None,
            is_closed: None,
            calibration_mode: Some("map".into()),
        });
        assert_eq!(s.measurements.iter().filter(|m| m.is_part_geometry()).count(), 0);
    }

    #[test]
    fn units_convert_to_millimetres() {
        assert_eq!(Unit::In.mm_per_unit(), 25.4);
        assert_eq!(Unit::from_str_lossy("furlong"), Unit::Mm);
    }
}
