use image::{GenericImage, GenericImageView, Rgb, RgbImage};

//calcs the pos for later
pub fn draw_sun(image: &mut RgbImage, color: [u8; 3]) {
    circle(image, 600, 300, 50, color);
}

fn circle(image: &mut RgbImage, center_x: i32, center_y: i32, r: i32, color: [u8; 3]) {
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
