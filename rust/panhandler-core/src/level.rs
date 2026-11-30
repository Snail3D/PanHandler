//! The camera level, from `CameraScreen`'s DeviceMotion handler.
//!
//! The app reads `beta` (forward/back tilt) and `gamma` (left/right tilt) from the motion
//! sensor, decides whether the phone is looking down at a table or at a wall, and moves a
//! bubble inside a circular track. The bubble's distance from centre drives a glow, so the
//! user knows when the photo is square-on.
//!
//! Ported so the web build behaves identically when the sensor is present, and so the
//! fallback (drag the bubble) uses the same maths.

use serde::Serialize;

/// The app's bubble travel, in points.
pub const MAX_BUBBLE_OFFSET: f64 = 48.0;
/// Tilt (degrees) that pushes the bubble all the way to the edge.
pub const BUBBLE_DEGREES_PER_EDGE: f64 = 15.0;
/// Within this distance of centre the crosshair glows.
pub const GLOW_RADIUS: f64 = 15.0;
/// Above this tilt the user gets a nudge.
pub const GUIDANCE_TILT: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Level {
    /// Bubble offset from centre, in points.
    pub bubble_x: f64,
    pub bubble_y: f64,
    /// Total tilt in degrees.
    pub tilt_degrees: f64,
    /// 0..1, peaking when the bubble is centred.
    pub glow: f64,
    /// True when the phone is looking down (horizontal), not at a wall.
    pub horizontal: bool,
    /// The nudge to show, if any.
    pub guidance: Option<&'static str>,
}

/// Reads a level from the device's tilt angles.
///
/// `beta` and `gamma` are the DeviceOrientation values in degrees, as the app reads them.
pub fn read_level(beta: f64, gamma: f64) -> Level {
    let abs_beta = beta.abs();
    let abs_gamma = gamma.abs();

    // Looking down at a table: both angles small. Looking at a wall: beta near 90.
    let horizontal = abs_beta < 45.0 && abs_gamma < 45.0;

    let tilt = if horizontal {
        (beta * beta + gamma * gamma).sqrt()
    } else {
        (abs_beta - 90.0).abs()
    };

    // Bubble travel: inverted on X (the app's choice), clamped to a circle.
    let mut x = -(gamma / BUBBLE_DEGREES_PER_EDGE) * MAX_BUBBLE_OFFSET;
    let mut y = (beta / BUBBLE_DEGREES_PER_EDGE) * MAX_BUBBLE_OFFSET;
    let distance = (x * x + y * y).sqrt();
    if distance > MAX_BUBBLE_OFFSET {
        let scale = MAX_BUBBLE_OFFSET / distance;
        x *= scale;
        y *= scale;
    }

    let from_centre = (x * x + y * y).sqrt();
    let glow = (1.0 - from_centre / GLOW_RADIUS).max(0.0);

    Level {
        bubble_x: x,
        bubble_y: y,
        tilt_degrees: tilt,
        glow,
        horizontal,
        guidance: guidance(beta, gamma, tilt, horizontal),
    }
}

/// The app's nudge strings, in its priority order.
fn guidance(beta: f64, gamma: f64, tilt: f64, horizontal: bool) -> Option<&'static str> {
    if tilt <= GUIDANCE_TILT {
        return None;
    }
    if horizontal {
        if beta > GUIDANCE_TILT {
            Some("Tilt backward")
        } else if beta < -GUIDANCE_TILT {
            Some("Tilt forward")
        } else if gamma > GUIDANCE_TILT {
            Some("Tilt left")
        } else if gamma < -GUIDANCE_TILT {
            Some("Tilt right")
        } else {
            None
        }
    } else if (beta.abs() - 90.0).abs() > GUIDANCE_TILT {
        Some(if beta > 0.0 { "Tilt forward" } else { "Tilt backward" })
    } else if gamma.abs() > GUIDANCE_TILT {
        Some(if gamma > 0.0 { "Turn left" } else { "Turn right" })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flat_phone_centres_the_bubble_and_glows() {
        let l = read_level(0.0, 0.0);
        assert_eq!((l.bubble_x, l.bubble_y), (0.0, 0.0));
        assert_eq!(l.tilt_degrees, 0.0);
        assert_eq!(l.glow, 1.0);
        assert!(l.horizontal);
        assert_eq!(l.guidance, None);
    }

    #[test]
    fn tilt_pushes_the_bubble_and_kills_the_glow() {
        let l = read_level(15.0, 0.0);
        assert!((l.bubble_y - 48.0).abs() < 1e-9, "{}", l.bubble_y);
        assert_eq!(l.glow, 0.0);
        assert_eq!(l.guidance, Some("Tilt backward"));
    }

    #[test]
    fn the_bubble_is_clamped_to_a_circle() {
        let l = read_level(90.0, 90.0);
        let r = (l.bubble_x * l.bubble_x + l.bubble_y * l.bubble_y).sqrt();
        assert!((r - MAX_BUBBLE_OFFSET).abs() < 1e-9, "{r}");
    }

    #[test]
    fn gamma_moves_the_bubble_left_and_right() {
        let right = read_level(0.0, 10.0);
        assert!(right.bubble_x < 0.0, "inverted, as in the app: {}", right.bubble_x);
        assert_eq!(right.guidance, Some("Tilt left"));
    }

    #[test]
    fn a_phone_facing_a_wall_is_not_horizontal() {
        let l = read_level(90.0, 0.0);
        assert!(!l.horizontal);
        assert_eq!(l.tilt_degrees, 0.0);
        assert_eq!(l.guidance, None);
    }

    #[test]
    fn small_tilt_gives_no_nudge() {
        let l = read_level(3.0, 2.0);
        assert_eq!(l.guidance, None);
        assert!(l.glow > 0.0);
    }
}
