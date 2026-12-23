//! A spectral ray tracer in the plane: the light of the website, one wavelength per component.

mod boxes;
pub mod color;
pub mod numbers;
pub mod optics;
pub mod scene;
pub mod trace;
pub mod vector;

#[cfg(target_arch = "wasm32")]
mod exports;
