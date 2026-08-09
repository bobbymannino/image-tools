use std::io::Cursor;

use image::{ImageFormat, ImageReader};

/// Take an image as a byte array and crop it from a point with a size
///
/// # Arguments
///
/// * `image` - The image as a byte array
/// * `x` - The x coordinate of the top-left corner of the crop
/// * `y` - The y coordinate of the top-left corner of the crop
/// * `width` - The width of the crop
/// * `height` - The height of the crop
///
/// # Errors
///
/// Returns an error if the image could not be decoded, the crop area falls
/// outside the image, or the result could not be encoded.
///
/// # Returns
///
/// A byte array of the cropped image, encoded in the same format as the input,
/// or an error message if the image could not be decoded, the crop area falls
/// outside the image, or the result could not be encoded.
pub fn crop(image: &[u8], x: u32, y: u32, width: u32, height: u32) -> Result<Vec<u8>, String> {
    if width == 0 || height == 0 {
        return Err("Crop width and height must be greater than zero".to_string());
    }

    let reader = ImageReader::new(Cursor::new(image))
        .with_guessed_format()
        .map_err(|e| format!("Could not read image: {e}"))?;
    let format = reader.format().ok_or_else(|| "Unrecognised image format".to_string())?;
    let img = reader.decode().map_err(|e| format!("Could not decode image: {e}"))?;

    let right = x.checked_add(width);
    let bottom = y.checked_add(height);
    if right.is_none_or(|r| r > img.width()) || bottom.is_none_or(|b| b > img.height()) {
        return Err(format!(
            "Crop area ({x}, {y}, {width}x{height}) is outside the image ({}x{})",
            img.width(),
            img.height()
        ));
    }

    let cropped = img.crop_imm(x, y, width, height);

    // GIF only encodes a subset of colour types, so normalise to RGBA8.
    let cropped = if format == ImageFormat::Gif {
        image::DynamicImage::ImageRgba8(cropped.to_rgba8())
    } else {
        cropped
    };

    let mut out = Cursor::new(Vec::new());
    cropped
        .write_to(&mut out, format)
        .map_err(|e| format!("Could not encode image: {e}"))?;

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

    #[test]
    fn test_crop_dimensions_and_format() {
        for format in [ImageFormat::Png, ImageFormat::Gif, ImageFormat::Bmp] {
            #[allow(clippy::unwrap_used)]
            let bytes = crop(&test_image(format), 2, 3, 4, 5).unwrap();

            #[allow(clippy::unwrap_used)]
            let reader = ImageReader::new(Cursor::new(&bytes)).with_guessed_format().unwrap();
            assert_eq!(reader.format(), Some(format));

            #[allow(clippy::unwrap_used)]
            let img = reader.decode().unwrap();
            assert_eq!((img.width(), img.height()), (4, 5));
        }
    }

    #[test]
    fn test_crop_pixels() {
        #[allow(clippy::unwrap_used)]
        let bytes = crop(&test_image(ImageFormat::Png), 2, 3, 4, 5).unwrap();
        #[allow(clippy::unwrap_used)]
        let img = image::load_from_memory(&bytes).unwrap().to_rgba8();

        assert_eq!(*img.get_pixel(0, 0), Rgba([50, 75, 0, 255]));
        assert_eq!(*img.get_pixel(3, 4), Rgba([125, 175, 0, 255]));
    }

    #[test]
    fn test_crop_whole_image() {
        assert!(crop(&test_image(ImageFormat::Png), 0, 0, 10, 10).is_ok());
    }

    #[test]
    fn test_crop_out_of_bounds() {
        let bytes = test_image(ImageFormat::Png);
        assert!(crop(&bytes, 8, 0, 4, 4).is_err());
        assert!(crop(&bytes, 0, 8, 4, 4).is_err());
        assert!(crop(&bytes, 0, 0, 11, 10).is_err());
    }

    #[test]
    fn test_crop_zero_size() {
        let bytes = test_image(ImageFormat::Png);
        assert!(crop(&bytes, 0, 0, 0, 4).is_err());
        assert!(crop(&bytes, 0, 0, 4, 0).is_err());
    }

    #[test]
    fn test_crop_invalid_image() {
        assert!(crop(b"not an image at all", 0, 0, 1, 1).is_err());
    }
}
