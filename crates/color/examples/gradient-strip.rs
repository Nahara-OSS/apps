use core::f32;
use std::{error::Error, fs::File, io::BufWriter};

use clap::{Parser, ValueEnum};
use glam::Vec3;
use nahara_crablib_color::model::{hsl2rgb, hsv2rgb};

/// Generate a gradient strip with color mixed in Oklab color space
#[derive(Parser)]
struct Args {
    /// Path to image output
    #[arg(short, long, default_value_t = "gradient-strip.png".into())]
    output: String,

    /// Width of the result image
    #[arg(short = 'W', long, default_value_t = 1024)]
    width: u32,

    /// Height of the result image
    #[arg(short = 'H', long, default_value_t = 256)]
    height: u32,

    /// Gradient sampling space
    #[arg(short, long)]
    space: SamplingSpace,

    /// Saturation/chroma value
    #[arg(short, long, default_value_t = 1.0)]
    z: f32,
}

#[derive(ValueEnum, Clone)]
enum SamplingSpace {
    Hsl,
    Hsv,
}

impl SamplingSpace {
    pub fn sample_gradient(&self, x: f32, y: f32, z: f32) -> (f32, f32, f32) {
        match self {
            Self::Hsl => hsl2rgb(Vec3::new(x, z, y)).into(),
            Self::Hsv => hsv2rgb(Vec3::new(x, z, y)).into(),
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let space = args.space;
    let data: Vec<_> = (0..args.height)
        .flat_map(|y| {
            let y = 1.0 - y as f32 / (args.height - 1) as f32;
            let space = space.clone();
            (0..args.width).flat_map(move |x| {
                let x = x as f32 / (args.width - 1) as f32;
                let v = (&space).sample_gradient(x, y, args.z);
                let r = (v.0 * 255.0) as u8;
                let g = (v.1 * 255.0) as u8;
                let b = (v.2 * 255.0) as u8;
                [r, g, b]
            })
        })
        .collect();

    let file = File::create(args.output)?;
    let ref mut w = BufWriter::new(file);
    let mut encoder = png::Encoder::new(w, args.width, args.height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&data)?;
    Ok(())
}
