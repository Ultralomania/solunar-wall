mod draw;

fn main() {
    // napomqnne za setwane na rezoluciq kum kraq na proekta
    let mut image = image::RgbImage::new(1920, 1080);
    draw::gradient(&mut image, [0, 0, 0], [200, 200, 200]);
    image.save("test.png");
}
