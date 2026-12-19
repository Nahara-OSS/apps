use core::f32;
use std::{error::Error, fs::File, str::FromStr};

#[cfg(not(feature = "wesl"))]
use std::{mem::MaybeUninit, num::NonZero, thread};

use clap::{Parser, Subcommand, ValueEnum};
use glam::{Vec3, vec3};
use nahara_colorist::{
    builtin::{Oklab, PcsLab, PcsXyz, Scrgb, Srgb},
    profile::{ColorProfile, RenderingIntent},
};

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    let data = render(&cli)?;
    let file = File::create(cli.output.clone())?;
    let mut encoder = png::Encoder::new(file, cli.width as u32, cli.height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&data)?;

    if !cli.silent {
        println!("Written to {}", cli.output);
    }

    Ok(())
}

#[cfg(not(feature = "wesl"))]
fn render(cli: &Cli) -> Result<Box<[u8]>, Box<dyn Error>> {
    fn render_to_slice(
        slice: &mut [MaybeUninit<u8>],
        start: usize,
        width: usize,
        height: usize,
        ty: &GradientType,
        mix_space: MixingSpace,
        intent: RenderingIntent,
    ) {
        for (i, pixel) in slice.chunks_exact_mut(4).enumerate() {
            let ix = (i + start) % width;
            let iy = (i + start) / width;
            let x = ix as f32 / (width - 1) as f32;
            let y = iy as f32 / (height - 1) as f32;
            let Vec3 { x, y, z } = ty.sample(x, y, mix_space, intent) * 255.0;
            pixel[0].write(x as u8);
            pixel[1].write(y as u8);
            pixel[2].write(z as u8);
            pixel[3].write(255);
        }
    }

    let pixels = cli.width * cli.height;
    let pixels_per_thread = pixels / cli.thread_count.get();
    let mut data = Box::<[u8]>::new_uninit_slice(pixels * 4);
    let intent = cli.intent.to_colorist();

    thread::scope(|scope| {
        let mut main_slice = &mut *data;

        for worker_id in 0..cli.thread_count.get() - 1 {
            let (worker_slice, extra_slice) = main_slice.split_at_mut(pixels_per_thread * 4);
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
    Ok(unsafe { data.assume_init() })
}

#[cfg(feature = "wesl")]
fn render(cli: &Cli) -> Result<Box<[u8]>, Box<dyn Error>> {
    use pollster::FutureExt;
    use wgpu::util::AlignTo;

    let mix_space = cli.mix_space;
    let intent = cli.intent.to_colorist();
    let gpu = wgpu::Instance::default();
    let adapter = gpu.request_adapter(&Default::default()).block_on()?;
    let (device, queue) = adapter.request_device(&Default::default()).block_on()?;
    let bytes_per_row = (cli.width * 4).align_to(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as usize);
    let out_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: (bytes_per_row * cli.height) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        dimension: wgpu::TextureDimension::D2,
        size: wgpu::Extent3d {
            width: cli.width as u32,
            height: cli.height as u32,
            ..Default::default()
        },
        mip_level_count: 1,
        sample_count: 1,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });

    let render_commands = cli.ty.encode_render_commands(
        &device,
        &texture.create_view(&Default::default()),
        mix_space,
        intent,
    )?;
    let copy_commands = {
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfoBase {
                texture: &texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfoBase {
                buffer: &out_buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row as u32),
                    rows_per_image: Some(cli.height as u32),
                },
            },
            wgpu::Extent3d {
                width: cli.width as u32,
                height: cli.height as u32,
                ..Default::default()
            },
        );
        encoder.finish()
    };

    queue.submit([render_commands, copy_commands]);
    out_buffer.map_async(wgpu::MapMode::Read, .., |_| ());
    device.poll(wgpu::PollType::wait_indefinitely())?;

    // SAFETY: The content will be populated in the for-loop
    let data = Box::<[u8]>::new_uninit_slice(cli.width * cli.height * 4);
    let mut data = unsafe { data.assume_init() };

    if bytes_per_row == cli.width * 4 {
        // fast path if aligned
        data.copy_from_slice(&*out_buffer.get_mapped_range(..)?);
    } else {
        for (row, row_data) in (&*out_buffer.get_mapped_range(..)?)
            .chunks_exact(bytes_per_row)
            .enumerate()
        {
            let out = &mut data[row * cli.width * 4..(row + 1) * cli.width * 4];
            let src = &row_data[0..cli.width * 4];
            out.copy_from_slice(src);
        }
    }

    Ok(data)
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
    #[cfg(not(feature = "wesl"))]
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
    #[cfg(not(feature = "wesl"))]
    fn sample(&self, x: f32, y: f32, mix_space: MixingSpace, intent: RenderingIntent) -> Vec3 {
        match self {
            Self::Strip { stops, .. } if stops.len() == 0 => vec3(0.0, 0.0, 0.0),

            Self::Strip { dir, stops } => {
                let p = dir.sample(x, y).clamp(0.0, 1.0);
                let i = p * (stops.len() - 1) as f32;
                let p = i.fract();
                let i = i as usize;

                if i >= stops.len() - 1 {
                    stops.last().expect("len is 1+").inner
                } else {
                    let a = stops[i].inner;
                    let b = stops[i + 1].inner;
                    mix_space.mix_from_srgb(a, b, p, intent)
                }
            }

            Self::Corners { tl, tr, bl, br } => {
                let top = mix_space.mix_from_srgb(tl.inner, tr.inner, x, intent);
                let bot = mix_space.mix_from_srgb(bl.inner, br.inner, x, intent);
                mix_space.mix_from_srgb(top, bot, y, intent)
            }
        }
    }

    #[cfg(feature = "wesl")]
    fn encode_render_commands(
        &self,
        device: &wgpu::Device,
        target: &wgpu::TextureView,
        mix_space: MixingSpace,
        intent: RenderingIntent,
    ) -> Result<wgpu::CommandBuffer, Box<dyn Error>> {
        use wesl::{
            Compiler,
            resolver::{PackageResolver, Router, VirtualResolver},
            syntax::ModulePath,
        };

        let mut router = Router::new();
        router.mount_resolver(
            ModulePath::from_path("/mixer"),
            mix_space.generate_wesl().ok_or(format!(
                "{} does not support GPU-accelerated color mixing",
                mix_space.to_string()
            ))?,
        );

        let mut packages = PackageResolver::new();
        packages.add_package(&nahara_colorist::wesl::PACKAGE);
        router.mount_fallback_resolver(packages);

        match self {
            Self::Strip { dir, stops } => {
                let mut generated = VirtualResolver::new();
                generated.add_module(
                    ModulePath::from_path("/constants"),
                    format!(
                        "
                        public const INTENT: u32 = {};
                        public const LUT_SIZE: u32 = {};
                        public const LUT: array<vec3f, LUT_SIZE> = array({});
                        ",
                        intent as u32,
                        stops.len(),
                        stops
                            .iter()
                            .map(|c| format!("vec3f({}, {}, {})", c.inner.x, c.inner.y, c.inner.z))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                    .into(),
                );
                generated.add_translation_unit(
                    ModulePath::from_path("/directional"),
                    dir.generate_wesl(),
                );
                generated.add_module(
                    ModulePath::new_root(),
                    stringify!(
                        import self::constants::{INTENT, LUT, LUT_SIZE};
                        import self::mixer::{Color, mixColor};
                        import self::directional::uvToProgress;

                        struct LutLookup {
                            a: Color,
                            b: Color,
                            a_to_b: f32,
                        }

                        struct VertexOut {
                            @builtin(position) position: vec4f,
                            @location(0) uv: vec2f,
                        }

                        const VERTICES: array<VertexOut, 4> = array(
                            VertexOut(vec4f(-1.0,  1.0, 0.0, 1.0), vec2f(0.0, 0.0)),
                            VertexOut(vec4f( 1.0,  1.0, 0.0, 1.0), vec2f(1.0, 0.0)),
                            VertexOut(vec4f(-1.0, -1.0, 0.0, 1.0), vec2f(0.0, 1.0)),
                            VertexOut(vec4f( 1.0, -1.0, 0.0, 1.0), vec2f(1.0, 1.0)),
                        );

                        fn lutLookup(x: f32) -> LutLookup {
                            let xn = clamp(x, 0.0, 1.0) * f32(LUT_SIZE - 1);
                            let a_to_b = fract(xn);
                            let ai = u32(xn);
                            let bi = clamp(ai + 1, 0, LUT_SIZE - 1);
                            return LutLookup(LUT[ai], LUT[bi], a_to_b);
                        }

                        @vertex
                        fn vertexMain(@builtin(vertex_index) vi: u32) -> VertexOut {
                            return VERTICES[vi];
                        }

                        @fragment
                        fn fragmentMain(vo: VertexOut) -> @location(0) vec4f {
                            let result = lutLookup(uvToProgress(vo.uv));
                            let srgb = mixColor(result.a, result.b, result.a_to_b, INTENT);
                            return vec4f(srgb, 1.0);
                        }
                    )
                    .into(),
                );
                router.mount_resolver(ModulePath::new_root(), generated);
            }

            Self::Corners { tl, tr, bl, br } => {
                let mut generated = VirtualResolver::new();
                generated.add_module(
                    ModulePath::from_path("/constants"),
                    format!(
                        "
                        public const INTENT: u32 = {};
                        public const TL: vec3f = vec3f({}, {}, {});
                        public const TR: vec3f = vec3f({}, {}, {});
                        public const BL: vec3f = vec3f({}, {}, {});
                        public const BR: vec3f = vec3f({}, {}, {});
                        ",
                        intent as u32,
                        tl.inner.x,
                        tl.inner.y,
                        tl.inner.z,
                        tr.inner.x,
                        tr.inner.y,
                        tr.inner.z,
                        bl.inner.x,
                        bl.inner.y,
                        bl.inner.z,
                        br.inner.x,
                        br.inner.y,
                        br.inner.z
                    )
                    .into(),
                );
                generated.add_module(
                    ModulePath::new_root(),
                    stringify!(
                        import self::constants::{INTENT, TL, TR, BL, BR};
                        import self::mixer::mixColor;

                        struct VertexOut {
                            @builtin(position) position: vec4f,
                            @location(0) uv: vec2f,
                        }

                        const VERTICES: array<VertexOut, 4> = array(
                            VertexOut(vec4f(-1.0,  1.0, 0.0, 1.0), vec2f(0.0, 0.0)),
                            VertexOut(vec4f( 1.0,  1.0, 0.0, 1.0), vec2f(1.0, 0.0)),
                            VertexOut(vec4f(-1.0, -1.0, 0.0, 1.0), vec2f(0.0, 1.0)),
                            VertexOut(vec4f( 1.0, -1.0, 0.0, 1.0), vec2f(1.0, 1.0)),
                        );

                        @vertex
                        fn vertexMain(@builtin(vertex_index) vi: u32) -> VertexOut {
                            return VERTICES[vi];
                        }

                        @fragment
                        fn fragmentMain(vo: VertexOut) -> @location(0) vec4f {
                            let t = mixColor(TL, TR, vo.uv.x, INTENT);
                            let b = mixColor(BL, BR, vo.uv.x, INTENT);
                            let srgb = mixColor(t, b, vo.uv.y, INTENT);
                            return vec4f(srgb, 1.0);
                        }
                    )
                    .into(),
                );
                router.mount_resolver(ModulePath::new_root(), generated);
            }
        }

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(
                Compiler::default()
                    .with_resolver(router)
                    .compile_root()?
                    .to_string()
                    .into(),
            ),
        });

        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            cache: None,
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..Default::default()
            },
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vertexMain"),
                buffers: &[],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fragmentMain"),
                targets: &[Some(wgpu::ColorTargetState {
                    format: wgpu::TextureFormat::Rgba8Unorm,
                    blend: Default::default(),
                    write_mask: Default::default(),
                })],
                compilation_options: Default::default(),
            }),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
        });

        let mut encoder = device.create_command_encoder(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
                depth_slice: None,
                resolve_target: None,
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        // pass.set_bind_group(0, Some(&bind_group), &[]);
        pass.draw(0..4, 0..1);
        drop(pass);
        Ok(encoder.finish())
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
    #[cfg(not(feature = "wesl"))]
    #[inline]
    fn sample(&self, x: f32, y: f32) -> f32 {
        match self {
            Self::LeftToRight => x,
            Self::RightToLeft => 1.0 - x,
            Self::TopToBottom => y,
            Self::BottomToTop => 1.0 - y,
        }
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn generate_wesl(&self) -> wesl::syntax::TranslationUnit {
        wesl::syntax::TranslationUnit::from_str(match self {
            Self::LeftToRight => "public fn uvToProgress(uv: vec2f) -> f32 { return uv.x; }",
            Self::RightToLeft => "public fn uvToProgress(uv: vec2f) -> f32 { return 1.0 - uv.x; }",
            Self::TopToBottom => "public fn uvToProgress(uv: vec2f) -> f32 { return uv.y; }",
            Self::BottomToTop => "public fn uvToProgress(uv: vec2f) -> f32 { return 1.0 - uv.y; }",
        })
        .unwrap()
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
    fn to_color_profile(&self) -> &dyn ColorProfile {
        match self {
            Self::Srgb => &Srgb,
            Self::Scrgb => &Scrgb,
            Self::Oklab => &Oklab,
            Self::Xyz => &PcsXyz,
            Self::Lab => &PcsLab,
        }
    }

    #[cfg(not(feature = "wesl"))]
    #[inline]
    fn mix_from_srgb(&self, a: Vec3, b: Vec3, a_to_b: f32, intent: RenderingIntent) -> Vec3 {
        use nahara_colorist::utils::mix_color;

        let mut result = [0.0; 3];
        mix_color(
            &Srgb,
            self.to_color_profile(),
            intent,
            &a.to_array(),
            &b.to_array(),
            a_to_b,
            &mut result,
        );
        Vec3::from_array(result)
    }

    #[cfg(feature = "wesl")]
    #[inline]
    fn generate_wesl(&self) -> Option<impl wesl::Resolver + use<>> {
        use std::borrow::Cow;

        use wesl::{
            resolver::{Router, VirtualResolver},
            syntax::ModulePath,
        };

        let mut router = Router::new();
        router.mount_resolver(ModulePath::from_path("/src_profile"), Srgb.generate_wesl()?);
        router.mount_resolver(
            ModulePath::from_path("/mix_profile"),
            self.to_color_profile().generate_wesl()?,
        );
        router.mount_resolver(ModulePath::from_path("/"), {
            let mut resolver = VirtualResolver::new();
            resolver.add_module(
                ModulePath::from_path("/"),
                Cow::Borrowed(stringify!(
                    import self::src_profile::{toPcs as srcToPcs, fromPcs as srcFromPcs};
                    import self::mix_profile::{toPcs as mixToPcs, fromPcs as mixFromPcs};

                    public import self::src_profile::Color;

                    public fn mixColor(a: Color, b: Color, a_to_b: f32, intent: u32) -> Color {
                        let mix_a = mixFromPcs(srcToPcs(a, intent), intent);
                        let mix_b = mixFromPcs(srcToPcs(b, intent), intent);
                        let mix_c = self::mix_profile::mixColor(mix_a, mix_b, a_to_b);
                        return srcFromPcs(mixToPcs(mix_c, intent), intent);
                    }
                )),
            );
            resolver
        });

        Some(router)
    }
}

#[derive(Clone, Copy)]
#[repr(C, align(16))]
pub struct Color {
    inner: Vec3,
    pad: [u8; 4],
}

impl FromStr for Color {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            s if s.starts_with('#') && s.len() == 7 => u32::from_str_radix(&s[1..7], 16)
                .map(|v| ((v & 0xFF0000) >> 16, (v & 0x00FF00) >> 8, (v & 0x0000FF)))
                .map(|(r, g, b)| Color {
                    inner: vec3(r as f32, g as f32, b as f32) / 255.0,
                    pad: [0; 4],
                })
                .map_err(|e| e.to_string()),
            _ => Err("Color should starts with '#' followed by 6 hex digits".into()),
        }
    }
}
