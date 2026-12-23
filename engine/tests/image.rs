#[cfg(test)]
mod tests {

use vulpes_engine::rendering::{Color, Image};

    #[test]
    fn test_creation_image() {
        let mut img = Image::new_dimensions(10, 10).unwrap();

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

        let img = Image::new_dimensions(10, 10);
        assert!(img.is_ok());

        let img_wrong_pixels = Image::new(10, 10, Vec::new());
        assert!(img_wrong_pixels.is_err());

        let img_wrong_dimensions = Image::new_dimensions(u32::MAX, 2);
        assert!(img_wrong_dimensions.is_err());
    }

    #[test]
    fn test_load() {
        let res = Image::load(r"C:\Users\anton\OneDrive\Images\Avatar\Eternal2F0x\foxy.png");
        assert!(res.is_ok());

        let img = res.unwrap();
        assert!(img.width() > 0);
        assert!(img.height() > 0);

        let err = Image::load(r"toto.png");
        assert!(err.is_err());
    }
}