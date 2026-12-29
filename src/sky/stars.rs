use crate::draw::{self, circle};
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
