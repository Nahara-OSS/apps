use clap::Parser;
use glam::{Vec2, vec2};
use nahara_crablib_geometry::bezier::adaptive_cubic_bezier;
use std::{error::Error, fs::File, io::Write};

/// Plot bezier curve with adaptive cubic bezier curve algorithm
#[derive(Parser, Debug)]
struct Args {
    /// Path to save the plotted curve
    #[arg(short, long, default_value = "output.svg")]
    output: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = Args::parse();
    let mut file = File::create(args.output)?;

    file.write(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"100\"><path stroke=\"red\" fill=\"none\" d=\"M0,100"
            .as_bytes(),
    )?;

    for Vec2 { x, y } in adaptive_cubic_bezier(
        vec2(0.0, 100.0),
        vec2(50.0, 100.0),
        vec2(50.0, 0.0),
        vec2(100.0, 0.0),
        0.5,
    )
    .skip(1)
    {
        file.write(format!(" L{},{}", x, y).as_bytes())?;
    }

    file.write("\" /></svg>".as_bytes())?;
    Ok(())
}
