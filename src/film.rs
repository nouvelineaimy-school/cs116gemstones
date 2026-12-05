/// The Film, our image, is a width x height grid of pixels
use image::{ImageBuffer, Rgb};
use glam::Vec3;

/// Color in RGB
pub type Color = Vec3;

/// The Film struct
/// width - horizontal resolution, pixels
/// height - vertical resolution, pixels
/// pixels - row-major; index = y * width + x
pub struct Film {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<Color>,
}

impl Film {
    /// Creates a new film and makes every pixel black by default.
    /// w - width
    /// h - height
    pub fn new(w: u32, h: u32) -> Self {
        Film {
            width: w,
            height: h,
            pixels: vec![Vec3::new(0.0, 0.0, 0.0); (w * h) as usize],
        }
    }

    /// Sets a pixel to a color.
    /// x - the column
    /// y - the row
    /// c - the color to set it to
    pub fn set_pixel(&mut self, x: u32, y: u32, c: Color) {
        if x < self.width && y < self.height {
            let index = (y * self.width + x) as usize;
            self.pixels[index] = c;
        }
    }

    /// Gets a pixel's color.
    /// x - the column
    /// y - the row
    pub fn get_pixel(&self, x: u32, y: u32) -> Color {
        if x < self.width && y < self.height {
            let index = (y * self.width + x) as usize;
            self.pixels[index]
        } else {
            Vec3::new(0.0, 0.0, 0.0) // out of bounds
        }
    }

    /// Gets the aspect ratio of the image.
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    /// Saves the image to a path.
    /// path - the path to save it to
    pub fn save(&mut self, path: &str) {
        // creates a blank 8bit image container with the given directions
        let mut img_buffer = ImageBuffer::new(self.width, self.height);

        // loop through every pixel position using x and y coordinates
        for y in 0..self.height {
            for x in 0..self.width {
                let color = self.get_pixel(x, y);

                // guatantees number doesn't go over 255
                let r = color.x.min(255.0) as u8;
                let g = color.y.min(255.0) as u8;
                let b = color.z.min(255.0) as u8;

                img_buffer.put_pixel(x, y, Rgb([r, g, b]));
            }
        }

        // just in case it fails
        if let Err(e) = img_buffer.save(path) {
            eprintln!("Failed to save image to {}: {}", path, e);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_film_colors() {
        let mut film = Film::new(2, 2);
        let pure_red = Vec3::new(255.0, 0.0, 0.0);
        let pure_green = Vec3::new(0.0, 255.0, 0.0);

        film.set_pixel(0, 0, pure_red);
        film.set_pixel(1, 1, pure_green);

        // Verify retrieval matches exactly using get_pixel
        assert_eq!(film.get_pixel(0, 0), pure_red);
        assert_eq!(film.get_pixel(1, 1), pure_green);
        assert_eq!(film.get_pixel(0, 1), Vec3::ZERO); // Unset pixel should be black
    }
}
