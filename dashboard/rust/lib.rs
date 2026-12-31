//! Browser application and its domain model share the same Rust implementation.
//! JSON records retain unknown fields so configuration exports are lossless.
#[cfg(target_arch = "wasm32")]
pub mod browser;
pub mod catalogs;
pub mod contracts;
#[cfg(not(target_arch = "wasm32"))]
pub mod development;
pub mod model;
mod release_controls;
pub mod render;
#[cfg(target_arch = "wasm32")]
mod theme_sweep;
pub mod updates;
#[cfg(target_arch = "wasm32")]
pub mod wasm_api;
