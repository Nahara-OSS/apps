//! Color models
//!
//! Module providing various functions for converting between color models.

use num_traits::{AsPrimitive, Float};

/// Convert from LCH to Lab
#[inline]
pub fn lch2lab<E: Float>(lch: (E, E, E)) -> (E, E, E) {
    let (l, c, h) = lch;
    let a = c * h.cos();
    let b = c * h.sin();
    (l, a, b)
}

/// Convert from Lab to LCH
#[inline]
pub fn lab2lch<E: Float>(lab: (E, E, E)) -> (E, E, E) {
    let (l, a, b) = lab;
    let c = (a * a + b * b).sqrt();
    let h = E::atan2(b, a);
    (l, c, h)
}

#[inline]
pub fn hsv2rgb<E>(hsv: (E, E, E)) -> (E, E, E)
where
    E: 'static + Float,
    f64: AsPrimitive<E>,
{
    let (h, s, v) = hsv;
    let (r, g, b) = hue2rgb(h);
    let r = (E::one() - ((E::one() - r) * s)) * v;
    let g = (E::one() - ((E::one() - g) * s)) * v;
    let b = (E::one() - ((E::one() - b) * s)) * v;
    (r, g, b)
}

#[inline]
pub fn hsl2rgb<E>(hsl: (E, E, E)) -> (E, E, E)
where
    E: 'static + Float,
    f64: AsPrimitive<E>,
{
    let (h, s, l) = hsl;
    let (r, g, b) = hue2rgb(h);
    let half = E::one() / 2.0.as_();
    let l_scale = E::one() - (l + l - E::one()).abs();
    let l_bias = (l + l - E::one()).max(E::zero());
    let r = ((r - half) * s + half) * l_scale + l_bias;
    let g = ((g - half) * s + half) * l_scale + l_bias;
    let b = ((b - half) * s + half) * l_scale + l_bias;
    (r, g, b)
}

/// Convert hue to RGB
///
/// The resulting RGB values are at full saturation with 50% lightness or 100% value.
#[inline]
pub fn hue2rgb<E>(hue: E) -> (E, E, E)
where
    E: 'static + Float,
    f64: AsPrimitive<E>,
{
    let cxfract = (hue * 3.0.as_()).fract();
    let c = ((E::one() - cxfract) * 2.0.as_()).min(E::one());
    let x = (cxfract * 2.0.as_()).min(E::one());

    match hue * 6.0.as_() {
        hue if hue < 2.0.as_() => (c, x, E::zero()),
        hue if hue < 4.0.as_() => (E::zero(), c, x),
        _ => (x, E::zero(), c),
    }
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
                    let expected = (x, y, z);
                    let actual_lab_lch = lch2lab(lab2lch(expected));
                    let error_lab_lch = (Vec3::from(actual_lab_lch) - Vec3::from(expected)).abs();

                    assert!(
                        error_lab_lch.lt(TOLERANCE).all(),
                        "error too large\n    expected {expected:?}\n    actual   {actual_lab_lch:?}\n    error    {error_lab_lch:?}"
                    );
                }
            }
        }
    }
}
