//! Built-in color profiles

use std::num::NonZero;

use glam::{Mat3, Vec3, vec3};

use crate::{
    internal::CHROMATIC_ADAPTATION_D65_D50,
    profile::{ColorProfile, RenderingIntent},
    trc::TransferFn,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Srgb {
    /// sRGB with traditional piecewise transfer function
    Normal,

    /// Linear version of sRGB
    Linear,
}

impl Srgb {
    /// Transfer function for non-linear sRGB
    pub const TRC: TransferFn = TransferFn::Type3 {
        g: 2.4,
        a: 1.0 / 1.055,
        b: 0.055 / 1.055,
        c: 1.0 / 12.92,
        d: 0.04045,
    };

    /// Matrix that converts from linear sRGB to XYZ
    pub const LINEAR_TO_XYZ: Mat3 = Mat3 {
        x_axis: vec3(0.4124564, 0.2126729, 0.0193339),
        y_axis: vec3(0.3575761, 0.7151522, 0.1191920),
        z_axis: vec3(0.1804375, 0.0721750, 0.9503041),
    };
}

impl ColorProfile for Srgb {
    #[inline]
    fn color_channels(&self) -> NonZero<usize> {
        // SAFETY: 3 is non-zero
        unsafe { NonZero::new_unchecked(3) }
    }

    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], ratio: f32, out: &mut [f32]) {
        assert_eq!(a.len(), 3, "Input array A must have exactly 3 elements");
        assert_eq!(b.len(), 3, "Input array B must have exactly 3 elements");
        assert_eq!(out.len(), 3, "Output array must have exactly 3 elements");

        for ((out, a), b) in out.iter_mut().zip(a).zip(b) {
            *out = a * (1.0 - ratio) + b * ratio;
        }
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(media.len(), 3, "Input array must have exactly 3 elements");
        self.to_pcs_3ch(Vec3::from_slice(media), intent)
    }

    fn to_pcs_3ch(&self, rgb: Vec3, intent: RenderingIntent) -> Vec3 {
        let rgb = match self {
            Self::Normal => rgb.map(|x| Self::TRC.to_linear(x)),
            Self::Linear => rgb,
        };
        let pcs = match intent {
            RenderingIntent::Absolute => Self::LINEAR_TO_XYZ * rgb,
            _ => CHROMATIC_ADAPTATION_D65_D50 * Self::LINEAR_TO_XYZ * rgb,
        };
        pcs
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        assert_eq!(out.len(), 3, "Output array must have exactly 3 elements");
        out[0..3].copy_from_slice(&self.from_pcs_3ch(pcs, intent).to_array());
    }

    fn from_pcs_3ch(&self, pcs: Vec3, intent: RenderingIntent) -> Vec3 {
        let rgb = match intent {
            RenderingIntent::Absolute => Self::LINEAR_TO_XYZ.inverse() * pcs,
            _ => Self::LINEAR_TO_XYZ.inverse() * CHROMATIC_ADAPTATION_D65_D50.inverse() * pcs,
        };
        let rgb = match self {
            Self::Normal => rgb.map(|y| Self::TRC.from_linear(y)),
            Self::Linear => rgb,
        };
        rgb
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Oklab;

impl Oklab {
    pub const M1: Mat3 = Mat3 {
        x_axis: vec3(0.8189330101, 0.0329845436, 0.0482003018),
        y_axis: vec3(0.3618667424, 0.9293118715, 0.2643662691),
        z_axis: vec3(-0.1288597137, 0.0361456387, 0.6338517070),
    };

    pub const M2: Mat3 = Mat3 {
        x_axis: vec3(0.2104542553, 1.9779984951, 0.0259040371),
        y_axis: vec3(0.7936177850, -2.4285922050, 0.7827717662),
        z_axis: vec3(-0.0040720468, 0.4505937099, -0.8086757660),
    };
}

impl ColorProfile for Oklab {
    #[inline]
    fn color_channels(&self) -> NonZero<usize> {
        // SAFETY: 3 is non-zero
        unsafe { NonZero::new_unchecked(3) }
    }

    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], ratio: f32, out: &mut [f32]) {
        assert_eq!(a.len(), 3, "Input array A must have exactly 3 elements");
        assert_eq!(b.len(), 3, "Input array B must have exactly 3 elements");
        assert_eq!(out.len(), 3, "Output array must have exactly 3 elements");

        for ((out, a), b) in out.iter_mut().zip(a).zip(b) {
            *out = a * (1.0 - ratio) + b * ratio;
        }
    }

    #[inline]
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3 {
        assert_eq!(media.len(), 3, "Input array must have exactly 3 elements");
        self.to_pcs_3ch(Vec3::from_slice(media), intent)
    }

    fn to_pcs_3ch(&self, lab: Vec3, intent: RenderingIntent) -> Vec3 {
        let lms = Self::M2.inverse() * lab;
        let lms = lms.map(|y| y.cbrt());
        let xyz = Self::M1.inverse() * lms;
        let pcs = match intent {
            RenderingIntent::Absolute => xyz,
            _ => CHROMATIC_ADAPTATION_D65_D50 * xyz,
        };
        pcs
    }

    #[inline]
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent) {
        assert_eq!(out.len(), 3, "Output array must have exactly 3 elements");
        out[0..3].copy_from_slice(&self.from_pcs_3ch(pcs, intent).to_array());
    }

    fn from_pcs_3ch(&self, pcs: Vec3, intent: RenderingIntent) -> Vec3 {
        let xyz = match intent {
            RenderingIntent::Absolute => pcs,
            _ => CHROMATIC_ADAPTATION_D65_D50.inverse() * pcs,
        };
        let lms = Self::M1 * xyz;
        let lms = lms.powf(3.0);
        let lab = Self::M2 * lms;
        lab
    }
}
