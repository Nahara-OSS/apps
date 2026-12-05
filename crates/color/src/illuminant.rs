//! Illuminants
//!
//! Module providing the pub constants for various illuminants. The pub constant values are obtained from
//! <http://www.brucelindbloom.com/index.html>.

use nahara_crablib_math::vector::Vec3;

pub const A: Vec3<f32> = Vec3 {
    x: 1.09850,
    y: 1.00000,
    z: 0.35585,
};

pub const B: Vec3<f32> = Vec3 {
    x: 0.99072,
    y: 1.00000,
    z: 0.85223,
};

pub const C: Vec3<f32> = Vec3 {
    x: 0.98074,
    y: 1.00000,
    z: 1.18232,
};

/// D50 illuminant
///
/// The profile connecting space (PCS) in this library is measured under D50 illuminant.
pub const D50: Vec3<f32> = Vec3 {
    x: 0.96422,
    y: 1.00000,
    z: 0.82521,
};

pub const D55: Vec3<f32> = Vec3 {
    x: 0.95682,
    y: 1.00000,
    z: 0.92149,
};

pub const D65: Vec3<f32> = Vec3 {
    x: 0.95047,
    y: 1.00000,
    z: 1.08883,
};

pub const D75: Vec3<f32> = Vec3 {
    x: 0.94972,
    y: 1.00000,
    z: 1.22638,
};

pub const E: Vec3<f32> = Vec3 {
    x: 1.00000,
    y: 1.00000,
    z: 1.00000,
};

pub const F2: Vec3<f32> = Vec3 {
    x: 0.99186,
    y: 1.00000,
    z: 0.67393,
};

pub const F7: Vec3<f32> = Vec3 {
    x: 0.95041,
    y: 1.00000,
    z: 1.08747,
};

pub const F11: Vec3<f32> = Vec3 {
    x: 1.00962,
    y: 1.00000,
    z: 0.64350,
};
