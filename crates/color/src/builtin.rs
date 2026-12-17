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
        let lms = lms.powf(3.0);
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
}
