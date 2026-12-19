//! Built-in color profiles
//!
//! This module provides the following built-in color profiles:
//!
//! - [PcsXyz]
//! - [PcsLab]
//! - [Srgb]
//! - [Scrgb]
//! - [Oklab]

use std::num::NonZero;

use glam::Vec3;

use crate::{
    internal::{CHROMATIC_ADAPTATION_D65_D50, D50, OKLAB_M1, OKLAB_M2, SCRGB_TO_XYZ, SRGB_TRC},
    model::{lab2xyz, xyz2lab},
    profile::{ColorProfile, RenderingIntent},
};

/// Profile connecting space in tristimulus values
///
/// This is the color space that perform no conversion on values between media space and profile connecting space. The
/// media color model is XYZ, which is independent of device and white point.
#[derive(Debug, Clone, Copy, Default, Hash)]
pub struct PcsXyz;

impl ColorProfile for PcsXyz {
    #[inline]
    fn color_channels(&self) -> NonZero<usize> {
        // SAFETY: 3 is non-zero
        unsafe { NonZero::new_unchecked(3) }
    }

    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], a_to_b: f32, out: &mut [f32]) {
        assert_eq!(3, a.len());
        assert_eq!(3, b.len());
        assert_eq!(3, out.len());

        for ((a, b), out) in a.iter().zip(b).zip(out) {
            *out = *a + (*b - *a) * a_to_b;
        }
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], _: RenderingIntent) -> Vec3 {
        assert_eq!(3, media.len());
        Vec3::from_slice(media)
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], _: RenderingIntent) {
        assert_eq!(3, out.len());
        pcs.write_to_slice(out);
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn can_generate_wesl(&self) -> bool {
        true
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn generate_wesl(&self) -> Option<Box<dyn wesl::Resolver>> {
        use wesl::{resolver::VirtualResolver, syntax::ModulePath};

        let mut resolver = VirtualResolver::new();
        resolver.add_module(
            ModulePath::from_path("/"),
            stringify!(
                public alias Color = vec3f;

                public fn mixColor(a: Color, b: Color, a_to_b: f32) -> Color {
                    return mix(a, b, vec3f(a_to_b));
                }

                public fn toPcs(media: Color, intent: u32) -> vec3f {
                    return media;
                }

                public fn fromPcs(pcs: vec3f, intent: u32) -> vec3f {
                    return pcs;
                }
            )
            .into(),
        );
        Some(Box::new(resolver))
    }
}

/// Profile connecting space in Lab values with D50
///
/// This isthe color space that converts from XYZ values to Lab values, using D50 as reference white point.
#[derive(Debug, Clone, Copy, Default, Hash)]
pub struct PcsLab;

impl ColorProfile for PcsLab {
    #[inline]
    fn color_channels(&self) -> NonZero<usize> {
        // SAFETY: 3 is non-zero
        unsafe { NonZero::new_unchecked(3) }
    }

    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], a_to_b: f32, out: &mut [f32]) {
        assert_eq!(3, a.len());
        assert_eq!(3, b.len());
        assert_eq!(3, out.len());

        for ((a, b), out) in a.iter().zip(b).zip(out) {
            *out = *a + (*b - *a) * a_to_b;
        }
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], _: RenderingIntent) -> Vec3 {
        assert_eq!(3, media.len());
        lab2xyz(Vec3::from_slice(media), D50)
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], _: RenderingIntent) {
        assert_eq!(3, out.len());
        xyz2lab(pcs, D50).write_to_slice(out);
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn can_generate_wesl(&self) -> bool {
        true
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn generate_wesl(&self) -> Option<Box<dyn wesl::Resolver>> {
        use wesl::{resolver::VirtualResolver, syntax::ModulePath};

        let mut resolver = VirtualResolver::new();
        resolver.add_module(
            ModulePath::from_path("/constants"),
            format!("public const D50 = vec3f({}, {}, {});", D50.x, D50.y, D50.z).into(),
        );
        resolver.add_module(
            ModulePath::from_path("/"),
            stringify!(
                import nahara_colorist::model::{xyz2lab, lab2xyz};
                import self::constants::D50;

                public alias Color = vec3f;

                public fn mixColor(a: Color, b: Color, a_to_b: f32) -> Color {
                    return mix(a, b, vec3f(a_to_b));
                }

                public fn toPcs(media: Color, intent: u32) -> vec3f {
                    return lab2xyz(media, D50);
                }

                public fn fromPcs(pcs: vec3f, intent: u32) -> vec3f {
                    return xyz2lab(pcs, D50);
                }
            )
            .into(),
        );
        Some(Box::new(resolver))
    }
}

/// sRGB IEC 61966-2-1
///
/// RGB color space with D65 white point, primaries and piecewise tone response function as described in IEC 61966-2-1
/// standard. This is also the most common color space with compatibility with most applications.
#[derive(Debug, Clone, Copy, Default, Hash)]
pub struct Srgb;

impl ColorProfile for Srgb {
    #[inline]
    fn color_channels(&self) -> NonZero<usize> {
        // SAFETY: 3 is non-zero
        unsafe { NonZero::new_unchecked(3) }
    }

    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], a_to_b: f32, out: &mut [f32]) {
        assert_eq!(3, a.len());
        assert_eq!(3, b.len());
        assert_eq!(3, out.len());

        for ((a, b), out) in a.iter().zip(b).zip(out) {
            *out = *a + (*b - *a) * a_to_b;
        }
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(3, media.len());
        let srgb = Vec3::from_slice(media);
        Scrgb.to_pcs(&srgb.map(|x| SRGB_TRC.to_linear(x)).to_array(), intent)
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        assert_eq!(3, out.len());
        let mut aux = [0.0; 3];
        Scrgb.from_pcs(pcs, &mut aux, intent);
        Vec3::from_slice(&aux)
            .map(|y| SRGB_TRC.from_linear(y))
            .write_to_slice(out);
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn can_generate_wesl(&self) -> bool {
        true
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn generate_wesl(&self) -> Option<Box<dyn wesl::Resolver>> {
        use wesl::{
            resolver::{Router, VirtualResolver},
            syntax::ModulePath,
        };

        let mut router = Router::new();
        router.mount_resolver(ModulePath::from_path("/scrgb"), Scrgb.generate_wesl()?);

        let mut resolver = VirtualResolver::new();
        resolver.add_translation_unit(ModulePath::from_path("/trc"), SRGB_TRC.generate_wesl());
        resolver.add_module(
            ModulePath::from_path("/"),
            stringify!(
                import self::trc::{toLinearVec3f, fromLinearVec3f};

                public alias Color = vec3f;

                public fn mixColor(a: Color, b: Color, a_to_b: f32) -> Color {
                    return mix(a, b, vec3f(a_to_b));
                }

                public fn toPcs(media: Color, intent: u32) -> vec3f {
                    return self::scrgb::toPcs(toLinearVec3f(media), intent);
                }

                public fn fromPcs(pcs: vec3f, intent: u32) -> vec3f {
                    return fromLinearVec3f(self::scrgb::fromPcs(pcs, intent));
                }
            )
            .into(),
        );

        router.mount_resolver(ModulePath::from_path("/"), resolver);
        Some(Box::new(router))
    }
}

/// scRGB IEC 61966-2-2
///
/// A linear TRC and unbounded alternative to [Srgb]. White point and primaries are the same as [Srgb], but with linear
/// tone response curve and unbounded color channel values (allowing channel values to go outside 0.00 - 1.00 range).
#[derive(Debug, Clone, Copy, Default, Hash)]
pub struct Scrgb;

impl ColorProfile for Scrgb {
    #[inline]
    fn color_channels(&self) -> NonZero<usize> {
        // SAFETY: 3 is non-zero
        unsafe { NonZero::new_unchecked(3) }
    }

    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], a_to_b: f32, out: &mut [f32]) {
        assert_eq!(3, a.len());
        assert_eq!(3, b.len());
        assert_eq!(3, out.len());

        for ((a, b), out) in a.iter().zip(b).zip(out) {
            *out = *a + (*b - *a) * a_to_b;
        }
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(3, media.len());
        let xyz = SCRGB_TO_XYZ * Vec3::from_slice(media);
        match intent {
            RenderingIntent::Absolute => xyz,
            _ => CHROMATIC_ADAPTATION_D65_D50 * xyz,
        }
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        assert_eq!(3, out.len());
        let xyz = match intent {
            RenderingIntent::Absolute => pcs,
            _ => CHROMATIC_ADAPTATION_D65_D50.inverse() * pcs,
        };
        let rgb = SCRGB_TO_XYZ.inverse() * xyz;
        rgb.write_to_slice(out);
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn can_generate_wesl(&self) -> bool {
        true
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn generate_wesl(&self) -> Option<Box<dyn wesl::Resolver>> {
        use wesl::{resolver::VirtualResolver, syntax::ModulePath};

        let d65_to_d50 = CHROMATIC_ADAPTATION_D65_D50;
        let d50_to_d65 = d65_to_d50.inverse();
        let scrgb_to_xyz = SCRGB_TO_XYZ;
        let xyz_to_scrgb = scrgb_to_xyz.inverse();

        macro_rules! vector {
            ($vec:expr) => {
                format!("vec3f({}, {}, {})", $vec.x, $vec.y, $vec.z)
            };
        }

        macro_rules! matrix {
            ($mat:expr) => {
                format!(
                    "mat3x3f({}, {}, {})",
                    vector!($mat.x_axis),
                    vector!($mat.y_axis),
                    vector!($mat.z_axis)
                )
            };
        }

        let mut resolver = VirtualResolver::new();
        resolver.add_module(
            ModulePath::from_path("/constants"),
            format!(
                "
                public const SCRGB_TO_XYZ: mat3x3f = {};
                public const XYZ_TO_SCRGB: mat3x3f = {};
                public const CHAD_D65_TO_D50: mat3x3f = {};
                public const CHAD_D50_TO_D65: mat3x3f = {};
                ",
                matrix!(scrgb_to_xyz),
                matrix!(xyz_to_scrgb),
                matrix!(d65_to_d50),
                matrix!(d50_to_d65)
            )
            .into(),
        );
        resolver.add_module(
            ModulePath::from_path("/"),
            stringify!(
                import nahara_colorist::intent::RELATIVE;
                import self::trc::{toLinearVec3f, fromLinearVec3f};
                import self::constants::{SCRGB_TO_XYZ, XYZ_TO_SCRGB, CHAD_D65_TO_D50, CHAD_D50_TO_D65};

                public alias Color = vec3f;

                public fn mixColor(a: Color, b: Color, a_to_b: f32) -> Color {
                    return mix(a, b, vec3f(a_to_b));
                }

                public fn toPcs(media: Color, intent: u32) -> vec3f {
                    let xyz_d65 = SCRGB_TO_XYZ * media;
                    let xyz_pcs = select(xyz_d65, CHAD_D65_TO_D50 * xyz_d65, intent == RELATIVE);
                    return xyz_pcs;
                }

                public fn fromPcs(pcs: vec3f, intent: u32) -> vec3f {
                    let xyz_d65 = select(pcs, CHAD_D50_TO_D65 * pcs, intent == RELATIVE);
                    return XYZ_TO_SCRGB * xyz_d65;
                }
            )
            .into(),
        );
        Some(Box::new(resolver))
    }
}

/// Oklab
///
/// A perceptually uniform color space for mixing colors.
///
/// More details about Oklab can be found at <https://bottosson.github.io/posts/oklab>.
#[derive(Debug, Clone, Copy, Default, Hash)]
pub struct Oklab;

impl ColorProfile for Oklab {
    #[inline]
    fn color_channels(&self) -> NonZero<usize> {
        // SAFETY: 3 is non-zero
        unsafe { NonZero::new_unchecked(3) }
    }

    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], a_to_b: f32, out: &mut [f32]) {
        assert_eq!(3, a.len());
        assert_eq!(3, b.len());
        assert_eq!(3, out.len());

        for ((a, b), out) in a.iter().zip(b).zip(out) {
            *out = *a + (*b - *a) * a_to_b;
        }
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(3, media.len());
        let lab = Vec3::from_slice(media);
        let lms = OKLAB_M2.inverse() * lab;
        let lms = lms.signum() * lms.abs().powf(3.0);
        let xyz = OKLAB_M1.inverse() * lms;
        match intent {
            RenderingIntent::Absolute => xyz,
            _ => CHROMATIC_ADAPTATION_D65_D50 * xyz,
        }
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        let xyz = match intent {
            RenderingIntent::Absolute => pcs,
            _ => CHROMATIC_ADAPTATION_D65_D50.inverse() * pcs,
        };
        let lms = OKLAB_M1 * xyz;
        let lms = lms.map(|x| x.cbrt());
        let lab = OKLAB_M2 * lms;
        lab.write_to_slice(out);
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn can_generate_wesl(&self) -> bool {
        true
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn generate_wesl(&self) -> Option<Box<dyn wesl::Resolver>> {
        use wesl::{resolver::VirtualResolver, syntax::ModulePath};

        let m1 = OKLAB_M1;
        let m2 = OKLAB_M2;
        let m1_inverse = m1.inverse();
        let m2_inverse = m2.inverse();
        let d65_to_d50 = CHROMATIC_ADAPTATION_D65_D50;
        let d50_to_d65 = d65_to_d50.inverse();

        macro_rules! vector {
            ($vec:expr) => {
                format!("vec3f({}, {}, {})", $vec.x, $vec.y, $vec.z)
            };
        }

        macro_rules! matrix {
            ($mat:expr) => {
                format!(
                    "mat3x3f({}, {}, {})",
                    vector!($mat.x_axis),
                    vector!($mat.y_axis),
                    vector!($mat.z_axis)
                )
            };
        }

        let mut resolver = VirtualResolver::new();
        resolver.add_module(
            ModulePath::from_path("/constants"),
            format!(
                "
                public const M1: mat3x3f = {};
                public const M2: mat3x3f = {};
                public const M1_INV: mat3x3f = {};
                public const M2_INV: mat3x3f = {};
                public const CHAD_D65_TO_D50: mat3x3f = {};
                public const CHAD_D50_TO_D65: mat3x3f = {};
                ",
                matrix!(m1),
                matrix!(m2),
                matrix!(m1_inverse),
                matrix!(m2_inverse),
                matrix!(d65_to_d50),
                matrix!(d50_to_d65)
            )
            .into(),
        );
        resolver.add_module(
            ModulePath::from_path("/"),
            stringify!(
                import nahara_colorist::intent::RELATIVE;
                import self::constants::{M1, M2, M1_INV, M2_INV, CHAD_D65_TO_D50, CHAD_D50_TO_D65};

                public alias Color = vec3f;

                public fn mixColor(a: Color, b: Color, a_to_b: f32) -> Color {
                    return mix(a, b, vec3f(a_to_b));
                }

                public fn toPcs(media: Color, intent: u32) -> vec3f {
                    let llms = M2_INV * media;
                    let lms = sign(llms) * pow(abs(llms), vec3f(3.0));
                    let xyz_d65 = M1_INV * lms;
                    let xyz_pcs = select(xyz_d65, CHAD_D65_TO_D50 * xyz_d65, intent == RELATIVE);
                    return xyz_pcs;
                }

                public fn fromPcs(pcs: vec3f, intent: u32) -> vec3f {
                    let xyz_d65 = select(pcs, CHAD_D50_TO_D65 * pcs, intent == RELATIVE);
                    let lms = M1 * xyz_d65;
                    let llms = sign(lms) * pow(abs(lms), vec3f(1.0 / 3.0));
                    return M2 * llms;
                }
            )
            .into(),
        );
        Some(Box::new(resolver))
    }
}
