use image::{GenericImage, GenericImageView, Rgb, RgbImage};
use rand::{RngExt, SeedableRng, rngs::StdRng};

//palette changes dune color
// top bottom between
// wavy

pub fn draw_dune(image: &mut RgbImage) {
    for x in 0..image.width() {
        let progress = x as f32 / image.width() as f32;
        let wave = (progress * std::f32::consts::PI * 2.0).sin();
        let top = ((wave * 0.05 + 0.5) * image.height() as f32) as u32;

        for y in top..image.height() {
            image.put_pixel(x, y, Rgb([255, 255, 50]));
        }
    }
}
