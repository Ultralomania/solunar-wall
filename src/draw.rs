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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mix_extensive() {
        let a = [0, 0, 0];
        let b = [10, 50, 100];
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, 0.1), [1, 5, 10]);
        assert_eq!(mix(a, b, 0.2), [2, 10, 20]);
        assert_eq!(mix(a, b, 0.5), [5, 25, 50]);
        assert_eq!(mix(a, b, 0.7), [7, 35, 70]);
    }

    #[test]
    fn gradient_top_to_bottom() {
        let mut image = RgbImage::new(10, 10);
        gradient(&mut image, [0, 0, 0], [100, 100, 100]);
        assert_eq!(*image.get_pixel(0, 0), Rgb([0, 0, 0]));
        assert_eq!(*image.get_pixel(3, 5), Rgb([50, 50, 50]));
        assert_eq!(*image.get_pixel(7, 8), Rgb([80, 80, 80]));
    }

    #[test]
    fn circle_over_edge() {
        let mut image = RgbImage::new(20, 20);
        circle(&mut image, 0, 0, 10, [100, 100, 100]);
        assert_eq!(*image.get_pixel(12, 15), Rgb([0, 0, 0]));
        assert_eq!(*image.get_pixel(3, 3), Rgb([100, 100, 100]));
    }

    #[test]
    fn circle_paints_circle() {
        let mut image = RgbImage::new(20, 20);
        circle(&mut image, 10, 10, 5, [100, 100, 100]);
        assert_eq!(*image.get_pixel(5, 5), Rgb([0, 0, 0]));
        assert_eq!(*image.get_pixel(9, 9), Rgb([100, 100, 100]));
    }
}
