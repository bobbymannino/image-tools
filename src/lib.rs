mod crop;
mod mirror;
mod utils;

use wasm_bindgen::prelude::*;

pub use crop::crop as crop_image;
pub use mirror::mirror as mirror_image;
pub use utils::is_image_file;

/// Crop an image, given as bytes, from a point with a size.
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
/// * `image` - The image cannot be decoded
/// * `x`, `y`, `width`, `height` - The crop area falls outside the image or has zero size
///
/// # Returns
///
/// The cropped image bytes, encoded in the same format as the input,
/// or throws a JS error with the failure reason.
#[wasm_bindgen(js_name = crop)]
pub fn crop_wasm(image: &[u8], x: u32, y: u32, width: u32, height: u32) -> Result<Vec<u8>, JsError> {
    crop::crop(image, x, y, width, height).map_err(|e| JsError::new(&e))
}

/// Mirror an image, given as bytes, on either axis.
///
/// # Arguments
///
/// * `image` - The image as a byte array
/// * `x` - Mirror across the x axis, swapping top and bottom
/// * `y` - Mirror across the y axis, swapping left and right
///
/// # Errors
///
/// * `image` - The image cannot be decoded
///
/// # Returns
///
/// The mirrored image bytes, encoded in the same format as the input,
/// or throws a JS error with the failure reason.
#[wasm_bindgen(js_name = mirror)]
pub fn mirror_wasm(image: &[u8], x: bool, y: bool) -> Result<Vec<u8>, JsError> {
    mirror::mirror(image, x, y).map_err(|e| JsError::new(&e))
}

/// Check if a file has a valid image extension.
///
/// # Arguments
///
/// * `image_path` - The file name or path to check
///
/// # Returns
///
/// A boolean indicating whether the file has a valid image extension.
#[wasm_bindgen(js_name = isImageFile)]
#[must_use = "use the result"]
pub fn is_image_file_wasm(image_path: &str) -> bool {
    utils::is_image_file(image_path)
}
