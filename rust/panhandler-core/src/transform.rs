//! Photo transforms, from `ZoomableImageV2`: pinch, pan and rotate, with the app's limits.
//!
//! The app allows scale 1–35, pans freely, and rotates. All three compose into one matrix:
//! the photo is drawn at `translate → scale → rotate`. Keeping the maths here means the web
//! build and any native front end agree on where a tap lands after a pinch.

use crate::geometry::PixelPoint;
use serde::Serialize;

pub const MIN_SCALE: f64 = 1.0;
pub const MAX_SCALE: f64 = 35.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Transform {
    pub scale: f64,
    pub translate_x: f64,
    pub translate_y: f64,
    /// Radians.
    pub rotation: f64,
}

impl Default for Transform {
    fn default() -> Self {
        Self { scale: 1.0, translate_x: 0.0, translate_y: 0.0, rotation: 0.0 }
    }
}

impl Transform {
    /// Applies a pinch delta, clamped to the app's range.
    pub fn pinched(self, gesture_scale: f64) -> Self {
        Self { scale: (self.scale * gesture_scale).clamp(MIN_SCALE, MAX_SCALE), ..self }
    }

    /// Applies a pan delta, in screen points.
    pub fn panned(self, dx: f64, dy: f64) -> Self {
        Self { translate_x: self.translate_x + dx, translate_y: self.translate_y + dy, ..self }
    }

    /// Applies a rotation delta, in radians.
    pub fn rotated(self, delta: f64) -> Self {
        Self { rotation: self.rotation + delta, ..self }
    }

    /// Screen point → original image point. The inverse of the draw transform.
    pub fn to_image(self, screen: PixelPoint) -> PixelPoint {
        // Undo translate, then scale, then rotate about the origin.
        let x = screen.x - self.translate_x;
        let y = screen.y - self.translate_y;
        let (sin, cos) = self.rotation.sin_cos();
        let rx = x * cos + y * sin;
        let ry = -x * sin + y * cos;
        PixelPoint { x: rx / self.scale, y: ry / self.scale }
    }

    /// Original image point → screen point.
    pub fn to_screen(self, image: PixelPoint) -> PixelPoint {
        let (sin, cos) = self.rotation.sin_cos();
        let sx = image.x * self.scale;
        let sy = image.y * self.scale;
        PixelPoint {
            x: sx * cos - sy * sin + self.translate_x,
            y: sx * sin + sy * cos + self.translate_y,
        }
    }

    /// Resets to fit.
    pub fn reset() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::PixelPoint;

    fn p(x: f64, y: f64) -> PixelPoint {
        PixelPoint { x, y }
    }

    #[test]
    fn scale_is_clamped_to_the_apps_range() {
        let t = Transform::default().pinched(100.0);
        assert_eq!(t.scale, MAX_SCALE);
        let t = Transform::default().pinched(0.01);
        assert_eq!(t.scale, MIN_SCALE);
    }

    #[test]
    fn a_pinch_then_pan_round_trips_a_point() {
        let t = Transform::default().pinched(2.5).panned(40.0, -25.0);
        let image = p(123.0, 456.0);
        let back = t.to_image(t.to_screen(image));
        assert!((back.x - image.x).abs() < 1e-9, "{}", back.x);
        assert!((back.y - image.y).abs() < 1e-9, "{}", back.y);
    }

    #[test]
    fn rotation_round_trips() {
        let t = Transform::default().pinched(3.0).panned(10.0, 10.0).rotated(0.7);
        let image = p(50.0, -80.0);
        let back = t.to_image(t.to_screen(image));
        assert!((back.x - image.x).abs() < 1e-9);
        assert!((back.y - image.y).abs() < 1e-9);
    }

    #[test]
    fn identity_leaves_a_point_alone() {
        let t = Transform::default();
        assert_eq!(t.to_image(p(10.0, 20.0)), p(10.0, 20.0));
    }

    #[test]
    fn zooming_in_moves_the_image_under_the_tap() {
        let t = Transform::default().pinched(2.0);
        // A point at image (100, 100) is now at screen (200, 200).
        assert_eq!(t.to_screen(p(100.0, 100.0)), p(200.0, 200.0));
        // And a tap at screen (200, 200) is image (100, 100).
        assert_eq!(t.to_image(p(200.0, 200.0)), p(100.0, 100.0));
    }
}
