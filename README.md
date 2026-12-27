# Description
Solunar-wall is a Rust desktop application that generates backgrounds and sets them as wallpaper. Images are generated through code with no premade images or AI being used.
The generated backgrounds match the colors and the position of the sun and moon of the current time. 

## Planned features
#TODO

## Structure
- `src/main.rs`
- `src/palette.rs`
- `src/draw.rs`
- `src/apply.rs`
- `src/sky/`: sun, moon, stars
- `src/scenes`: mountain, forest, city, village, dune, beach, water

## Questions:
Libraries ? - image, chrono, rand
Compatible with which desktops ? - seperate apply.rs file
Scenes ? - Mountain, Forest, City, Village, Dune, Water, Underwater
GUI layout and initial settings, auto recognize ?
