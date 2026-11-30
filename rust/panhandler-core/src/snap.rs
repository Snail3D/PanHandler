//! Snapping and polygon auto-detection, from `DimensionOverlay`.
//!
//! Two behaviours make the app feel precise rather than fiddly:
//!
//! * **Alignment snap** — while placing the second point of a distance or angle, the cursor
//!   snaps to horizontal or vertical from the first point when it is within a small angle.
//! * **Polygon auto-detect** — four or more connected distance lines that close back on
//!   themselves merge into one polygon measurement.
//!
//! Both are ported with the app's thresholds (20 px before snapping is considered, 30 px
//! endpoint tolerance) so the web build behaves the same.

use crate::geometry::PixelPoint;
use serde::Serialize;

/// The app's "too close to snap" radius, in image pixels.
pub const MIN_SNAP_DISTANCE: f64 = 20.0;
/// The app's endpoint tolerance for polygon closure, in image pixels.
pub const POLYGON_SNAP_TOLERANCE: f64 = 30.0;
/// Degrees either side of an axis within which the cursor snaps to it.
pub const SNAP_ANGLE_DEGREES: f64 = 8.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Snapped {
    pub point: PixelPoint,
    pub snapped: bool,
    /// `Some("horizontal")` or `Some("vertical")` when it snapped.
    pub axis: Option<&'static str>,
}

/// Snaps the cursor to horizontal or vertical alignment with the first point.
///
/// Mirrors `snapCursorToAlignment`: nothing happens closer than 20 px, and only within
/// [`SNAP_ANGLE_DEGREES`] of an axis.
pub fn snap_to_alignment(first: PixelPoint, cursor: PixelPoint) -> Snapped {
    let dx = cursor.x - first.x;
    let dy = cursor.y - first.y;
    if (dx.hypot(dy)) < MIN_SNAP_DISTANCE {
        return Snapped { point: cursor, snapped: false, axis: None };
    }

    let angle = dy.atan2(dx).to_degrees();
    // Distance from the nearest axis (0, ±90, ±180).
    let from_horizontal = angle.abs().min((angle.abs() - 180.0).abs());
    let from_vertical = (angle.abs() - 90.0).abs();

    if from_horizontal <= SNAP_ANGLE_DEGREES && from_horizontal <= from_vertical {
        Snapped { point: PixelPoint { x: cursor.x, y: first.y }, snapped: true, axis: Some("horizontal") }
    } else if from_vertical <= SNAP_ANGLE_DEGREES {
        Snapped { point: PixelPoint { x: first.x, y: cursor.y }, snapped: true, axis: Some("vertical") }
    } else {
        Snapped { point: cursor, snapped: false, axis: None }
    }
}

/// One distance line, as polygon detection needs it.
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub id: String,
    pub a: PixelPoint,
    pub b: PixelPoint,
}

/// A polygon found by closing a chain of distance lines.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DetectedPolygon {
    /// The corner points, in order.
    pub points: Vec<PixelPoint>,
    /// The ids of the segments that make it up.
    pub segments: Vec<String>,
    /// Perimeter in image pixels.
    pub perimeter_px: f64,
    /// Area in square image pixels.
    pub area_px2: f64,
}

impl Segment {
    fn length(&self) -> f64 {
        (self.b.x - self.a.x).hypot(self.b.y - self.a.y)
    }
}

/// Builds a chain starting at `start`, following segments end-to-start within tolerance.
fn chain_from(start: &Segment, segments: &[Segment], used: &mut Vec<usize>) -> Vec<Segment> {
    let mut chain = vec![start.clone()];
    used.push(segments.iter().position(|s| s.id == start.id).unwrap_or(usize::MAX));
    let mut cursor = start.b;

    loop {
        let mut next: Option<(usize, Segment)> = None;
        for (i, s) in segments.iter().enumerate() {
            if used.contains(&i) {
                continue;
            }
            if dist(s.a, cursor) < POLYGON_SNAP_TOLERANCE {
                next = Some((i, s.clone()));
                break;
            }
            if dist(s.b, cursor) < POLYGON_SNAP_TOLERANCE {
                next = Some((i, Segment { id: s.id.clone(), a: s.b, b: s.a }));
                break;
            }
        }
        match next {
            Some((i, s)) => {
                used.push(i);
                cursor = s.b;
                chain.push(s);
            }
            None => break,
        }
    }
    chain
}

fn dist(a: PixelPoint, b: PixelPoint) -> f64 {
    (b.x - a.x).hypot(b.y - a.y)
}

/// Detects a closed polygon that ends with `last_id`, exactly as the app does: only the chain
/// containing the most recent line is considered, and only if it closes on itself.
pub fn detect_polygon(segments: &[Segment], last_id: &str) -> Option<DetectedPolygon> {
    if segments.len() < 3 {
        return None;
    }
    let last = segments.iter().find(|s| s.id == last_id)?;
    let mut used = Vec::new();
    let chain = chain_from(last, segments, &mut used);

    if chain.len() < 3 {
        return None;
    }
    let first = chain[0].a;
    let end = chain[chain.len() - 1].b;
    if dist(first, end) >= POLYGON_SNAP_TOLERANCE {
        return None;
    }

    let points: Vec<PixelPoint> = chain.iter().map(|s| s.a).collect();
    if points.len() < 3 {
        return None;
    }
    // A collapsed polygon is not a polygon.
    let p0 = points[0];
    if points.iter().all(|p| (p.x - p0.x).abs() < 1.0 && (p.y - p0.y).abs() < 1.0) {
        return None;
    }

    let perimeter_px: f64 = chain.iter().map(Segment::length).sum();
    let mut area_px2 = 0.0;
    for i in 0..points.len() {
        let a = points[i];
        let b = points[(i + 1) % points.len()];
        area_px2 += a.x * b.y - b.x * a.y;
    }
    area_px2 = (area_px2 / 2.0).abs();

    Some(DetectedPolygon {
        points,
        segments: chain.iter().map(|s| s.id.clone()).collect(),
        perimeter_px,
        area_px2,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> PixelPoint {
        PixelPoint { x, y }
    }
    fn seg(id: &str, a: PixelPoint, b: PixelPoint) -> Segment {
        Segment { id: id.into(), a, b }
    }

    #[test]
    fn snaps_a_near_horizontal_ray() {
        let r = snap_to_alignment(p(0.0, 0.0), p(200.0, 6.0));
        assert!(r.snapped);
        assert_eq!(r.axis, Some("horizontal"));
        assert_eq!(r.point, p(200.0, 0.0));
    }

    #[test]
    fn snaps_a_near_vertical_ray() {
        let r = snap_to_alignment(p(0.0, 0.0), p(-5.0, 200.0));
        assert!(r.snapped);
        assert_eq!(r.axis, Some("vertical"));
        assert_eq!(r.point, p(0.0, 200.0));
    }

    #[test]
    fn leaves_a_diagonal_alone() {
        let r = snap_to_alignment(p(0.0, 0.0), p(100.0, 100.0));
        assert!(!r.snapped);
        assert_eq!(r.point, p(100.0, 100.0));
    }

    #[test]
    fn does_not_snap_when_too_close() {
        let r = snap_to_alignment(p(0.0, 0.0), p(10.0, 1.0));
        assert!(!r.snapped);
    }

    #[test]
    fn detects_a_square_from_four_lines() {
        let a = p(0.0, 0.0);
        let b = p(100.0, 0.0);
        let c = p(100.0, 100.0);
        let d = p(0.0, 100.0);
        let segs = vec![seg("1", a, b), seg("2", b, c), seg("3", c, d), seg("4", d, a)];
        let poly = detect_polygon(&segs, "4").expect("polygon");
        assert_eq!(poly.points.len(), 4);
        assert!((poly.perimeter_px - 400.0).abs() < 1e-9);
        assert!((poly.area_px2 - 10_000.0).abs() < 1e-9);
    }

    #[test]
    fn detects_a_square_drawn_in_mixed_directions() {
        let a = p(0.0, 0.0);
        let b = p(100.0, 0.0);
        let c = p(100.0, 100.0);
        let d = p(0.0, 100.0);
        // line 3 and 4 are drawn backwards, as a user would
        let segs = vec![seg("1", a, b), seg("2", b, c), seg("3", d, c), seg("4", a, d)];
        assert!(detect_polygon(&segs, "4").is_some());
    }

    #[test]
    fn an_open_chain_is_not_a_polygon() {
        let segs = vec![
            seg("1", p(0.0, 0.0), p(100.0, 0.0)),
            seg("2", p(100.0, 0.0), p(100.0, 100.0)),
            seg("3", p(100.0, 100.0), p(0.0, 100.0)),
        ];
        assert!(detect_polygon(&segs, "3").is_none());
    }

    #[test]
    fn two_lines_never_make_a_polygon() {
        let segs = vec![
            seg("1", p(0.0, 0.0), p(100.0, 0.0)),
            seg("2", p(100.0, 0.0), p(0.0, 0.0)),
        ];
        assert!(detect_polygon(&segs, "2").is_none());
    }

    #[test]
    fn endpoints_within_tolerance_still_close() {
        let segs = vec![
            seg("1", p(0.0, 0.0), p(100.0, 0.0)),
            seg("2", p(100.0, 0.0), p(100.0, 100.0)),
            seg("3", p(100.0, 100.0), p(0.0, 100.0)),
            // ends 25 px short of the start: inside the 30 px tolerance
            seg("4", p(0.0, 100.0), p(0.0, 25.0)),
        ];
        assert!(detect_polygon(&segs, "4").is_some());
    }
}
