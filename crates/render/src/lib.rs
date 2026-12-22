//! RG's presentation logic and WebGPU renderer. This crate consumes recipient views.
mod camera;
mod frame_graph;
mod gpu;
pub mod lighting;
mod readback;
mod scene;
mod surface;

pub use camera::*;
pub use frame_graph::*;
pub use gpu::*;
pub use readback::*;
pub use scene::*;
pub use surface::*;

#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    #[error("invalid render input: {0}")]
    Invalid(&'static str),
    #[error("required resource is missing: {0}")]
    Missing(String),
    #[error("no compatible graphics adapter")]
    Adapter,
    #[error("graphics device could not be created: {0}")]
    Device(String),
    #[error("graphics device was lost")]
    DeviceLost,
    #[error("graphics surface: {0}")]
    Surface(String),
}
