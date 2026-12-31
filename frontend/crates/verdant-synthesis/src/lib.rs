/// Raise this when the same request yields different audio. It is part of the engine version in
/// the render cache key, so a build never plays back what an earlier one rendered differently.
pub const ACOUSTIC_REVISION: u32 = 2;

pub mod core;
pub mod model;
pub mod parameters;
pub mod dsp;
pub mod options;
pub mod signal;
mod graph;
pub use graph::onnxruntime_available;
pub mod voice;
pub mod output;
pub use core::*;
