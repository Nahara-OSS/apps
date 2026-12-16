//! Color models
//!
//! Module providing various functions for converting between color models.

use glam::{Vec3, Vec3Swizzles, vec3};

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
