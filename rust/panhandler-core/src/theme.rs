//! Session colour themes, from `CameraScreen.COLOR_PAIRS`.
//!
//! The app re-rolls a theme every time the user returns to the camera, and carries it through
//! calibration and measurement. Three roles: the crosshair (reference lines), the bubble
//! (level indicator) and the shutter (the action button).

use serde::Serialize;

/// A colour and the glow the app pairs with it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Tint {
    pub main: &'static str,
    pub glow: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SessionTheme {
    pub crosshair: Tint,
    pub bubble: Tint,
    pub shutter: Tint,
}

/// The app's seven themes, verbatim.
pub const THEMES: &[SessionTheme] = &[
    SessionTheme {
        crosshair: Tint { main: "#3B82F6", glow: "#60A5FA" },
        bubble: Tint { main: "#F59E0B", glow: "#FBBF24" },
        shutter: Tint { main: "#EC4899", glow: "#F472B6" },
    },
    SessionTheme {
        crosshair: Tint { main: "#8B5CF6", glow: "#A78BFA" },
        bubble: Tint { main: "#10B981", glow: "#34D399" },
        shutter: Tint { main: "#F97316", glow: "#FB923C" },
    },
    SessionTheme {
        crosshair: Tint { main: "#EC4899", glow: "#F472B6" },
        bubble: Tint { main: "#06B6D4", glow: "#22D3EE" },
        shutter: Tint { main: "#84CC16", glow: "#A3E635" },
    },
    SessionTheme {
        crosshair: Tint { main: "#EF4444", glow: "#F87171" },
        bubble: Tint { main: "#3B82F6", glow: "#60A5FA" },
        shutter: Tint { main: "#10B981", glow: "#34D399" },
    },
    SessionTheme {
        crosshair: Tint { main: "#10B981", glow: "#34D399" },
        bubble: Tint { main: "#8B5CF6", glow: "#A78BFA" },
        shutter: Tint { main: "#F59E0B", glow: "#FBBF24" },
    },
    SessionTheme {
        crosshair: Tint { main: "#F59E0B", glow: "#FBBF24" },
        bubble: Tint { main: "#EC4899", glow: "#F472B6" },
        shutter: Tint { main: "#06B6D4", glow: "#22D3EE" },
    },
    SessionTheme {
        crosshair: Tint { main: "#06B6D4", glow: "#22D3EE" },
        bubble: Tint { main: "#EF4444", glow: "#F87171" },
        shutter: Tint { main: "#84CC16", glow: "#A3E635" },
    },
];

/// A theme by index, wrapping. The app picks one at random per session; a caller that wants
/// repeatability (tests, screenshots) passes a fixed index.
pub fn theme(index: usize) -> SessionTheme {
    THEMES[index % THEMES.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_theme_matches_the_app() {
        let t = theme(0);
        assert_eq!(t.crosshair.main, "#3B82F6");
        assert_eq!(t.bubble.main, "#F59E0B");
        assert_eq!(t.shutter.main, "#EC4899");
    }

    #[test]
    fn themes_wrap() {
        assert_eq!(theme(7), theme(0));
        assert_eq!(theme(9), theme(2));
    }

    #[test]
    fn every_theme_has_three_distinct_roles() {
        for t in THEMES {
            assert_ne!(t.crosshair.main, t.bubble.main);
            assert_ne!(t.crosshair.main, t.shutter.main);
        }
    }
}
