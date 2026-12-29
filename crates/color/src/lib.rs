//! Nahara's Colorist
//!
//! Rust library for working with colors.
//!
//! # Intended usage
//!
//! The core use case for Colorist is converting colors to any color space (including common color spaces like sRGB and
//! Oklab, as well as custom color space loaded from JSON or ICC v4 profile), as well as performing color interpolation
//! in specific space.
//!
//! # Shader generation
//!
//! Colorist provides WESL (WebGPU Enhanced Shading Language) modules for doing basic color model conversion, as well as
//! support for generating WESL modules in runtime for cases where color space conversion need to be done on GPU, which
//! can be enabled with `wesl` feature. When consuming the generated module, the [wesl::PACKAGE] package must be
//! included during WESL to WGSL compilation.

pub(crate) mod internal;

pub mod builtin;
pub mod model;
pub mod profile;
pub mod trc;
pub mod utils;
#[cfg(feature = "wesl")]
pub mod wesl;

/// Third-party crates
pub mod third_party {
    #[cfg(feature = "wesl")]
    pub use wesl;
}
