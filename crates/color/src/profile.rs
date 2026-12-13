use core::num::NonZero;

use glam::{Vec3, vec3};
use nahara_crablib_math::linear::lerp_slice_f32;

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

    /// Mix 2 colors with a ratio A:B and store to output
    ///
    /// Most implementations would perform linear interpolation between color channel values; some implementations
    /// may treat color mixing operation a bit differently.
    ///
    /// # Panics
    ///
    /// Panics if the length of A, B or output arrays does not equals to [ColorProfile::color_channels].
    #[inline]
    fn mix_color(&self, a: &[f32], b: &[f32], ratio: f32, out: &mut [f32]) {
        let channels = self.color_channels().get();
        assert_eq!(a.len(), channels, "Input A length must be {channels}");
        assert_eq!(b.len(), channels, "Input B length must be {channels}");
        assert_eq!(out.len(), channels, "Output length must be {channels}");
        lerp_slice_f32(a, b, ratio, out);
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
    fn mix_color_3ch(&self, a: Vec3, b: Vec3, ratio: f32) -> Vec3 {
        assert_eq!(
            self.color_channels().get(),
            3,
            "Only works on 3-channel color profile"
        );
        let mut out = [0.0; 3];
        self.mix_color(&a.to_array(), &b.to_array(), ratio, &mut out);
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
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RenderingIntent {
    /// Media-relative colorimetric rendering intent
    ///
    /// The tristimulus values is scaled so that the media white point maps to profile connecting space's white point
    /// (which is D50). Commonly used for converting from document color to printer color for printing.
    ///
    /// When implementing [ColorProfile::to_pcs], the output should be chromatically adapted to D50. When impleenting
    /// [ColorProfile::from_pcs], the input is chromatically adapted to XYZ D50, so if the media white point is
    /// different, the implementation should reverse the chromatic adaptation step.
    #[default]
    Relative,

    /// PCS-absolute colorimetric rendering intent
    ///
    /// The tristimulus values of source space's white point are kept as-is when converting to profile connecting space
    /// (a.k.a not using chromatic adaptation). Commonly used for soft proofing (previewing what the prints should look
    /// like if it were illuminated by the monitor).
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
