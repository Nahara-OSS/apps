use glam::{Mat3, Vec3};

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

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use crate::internal::CHROMATIC_ADAPTATION_D65_D50;

    const D50: Vec3 = Vec3 {
        x: 0.96422,
        y: 1.0,
        z: 0.82521,
    };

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
