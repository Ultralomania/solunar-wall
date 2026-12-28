use image::{Rgb, RgbImage};

// jan 6 2000 new moon
//29.53059 days

pub fn moon_phase(days: f32) -> f32 {
    let month = 29.53059;
    (days % month) / month
}

fn night_progress(time: f32, sunrise: f32, sunset: f32) -> Option<f32> {
    let night_len = 24.0 - sunset + sunrise;
    if time >= sunset {
        Some((time - sunset) / night_len)
    } else if time < sunrise {
        Some((24.0 - sunset + time) / night_len)
    } else {
        None
    }
}

fn is_illuminated(x: f32, y: f32, phase: f32) -> bool {
    let z = (1.0 - x * x - y * y).max(0.0).sqrt();
    let angle = phase * std::f32::consts::PI * 2.0;
    x * angle.sin() - z * angle.cos() > 0.0
}

pub fn draw_moon(image: &mut RgbImage, time: f32, sunrise: f32, sunset: f32, phase: f32) {
    let Some(progress) = night_progress(time, sunrise, sunset) else {
        return;
    };
    let width = image.width() as f32;
    let height = image.height() as f32;
    let center_x = (width * (0.1 + 0.8 * progress)) as i32;
    let center_y = (height * (0.55 - 0.45 * (progress * std::f32::consts::PI).sin())) as i32;
    let r = 50;

    for y in center_y - r..=center_y + r {
        for x in center_x - r..=center_x + r {
            //inside
            let dist_x = x - center_x;
            let dist_y = y - center_y;
            let in_circle = dist_x * dist_x + dist_y * dist_y <= r * r;
            let in_frame =
                x >= 0 && y >= 0 && x < image.width() as i32 && y < image.height() as i32;

            if in_circle && in_frame {
                let lit = is_illuminated(dist_x as f32 / r as f32, dist_y as f32 / r as f32, phase);
                let color = if lit { [200, 200, 200] } else { [50, 50, 50] };
                image.put_pixel(x as u32, y as u32, Rgb(color));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn before_midnight_progress() {
        assert_eq!(night_progress(20.0, 5.0, 19.0), Some(0.1));
    }

    #[test]
    fn after_midnight_progress() {
        assert_eq!(night_progress(1.0, 8.0, 18.0), Some(0.5));
    }

    #[test]
    fn no_night_progress() {
        assert_eq!(night_progress(10.0, 5.0, 20.0), None);
    }

    #[test]
    fn moon_fases_2_4_8() {
        let month = 29.53059;
        assert_eq!(moon_phase(month / 2.0), 0.5);
        assert_eq!(moon_phase(month / 4.0), 0.25);
        assert_eq!(moon_phase(month / 8.0), 0.125);
    }

    #[test]
    fn illuminated_half() {
        assert!(is_illuminated(0.5, 0.0, 0.25));
        assert!(!is_illuminated(-0.5, 0.0, 0.25));
    }

    #[test]
    fn illuminated_circle() {
        let mut image = RgbImage::new(200, 200);
        draw_moon(&mut image, 0.0, 7.0, 17.0, 0.5);
        // (100, 20)
        assert_eq!(*image.get_pixel(145, 20), Rgb([200, 200, 200]));
        assert_eq!(*image.get_pixel(145, 65), Rgb([0, 0, 0]));
    }

    #[test]
    fn draw_moon_day() {
        let mut image = RgbImage::new(200, 200);
        draw_moon(&mut image, 12.0, 7.0, 17.0, 0.5);
        assert_eq!(*image.get_pixel(100, 20), Rgb([0, 0, 0]));
    }
}
