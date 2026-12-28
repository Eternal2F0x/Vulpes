#[cfg(test)]
mod tests {

use vulpes_engine::rendering::{Color, Framebuffer, Image, framebuffer};

    #[test]
    fn test_framebuffer_creation() {
        let framebuffer = Framebuffer::new(10, 10);

        assert_eq!(framebuffer.width(), 10);
        assert_eq!(framebuffer.height(), 10);
    }

    #[test]
    fn test_framebuffer_draw_rectangle() {
        let mut framebuffer = Framebuffer::new(10, 10);

        for i in 0..6 {
            match i {
                0 => framebuffer.draw_rectangle(2, 1, 3, 2, Color::RED),
                1 => framebuffer.draw_rectangle(3, 3, 10, 10, Color::RED),
                2 => framebuffer.draw_rectangle(10, 10, 5, 5, Color::RED),
                3 => framebuffer.draw_rectangle(2, 2, 0, 5, Color::RED),
                4 => framebuffer.draw_rectangle(2, 2, 5, 0, Color::RED),
                5 => framebuffer.draw_rectangle(0, 0, 20, 10, Color::RED),
                _ => return,
            }

            for y in 0..framebuffer.height(){
                for x in 0..framebuffer.width() {
                    match i {
                        0 => {
                            let expected = if (2..5).contains(&x) && (1..3).contains(&y)  {Color::RED} else {Color::BLACK};
                            assert_eq!(framebuffer.get_pixel(x, y), Some(expected));
                        }
                        1 => {
                            let expected = if x >= 3 && y >= 3 {Color::RED} else {Color::BLACK};
                            assert_eq!(framebuffer.get_pixel(x, y), Some(expected));
                        }
                        2..=4 => {
                            assert_eq!(framebuffer.get_pixel(x, y), Some(Color::BLACK));
                        }
                        5 => {
                            assert_eq!(framebuffer.get_pixel(x, y), Some(Color::RED));
                        }
                        _ => return,
                    }
                }
            }
            framebuffer.clear(Color::BLACK);

        }
    }

    #[test]
    fn test_draw_line_classic() {
        let mut framebuffer = Framebuffer::new(10, 10);

        for i in 0..6{
            match i {
                0 => framebuffer.draw_line(4, 3, 4, 3, Color::BLUE),
                1 => framebuffer.draw_line(4, 3, 4, 8, Color::BLUE),
                2 => framebuffer.draw_line(3, 4, 8, 4, Color::BLUE),
                3 => framebuffer.draw_line(-3, 3, 5, 3, Color::BLUE),
                4 => framebuffer.draw_line(3, -3, 3, 5, Color::BLUE),
                5 => framebuffer.draw_line(-3, -3, -1, -1, Color::BLUE),
                _ => return,
            }

            for y in 0..framebuffer.height() {
                for x in 0..framebuffer.width() {
                    match i {
                        0 => { 
                            let expected = if x == 4 && y == 3 { Color::BLUE } else { Color::BLACK };
                            assert_eq!(framebuffer.get_pixel(x, y), Some(expected), "1 seul pixel");
                        }
                        1 => {
                            let expected = if (3..=8).contains(&y) && x == 4 { Color::BLUE } else { Color::BLACK };
                            assert_eq!(framebuffer.get_pixel(x, y), Some(expected), "Ligne Verticale");
                        }
                        2 => {
                            let expected = if (3..=8).contains(&x) && y == 4 { Color::BLUE } else { Color::BLACK };
                            assert_eq!(framebuffer.get_pixel(x, y), Some(expected), "Ligne Horizontale");
                        }
                        3 => {
                            let expected = if (0..=5).contains(&x) && y == 3{ Color::BLUE } else { Color::BLACK };
                            assert_eq!(framebuffer.get_pixel(x, y), Some(expected), "Partie visible uniquement verticale");
                        }
                        4 => {
                            let expected = if (0..=5).contains(&y) && x == 3 { Color::BLUE } else { Color::BLACK };
                            assert_eq!(framebuffer.get_pixel(x, y), Some(expected), "Partie visible uniquement horizontale");
                        }
                        5 => {
                            assert_eq!(framebuffer.get_pixel(x, y), Some(Color::BLACK), "Aucun pixel");
                        }
                        _ => return,
                    }
                }
            }
            framebuffer.clear(Color::BLACK);
        }
    }

    #[test]
    fn test_draw_line_diagonal() {
        let mut framebuffer = Framebuffer::new(10, 10);

        for i in 0..12 {
            match i {
                0 => framebuffer.draw_line(2, 2, 8, 5, Color::BLUE),
                1 => framebuffer.draw_line(2, 2, 5, 8, Color::BLUE),
                2 => framebuffer.draw_line(8, 2, 2, 8, Color::BLUE),
                3 => framebuffer.draw_line(2, 8, 8, 2, Color::BLUE),
                4 => framebuffer.draw_line(2, 2, 2, 8, Color::BLUE),
                5 => framebuffer.draw_line(2, 2, 8, 2, Color::BLUE),
                6 => framebuffer.draw_line(-5, 2, -5, 8, Color::BLUE),
                7 => framebuffer.draw_line(2, -5, -5, 2, Color::BLUE),
                8 => framebuffer.draw_line(-5, 2, 5, 8, Color::BLUE),
                9 => framebuffer.draw_line(5, 2, 15, 8, Color::BLUE),
                10 => framebuffer.draw_line(2, -5, 8, 5, Color::BLUE),
                11 => framebuffer.draw_line(2, 5, 8, 15, Color::BLUE),
                _ => return,
            }

            for y in 0..framebuffer.height() {
                for x in 0..framebuffer.width() {
                    let is_drawn = match i {
                        0 => matches!((x, y), (2, 2) | (3, 3) | (4, 3) | (5, 4) | (6, 4) | (7, 5) | (8, 5)),
                        1 => matches!((x, y), (2, 2) | (3, 3) | (3, 4) | (4, 5) | (4, 6) | (5, 7) | (5, 8)),
                        2 => x + y == 10 && (2..=8).contains(&x),
                        3 => x + y == 10 && (2..=8).contains(&x),
                        4 => x == 2 && (2..=8).contains(&y),
                        5 => y == 2 && (2..=8).contains(&x),
                        6 => false,
                        7 => false,
                        8 => matches!((x, y), (0, 5) | (1, 6) | (2, 6) | (3, 7) | (4, 7) | (5, 8)),
                        9 => matches!((x, y), (5, 2) | (6, 3) | (7, 3) | (8, 4) | (9, 4)),
                        10 => matches!((x, y), (5, 0) | (6, 1) | (6, 2) | (7, 3) | (7, 4) | (8, 5)),
                        11 => matches!((x, y), (2, 5) | (3, 6) | (3, 7) | (4, 8) | (4, 9)),
                        _ => return,
                    };

                    let expected = if is_drawn { Color::BLUE } else { Color::BLACK };
                    assert_eq!(
                        framebuffer.get_pixel(x, y),
                        Some(expected),
                        "Échec au cas {} sur le pixel ({}, {})", i, x, y
                    );
                }
            }
            framebuffer.clear(Color::BLACK);
        }
    }

    #[test]
    fn test_draw_circle() {
        let mut framebuffer = Framebuffer::new(20, 20);

        for i in 0..6 {
            match i {
                0 => framebuffer.draw_circle(10, 10, 0, Color::GREEN),
                1 => framebuffer.draw_circle(10, 10, 1, Color::GREEN),
                2 => framebuffer.draw_circle(10, 10, 5, Color::GREEN),
                3 => framebuffer.draw_circle(0, 0, 5, Color::GREEN),
                4 => framebuffer.draw_circle(-3, 5, 5, Color::GREEN),
                5 => framebuffer.draw_circle(50, 50, 5, Color::GREEN),
                _ => return,
            }

            for y in 0..framebuffer.height() {
                for x in 0..framebuffer.width() {
                    let is_drawn = match i {
                        0 => (x, y) == (10, 10),
                        1 => matches!((x, y), (9, 10) | (10, 9) | (10, 11) | (11, 10)),
                        2 => matches!((x, y), 
                              (5, 8) | (5, 9)
                            | (5, 10) | (5, 11) 
                            | (6, 7) | (6, 13)
                            | (7, 6) | (7, 14)
                            | (8, 5) | (8, 15)
                            | (9, 5) | (9, 15)
                            | (10, 5) | (10, 15)
                            | (11, 5) | (11, 15)
                            | (12, 5) | (12, 15)
                            | (13, 6) | (13, 14)
                            | (14, 7) | (14, 13)
                            | (15, 8) | (15, 9)
                            | (15, 10) | (15, 11)
                            | (15, 12) | (5, 12)
                        ),
                        3 => matches!((x, y),
                            (0, 5) | (1, 5) | (2, 5) | (3, 4) | (4, 3) | (5, 0) | (5, 1) | (5, 2)
                        ),
                        4 => matches!((x, y),
                            (0, 1) | (0, 9) | (1, 2) | (1, 8) | (2, 3) | (2, 4) | (2, 5) | (2, 6) | (2, 7)
                        ),
                        5 => false,
                        _ => false,
                    };

                    let expected = if is_drawn { Color::GREEN } else { Color::BLACK };
                    assert_eq!(
                        framebuffer.get_pixel(x, y), Some(expected),
                        "Échec au cas {} sur le pixel ({}, {})", i, x, y);
                }
            }
            framebuffer.clear(Color::BLACK);
        }
    }

    #[test]
    fn test_draw_triangle() {
        let mut framebuffer = Framebuffer::new(10, 10);

        for i in 0..6 {
            match i {
                0 => framebuffer.draw_triangle(4, 2, 2, 6, 6, 6, Color::YELLOW),
                1 => framebuffer.draw_triangle(2, 2, 6, 2, 4, 6, Color::YELLOW),
                2 => framebuffer.draw_triangle(2, 5, 5, 2, 8, 7, Color::YELLOW),
                3 => framebuffer.draw_triangle(2, 4, 7, 4, 5, 4, Color::YELLOW),
                4 => framebuffer.draw_triangle(-2, -2, 4, 2, 1, 5, Color::YELLOW),
                5 => framebuffer.draw_triangle(-5, -5, -2, -8, -8, -2, Color::YELLOW),
                _ => return,
            }

            for y in 0..framebuffer.height() {
                for x in 0..framebuffer.width() {
                    let is_drawn = match i {
                        0 => match y {
                            2 => x == 4,
                            3 => (3..=5).contains(&x),
                            4 => (3..=5).contains(&x),
                            5 => (2..=6).contains(&x),
                            6 => (2..=6).contains(&x),
                            _ => false,
                        },
                        1 => match y {
                            2 => (2..=6).contains(&x),
                            3 => (2..=6).contains(&x),
                            4 => (3..=5).contains(&x),
                            5 => (3..=5).contains(&x),
                            6 => x == 4,
                            _ => false,
                        },
                        2 => match y {
                            2 => x == 5,
                            3 => (4..=6).contains(&x),
                            4 => (3..=7).contains(&x),
                            5 => (2..=7).contains(&x),
                            6 => (5..=8).contains(&x),
                            7 => x == 8,
                            _ => false,
                        },
                        3 => y == 4 && (2..=7).contains(&x),
                        4 => match y {
                            0 => (0..=1).contains(&x),
                            1 => (0..=3).contains(&x),
                            2 => (0..=4).contains(&x),
                            3 => (0..=3).contains(&x),
                            4 => (0..=2).contains(&x),
                            5 => x == 1,
                            _ => false,
                        },
                        5 => false,
                        _ => false,
                    };

                    let expected = if is_drawn {Color::YELLOW} else {Color::BLACK};

                    assert_eq!(framebuffer.get_pixel(x, y), Some(expected),
                        "Échec au cas {} sur le pixel ({}, {})", i, x, y);
                }
            }

            framebuffer.clear(Color::BLACK);
        }
    }

    #[test]
    fn test_draw_image() {
        let mut framebuffer = Framebuffer::new(20, 1);

        let img_blue = Image::new(5, 1, vec![Color::BLUE; 5]).unwrap();
        let img_transparent = Image::new(5, 1, vec![Color::TRANSPARENT; 5]).unwrap();

        let half_visible = Color::new(255, 0, 255, 123);
        let r = blend_channel(half_visible.r, Color::BLUE.r, half_visible.a);
        let g = blend_channel(half_visible.g, Color::BLUE.g, half_visible.a);
        let b = blend_channel(half_visible.b, Color::BLUE.b, half_visible.a);
        let fusion_color = Color::new(r, g, b, 255);
        let img_half_visible = Image::new(5, 1, vec![half_visible; 5]).unwrap();

        assert_eq!(fusion_color, Color::new(123, 0, 255, 255));

        framebuffer.draw_image(0, 0, &img_blue);
        framebuffer.draw_image(5, 0, &img_transparent);
        framebuffer.draw_image(10, 0, &img_blue);
        framebuffer.draw_image(10, 0, &img_half_visible);
        framebuffer.draw_image(19, 0, &img_blue);

        for x in 0..20 {
            match x {
                0..=4 => assert_eq!(framebuffer.get_pixel(x, 0), Some(Color::BLUE)),
                5..=9 => assert_eq!(framebuffer.get_pixel(x, 0), Some(Color::BLACK)),
                10..=14 => assert_eq!(framebuffer.get_pixel(x, 0), Some(fusion_color)),
                15..=18 => assert_eq!(framebuffer.get_pixel(x, 0), Some(Color::BLACK)),
                19 => assert_eq!(framebuffer.get_pixel(x, 0), Some(Color::BLUE)),
                _ => return,
            }
        }
    }

    fn blend_channel(src: u8, dst: u8, alpha: u8) -> u8 {
        ((src as u32 * alpha as u32 + dst as u32 * (255 - alpha) as u32) / 255) as u8
    }

    #[test]
    fn test_draw_image_scaled() {
        let mut framebuffer = Framebuffer::new(10, 10);

        let img_2x2 = Image::new(2,2,vec![Color::RED, Color::GREEN, Color::BLUE, Color::YELLOW],).unwrap();

        let mut pixels_4x4 = Vec::with_capacity(16);
        for y in 0..4 {
            for x in 0..4 {
                if (x + y) % 2 == 0 {
                    pixels_4x4.push(Color::RED);
                } else {
                    pixels_4x4.push(Color::BLUE);
                }
            }
        }
        let img_4x4 = Image::new(4, 4, pixels_4x4).unwrap();

        for i in 0..3 {
            match i {
                0 => framebuffer.draw_image_scaled(1, 1, &img_2x2, 2.0, 2.0),
                1 => framebuffer.draw_image_scaled(2, 2, &img_4x4, 0.5, 0.5),
                2 => framebuffer.draw_image_scaled(-2, -2, &img_2x2, 2.0, 2.0),
                _ => return,
            }

            for y in 0..framebuffer.height() {
                for x in 0..framebuffer.width() {
                    let expected = match i {
                        0 => match (x, y) {
                            (1..=2, 1..=2) => Color::RED,
                            (3..=4, 1..=2) => Color::GREEN,
                            (1..=2, 3..=4) => Color::BLUE,
                            (3..=4, 3..=4) => Color::YELLOW,
                            _ => Color::BLACK,
                        },
                        1 => match (x, y) {
                            (2..=3, 2..=3) => Color::RED,
                            _ => Color::BLACK,
                        },
                        2 => match (x, y) {
                            (0..=1, 0..=1) => Color::YELLOW,
                            _ => Color::BLACK,
                        },
                        _ => return,
                    };

                    assert_eq!(framebuffer.get_pixel(x, y), Some(expected));
                }
            }
            framebuffer.clear(Color::BLACK);
        }
    }
}