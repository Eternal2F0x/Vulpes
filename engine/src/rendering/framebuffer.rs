use super::{Color, Image};

pub struct Framebuffer {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Framebuffer {

    pub fn new(width: u32, height: u32) -> Self {
        let size = (width as usize) * (height as usize);

        Self {
            width,
            height,
            pixels: vec![Color::BLACK; size],
        }
    }

    pub fn width(&self) -> u32{
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn pixels(&self) -> &[Color] {
        &self.pixels
    }

    fn get_index(&self, x: u32, y: u32) -> usize {
        (y as usize) * (self.width() as usize) + (x as usize)
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color){
        if x < self.width() && y < self.height() {
            let index = self.get_index(x, y);
            self.pixels[index] = color; 
        }
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x < self.width() && y < self.height() {
            let index = self.get_index(x, y);
            Some(self.pixels[index])
        } else {
            None
        }
    }

    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(color);
    }

    pub fn draw_rectangle(&mut self, x: u32, y: u32, width: u32, height: u32,  color: Color) {
        let x_start = x as u64;
        let y_start = y as u64;
        let x_end = (x_start + width as u64).min(self.width() as u64);
        let y_end = (y_start + height as u64).min(self.height() as u64);

        if x_start >= self.width() as u64 
            || y_start >= self.height() as u64
            || x_start >= x_end as u64
            || y_start >= y_end as u64 {
                
            return;
        }

        for py in y_start..y_end {
            for px in x_start..x_end {
                self.set_pixel(px as u32, py as u32, color);
            }
        }
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, color: Color) {
        if (x0 < 0 && x1 < 0) || (x0 >= self.width() as i32 && x1 >= self.width() as i32) ||
            (y0 < 0 && y1 < 0) || (y0 >= self.height() as i32 && y1 >= self.height() as i32) {
                
            return;
        }

        if x0 == x1 {
            let y_start = y0.min(y1).max(0);
            let y_end = y0.max(y1).min(self.height() as i32 - 1);
            for y in y_start..=y_end {
                self.set_pixel(x0 as u32, y as u32, color);
            }
            return;
        }

        if y0 == y1 {
            let x_start = x0.min(x1).max(0);
            let x_end = x0.max(x1).min(self.width() as i32 - 1);
            for x in x_start..=x_end {
                self.set_pixel(x as u32, y0 as u32, color);
            }
            return;
        }

        let delta_x = (x1 as i64 - x0 as i64).abs();
        let delta_y = -(y1 as i64 - y0 as i64).abs();
        let step_x = if x0 < x1 { 1 } else { -1 };
        let step_y = if y0 < y1 { 1 } else { -1 };
        let mut err = delta_x + delta_y;
        let mut x = x0 as i64;
        let mut y = y0 as i64;

        loop {
            if x >= 0 && x < self.width() as i64 && y >= 0 && y < self.height() as i64 {
                self.set_pixel(x as u32, y as u32, color);
            }

            if x == x1 as i64 && y == y1 as i64 {
                break;
            }

            let e2 = 2 * err;
            if e2 >= delta_y {
                err += delta_y;
                x += step_x;
            }
            if e2 <= delta_x {
                err += delta_x;
                y += step_y;
            }
        }
    }

    pub fn draw_circle(&mut self, center_x: i32, center_y: i32, radius: u32, color: Color) {
        if radius == 0 {
            if center_x < 0 && center_y < 0 {
                return;
            }
            self.set_pixel(center_x as u32, center_y as u32, color);
            return;
        }

        let mut x = 0;
        let mut y = radius as i32;
        let mut p = 1 - radius as i32;

        while x <= y {
            self.draw_circle_point(center_x, center_y, x, y, color);

            if p >= 0 {
                y -= 1;
                p += 2*(x-y) + 5;
            } else {
                p += 2*x + 3;
            }
            x += 1;
        }
    }

    pub fn draw_circle_point(&mut self, center_x: i32, center_y: i32, x: i32, y: i32, color: Color) {
        for i in 0..4 {
            let symb0 = match i {
                0|2 => 1,
                1|3 => -1,
                _ => 0,
            };
            let symb1 = match i {
                0|1 => 1,
                2|3 => -1,
                _ => 0,
            };

            self.set_pixel((center_x + (x*symb0)) as u32, (center_y + (y*symb1)) as u32, color);
            self.set_pixel((center_x + (y*symb0)) as u32, (center_y + (x*symb1)) as u32, color);
        }
    }

    pub fn draw_triangle_outline(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, x2: i32, y2: i32, color: Color) {
        self.draw_line(x0, y0, x1, y1, color);
        self.draw_line(x1, y1, x2, y2, color);
        self.draw_line(x2, y2, x0, y0, color);
    }

    
    pub fn draw_triangle(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, x2: i32, y2: i32, color: Color) {
        let mut top = (x0 as f32, y0);
        let mut middle = (x1 as f32, y1);
        let mut bottom = (x2 as f32, y2);

        if top.1 > middle.1 {
            std::mem::swap(&mut top, &mut middle);
        }

        if middle.1 > bottom.1 {
            std::mem::swap(&mut middle, &mut bottom);
        }

        if top.1 > middle.1 {
            std::mem::swap(&mut top, &mut middle);
        }

        if top.1 == bottom.1 {
            let left = top.0.min(middle.0).min(bottom.0).floor() as i32;
            let right = top.0.max(middle.0).max(bottom.0).ceil() as i32;
            self.draw_line(left, top.1, right, top.1, color);
            return;
        }

        let long_slope = (bottom.0 - top.0) / (bottom.1 - top.1) as f32;
        let upper_slope = if middle.1 != top.1 { (middle.0 - top.0) / (middle.1 - top.1) as f32 } else { 0.0 };
        let lower_slope = if bottom.1 != middle.1 { (bottom.0 - middle.0) / (bottom.1 - middle.1) as f32 } else { 0.0 };

        let long_x_at_middle = top.0 + long_slope * (middle.1 - top.1) as f32;

        let mut long_x = top.0;
        let mut short_x = top.0;

        for y in top.1..=middle.1 {
            let left = long_x.min(short_x).floor() as i32;
            let right = long_x.max(short_x).ceil() as i32;

            self.draw_line(left, y, right, y, color);

            long_x += long_slope;
            short_x += upper_slope;
        }

        let mut long_second_x = long_x_at_middle;
        let mut short_second_x = middle.0;

        for y in middle.1..=bottom.1 {
            let left = long_second_x.min(short_second_x).floor() as i32;
            let right = long_second_x.max(short_second_x).ceil() as i32;

            self.draw_line(left, y, right, y, color);

            long_second_x += long_slope;
            short_second_x += lower_slope;
        }
    }

    fn blend_channel(src: u8, dst: u8, alpha: u8) -> u8 {
        ((src as u32 * alpha as u32 + dst as u32 * (255 - alpha) as u32) / 255) as u8
    }

    pub fn draw_image(&mut self, x: i32, y: i32, image: &Image) {
        for dy in 0..image.height() as i32 {
            for dx in 0..image.width() as i32 {
                if let Some(color) = image.get_pixel(dx as u32, dy as u32) {
                    if color.a == 0 {
                        continue;
                    }

                    let Some(px) = x.checked_add(dx) else { continue; };
                    let Some(py) = y.checked_add(dy) else { continue; };

                    if px < 0 || py < 0 {
                        continue;
                    }

                    if color.a == 255 {
                        self.set_pixel(px as u32, py as u32, color);
                    } else {
                        let Some(dst_color) = self.get_pixel(px as u32, py as u32) else { continue; };

                        let r = Self::blend_channel(color.r, dst_color.r, color.a);
                        let g = Self::blend_channel(color.g, dst_color.g, color.a);
                        let b = Self::blend_channel(color.b, dst_color.b, color.a);

                        let res_color = Color::new(r as u8, g as u8, b as u8, 255);
                        self.set_pixel(px as u32, py as u32, res_color);
                    }
                }
            }
        }
    }

    pub fn draw_image_scaled(&mut self, x: i32, y: i32, image: &Image, scale_x: f32, scale_y: f32) {

        if !scale_x.is_finite() || !scale_y.is_finite()
            || scale_x <= 0.0 || scale_y <= 0.0 {
            return;
        }

        let scaled_width = (image.width() as f64 * scale_x as f64).ceil();
        let scaled_height = (image.height() as f64 * scale_y as f64).ceil();

        if scaled_width > i32::MAX as f64 || scaled_height > i32::MAX as f64 {
            return;
        }

        let scaled_width = scaled_width as i32;
        let scaled_height = scaled_height as i32;

        for dy in 0..scaled_height {
            for dx in 0..scaled_width {
                // Coordonnées dans l'image originale
                let source_x = (dx as f64 / scale_x as f64) as u32;
                let source_y = (dy as f64 / scale_y as f64) as u32;

                let Some(color) = image.get_pixel(source_x, source_y) else {
                    continue;
                };

                if color.a == 0 {
                    continue;
                }

                let Some(px) = x.checked_add(dx) else {
                    continue;
                };

                let Some(py) = y.checked_add(dy) else {
                    continue;
                };

                if px < 0 || py < 0 {
                    continue;
                }

                if color.a == 255 {
                    self.set_pixel(px as u32, py as u32, color);
                } else {
                    let Some(dst_color) = self.get_pixel(px as u32, py as u32) else {
                        continue;
                    };

                    let r = Self::blend_channel(color.r, dst_color.r, color.a);
                    let g = Self::blend_channel(color.g, dst_color.g, color.a);
                    let b = Self::blend_channel(color.b, dst_color.b, color.a);

                    let result = Color::new(r, g, b, 255);
                    self.set_pixel(px as u32, py as u32, result);
                }
            }
        }
    }
    
}