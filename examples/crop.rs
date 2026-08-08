//! Crop an image from the command line.
//!
//! ```text
//! cargo run --example crop -- <input> <output> <x> <y> <width> <height>
//! ```

use std::{env, fs};

use image_tools::{crop_image, is_image_file};

const USAGE: &str = "usage: cargo run --example crop -- <input> <output> <x> <y> <width> <height>";

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [input, output, x, y, width, height] = args.as_slice() else {
        return Err(USAGE.to_string());
    };

    for path in [input, output] {
        if !is_image_file(path) {
            return Err(format!("{path} is not a supported image file"));
        }
    }

    let parse = |name: &str, value: &String| {
        value
            .parse::<u32>()
            .map_err(|e| format!("Could not parse {name} `{value}`: {e}"))
    };

    let bytes = fs::read(input).map_err(|e| format!("Could not read {input}: {e}"))?;
    let cropped = crop_image(
        &bytes,
        parse("x", x)?,
        parse("y", y)?,
        parse("width", width)?,
        parse("height", height)?,
    )?;

    fs::write(output, &cropped).map_err(|e| format!("Could not write {output}: {e}"))?;

    println!("Wrote {} bytes to {output}", cropped.len());

    Ok(())
}
