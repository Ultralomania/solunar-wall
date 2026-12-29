# solunar-wall
Solunar-wall is a Rust desktop application that generates backgrounds and sets them as wallpaper. Images are generated through code with no premade images or AI being used.
The generated backgrounds match the colors and the position of the sun and moon of the current time. 

## Planned features
- Scenes: mountain, ~~forest~~, city, ~~village~~, dune, beach, ~~water~~
- Sun that moves across the sky to show the time
- Moon(with its current phase) that moves across the sky to show the time at night
- Stars at night
- Colors for sunrise, day, sunset and night and in between
- Regenerating version of a scene
- Different parameters for each scene
- GUI / ~~TUI~~ / CLI
- Manualy / Automatically save the wallpapaer as background

## Structure
### `src/main.rs`: making of the image and saving it
### `src/palette.rs`: choses colors based on the time of the day 
### `src/draw.rs`: sahred color functions
### `src/apply.rs`: sets the image as wallpaper
### `src/location.rs`:gives the location fully offline checking the timezone from the computer
### `src/time.rs`: the sunrise and sunset times, to_hours function 
### `src/sky/`: 
- mod.rs
- sun.rs: the sun position based on the time of the day
- moon.rs: the moon position based in the time of the night (NOT REAL MOON POSITION perhaps later)
- stars.rs: stars in the night
### `src/scenes`
- mod.rs
- mountain.rs
- ~~forest.rs~~
- city.rs
- ~~village.rs~~
- dune.rs
- beach.rs
- ~~water.rs~~

## Progress image
![wallpaper](test.png)

## TODO checklist
- [x] Figure out the sunrise crate -> offline, online
- [x] Sun position by time
- [x] First batch of tests
- [x] Moon position by time
- [x] Moon tests
- [x] Color palette by time
- [x] Color tests
- [x] Stars in the night
- [x] Stars test
- [ ] Dune
- [ ] Dune tests
- [ ] First demo test
- [ ] Apply wallpaper automatically
- [ ] Mountain
- [ ] Mountain test
- [ ] Second demo test
- [ ] Beach
- [ ] Beach test
- [ ] Third demo test
- [ ] City
- [ ] City test
- [ ] Fourth demo test
- [ ] Fix location Windows
- [ ] Decide GUI/CLI
