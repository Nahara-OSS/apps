//! Color models
//!
//! Module providing various functions for converting between color models.

use glam::{Vec3, Vec3Swizzles, vec3};

use crate::internal::{LAB_L_E, LAB_L_K};

/// Convert from Lab to Lch
#[inline]
pub fn lab2lch(lab: Vec3) -> Vec3 {
    vec3(lab.x, lab.yz().length(), lab.z.atan2(lab.y))
}

/// Convert from Lch to Lab
#[inline]
pub fn lch2lab(lch: Vec3) -> Vec3 {
    vec3(lch.x, lch.y * lch.z.cos(), lch.y * lch.z.sin())
}

/// Convert from XYZ to Lab with given reference white point
#[inline]
pub fn xyz2lab(xyz: Vec3, wp: Vec3) -> Vec3 {
    // http://www.brucelindbloom.com/index.html?Eqn_XYZ_to_Lab.html
    let r = xyz / wp;
    let f = r.map(|r| match r {
        r if r > LAB_L_E => r.cbrt(),
        r => (LAB_L_K * r + 16.0) / 116.0,
    });
    vec3(116.0 * f.y - 16.0, 500.0 * (f.x - f.y), 200.0 * (f.y - f.z))
}

/// Convert from Lab to XYZ with given reference white point
#[inline]
pub fn lab2xyz(lab: Vec3, wp: Vec3) -> Vec3 {
    // http://www.brucelindbloom.com/index.html?Eqn_Lab_to_XYZ.html
    let Vec3 { x: l, y: a, z: b } = lab;
    let fy = (l + 16.0) / 116.0;
    let fx = fy + a / 500.0;
    let fz = fy - b / 200.0;
    let xr = match fx * fx * fx {
        xr if xr > LAB_L_E => xr,
        _ => (116.0 * fx - 16.0) / LAB_L_K,
    };
    let yr = match l {
        l if l > 8.0 => {
            let cbrt = (l + 16.0) / 116.0;
            cbrt * cbrt * cbrt
        }
        l => l / LAB_L_K,
    };
    let zr = match fz * fz * fz {
        zr if zr > LAB_L_E => zr,
        _ => (116.0 * fz - 16.0) / LAB_L_K,
    };
    vec3(xr, yr, zr) * wp
}

/// Calculate RGB from hue
#[inline]
pub fn hue2rgb(hue: f32) -> Vec3 {
    let h = hue * 6.0;
    vec3(
        (h - 3.0).abs() - 1.0,
        2.0 - (h - 2.0).abs(),
        2.0 - (h - 4.0).abs(),
    )
    .clamp(Vec3::ZERO, Vec3::ONE)
}

/// Convert from HSV to RGB
#[inline]
pub fn hsv2rgb(hsv: Vec3) -> Vec3 {
    Vec3::ONE.move_towards(hue2rgb(hsv.x), hsv.y) * hsv.z
}

/// Convert from HSL to RGB
#[inline]
pub fn hsl2rgb(hsl: Vec3) -> Vec3 {
    (hue2rgb(hsl.x) - 0.5) * hsl.y * (1.0 - (hsl.z * 2.0 - 1.0).abs()) + hsl.z
}

#[cfg(test)]
mod tests {
    use glam::{Vec3, vec3};

    use crate::model::{lab2xyz, xyz2lab};

    const D50: Vec3 = Vec3 {
        x: 0.96422,
        y: 1.0,
        z: 0.82521,
    };

    macro_rules! assert_vector_error {
        ($a:expr, $b:expr, $precision:expr) => {{
            let left = $a;
            let right = $b;

            assert!(
                left.abs_diff_eq(right, $precision),
                "{left} and {right} are not similar"
            );
        }};
    }

    #[test]
    fn roundtrip_test() {
        for x in 0..=10 {
            let x = x as f32 / 10.0;

            for y in 0..=10 {
                let y = y as f32 / 10.0;

                for z in 0..=10 {
                    let z = z as f32 / 10.0;
                    let v = vec3(x, y, z);
                    assert_vector_error!(v, lab2xyz(xyz2lab(v, D50), D50), 0.001);
                }
            }
        }
    }
}
