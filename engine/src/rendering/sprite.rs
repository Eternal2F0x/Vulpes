use super::{Framebuffer, Image};

pub struct Sprite {
    image: Image,
    x: i32,
    y: i32,
    scale_x: f32,
    scale_y: f32,
}

impl Sprite {

    pub fn new(x: i32, y: i32, image: Image) -> Self {
        Self{x, y, image, scale_x: 1.0, scale_y: 1.0}
    }

    pub fn draw(&self, framebuffer: &mut Framebuffer) {
        framebuffer.draw_image_scaled(self.x, self.y, &self.image, self.scale_x, self.scale_y,);
    }

    pub fn get_scale_x(&self) -> f32 {
        self.scale_x
    }

    pub fn get_scale_y(&self) -> f32 {
        self.scale_y
    }

    pub fn set_scale(&mut self, scale_x: f32, scale_y: f32) {
        if scale_x <= 0.0 || scale_y <= 0.0
            || !scale_x.is_finite() || !scale_y.is_finite() {
            return;
        }
        self.scale_x = scale_x;
        self.scale_y = scale_y;
    }

}