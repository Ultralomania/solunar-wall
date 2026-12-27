use image::{Rgb, RgbImage};

pub fn mix(color1: [u8; 3], color2: [u8; 3], h: f32) -> [u8; 3] {
    let mut result = [0; 3];
    for i in 0..3 {
        let c1 = color1[i] as f32;
        let c2 = color2[i] as f32;
        result[i] = (c1 + (c2 - c1) * h) as u8;
    }
    result
}

//top to bottom left to righ ???
//enumerate left to right top to bottom

pub fn gradient(image: &mut RgbImage, top: [u8; 3], bottom: [u8; 3]) {
    let height = image.height() as f32;
    for (_, y, pixel) in image.enumerate_pixels_mut() {
        *pixel = Rgb(mix(top, bottom, y as f32 / height));
    }
}
