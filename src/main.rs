use crate::sky::moon::moon_phase;
use chrono::{DateTime, Utc};
mod draw;
mod location;
mod palette;
mod scenes;
mod sky;
mod time;

fn main() {
    let now = chrono::Local::now();
    let time = 20.0;
    let (lat, lon) = location::location().unwrap();
    let (sunrise, sunset) = time::get_sunrise_sunset(lat, lon, now.date_naive()).unwrap();

    let mut image = image::RgbImage::new(1920, 1080);
    let color = palette::color_at(time, sunrise, sunset);
    draw::gradient(&mut image, color.top, color.bottom);

    // jan 6 2000
    let new_moon: DateTime<Utc> = "2000-01-06T18:14:00Z".parse().expect("not real date");
    let days = (Utc::now() - new_moon).num_minutes() as f32 / 1440.0;
    let phase = moon_phase(days);
    sky::stars::draw_stars(&mut image, time, sunrise, sunset, 15);
    sky::moon::draw_moon(&mut image, time, sunrise, sunset, phase);
    sky::sun::draw_sun(&mut image, time, sunrise, sunset);
    scenes::dune::draw_dune(&mut image);

    image.save("test.png");
}
