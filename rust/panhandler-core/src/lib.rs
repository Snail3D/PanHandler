//! PanHandler core: coin table, coin auto-fit, the measurement engine, value formatting and
//! the SolidCraft bundle.
//!
//! The TypeScript app (`src/utils/`, `src/components/DimensionOverlay.tsx`) is the reference;
//! this crate is the same behaviour in Rust so the web app, the CLI and any native front end
//! share one implementation.

pub mod calibrate;
pub mod coins;
pub mod fit;
pub mod format;
pub mod geometry;
pub mod haptics;
pub mod level;
pub mod measure;
pub mod snap;
pub mod theme;
pub mod transform;
pub mod solidcraft;
