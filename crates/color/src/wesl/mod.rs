//! WESL support
//!
//! This module (in Rust) contains [PACKAGE], which is the Nahara's Colorist WESL package that must be imported when
//! consuming WESL modules generated from this library.

use wesl::package::StaticPackage;

macro_rules! wesl_package {
    (name: $name:expr, dependencies: [$($dep:expr),*], root: $root:expr) => {
        wesl::package::StaticPackage {
            crate_name: $name,
            dependencies: &[$(&$dep),*],
            root: &$root
        }
    };
}

macro_rules! wesl_module {
    ($name:expr => $src:expr, { $($submodule:expr),* }) => {
        wesl::package::StaticPackageModule {
            name: $name,
            source: $src,
            submodules: &[$(&$submodule),*],
        }
    };

    ($name:expr => $src:expr) => {
        wesl::package::StaticPackageModule {
            name: $name,
            source: $src,
            submodules: &[],
        }
    };
}

/// Shared WESL package
///
/// The package may be included inside [wesl::CompileOptions::dependencies] or [wesl::resolver::PackageResolver]. This
/// package must be included when using WESL modules generated from Nahara's Colorist during runtime.
pub const PACKAGE: StaticPackage = wesl_package!(
    name: "nahara_colorist",
    dependencies: [],
    root: wesl_module!("nahara_colorist" => "", {
        wesl_module!("intent" => include_str!("./intent.wesl")),
        wesl_module!("model" => include_str!("./model.wesl"))
    })
);
