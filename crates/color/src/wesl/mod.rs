//! WESL support
//!
//! This module (in Rust) contains [PACKAGE], which is the Nahara's Colorist WESL package that must be imported when
//! consuming WESL modules generated from this library.

use nahara_crablib_wesl::{wesl_module, wesl_package};
use wesl::package::StaticPackage;

/// Shared WESL package
///
/// The package may be included inside [wesl::CompileOptions::dependencies] or [wesl::resolver::PackageResolver]. This
/// package must be included when using WESL modules generated from Nahara's Colorist during runtime.
pub const PACKAGE: StaticPackage = wesl_package!(
    name: "nahara_colorist",
    root: wesl_module!("nahara_colorist" => "", {
        wesl_module!("intent" => include_str!("./intent.wesl")),
        wesl_module!("model" => include_str!("./model.wesl"))
    })
);
