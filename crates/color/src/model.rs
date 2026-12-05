//! Color models

use nahara_crablib_math::vector::Vec3;
use num_traits::Float;

/// Convert from LCH to Lab
#[inline]
pub fn lch2lab<E: Float>(lch: impl Into<Vec3<E>>) -> Vec3<E> {
    let Vec3 { x: l, y: c, z: h } = lch.into();
    let a = c * h.cos();
    let b = c * h.sin();
    Vec3 { x: l, y: a, z: b }
}

/// Convert from Lab to LCH
#[inline]
pub fn lab2lch<E: Float>(lab: impl Into<Vec3<E>>) -> Vec3<E> {
    let Vec3 { x: l, y: a, z: b } = lab.into();
    let c = (a * a + b * b).sqrt();
    let h = E::atan2(b, a);
    Vec3 { x: l, y: c, z: h }
}

#[cfg(test)]
mod tests {
    use nahara_crablib_math::vector::Vec3;

    use crate::model::{lab2lch, lch2lab};

    const TOLERANCE: f32 = 0.001;

    #[test]
    fn roundtrip_test() {
        for x in 0..=10 {
            let x = x as f32 / 10.0;

            for y in 0..=10 {
                let y = y as f32 / 10.0;

                for z in 0..=10 {
                    let z = z as f32 / 10.0;
                    let expected: Vec3<f32> = (x, y, z).into();
                    let actual_lab_lch: Vec3<f32> = lch2lab(lab2lch(expected));
                    let error_lab_lch = (actual_lab_lch - expected).abs();

                    assert!(
                        error_lab_lch.lt(TOLERANCE).all(),
                        "error too large\n    expected {expected:?}\n    actual   {actual_lab_lch:?}\n    error    {error_lab_lch:?}"
                    );
                }
            }
        }
    }
}
