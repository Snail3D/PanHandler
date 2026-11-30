//! PanHandler core: coin table, coin auto-fit, measurement maths and the SolidCraft bundle.
//!
//! The TypeScript app (`src/utils/`) is the reference implementation; this crate is the same
//! behaviour in Rust so a CLI, a wasm build or a native front end can share it.

pub mod coins;
pub mod fit;
pub mod geometry;
pub mod solidcraft;
