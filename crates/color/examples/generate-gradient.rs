use core::f32;
use std::{error::Error, fs::File, mem::MaybeUninit, num::NonZero, str::FromStr, thread};

use clap::{Parser, Subcommand, ValueEnum};
use glam::{Vec3, vec3};
use nahara_colorist::{
    builtin::{Oklab, PcsLab, PcsXyz, Scrgb, Srgb},
    profile::RenderingIntent,
    utils::mix_color,
};

const CHANNELS: usize = 3;

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let pixels = cli.width * cli.height;
    let pixels_per_thread = pixels / cli.thread_count.get();
    let mut data = Box::<[u8]>::new_uninit_slice(pixels * CHANNELS);
    let intent = cli.intent.to_colorist();

    thread::scope(|scope| {
        let mut main_slice = &mut *data;

        for worker_id in 0..cli.thread_count.get() - 1 {
            let (worker_slice, extra_slice) = main_slice.split_at_mut(pixels_per_thread * CHANNELS);
            let gradient_type = &cli.ty;
            main_slice = extra_slice;

            scope.spawn(move || {
                render_to_slice(
                    worker_slice,
                    worker_id * pixels_per_thread,
                    cli.width,
                    cli.height,
                    gradient_type,
                    cli.mix_space,
                    intent,
                );
            });
        }

        render_to_slice(
            main_slice,
            (cli.thread_count.get() - 1) * pixels_per_thread,
            cli.width,
            cli.height,
            &cli.ty,
            cli.mix_space,
            intent,
        );
    });

    // SAFETY: the data is initialized in for-loop
    let data = unsafe { data.assume_init() };

    let file = File::create(cli.output.clone())?;
    let mut encoder = png::Encoder::new(file, cli.width as u32, cli.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&data)?;

    if !cli.silent {
        println!("Written to {}", cli.output);
    }

    Ok(())
}

fn render_to_slice(
    slice: &mut [MaybeUninit<u8>],
    start: usize,
    width: usize,
    height: usize,
    ty: &GradientType,
    mix_space: MixingSpace,
    intent: RenderingIntent,
) {
    for (i, pixel) in slice.chunks_exact_mut(3).enumerate() {
        let ix = (i + start) % width;
        let iy = (i + start) / width;
        let x = ix as f32 / (width - 1) as f32;
        let y = iy as f32 / (height - 1) as f32;
        let Vec3 { x, y, z } = ty.sample(x, y, mix_space, intent) * 255.0;
        pixel[0].write(x as u8);
        pixel[1].write(y as u8);
        pixel[2].write(z as u8);
    }
}

/// Generate a gradient bitmap with colors mixed in specific color spaces
#[derive(Parser)]
struct Cli {
    /// Path to image output
    #[arg(short, long, default_value_t = "output.png".into())]
    output: String,

    /// Width of the result image
    #[arg(short = 'W', long, default_value_t = 1024)]
    width: usize,

    /// Height of the result image
    #[arg(short = 'H', long, default_value_t = 1024)]
    height: usize,

    /// Color mixing space
    #[arg(long, value_name = "SPACE", default_value_t = MixingSpace::Srgb)]
    mix_space: MixingSpace,

    /// Rendering intent when converting between sRGB and color mixing space
    #[arg(long, default_value_t = RenderingIntentCli::Relative)]
    intent: RenderingIntentCli,

    /// Silent mode
    #[arg(short = 's', long)]
    silent: bool,

    /// Number of threads to run in parallel
    #[arg(long, value_name = "THREADS", default_value_t = unsafe { NonZero::new_unchecked(1) })]
    thread_count: NonZero<usize>,

    #[command(subcommand)]
    ty: GradientType,
}

#[derive(Subcommand)]
enum GradientType {
    /// Gradient strip
    Strip {
        /// Gradient strip direction
        #[arg(short = 'D', long, default_value_t = Direction::LeftToRight)]
        dir: Direction,

        #[arg(value_name = "#RRGGBB")]
        stops: Vec<Color>,
    },

    /// 4-corner gradient
    Corners {
        /// Top-left corner
        #[arg(short = '1', long, value_name = "#RRGGBB")]
        tl: Color,

        /// Top-right corner
        #[arg(short = '2', long, value_name = "#RRGGBB")]
        tr: Color,

        /// Bottom-left corner
        #[arg(short = '3', long, value_name = "#RRGGBB")]
        bl: Color,

        /// Bottom-left corner
        #[arg(short = '4', long, value_name = "#RRGGBB")]
        br: Color,
    },
}

impl GradientType {
    fn sample(&self, x: f32, y: f32, mix_space: MixingSpace, intent: RenderingIntent) -> Vec3 {
        match self {
            Self::Strip { stops, .. } if stops.len() == 0 => vec3(0.0, 0.0, 0.0),

            Self::Strip { dir, stops } => {
                let p = dir.sample(x, y).clamp(0.0, 1.0);
                let i = p * (stops.len() - 1) as f32;
                let p = i.fract();
                let i = i as usize;

                if i >= stops.len() - 1 {
                    stops.last().expect("len is 1+").0
                } else {
                    let a = stops[i].0;
                    let b = stops[i + 1].0;
                    mix_space.mix_from_srgb(a, b, p, intent)
                }
            }

            Self::Corners { tl, tr, bl, br } => {
                let top = mix_space.mix_from_srgb(tl.0, tr.0, x, intent);
                let bot = mix_space.mix_from_srgb(bl.0, br.0, x, intent);
                mix_space.mix_from_srgb(top, bot, y, intent)
            }
        }
    }
}

#[derive(ValueEnum, Clone, Copy)]
enum Direction {
    LeftToRight,
    RightToLeft,
    TopToBottom,
    BottomToTop,
}

impl ToString for Direction {
    fn to_string(&self) -> String {
        match self {
            Self::LeftToRight => "left-to-right".into(),
            Self::RightToLeft => "right-to-left".into(),
            Self::TopToBottom => "top-to-bottom".into(),
            Self::BottomToTop => "bottom-to-top".into(),
        }
    }
}

impl Direction {
    #[inline]
    fn sample(&self, x: f32, y: f32) -> f32 {
        match self {
            Self::LeftToRight => x,
            Self::RightToLeft => 1.0 - x,
            Self::TopToBottom => y,
            Self::BottomToTop => 1.0 - y,
        }
    }
}

#[derive(ValueEnum, Clone, Copy)]
enum RenderingIntentCli {
    Relative,
    Absolute,
    Perceptual,
    Saturation,
}

impl ToString for RenderingIntentCli {
    fn to_string(&self) -> String {
        match self {
            Self::Relative => "relative".into(),
            Self::Absolute => "absolute".into(),
            Self::Perceptual => "perceptual".into(),
            Self::Saturation => "saturation".into(),
        }
    }
}

impl RenderingIntentCli {
    #[inline]
    fn to_colorist(&self) -> RenderingIntent {
        match self {
            Self::Relative => RenderingIntent::Relative,
            Self::Absolute => RenderingIntent::Absolute,
            Self::Perceptual => RenderingIntent::Perceptual,
            Self::Saturation => RenderingIntent::Saturation,
        }
    }
}

#[derive(ValueEnum, Clone, Copy)]
enum MixingSpace {
    Srgb,
    Scrgb,
    Oklab,
    Xyz,
    Lab,
}

impl ToString for MixingSpace {
    fn to_string(&self) -> String {
        match self {
            Self::Srgb => "srgb".into(),
            Self::Scrgb => "scrgb".into(),
            Self::Oklab => "oklab".into(),
            Self::Xyz => "xyz".into(),
            Self::Lab => "lab".into(),
        }
    }
}

impl MixingSpace {
    #[inline]
    fn mix_from_srgb(&self, a: Vec3, b: Vec3, a_to_b: f32, intent: RenderingIntent) -> Vec3 {
        let mut result = [0.0; 3];
        mix_color(
            &Srgb,
            match self {
                Self::Srgb => &Srgb,
                Self::Scrgb => &Scrgb,
                Self::Oklab => &Oklab,
                Self::Xyz => &PcsXyz,
                Self::Lab => &PcsLab,
            },
            intent,
            &a.to_array(),
            &b.to_array(),
            a_to_b,
            &mut result,
        );
        Vec3::from_array(result)
    }
}

#[derive(Clone, Copy)]
#[repr(transparent)]
pub struct Color(Vec3);

impl FromStr for Color {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            s if s.starts_with('#') && s.len() == 7 => u32::from_str_radix(&s[1..7], 16)
                .map(|v| ((v & 0xFF0000) >> 16, (v & 0x00FF00) >> 8, (v & 0x0000FF)))
                .map(|(r, g, b)| Color(vec3(r as f32, g as f32, b as f32) / 255.0))
                .map_err(|e| e.to_string()),
            _ => Err("Color should starts with '#' followed by 6 hex digits".into()),
        }
    }
}
