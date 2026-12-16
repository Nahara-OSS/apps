//! Color profiles
//!
//! A color profile represent the profile of color space for a given medium (such as display, camera or prints). The
//! color profile describe the conversion between media space and profile connecting space, so that the colors can be
//! converted between different color spaces by going through profile connecting space.
//!
//! The color profile in this library is aligned with ICC v4 specification (which can be found at
//! <https://media.color.org/icc1-2022.pdf>) with some slight modification to allows unbounded color channel values,
//! supports for special color spaces, such as Oklab and spectral colors (generally used for simulation of realistic
//! pigment mixing) and removal of link profiles.
//!
//! # Profile connecting space
//!
//! The profile connecting space (PCS) is the intermediary color space for connecting between different color profiles.
//! This color space in the library is defined to be CIEXYZ, which is a device-independent color space.
//!
//! All conversions between media space and profile connecting space assumes the white point is D50. That means if the
//! white point of source media space is different (e.g. D65 for display profile), a chromatic adaptation method must
//! be applied after conversion to XYZ when using [RenderingIntent::Relative].
//!
//! Notice that we use "profile connecting space" while ICC v4 specification uses "profile connection space". They are
//! pretty much the same, however.
//!
//! # Lack of link profiles
//!
//! Link profile is not implemented in this library because such profile is specialized for specific pair of displays,
//! making it not suitable with the generalization of [ColorProfile] trait. The ICC profile parser, however, does parse
//! link profiles, but it is up to library consumers to implement the conversion.

use core::num::NonZero;

use glam::{Vec3, vec3};

/// Represent a color profile
///
/// All color profiles must define both transformation paths to convert from media color space to profile connecting
/// space, and from profile connecting space back to media color space. There is no concept of "link profile" where one
/// color space gets transformed into another color space without going through profile connecting space.
///
/// All color profiles are required to support colorimetric rendering intents with optional support for perceptual and
/// saturation intents. If the profile does not support optional rendering intents, it should fallback to relative
/// colorimetric.
pub trait ColorProfile {
    /// Number of color channels for media color
    fn color_channels(&self) -> NonZero<usize>;

    /// Mix 2 colors and store to output
    ///
    /// The `a_to_b` parameter describe the progress from color A to color B. At value 0.00, the output color should be
    /// equals to values in color A. At value 1.00, the output color should be equals to values in color B. Any values
    /// between 0.00 and 1.00 is entirely implementation-specific. The behavior is undefined if the value of this
    /// parameter went outside of `[0.00; 1.00]` bounds (most likely it will be clamped, but some implementations may
    /// extrapolate the result).
    ///
    /// Most implementations would perform linear interpolation between color channel values; some implementations
    /// may treat color mixing operation a bit differently (e.g. spectral color space accounts for subsurface scattering
    /// when mixing pigments).
    ///
    /// # Panics
    ///
    /// Panics if the length of A, B or output arrays does not equals to [ColorProfile::color_channels].
    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], a_to_b: f32, out: &mut [f32]) {
        let channels = self.color_channels().get();
        assert_eq!(a.len(), channels, "Input A length must be {channels}");
        assert_eq!(b.len(), channels, "Input B length must be {channels}");
        assert_eq!(out.len(), channels, "Output length must be {channels}");

        let b_to_a = 1.0 - a_to_b;

        for ((out, a), b) in out.iter_mut().zip(a).zip(b) {
            *out = a * b_to_a + b * a_to_b;
        }
    }

    /// Convert media color space values to profile connecting space
    ///
    /// # Panics
    ///
    /// Panics if the length of input array does not equals to [ColorProfile::color_channels].
    fn to_pcs(&self, media: &[f32], intent: RenderingIntent) -> Vec3;

    /// Convert profile connecting space values to media color space
    ///
    /// # Panics
    ///
    /// Panics if the length of output array does not equals to [ColorProfile::color_channels].
    fn from_pcs(&self, pcs: Vec3, out: &mut [f32], intent: RenderingIntent);

    /// A 3-channel version of [ColorProfile::mix_color]
    ///
    /// # Panics
    ///
    /// Panics if [ColorProfile::color_channels] does not equals to 3 before calling this method.
    fn mix_color_3ch(&self, a: Vec3, b: Vec3, a_to_b: f32) -> Vec3 {
        assert_eq!(
            self.color_channels().get(),
            3,
            "Only works on 3-channel color profile"
        );
        let mut out = [0.0; 3];
        self.mix_color(&a.to_array(), &b.to_array(), a_to_b, &mut out);
        Vec3::from_array(out)
    }

    /// A 3-channel version of [ColorProfile::to_pcs]
    ///
    /// # Panics
    ///
    /// Panics if [ColorProfile::color_channels] does not equals to 3 before calling this method.
    fn to_pcs_3ch(&self, media: Vec3, intent: RenderingIntent) -> Vec3 {
        assert_eq!(
            self.color_channels().get(),
            3,
            "Only works on 3-channel color profile"
        );
        self.to_pcs(&media.to_array(), intent)
    }

    /// A 3-channel version of [ColorProfile::from_pcs]
    ///
    /// # Panics
    ///
    /// Panics if [ColorProfile::color_channels] does not equals to 3 before calling this method.
    fn from_pcs_3ch(&self, pcs: Vec3, intent: RenderingIntent) -> Vec3 {
        assert_eq!(
            self.color_channels().get(),
            3,
            "Only works on 3-channel color profile"
        );
        let mut media = [0.0; 3];
        self.from_pcs(pcs, &mut media, intent);
        vec3(media[0], media[1], media[2])
    }
}

/// Rendering intents
///
/// All color profiles are expected to implement path for colorimetric rendering intents with an optional support for
/// vendor-specific perceptual and saturation intents.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RenderingIntent {
    /// Media-relative colorimetric rendering intent
    ///
    /// This rendering intent adjust the colors such that the white point in media space is aligned with D50 in profile
    /// connecting space or white point of target media space.
    ///
    /// When implementing [ColorProfile::to_pcs], the output should be chromatically adapted to D50. When implementing
    /// [ColorProfile::from_pcs], the input is chromatically adapted to XYZ D50, so if the media white point is
    /// different, the implementation should reverse the chromatic adaptation step.
    #[default]
    Relative,

    /// PCS-absolute colorimetric rendering intent
    ///
    /// This rendering intent keeps the colors such that the tristimulus of source color will be preserved in target
    /// media space. In other words, the rendering intent will simulate the color of white point when converting to
    /// target media space.
    ///
    /// When implementing [ColorProfile::to_pcs], the output should be kept as-is (rather than being chromatically
    /// adapted, unlike relative colorimetric). When implementing [ColorProfile::from_pcs], the input should be treated
    /// as if it were illuminated under media white point.
    Absolute,

    /// Vendor-specific perceptual rendering intent
    ///
    /// This rendering intent is intended for compressing the color gamut of source color space to output color space so
    /// that color relativity is kept the same. However, the profile supporting perceptual intent tends to "guess" what
    /// the source gamut is, which could make the result less saturated if the source gamut is smaller than profile's
    /// predicted gamut. Therefore, it is recommended to create perceptual intent profile that is linked to known input
    /// source gamut, such as the gamut of sRGB or P3.
    ///
    /// Not all color profile supports perceptual rendering intent. When a profile doesn't support perceptual intent, it
    /// should fallback to relative colorimetric instead.
    Perceptual,

    /// Vendor-specific saturation rendering intent
    ///
    /// This rendering intent is intended for converting simple graphics like graphs or basic shapes. As such, color
    /// relativity in this rendering intent usually get thrown away in favor of better graphics clarity.
    ///
    /// Not all color profile supports saturation rendering intent. When a profile doesn't support saturation intent, it
    /// should fallback to relative colorimetric instead.
    Saturation,
}
