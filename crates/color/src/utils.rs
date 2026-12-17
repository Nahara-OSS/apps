//! Extra utility functions

use crate::profile::{ColorProfile, RenderingIntent};

/// Maximum number of color channels in mixing space that will use stack allocation instead of heap allocation for
/// auxiliary arrays (about 5% faster)
const MIX_SPACE_STACK_ALLOC_NCH: usize = 16;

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

/// Convert 2 source colors to mixing color space, mix colors in mixing space then convert result in mixing space back
/// to source color space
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
    a_to_b: f32,
    out: &mut [f32],
) {
    let pcs_a = src_profile.to_pcs(&src_a, intent);
    let pcs_b = src_profile.to_pcs(&src_b, intent);
    let mix_channels = mix_profile.color_channels().get();

    if mix_channels <= MIX_SPACE_STACK_ALLOC_NCH {
        // dedicated path with no heap allocation when number of channels is less than 16
        // there is no need to allocate [f32; N * 3] in one go like heap allocation path since these 3 variables are
        // placed close to each other on the stack
        let mut mix_a = [0.0; MIX_SPACE_STACK_ALLOC_NCH];
        let mut mix_b = [0.0; MIX_SPACE_STACK_ALLOC_NCH];
        let mut mix_c = [0.0; MIX_SPACE_STACK_ALLOC_NCH];

        mix_profile.from_pcs(pcs_a, &mut mix_a[0..mix_channels], intent);
        mix_profile.from_pcs(pcs_b, &mut mix_b[0..mix_channels], intent);
        mix_profile.mix_color(
            &mix_a[0..mix_channels],
            &mix_b[0..mix_channels],
            a_to_b,
            &mut mix_c[0..mix_channels],
        );

        let pcs_c = mix_profile.to_pcs(&mix_c[0..mix_channels], intent);
        src_profile.from_pcs(pcs_c, out, intent);
    } else {
        // SAFETY: The result buffer is `mix_channels * 3`, where `from_pcs` calls only write (not read) to
        // `&buffer[0..mix_channels * 2]`; the out parameter of `mix_color` only write (not read) to
        // `&buffer[mix_channels * 3..mix_channels * 3]`. Therefore, no invocations will read the region of the buffer
        // that hasn't been initialized.
        let mut buffer = unsafe { Box::<[f32]>::new_uninit_slice(mix_channels * 3).assume_init() };
        let (mix_a, buffer) = buffer.split_at_mut(mix_channels);
        let (mix_b, mix_c) = buffer.split_at_mut(mix_channels);

        mix_profile.from_pcs(pcs_a, mix_a, intent);
        mix_profile.from_pcs(pcs_b, mix_b, intent);
        mix_profile.mix_color(&mix_a, &mix_b, a_to_b, mix_c);

        let pcs_c = mix_profile.to_pcs(&mix_c, intent);
        src_profile.from_pcs(pcs_c, out, intent);
    }
}
