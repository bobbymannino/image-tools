/// Check if a file has a valid image extension.
#[must_use = "use the result"]
pub fn is_image_file(image_path: &str) -> bool {
    let Some(index) = image_path.rfind('.') else {
        return false;
    };
    let extension = &image_path[index + 1..].to_lowercase();
    matches!(extension.as_str(), "jpg" | "jpeg" | "png" | "gif" | "bmp")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_check_image_ext() {
        assert!(is_image_file("image.jpg"));
        assert!(is_image_file("image.jpeg"));
        assert!(is_image_file("image.png"));
        assert!(is_image_file("image.gif"));
        assert!(is_image_file("image.bmp"));
        assert!(!is_image_file("image.svg"));
        assert!(!is_image_file("image.jpegg"));
        assert!(!is_image_file("image.txt"));
        assert!(!is_image_file("image.avif"));
        assert!(!is_image_file("image.webp"));
    }
}
