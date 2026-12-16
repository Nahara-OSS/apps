//! Built-in color profiles
//!
//! This module provides the following built-in color profiles:
//!
//! - [PcsXyz]
//! - [Srgb]
//! - [Scrgb]
//! - [Oklab]

use std::num::NonZero;

use glam::Vec3;

use crate::{
    internal::{CHROMATIC_ADAPTATION_D65_D50, OKLAB_M1, OKLAB_M2, SCRGB_TO_XYZ, SRGB_TRC},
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
        assert_eq!(a.len(), 3, "Input A length must be 3");
        assert_eq!(b.len(), 3, "Input B length must be 3");
        assert_eq!(out.len(), 3, "Output length must be 3");
        self.mix_color_3ch(Vec3::from_slice(a), Vec3::from_slice(b), a_to_b)
            .write_to_slice(out);
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(media.len(), 3, "Input array length must be 3");
        self.to_pcs_3ch(Vec3::from_slice(media), intent)
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        assert_eq!(out.len(), 3, "Output array length must be 3");
        self.from_pcs_3ch(pcs, intent).write_to_slice(out);
    }

    #[inline]
    fn mix_color_3ch(&self, a: Vec3, b: Vec3, a_to_b: f32) -> Vec3 {
        Vec3::lerp(a, b, a_to_b)
    }

    #[inline]
    fn to_pcs_3ch(&self, media: Vec3, _: RenderingIntent) -> Vec3 {
        media
    }

    #[inline]
    fn from_pcs_3ch(&self, pcs: Vec3, _: RenderingIntent) -> Vec3 {
        pcs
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
        assert_eq!(a.len(), 3, "Input A length must be 3");
        assert_eq!(b.len(), 3, "Input B length must be 3");
        assert_eq!(out.len(), 3, "Output length must be 3");
        self.mix_color_3ch(Vec3::from_slice(a), Vec3::from_slice(b), a_to_b)
            .write_to_slice(out);
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(media.len(), 3, "Input array length must be 3");
        self.to_pcs_3ch(Vec3::from_slice(media), intent)
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        assert_eq!(out.len(), 3, "Output array length must be 3");
        self.from_pcs_3ch(pcs, intent).write_to_slice(out);
    }

    #[inline]
    fn mix_color_3ch(&self, a: Vec3, b: Vec3, a_to_b: f32) -> Vec3 {
        Vec3::lerp(a, b, a_to_b)
    }

    #[inline]
    fn to_pcs_3ch(&self, rgb: Vec3, intent: RenderingIntent) -> Vec3 {
        Scrgb.to_pcs_3ch(rgb.map(|x| SRGB_TRC.to_linear(x)), intent)
    }

    #[inline]
    fn from_pcs_3ch(&self, pcs: Vec3, intent: RenderingIntent) -> Vec3 {
        Scrgb
            .from_pcs_3ch(pcs, intent)
            .map(|y| SRGB_TRC.from_linear(y))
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
        assert_eq!(a.len(), 3, "Input A length must be 3");
        assert_eq!(b.len(), 3, "Input B length must be 3");
        assert_eq!(out.len(), 3, "Output length must be 3");
        self.mix_color_3ch(Vec3::from_slice(a), Vec3::from_slice(b), a_to_b)
            .write_to_slice(out);
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(media.len(), 3, "Input array length must be 3");
        self.to_pcs_3ch(Vec3::from_slice(media), intent)
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        assert_eq!(out.len(), 3, "Output array length must be 3");
        self.from_pcs_3ch(pcs, intent).write_to_slice(out);
    }

    #[inline]
    fn mix_color_3ch(&self, a: Vec3, b: Vec3, a_to_b: f32) -> Vec3 {
        Vec3::lerp(a, b, a_to_b)
    }

    #[inline]
    fn to_pcs_3ch(&self, rgb: Vec3, intent: RenderingIntent) -> Vec3 {
        let xyz = SCRGB_TO_XYZ * rgb;
        match intent {
            RenderingIntent::Absolute => xyz,
            _ => CHROMATIC_ADAPTATION_D65_D50 * xyz,
        }
    }

    #[inline]
    fn from_pcs_3ch(&self, pcs: Vec3, intent: RenderingIntent) -> Vec3 {
        let xyz = match intent {
            RenderingIntent::Absolute => pcs,
            _ => CHROMATIC_ADAPTATION_D65_D50.inverse() * pcs,
        };
        let rgb = SCRGB_TO_XYZ.inverse() * xyz;
        rgb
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
        assert_eq!(a.len(), 3, "Input A length must be 3");
        assert_eq!(b.len(), 3, "Input B length must be 3");
        assert_eq!(out.len(), 3, "Output length must be 3");
        self.mix_color_3ch(Vec3::from_slice(a), Vec3::from_slice(b), a_to_b)
            .write_to_slice(out);
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(media.len(), 3, "Input array length must be 3");
        self.to_pcs_3ch(Vec3::from_slice(media), intent)
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        assert_eq!(out.len(), 3, "Output array length must be 3");
        self.from_pcs_3ch(pcs, intent).write_to_slice(out);
    }

    #[inline]
    fn mix_color_3ch(&self, a: Vec3, b: Vec3, a_to_b: f32) -> Vec3 {
        Vec3::lerp(a, b, a_to_b)
    }

    #[inline]
    fn to_pcs_3ch(&self, lab: Vec3, intent: RenderingIntent) -> Vec3 {
        let lms = OKLAB_M2.inverse() * lab;
        let lms = lms.powf(3.0);
        let xyz = OKLAB_M1.inverse() * lms;
        match intent {
            RenderingIntent::Absolute => xyz,
            _ => CHROMATIC_ADAPTATION_D65_D50 * xyz,
        }
    }

    #[inline]
    fn from_pcs_3ch(&self, pcs: Vec3, intent: RenderingIntent) -> Vec3 {
        let xyz = match intent {
            RenderingIntent::Absolute => pcs,
            _ => CHROMATIC_ADAPTATION_D65_D50.inverse() * pcs,
        };
        let lms = OKLAB_M1 * xyz;
        let lms = lms.map(|x| x.cbrt());
        let lab = OKLAB_M2 * lms;
        lab
    }
}
