#[cfg(test)]
mod tests {

use vulpes_engine::rendering::{Color, Image};

    #[test]
    fn test_creation_image() {
        let mut img = Image::new(10, 10);

        assert_eq!(img.width(), 10);
        assert_eq!(img.height(), 10);

        for y in 0..=img.height() {
            for x in 0..=img.width() {
                if x == img.width() || y == img.height() {
                    assert_eq!(img.get_pixel(x, y), None);
                    img.set_pixel(x, y, Color::BLACK);
                    assert_eq!(img.get_pixel(x, y), None);
                } else {
                    assert_eq!(img.get_pixel(x, y), Some(Color::TRANSPARENT));
                    img.set_pixel(x, y, Color::BLACK);
                    assert_eq!(img.get_pixel(x, y), Some(Color::BLACK));
                }
            }
        }
    }
}