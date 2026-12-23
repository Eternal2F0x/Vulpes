use super::Color;

pub struct Image {
    width: u32,
    height: u32,
    pixels: Vec<Color>,
}

impl Image {
    pub fn new_dimensions(width: u32, height: u32) -> Result<Self, Box<dyn std::error::Error>>{
        let size = usize::try_from(
            width.checked_mul(height).ok_or("Dépassement de capacité des dimensions")?
        )?;
        Ok(Self {width, height, pixels: vec![Color::TRANSPARENT; size]})
    }

    pub fn new(width: u32, height: u32, pixels: Vec<Color>) -> Result<Self, Box<dyn std::error::Error>> {
        let size = usize::try_from(
            width.checked_mul(height).ok_or("Dépassement de capacité des dimensions")?
        )?;

        if pixels.len() != size {
            return Err("Le nombre de pixels ne correspond pas aux dimensions".into());
        }
        Ok(Self {width, height, pixels})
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

    pub fn load(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let file = std::fs::File::open(path)?;
        let reader = std::io::BufReader::new(file);
        let mut decoder = png::Decoder::new(reader);
        decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);

        let mut reader = decoder.read_info()?;
        let buffer_size = reader.output_buffer_size().ok_or("Taille de buffer PNG invalide")?;
        let mut buffer = vec![0u8; buffer_size];
        let frame_info = reader.next_frame(&mut buffer)?;
        let bytes = &buffer[..frame_info.buffer_size()];

        let width = frame_info.width;
        let height = frame_info.height;
        let color_type = frame_info.color_type;

        let pixels: Vec<Color> = match color_type {
            png::ColorType::Rgb => { bytes
                .chunks_exact(3)
                .map(|pixel| { Color::new(pixel[0], pixel[1], pixel[2], 255)})
                .collect()
            },
            png::ColorType::Rgba => { bytes
                .chunks_exact(4)
                .map(|pixel| { Color::new(pixel[0], pixel[1], pixel[2], pixel[3])})
                .collect()
            },
            png::ColorType::Grayscale => { bytes
                .chunks_exact(1)
                .map(|pixel| { Color::new(pixel[0], pixel[0], pixel[0], 255)})
                .collect()
            },
            png::ColorType::GrayscaleAlpha => { bytes
                .chunks_exact(2)
                .map(|pixel| { Color::new(pixel[0], pixel[0], pixel[0], pixel[1])})
                .collect()
            },
            _ => return Err("Format de pixels PNG non supporté".into()),
        };

        Image::new(width, height, pixels)
    }
}