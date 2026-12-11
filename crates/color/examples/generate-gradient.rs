use core::f32;
use std::{
    error::Error,
    fmt::{Display, Formatter},
    fs::File,
};

use clap::{Parser, ValueEnum};
use glam::{Vec3, vec3};
use nahara_crablib_color::model::{hsl2rgb, hsv2rgb};

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let mut data = Box::<[u8]>::new_uninit_slice(args.width * args.height * 3);

    for (i, pixel) in data.chunks_exact_mut(3).enumerate() {
        let x = (i % args.width) as f32 / (args.width - 1) as f32;
        let y = 1.0 - (i / args.width) as f32 / (args.height - 1) as f32;
        let Vec3 { x: r, y: g, z: b } = args.sample(x, y) * 255.0;
        let r = r as u8;
        let g = g as u8;
        let b = b as u8;

        // SAFETY: `pixel` is a chunk of 3 elements; the `get_unchecked_mut()` calls will only access items at index 0,
        // 1 and 2.
        unsafe {
            pixel.get_unchecked_mut(0).write(r);
            pixel.get_unchecked_mut(1).write(g);
            pixel.get_unchecked_mut(2).write(b);
        }
    }

    // SAFETY: all elements are intialized from above code
    let data = unsafe { data.assume_init() };

    let file = File::create(args.output)?;
    let mut encoder = png::Encoder::new(file, args.width as u32, args.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&data)?;
    Ok(())
}

/// Generate a gradient bitmap with colors mixed in specific color spaces
#[derive(Parser)]
struct Args {
    /// Path to image output
    #[arg(short, long, default_value_t = "output.png".into())]
    output: String,

    /// Width of the result image
    #[arg(short = 'W', long, default_value_t = 1024)]
    width: usize,

    /// Height of the result image
    #[arg(short = 'H', long, default_value_t = 1024)]
    height: usize,

    /// Red channel axis (RGB only)
    #[arg(long, default_value_t = Axis::X)]
    red: Axis,

    /// Green channel axis (RGB only)
    #[arg(long, default_value_t = Axis::Y)]
    green: Axis,

    /// Blue channel axis (RGB only)
    #[arg(long, default_value_t = Axis::Z)]
    blue: Axis,

    /// Hue channel axis (HSL/HSV only)
    #[arg(long, default_value_t = Axis::X)]
    hue: Axis,

    /// Saturation channel axis (HSL/HSV only)
    #[arg(long, default_value_t = Axis::Z)]
    sat: Axis,

    /// Value channel axis (HSV only)
    #[arg(long, default_value_t = Axis::Y)]
    val: Axis,

    /// Lightness channel axis (HSL/LCH only)
    #[arg(long, default_value_t = Axis::Y)]
    lig: Axis,

    /// Z constant value (default to 1.0 for saturation/value and 0.5 for everything else)
    #[arg(short, long)]
    z: Option<f32>,

    /// Color space to mix the colors
    space: MixingSpace,
}

impl Args {
    fn z(&self) -> f32 {
        self.z.unwrap_or(match self.space {
            MixingSpace::SrgbHsv if let Axis::Z = self.val => 1.0,
            MixingSpace::SrgbHsv | MixingSpace::SrgbHsl if let Axis::Z = self.sat => 1.0,
            _ => 0.5,
        })
    }

    fn sample(&self, x: f32, y: f32) -> Vec3 {
        let input = vec3(x, y, self.z());

        match self.space {
            MixingSpace::Srgb => map_axes(input, self.red, self.green, self.blue),
            MixingSpace::SrgbHsv => hsv2rgb(map_axes(input, self.hue, self.sat, self.val)),
            MixingSpace::SrgbHsl => hsl2rgb(map_axes(input, self.hue, self.sat, self.lig)),
        }
    }
}

#[derive(ValueEnum, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum MixingSpace {
    Srgb,
    SrgbHsv,
    SrgbHsl,
}

#[derive(Clone, Copy, ValueEnum, PartialEq, Eq, PartialOrd, Ord)]
enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    fn select(&self, v: Vec3) -> f32 {
        match self {
            Self::X => v.x,
            Self::Y => v.y,
            Self::Z => v.z,
        }
    }
}

impl Display for Axis {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::X => write!(f, "x"),
            Self::Y => write!(f, "y"),
            Self::Z => write!(f, "z"),
        }
    }
}

#[inline]
fn map_axes(input: Vec3, x: Axis, y: Axis, z: Axis) -> Vec3 {
    vec3(x.select(input), y.select(input), z.select(input))
}
