use crate::sky::moon::moon_phase;
use chrono::{DateTime, Utc};
mod draw;
mod location;
mod sky;
mod time;

fn main() {
    let now = chrono::Local::now();
    let time = time::to_hours(now);
    let (lat, lon) = location::location().unwrap();
    let (sunrise, sunset) = time::get_sunrise_sunset(lat, lon, now.date_naive()).unwrap();

    let mut image = image::RgbImage::new(1920, 1080);
    draw::gradient(&mut image, [0, 0, 0], [200, 200, 200]);

    // jan 6 2000
    let new_moon: DateTime<Utc> = "2000-01-06T18:14:00Z".parse().expect("not real date");

    let days = (Utc::now() - new_moon).num_minutes() as f32 / 1440.0;
    let phase = moon_phase(days);
    sky::moon::draw_moon(&mut image, time, sunrise, sunset, phase);
    image.save("test.png");
}
