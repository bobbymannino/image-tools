//! Mirror an image from the command line.
//!
//! ```text
//! cargo run --example mirror -- <input> <output> <x> <y>
//! ```

use std::{env, fs};

use image_tools::{is_image_file, mirror_image};

const USAGE: &str = "usage: cargo run --example mirror -- <input> <output> <x> <y>";

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [input, output, x, y] = args.as_slice() else {
        return Err(USAGE.to_string());
    };

    for path in [input, output] {
        if !is_image_file(path) {
            return Err(format!("{path} is not a supported image file"));
        }
    }

    let parse = |name: &str, value: &String| value.parse::<bool>().map_err(|e| format!("Could not parse {name} `{value}`: {e}"));

    let bytes = fs::read(input).map_err(|e| format!("Could not read {input}: {e}"))?;
    let mirrored = mirror_image(&bytes, parse("x", x)?, parse("y", y)?)?;

    fs::write(output, &mirrored).map_err(|e| format!("Could not write {output}: {e}"))?;

    println!("Wrote {} bytes to {output}", mirrored.len());

    Ok(())
}
