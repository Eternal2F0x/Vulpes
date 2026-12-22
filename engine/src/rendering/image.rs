use super::Color;

pub struct Image {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Image {
    pub fn new(width: u32, height: u32) -> Self{
        let size = (width as usize) * (height as usize);

        Self {
            width,
            height,
            pixels: vec![Color::TRANSPARENT; size],
        }
    }

    pub fn width(&self) -> u32{
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    fn get_index(&self, x: u32, y: u32) -> usize {
        (y as usize) * (self.width() as usize) + (x as usize)
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Option<Color> {
        if x < self.width() && y < self.height() {
            let index = self.get_index(x, y);
            Some(self.pixels[index])
        } else {
        None
        }
    }

    pub fn set_pixel(&mut self, x: u32, y: u32, color: Color) {
        if x < self.width() && y < self.height() {
            let index = self.get_index(x, y);
            self.pixels[index] = color; 
        }
    }
}