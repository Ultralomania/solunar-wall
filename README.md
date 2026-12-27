# solunar-wall
Solunar-wall is a Rust desktop application that generates backgrounds and sets them as wallpaper. Images are generated through code with no premade images or AI being used.
The generated backgrounds match the colors and the position of the sun and moon of the current time. 

## Planned features
- Scenes: mountain, forest, city, village, dune, beach, water
- Sun that moves across the sky to show the time
- Moon(with its current faze) that moves across the sky to show the time at night
- Stars at night
- Colors for sunrise, day, sunset and night and in between
- Regenerating version of a scene
- Different parameters for each scene
- GUI / ~~TUI~~
- Manualy / Automatically save the wallpapaer as background

## Structure
- `src/main.rs`
- `src/palette.rs`
- `src/draw.rs`
- `src/apply.rs`
- `src/sky/`: sun, moon, stars
- `src/scenes`: mountain, forest, city, village, dune, beach, water

## Progress image
![wallpaper](test.png)

## Questions:
Libraries ? - image, chrono, rand
Compatible with which desktops ? - seperate apply.rs file
Scenes ? - Mountain, Forest, City, Village, Dune, Water, Underwater
GUI layout and initial settings, auto recognize ?
