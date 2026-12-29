use crate::draw;
use image::{Rgb, RgbImage};
use rand::{RngExt, SeedableRng, rngs::StdRng};

pub fn draw_stars(image: &mut RgbImage, time: f32, sunrise: f32, sunset: f32, seed: u64) {
    if time >= sunrise && time < sunset {
        return;
    }

    let mut rand = StdRng::seed_from_u64(seed);
    let height = image.height() / 2;

    let stars_count = rand.random_range(100..=500);
    for _ in 0..stars_count {
        let x = rand.random_range(0..image.width()) as i32;
        let y = rand.random_range(0..height) as i32;
        let brightness = rand.random_range(100..=255);

        let size = match rand.random_range(0..30) {
            0 => 3,
            1..4 => 2,
            _ => 1,
        };

        draw::circle(image, x, y, size, [brightness, brightness, brightness]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image_stars(time: f32, seed: u64) -> RgbImage {
        let mut image = RgbImage::new(200, 200);
        draw_stars(&mut image, time, 7.0, 18.0, seed);
        image
    }

    #[test]
    fn no_stars_day() {
        let empty = RgbImage::new(200, 200);
        assert_eq!(empty, image_stars(14.0, 1));
    }

    #[test]
    fn stars_night() {
        let empty = RgbImage::new(200, 200);
        assert_ne!(empty, image_stars(22.0, 1));
    }

    #[test]
    fn same_seed() {
        assert_eq!(image_stars(22.0, 1), image_stars(23.0, 1));
    }

    #[test]
    fn different_seed() {
        assert_ne!(image_stars(22.0, 1), image_stars(22.0, 2));
    }
}
