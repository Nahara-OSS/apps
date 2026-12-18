//! Nahara's Colorist
//!
//! Color management and conversion module for desktop applications.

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
