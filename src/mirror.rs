use std::io::Cursor;

use image::{ImageFormat, ImageReader};

/// Take an image as a byte array and mirror it on either axis
///
/// # Arguments
///
/// * `image` - The image as a byte array
/// * `x` - Mirror across the x axis, swapping top and bottom
/// * `y` - Mirror across the y axis, swapping left and right
///
/// # Errors
///
/// Returns an error if the image could not be decoded or the result could not
/// be encoded.
///
/// # Returns
///
/// A byte array of the mirrored image, encoded in the same format as the input,
/// or an error message if the image could not be decoded or the result could
/// not be encoded. Passing `false` for both axes returns the image unchanged,
/// though it is still decoded and re-encoded.
pub fn mirror(image: &[u8], x: bool, y: bool) -> Result<Vec<u8>, String> {
    let reader = ImageReader::new(Cursor::new(image))
        .with_guessed_format()
        .map_err(|e| format!("Could not read image: {e}"))?;
    let format = reader.format().ok_or_else(|| "Unrecognised image format".to_string())?;
    let mut img = reader.decode().map_err(|e| format!("Could not decode image: {e}"))?;

    if x {
        img = img.flipv();
    }
    if y {
        img = img.fliph();
    }

    // GIF only encodes a subset of colour types, so normalise to RGBA8.
    let img = if format == ImageFormat::Gif {
        image::DynamicImage::ImageRgba8(img.to_rgba8())
    } else {
        img
    };

    let mut out = Cursor::new(Vec::new());
    img.write_to(&mut out, format).map_err(|e| format!("Could not encode image: {e}"))?;

    Ok(out.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{DynamicImage, Rgba, RgbaImage};

    fn test_image(format: ImageFormat) -> Vec<u8> {
        let mut img = RgbaImage::new(10, 10);
        for (x, y, pixel) in img.enumerate_pixels_mut() {
            #[allow(clippy::unwrap_used)]
            let x = u8::try_from(x).unwrap();
            #[allow(clippy::unwrap_used)]
            let y = u8::try_from(y).unwrap();
            *pixel = Rgba([x * 25, y * 25, 0, 255]);
        }

        let mut out = Cursor::new(Vec::new());
        #[allow(clippy::unwrap_used)]
        DynamicImage::ImageRgba8(img).write_to(&mut out, format).unwrap();
        out.into_inner()
    }

    fn mirrored(x: bool, y: bool) -> image::RgbaImage {
        #[allow(clippy::unwrap_used)]
        let bytes = mirror(&test_image(ImageFormat::Png), x, y).unwrap();
        #[allow(clippy::unwrap_used)]
        image::load_from_memory(&bytes).unwrap().to_rgba8()
    }

    #[test]
    fn test_mirror_dimensions_and_format() {
        for format in [ImageFormat::Png, ImageFormat::Gif, ImageFormat::Bmp] {
            #[allow(clippy::unwrap_used)]
            let bytes = mirror(&test_image(format), true, true).unwrap();

            #[allow(clippy::unwrap_used)]
            let reader = ImageReader::new(Cursor::new(&bytes)).with_guessed_format().unwrap();
            assert_eq!(reader.format(), Some(format));

            #[allow(clippy::unwrap_used)]
            let img = reader.decode().unwrap();
            assert_eq!((img.width(), img.height()), (10, 10));
        }
    }

    #[test]
    fn test_mirror_x_swaps_top_and_bottom() {
        let img = mirrored(true, false);

        // The original top-left pixel is (0, 0) => [0, 0, 0, 255].
        assert_eq!(*img.get_pixel(0, 9), Rgba([0, 0, 0, 255]));
        assert_eq!(*img.get_pixel(0, 0), Rgba([0, 225, 0, 255]));
    }

    #[test]
    fn test_mirror_y_swaps_left_and_right() {
        let img = mirrored(false, true);

        assert_eq!(*img.get_pixel(9, 0), Rgba([0, 0, 0, 255]));
        assert_eq!(*img.get_pixel(0, 0), Rgba([225, 0, 0, 255]));
    }

    #[test]
    fn test_mirror_both_axes() {
        let img = mirrored(true, true);

        assert_eq!(*img.get_pixel(9, 9), Rgba([0, 0, 0, 255]));
        assert_eq!(*img.get_pixel(0, 0), Rgba([225, 225, 0, 255]));
    }

    #[test]
    fn test_mirror_neither_axis_is_unchanged() {
        let img = mirrored(false, false);

        assert_eq!(*img.get_pixel(0, 0), Rgba([0, 0, 0, 255]));
        assert_eq!(*img.get_pixel(9, 9), Rgba([225, 225, 0, 255]));
    }

    #[test]
    fn test_mirror_twice_is_identity() {
        let original = test_image(ImageFormat::Png);
        #[allow(clippy::unwrap_used)]
        let once = mirror(&original, true, true).unwrap();
        #[allow(clippy::unwrap_used)]
        let twice = mirror(&once, true, true).unwrap();

        assert_eq!(original, twice);
    }

    #[test]
    fn test_mirror_invalid_image() {
        assert!(mirror(b"not an image at all", true, true).is_err());
    }
}
