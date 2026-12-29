/// Macro that produce [wesl::package::StaticPackage]
///
/// This macro can be used to manually produce static package, instead of having to use WESL package builder inside
/// build script.
#[macro_export]
macro_rules! wesl_package {
    (
        name: $name:expr,
        dependencies: [$($dep:expr),*],
        root: $root:expr
    ) => {
        wesl::package::StaticPackage {
            crate_name: $name,
            dependencies: &[$(&$dep),*],
            root: &$root
        }
    };

    (
        name: $name:expr,
        root: $root:expr
    ) => {
        wesl::package::StaticPackage {
            crate_name: $name,
            dependencies: &[],
            root: &$root
        }
    };
}

/// Macro that produce [wesl::package::StaticPackageModule]
#[macro_export]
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

/// Macro that produce [wesl::syntax::ModulePath]
#[macro_export]
macro_rules! wesl_module_path {
    (package$(::$segment:ident)*) => {
        wesl::syntax::ModulePath {
            origin: wesl::syntax::PathOrigin::Absolute,
            components: vec![$(stringify!($segment).into()),*],
        }
    };

    (self$(::$segment:ident)*) => {
        wesl::syntax::ModulePath {
            origin: wesl::syntax::PathOrigin::Relative(0),
            components: vec![$(stringify!($segment).into()),*],
        }
    };

    (super$(::$segment:ident)*) => {
        wesl::syntax::ModulePath {
            origin: wesl::syntax::PathOrigin::Relative(1),
            components: vec![$(stringify!($segment).into()),*],
        }
    };

    (super($n:expr)$(::$segment:ident)*) => {
        wesl::syntax::ModulePath {
            origin: wesl::syntax::PathOrigin::Relative($n),
            components: vec![$(stringify!($segment).into()),*],
        }
    };

    ($pkg:ident$(::$segment:ident)*) => {
        wesl::syntax::ModulePath {
            origin: wesl::syntax::PathOrigin::Package(stringify!($pkg).into()),
            components: vec![$(stringify!($segment).into()),*],
        }
    };
}
