//! Color profile module
//!
//! This module provide the in-memory model for representing color profiles.
//!
//! # What is a color profile?
//!
//! It is essentially a description of color conversion from device color space to profile connecting space (abbr. PCS)
//! and vice versa.
//!
//! # Profile Connecting Space (PCS)
//!
//! Profile Connecting Space (abbr. PCS) is the intermediary color space that acts as middleman for converting from one
//! device space to another. The values first converted from source device space to PCS, then from PCS to target device
//! space.
//!
//! The profile connecting space for all color profiles in this library is XYZ with D50 white point (similar to the PCS
//! defined in ICC profile specification version 4.0, as described in <https://media.color.org/icc1-2022.pdf>).
//!
//! # Converting color
//!
//! To convert color, use either of the following:
//!
//! - The [convert] function;
//! - Convert from source device space to PCS with [ColorProfile::device_to_pcs], then convert from PCS to target device
//!   space with [ColorProfile::pcs_to_device].
//!
//! The former is quick and easy to use; the latter assumes you are familiar with profile connecting space and want to
//! get a little bit low level. For example, to convert from sRGB #ff80ce to Oklab, you can use either of the
//! following:
//!
//! ```
//! # use nahara_crablib_color::profile;
//! # use nahara_crablib_math::vector::Vec
//! let srgb: Vec3<f32> = (1.00, 0.50, 0.80).into();
//!
//! // Simple usage
//! let oklab = profile::convert_color(
//!     &BuiltinColorProfile::Srgb,
//!     &BuiltinColorProfile::Oklab,
//!     srgb
//! );
//!
//! // (slightly) Advanced usage
//! let pcs = BuiltinColorProfile::Srgb.device_to_pcs(srgb);
//! let oklab = BuiltinColorProfile::Oklab.pcs_to_device(pcs);
//! ```

use nahara_crablib_math::{matrix::Mat3x3, vector::Vec3};

use crate::{
    constant::{CHROMATIC_ADAPTATION_D65, LINEAR_SRGB_D65, OKLAB_M1_INV, OKLAB_M2_INV, SRGB_TRC},
    trc::TransferFn,
};

/// Color profile
///
/// See module documentation for more information.
pub trait ColorProfile {
    /// Convert color from device space to profile connecting space
    ///
    /// See module documentation for information about profile connecting space.
    fn device_to_pcs(&self, device: Vec3<f32>) -> Vec3<f32>;

    /// Convert color from profile connecting space to device space
    ///
    /// See module documentation for information about profile connecting space.
    fn pcs_to_device(&self, pcs: Vec3<f32>) -> Vec3<f32>;
}

/// Built-in color profile
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuiltinColorProfile {
    Srgb,
    LinearSrgb,
    Oklab,
}

impl BuiltinColorProfile {
    pub fn steps(&self) -> impl DoubleEndedIterator<Item = &ColorProfileStep> {
        match self {
            Self::Srgb => SRGB.iter(),
            Self::LinearSrgb => LINEAR_SRGB.iter(),
            Self::Oklab => OKLAB.iter(),
        }
    }
}

impl ColorProfile for BuiltinColorProfile {
    fn device_to_pcs(&self, device: Vec3<f32>) -> Vec3<f32> {
        let mut out = device;

        for step in self.steps() {
            out = step.step_towards_pcs(out);
        }

        out
    }

    fn pcs_to_device(&self, pcs: Vec3<f32>) -> Vec3<f32> {
        let mut out = pcs;

        for step in self.steps().rev() {
            out = step.step_towards_device(out);
        }

        out
    }
}

const SRGB: [ColorProfileStep; 3] = [
    ColorProfileStep::Trc(SRGB_TRC, SRGB_TRC, SRGB_TRC),
    ColorProfileStep::Matrix(LINEAR_SRGB_D65),
    ColorProfileStep::Matrix(CHROMATIC_ADAPTATION_D65),
];

const LINEAR_SRGB: [ColorProfileStep; 2] = [
    ColorProfileStep::Matrix(LINEAR_SRGB_D65),
    ColorProfileStep::Matrix(CHROMATIC_ADAPTATION_D65),
];

const OKLAB: [ColorProfileStep; 4] = [
    ColorProfileStep::Matrix(OKLAB_M2_INV),
    ColorProfileStep::Trc(
        TransferFn::Gamma(3.0),
        TransferFn::Gamma(3.0),
        TransferFn::Gamma(3.0),
    ),
    ColorProfileStep::Matrix(OKLAB_M1_INV),
    ColorProfileStep::Matrix(CHROMATIC_ADAPTATION_D65),
];

/// Represent a conversion step in color profile
pub enum ColorProfileStep {
    /// Apply matrix transformation
    Matrix(Mat3x3<f32>),

    /// Apply transform functions
    Trc(TransferFn, TransferFn, TransferFn),
}

impl ColorProfileStep {
    /// Apply this step while converting color towards PCS
    pub fn step_towards_pcs(&self, input: impl Into<Vec3<f32>>) -> Vec3<f32> {
        let input = input.into();

        match self {
            ColorProfileStep::Matrix(mat) => *mat * input,
            ColorProfileStep::Trc(x_trc, y_trc, z_trc) => Vec3 {
                x: x_trc.to_linear(input.x),
                y: y_trc.to_linear(input.y),
                z: z_trc.to_linear(input.z),
            },
        }
    }

    /// Apply this step while converting color towards device space
    pub fn step_towards_device(&self, input: impl Into<Vec3<f32>>) -> Vec3<f32> {
        let input = input.into();

        match self {
            ColorProfileStep::Matrix(mat) => mat.solve(input),
            ColorProfileStep::Trc(x_trc, y_trc, z_trc) => Vec3 {
                x: x_trc.from_linear(input.x),
                y: y_trc.from_linear(input.y),
                z: z_trc.from_linear(input.z),
            },
        }
    }
}

/// Convert color from one color space to another
#[inline]
pub fn convert_color(
    src_profile: &(impl ColorProfile + ?Sized),
    dst_profile: &(impl ColorProfile + ?Sized),
    src: impl Into<Vec3<f32>>,
) -> Vec3<f32> {
    let src = src.into();
    let pcs = src_profile.device_to_pcs(src);
    let dst = dst_profile.pcs_to_device(pcs);
    dst
}

#[cfg(test)]
mod tests {
    use nahara_crablib_math::vector::Vec3;

    use crate::profile::{BuiltinColorProfile, ColorProfile, convert_color};

    const TOLERANCE: f32 = 0.002;

    #[test]
    fn oklab_roundtrip_test() {
        let expected_xyz: Vec3<f32> = (0.5802, 0.2835, 0.7279).into();
        let expected_oklab: Vec3<f32> = (0.7020, 0.2750, -0.1690).into();
        let actual_xyz = BuiltinColorProfile::Oklab.device_to_pcs(expected_oklab);
        let actual_oklab = BuiltinColorProfile::Oklab.pcs_to_device(actual_xyz);

        assert!(
            (actual_xyz - expected_xyz).abs().lt(TOLERANCE).all(),
            "error too large\n    expected {expected_xyz:?}\n    actual {actual_xyz:?}"
        );

        assert!(
            (actual_oklab - expected_oklab).abs().lt(TOLERANCE).all(),
            "error too large\n    expected {expected_oklab:?}\n    actual {actual_oklab:?}"
        );
    }

    #[test]
    fn srgb_to_oklab_test() {
        let srgb: Vec3<f32> = (1.0, 0.0, 1.0).into();
        let expected: Vec3<f32> = (0.702, 0.275, -0.169).into();
        let pcs = BuiltinColorProfile::Srgb.device_to_pcs(srgb);
        let actual = BuiltinColorProfile::Oklab.pcs_to_device(pcs);
        let error = (actual - expected).abs();

        assert!(
            error.lt(TOLERANCE).all(),
            "error too large\n    expected {expected:?}\n    actual   {actual:?}\n    PCS      {pcs:?}\n    error    {error:?}"
        );

        let actual = convert_color(
            &BuiltinColorProfile::Srgb,
            &BuiltinColorProfile::Oklab,
            srgb,
        );

        assert!(
            error.lt(TOLERANCE).all(),
            "error too large\n    expected {expected:?}\n    actual   {actual:?}\n    PCS      {pcs:?}\n    error    {error:?}"
        );
    }
}
