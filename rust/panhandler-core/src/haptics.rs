//! Haptic patterns, from `DimensionOverlay.playModeHaptic`.
//!
//! The app gives each tool its own little burst — Sonic Spin Dash for distance, Hadouken for
//! angle, Pac-Man for circle, Tetris for box, Mario Paint for freehand. A phone buzzes; the
//! browser's Vibration API is the closest equivalent, so the pattern is expressed as a
//! timed list that a web front end can replay.

use crate::geometry::MeasurementMode;
use serde::Serialize;

/// One buzz: how long to vibrate, then how long to wait before the next.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Buzz {
    pub vibrate_ms: u32,
    pub wait_ms: u32,
}

/// The app's three strengths, mapped to a duration.
const LIGHT: u32 = 8;
const MEDIUM: u32 = 16;
const HEAVY: u32 = 28;

/// The pattern for switching to a tool.
pub fn mode_pattern(mode: MeasurementMode) -> &'static [Buzz] {
    match mode {
        // Sonic Spin Dash: quick ascending buzz.
        MeasurementMode::Distance => &[
            Buzz { vibrate_ms: MEDIUM, wait_ms: 40 },
            Buzz { vibrate_ms: HEAVY, wait_ms: 40 },
            Buzz { vibrate_ms: HEAVY, wait_ms: 0 },
        ],
        // Hadouken: charge then release.
        MeasurementMode::Angle => &[
            Buzz { vibrate_ms: HEAVY, wait_ms: 100 },
            Buzz { vibrate_ms: HEAVY, wait_ms: 20 },
            Buzz { vibrate_ms: MEDIUM, wait_ms: 0 },
        ],
        // Pac-Man wakka: quick oscillating.
        MeasurementMode::Circle => &[
            Buzz { vibrate_ms: MEDIUM, wait_ms: 60 },
            Buzz { vibrate_ms: HEAVY, wait_ms: 60 },
            Buzz { vibrate_ms: MEDIUM, wait_ms: 0 },
        ],
        // Tetris rotate: solid mechanical click.
        MeasurementMode::Rectangle => &[
            Buzz { vibrate_ms: HEAVY, wait_ms: 50 },
            Buzz { vibrate_ms: MEDIUM, wait_ms: 50 },
            Buzz { vibrate_ms: HEAVY, wait_ms: 0 },
        ],
        // Mario Paint: creative bounce.
        MeasurementMode::Freehand => &[
            Buzz { vibrate_ms: MEDIUM, wait_ms: 70 },
            Buzz { vibrate_ms: HEAVY, wait_ms: 70 },
            Buzz { vibrate_ms: MEDIUM, wait_ms: 70 },
            Buzz { vibrate_ms: HEAVY, wait_ms: 0 },
        ],
        // Polygon: the app reuses the rectangle feel.
        MeasurementMode::Polygon => mode_pattern(MeasurementMode::Rectangle),
    }
}

/// The Vibration API's flat `[on, off, on, off, …]` form.
pub fn as_vibration(pattern: &[Buzz]) -> Vec<u32> {
    let mut out = Vec::with_capacity(pattern.len() * 2);
    for b in pattern {
        out.push(b.vibrate_ms);
        if b.wait_ms > 0 {
            out.push(b.wait_ms);
        }
    }
    out
}

/// A success buzz, for a completed measurement or a good calibration.
pub fn success() -> &'static [Buzz] {
    &[Buzz { vibrate_ms: MEDIUM, wait_ms: 60 }, Buzz { vibrate_ms: HEAVY, wait_ms: 0 }]
}

/// A warning buzz.
pub fn warning() -> &'static [Buzz] {
    &[Buzz { vibrate_ms: HEAVY, wait_ms: 120 }, Buzz { vibrate_ms: HEAVY, wait_ms: 0 }]
}

/// The calibration "lock in" flourish: the app's Zelda item-get, da-na-na-NAAAA.
pub fn lock_in() -> &'static [Buzz] {
    &[
        Buzz { vibrate_ms: MEDIUM, wait_ms: 100 },
        Buzz { vibrate_ms: MEDIUM, wait_ms: 100 },
        Buzz { vibrate_ms: HEAVY, wait_ms: 100 },
        Buzz { vibrate_ms: HEAVY, wait_ms: 0 },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_tool_has_its_own_burst() {
        for m in [
            MeasurementMode::Distance,
            MeasurementMode::Angle,
            MeasurementMode::Circle,
            MeasurementMode::Rectangle,
            MeasurementMode::Freehand,
        ] {
            assert!(!mode_pattern(m).is_empty(), "{m:?}");
        }
    }

    #[test]
    fn patterns_differ_between_tools() {
        assert_ne!(mode_pattern(MeasurementMode::Circle), mode_pattern(MeasurementMode::Angle));
        assert_ne!(mode_pattern(MeasurementMode::Distance), mode_pattern(MeasurementMode::Freehand));
    }

    #[test]
    fn vibration_form_drops_a_trailing_zero_wait() {
        let v = as_vibration(&[Buzz { vibrate_ms: 10, wait_ms: 0 }]);
        assert_eq!(v, vec![10]);
        let v = as_vibration(&[Buzz { vibrate_ms: 10, wait_ms: 20 }]);
        assert_eq!(v, vec![10, 20]);
    }

    #[test]
    fn the_lock_in_flourish_ends_on_a_long_buzz() {
        let p = lock_in();
        assert_eq!(p.last().unwrap().vibrate_ms, HEAVY);
        assert_eq!(p.len(), 4);
    }
}
