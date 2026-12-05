use core::f32;
use std::{error::Error, f32::consts::PI, fs::File, io::BufWriter};

use clap::Parser;
use nahara_crablib_color::{
    model::lch2lab,
    profile::{BuiltinColorProfile, ColorProfile},
};
use nahara_crablib_math::vector::Vec3;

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

    /// Constant luminance value
    #[arg(long)]
    luminance: Option<f32>,

    /// Constant chroma value
    #[arg(long)]
    chroma: Option<f32>,

    /// Constant hue value
    #[arg(long)]
    hue: Option<f32>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let data: Vec<_> = (0..args.height)
        .flat_map(|_| {
            (0..=(args.width - 1)).flat_map(|i| {
                let p = i as f32 / (args.width as f32 - 1.0);
                let l = args.luminance.unwrap_or(p);
                let c = args.chroma.unwrap_or(p);
                let h = args.hue.map(|h| h.to_radians()).unwrap_or(p * PI * 2.0);
                let oklab: Vec3<f32> = lch2lab((l, c, h));
                let pcs = BuiltinColorProfile::Oklab.device_to_pcs(oklab);
                let srgb = BuiltinColorProfile::Srgb.pcs_to_device(pcs);
                let Vec3 { x, y, z }: Vec3<u8> = (srgb * Vec3::from(255.0)).as_();
                [x, y, z]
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
