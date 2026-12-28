#[cfg(test)]
mod tests {

use vulpes_engine::rendering::{Sprite, Framebuffer, Image, Color};

    #[test]
    fn test_draw_sprite() {
        let mut framebuffer = Framebuffer::new(10, 10);

        let img_blue = Image::new(5, 5, vec![Color::BLUE; 25]).unwrap();
        let positive_sprite = Sprite::new(5, 5, img_blue);

        let img_green = Image::new(6, 5, vec![Color::GREEN; 30]).unwrap();
        let left_sprite = Sprite::new(-1, 0, img_green);

        let img_red = Image::new(5, 7, vec![Color::RED; 35]).unwrap();
        let up_sprite = Sprite::new(5, -2, img_red);

        let img_white = Image::new(7, 7, vec![Color::WHITE; 49]).unwrap();
        let out_sprite = Sprite::new(-20, 500, img_white);

        let img_yellow = Image::new(5, 5, vec![Color::YELLOW; 25]).unwrap();
        let right_sprite = Sprite::new(8, 2, img_yellow);

        let img_purple = Image::new(5, 5, vec![Color::PURPLE; 25]).unwrap();
        let bottom_sprite = Sprite::new(2, 8, img_purple);

        positive_sprite.draw(&mut framebuffer);
        left_sprite.draw(&mut framebuffer);
        up_sprite.draw(&mut framebuffer);
        out_sprite.draw(&mut framebuffer);
        right_sprite.draw(&mut framebuffer);
        bottom_sprite.draw(&mut framebuffer);

        for y in 0..framebuffer.height() {
            for x in 0..framebuffer.width() {
                let expected = if (8..=9).contains(&x) && (2..=6).contains(&y) {
                    Color::YELLOW
                } else if (2..=6).contains(&x) && (8..=9).contains(&y) {
                    Color::PURPLE
                } else if (0..=4).contains(&x) && (0..=4).contains(&y) {
                    Color::GREEN
                } else if (5..=9).contains(&x) && (0..=4).contains(&y) {
                    Color::RED
                } else if (5..=9).contains(&x) && (5..=9).contains(&y) {
                    Color::BLUE
                } else {
                    Color::BLACK
                };

                assert_eq!(framebuffer.get_pixel(x, y), Some(expected), "Erreur en ({x}, {y})");
            }
        }
    }

    #[test]
    fn test_draw_scaled_sprite() {
        let mut framebuffer = Framebuffer::new(10, 10);

        let image = Image::new(2, 2, vec![Color::RED, Color::GREEN, Color::BLUE, Color::YELLOW],).unwrap();
        let mut sprite = Sprite::new(2, 2, image);

        sprite.set_scale(2.0, 2.0);
        sprite.draw(&mut framebuffer);

        for y in 0..framebuffer.height() {
            for x in 0..framebuffer.width() {
                let expected = match (x, y) {
                    (2..=3, 2..=3) => Color::RED,
                    (4..=5, 2..=3) => Color::GREEN,
                    (2..=3, 4..=5) => Color::BLUE,
                    (4..=5, 4..=5) => Color::YELLOW,
                    _ => Color::BLACK,
                };

                assert_eq!(framebuffer.get_pixel(x, y), Some(expected));
            }
        }
    }
}