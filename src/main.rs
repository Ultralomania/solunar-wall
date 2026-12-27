mod draw;
mod location;
mod sky;
mod time;

fn main() {
    // napomqnne za setwane na rezoluciq kum kraq na proekta
    let mut image = image::RgbImage::new(1920, 1080);
    draw::gradient(&mut image, [0, 0, 0], [200, 200, 200]);
    sky::sun::draw_sun(&mut image, 13.0, 7.0, 18.0);
    image.save("test.png");
}
