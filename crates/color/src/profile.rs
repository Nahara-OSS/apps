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

use glam::Vec3;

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
    fn mix_color(&self, a: &[f32], b: &[f32], a_to_b: f32, out: &mut [f32]);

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

    /// Check whether WESL can be generated from this color profile
    ///
    /// Although [ColorProfile::generate_wesl] returns [Option] which can also be used for detecting whether the color
    /// profile can be used to generate WESL, this method is recommended for checking since it doesn't have to generate
    /// WESL module when the color profile can generate WESL.
    #[cfg(feature = "wesl")]
    fn can_generate_wesl(&self) -> bool;

    /// Generate WESL module
    /// 
    /// The `package` module path points to the main color profile module containing following items:
    /// 
    /// ```plain
    /// public alias Color = <type based on number of channels>;
    /// public fn mixColor(a: Color, b: Color, a_to_b: f32) -> Color;
    /// public fn toPcs(media: Color, intent: u32) -> vec3f;
    /// public fn fromPcs(pcs: vec3f, intent: u32) -> Color;
    /// ```
    /// 
    /// The type alias `package::Color` is aliased depending on number of channels:
    /// 
    /// - 1 channel: `f32`;
    /// - 2 channels: `vec2f`;
    /// - 3 channels: `vec3f`;
    /// - 4 channels: `vec4f`;
    /// - More than 4 channels: `array<f32, N>` where `N` is [ColorProfile::color_channels]
    #[cfg(feature = "wesl")]
    fn generate_wesl(&self) -> Option<Box<dyn wesl::Resolver>>;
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
    Relative = 0,

    /// PCS-absolute colorimetric rendering intent
    ///
    /// This rendering intent keeps the colors such that the tristimulus of source color will be preserved in target
    /// media space. In other words, the rendering intent will simulate the color of white point when converting to
    /// target media space.
    ///
    /// When implementing [ColorProfile::to_pcs], the output should be kept as-is (rather than being chromatically
    /// adapted, unlike relative colorimetric). When implementing [ColorProfile::from_pcs], the input should be treated
    /// as if it were illuminated under media white point.
    Absolute = 1,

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
    Perceptual = 2,

    /// Vendor-specific saturation rendering intent
    ///
    /// This rendering intent is intended for converting simple graphics like graphs or basic shapes. As such, color
    /// relativity in this rendering intent usually get thrown away in favor of better graphics clarity.
    ///
    /// Not all color profile supports saturation rendering intent. When a profile doesn't support saturation intent, it
    /// should fallback to relative colorimetric instead.
    Saturation = 3,
}
