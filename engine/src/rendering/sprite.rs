use super::{Framebuffer, Image};

pub struct Sprite {
    image: Image,
    x: i32,
    y: i32,
}

impl Sprite {

    pub fn new(x: i32, y: i32, image: Image) -> Self {
        Self{x, y, image}
    }

    pub fn draw(&self, framebuffer: &mut Framebuffer) {
        framebuffer.draw_image(self.x, self.y, &self.image);
    }

}