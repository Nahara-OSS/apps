//! Constant values
//!
//! This module provide various constants that are used in the library.

use nahara_crablib_math::matrix::Mat3x3;

use crate::trc::TransferFn;

/// Bradford chromatic adaptation method
pub const BRADFORD: Mat3x3<f32> = Mat3x3 {
    m11: 0.8951,
    m12: 0.2664,
    m13: -0.1614,
    m21: -0.7502,
    m22: 1.7135,
    m23: 0.0367,
    m31: 0.0389,
    m32: -0.0685,
    m33: 1.0296,
};

/// Chromatic adaptation matrix for D65 to D50
///
/// D65 is quite common in popular color spaces (such as sRGB or Oklab), which is why there is a dedicated constant
/// matrix just for D65 to D50 chromatic adaptation.
///
/// The matrix was created using Bradford chromatic adaptation method.
pub const CHROMATIC_ADAPTATION_D65: Mat3x3<f32> = Mat3x3 {
    m11: 1.047811243660631,
    m21: 0.02954239829057495,
    m31: -0.009234489723309473,
    m12: 0.02288660248169292,
    m22: 0.9904844034904393,
    m32: 0.01504361679349874,
    m13: -0.05012697596852887,
    m23: -0.01704909562896157,
    m33: 0.7521316354746059,
};

/// sRGB transfer function
///
/// This transfer function converts from non-linear sRGB to linear sRGB.
pub const SRGB_TRC: TransferFn = TransferFn::Type3 {
    g: 2.4,
    a: 1.0 / 1.055,
    b: 0.055 / 1.055,
    c: 1.0 / 12.92,
    d: 0.04045,
};

/// Linear sRGB to XYZ D65 conversion matrix
///
/// Note that the library uses XYZ D50 as profile connecting space, rather than D65.
pub const LINEAR_SRGB_D65: Mat3x3<f32> = Mat3x3 {
    m11: 0.4124564,
    m21: 0.2126729,
    m31: 0.0193339,
    m12: 0.3575761,
    m22: 0.7151522,
    m32: 0.1191920,
    m13: 0.1804375,
    m23: 0.0721750,
    m33: 0.9503041,
};

/// Invert of Oklab M1 matrix
///
/// This matrix converts from linear cone responses to XYZ D65. The library uses XYZ D50 as profile connecting space,
/// so an additional chromatic adaptation step to convert from XYZ D65 to XYZ D50 is required.
pub const OKLAB_M1_INV: Mat3x3<f32> = Mat3x3 {
    m11: 1.227013851103521,
    m21: -0.0405801784232806,
    m31: -0.0763812845057069,
    m12: -0.5577999806518222,
    m22: 1.11225686961683,
    m32: -0.4214819784180127,
    m13: 0.2812561489664678,
    m23: -0.07167667866560121,
    m33: 1.586163220440795,
};

/// Invert of Oklab M2 matrix
///
/// This matrix converts from Oklab values to non-linear cone responses. The non-linear cone responses can be converted
/// to linear cone responses by applying gamma 3.00 transfer function onto it.
pub const OKLAB_M2_INV: Mat3x3<f32> = Mat3x3 {
    m11: 1.0,
    m21: 1.0,
    m31: 1.0,
    m12: 0.3963377921737679,
    m22: -0.1055613423236563,
    m32: -0.08948418209496574,
    m13: 0.2158037580607588,
    m23: -0.06385417477170588,
    m33: -1.291485537864092,
};
