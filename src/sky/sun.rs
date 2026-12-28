use crate::draw::circle;
use image::{Rgb, RgbImage};

pub fn draw_sun(image: &mut RgbImage, time: f32, sunrise: f32, sunset: f32) {
    if time < sunrise || time >= sunset {
        return;
    }

    let progress = (time - sunrise) / (sunset - sunrise);
    let width = image.width() as f32;
    let height = image.height() as f32;
    let x = width * (0.1 + 0.8 * progress);
    let y = height * (0.55 - 0.45 * (progress * std::f32::consts::PI).sin());

    circle(image, x as i32, y as i32, 50, [200, 200, 200]);
}

// maybe make an extensive eye test with scenarios ?? later
