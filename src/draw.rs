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

pub fn gradient(image: &mut RgbImage, top: [u8; 3], bottom: [u8; 3]) {
    let height = image.height() as f32;
    for (_, y, pixel) in image.enumerate_pixels_mut() {
        *pixel = Rgb(mix(top, bottom, y as f32 / height));
    }
}

pub fn circle(image: &mut RgbImage, center_x: i32, center_y: i32, r: i32, color: [u8; 3]) {
    for y in center_y - r..=center_y + r {
        for x in center_x - r..=center_x + r {
            //inside
            let dist_x = x - center_x;
            let dist_y = y - center_y;
            let in_circle = dist_x * dist_x + dist_y * dist_y <= r * r;
            let in_frame =
                x >= 0 && y >= 0 && x < image.width() as i32 && y < image.height() as i32;

            if in_circle && in_frame {
                image.put_pixel(x as u32, y as u32, Rgb(color));
            }
        }
    }
}
