#![forbid(unsafe_code)]

mod raster;
pub use raster::{CpuPainter, PaintError, PaintStats, MAX_SIDE};
#[cfg(feature = "desktop")]
pub mod desktop;
