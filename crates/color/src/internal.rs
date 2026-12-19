use glam::{Mat3, Vec3, vec3};

use crate::trc::TransferFnType3;

/// Matrix to apply chromatic adaptation from D65 to D50 using Bradford method
pub const CHROMATIC_ADAPTATION_D65_D50: Mat3 = Mat3 {
    x_axis: Vec3 {
        x: 1.047811243660631,
        y: 0.02954239829057495,
        z: -0.009234489723309473,
    },
    y_axis: Vec3 {
        x: 0.02288660248169292,
        y: 0.9904844034904393,
        z: 0.01504361679349874,
    },
    z_axis: Vec3 {
        x: -0.05012697596852887,
        y: -0.01704909562896157,
        z: 0.7521316354746059,
    },
};

/// Tone response curve for sRGB
pub const SRGB_TRC: TransferFnType3 = TransferFnType3 {
    g: 2.4,
    a: 1.0 / 1.055,
    b: 0.055 / 1.055,
    c: 1.0 / 12.92,
    d: 0.04045,
};

/// Transform matrix to convert from scRGB to XYZ
pub const SCRGB_TO_XYZ: Mat3 = Mat3 {
    x_axis: vec3(0.4124564, 0.2126729, 0.0193339),
    y_axis: vec3(0.3575761, 0.7151522, 0.1191920),
    z_axis: vec3(0.1804375, 0.0721750, 0.9503041),
};

/// Oklab M1 matrix
pub const OKLAB_M1: Mat3 = Mat3 {
    x_axis: vec3(0.8189330101, 0.0329845436, 0.0482003018),
    y_axis: vec3(0.3618667424, 0.9293118715, 0.2643662691),
    z_axis: vec3(-0.1288597137, 0.0361456387, 0.6338517070),
};

/// Oklab M2 matrix
pub const OKLAB_M2: Mat3 = Mat3 {
    x_axis: vec3(0.2104542553, 1.9779984951, 0.0259040371),
    y_axis: vec3(0.7936177850, -2.4285922050, 0.7827717662),
    z_axis: vec3(-0.0040720468, 0.4505937099, -0.8086757660),
};

pub const LAB_L_E: f32 = 216.0 / 24389.0;
pub const LAB_L_K: f32 = 24389.0 / 27.0;

/// D50 tristimulus values
///
/// This is also the reference white point for profile connecting space when converting between XYZ and Lab.
pub const D50: Vec3 = Vec3 {
    x: 0.96422,
    y: 1.0,
    z: 0.82521,
};

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use crate::internal::{CHROMATIC_ADAPTATION_D65_D50, D50};

    const D65: Vec3 = Vec3 {
        x: 0.95047,
        y: 1.0,
        z: 1.08883,
    };

    #[test]
    fn d65_to_d50_chad_test() {
        assert!(D50.abs_diff_eq(CHROMATIC_ADAPTATION_D65_D50 * D65, 0.001));
    }
}
