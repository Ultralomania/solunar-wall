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
    sky::sun::draw_sun(&mut image, time, sunrise, sunset);
    image.save("test.png");
}
