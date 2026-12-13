//! Extra utility functions

use glam::Vec3;

use crate::profile::{ColorProfile, RenderingIntent};

/// Convert color between 2 different color spaces.
///
/// # Panics
///
/// Panics when source array length does not match with source profile color channel count, or when destination array
/// length does not match with destination profile color channel count.
#[inline]
pub fn convert_color(
    src_profile: &dyn ColorProfile,
    dst_profile: &dyn ColorProfile,
    intent: RenderingIntent,
    src: &[f32],
    dst: &mut [f32],
) {
    dst_profile.from_pcs(src_profile.to_pcs(src, intent), dst, intent);
}

/// 3-channel version of [convert_color]
///
/// # Panics
///
/// Panics when [ColorProfile::color_channels] of either source profile or destination profile are not equals to 3.
#[inline]
pub fn convert_color_3ch(
    src_profile: &dyn ColorProfile,
    dst_profile: &dyn ColorProfile,
    intent: RenderingIntent,
    src: Vec3,
) -> Vec3 {
    dst_profile.from_pcs_3ch(src_profile.to_pcs_3ch(src, intent), intent)
}

/// Convert 2 colors to mixing color space, mix colors in that space then convert output back to source color space
///
/// # Panics
///
/// Panics when source A, source B or output arrays length does not match with source profile color channel count.
#[inline]
pub fn mix_color(
    src_profile: &dyn ColorProfile,
    mix_profile: &dyn ColorProfile,
    intent: RenderingIntent,
    src_a: &[f32],
    src_b: &[f32],
    ratio: f32,
    out: &mut [f32],
) {
    let pcs_a = src_profile.to_pcs(src_a, intent);
    let pcs_b = src_profile.to_pcs(src_b, intent);
    let mut mix_a = vec![0.0; mix_profile.color_channels().get()].into_boxed_slice();
    let mut mix_b = vec![0.0; mix_profile.color_channels().get()].into_boxed_slice();
    let mut mix_c = vec![0.0; mix_profile.color_channels().get()].into_boxed_slice();
    mix_profile.from_pcs(pcs_a, &mut mix_a, intent);
    mix_profile.from_pcs(pcs_b, &mut mix_b, intent);
    mix_profile.mix_color(&mix_a, &mix_b, ratio, &mut mix_c);
    let pcs_c = mix_profile.to_pcs(&mix_c, intent);
    src_profile.from_pcs(pcs_c, out, intent);
}

/// 3-channel version of [mix_color]
///
/// # Panics
///
/// Panics when [ColorProfile::color_channels] of source profile is not equals to 3.
#[inline]
pub fn mix_color_3ch(
    src_profile: &dyn ColorProfile,
    mix_profile: &dyn ColorProfile,
    intent: RenderingIntent,
    src_a: Vec3,
    src_b: Vec3,
    ratio: f32,
) -> Vec3 {
    let pcs_a = src_profile.to_pcs_3ch(src_a, intent);
    let pcs_b = src_profile.to_pcs_3ch(src_b, intent);
    let mut mix_a = vec![0.0; mix_profile.color_channels().get()].into_boxed_slice();
    let mut mix_b = vec![0.0; mix_profile.color_channels().get()].into_boxed_slice();
    let mut mix_c = vec![0.0; mix_profile.color_channels().get()].into_boxed_slice();
    mix_profile.from_pcs(pcs_a, &mut mix_a, intent);
    mix_profile.from_pcs(pcs_b, &mut mix_b, intent);
    mix_profile.mix_color(&mix_a, &mix_b, ratio, &mut mix_c);
    let pcs_c = mix_profile.to_pcs(&mix_c, intent);
    src_profile.from_pcs_3ch(pcs_c, intent)
}
