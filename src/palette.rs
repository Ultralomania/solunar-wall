use crate::draw;

pub struct Palette {
    pub top: [u8; 3],
    pub bottom: [u8; 3],
}

const NIGHT: Palette = Palette {
    top: [10, 15, 45],
    bottom: [40, 55, 100],
};
const DAY: Palette = Palette {
    top: [70, 140, 220],
    bottom: [200, 230, 250],
};
const BETWEEN: Palette = Palette {
    top: [70, 80, 140],
    bottom: [250, 150, 90],
};

pub fn color_at(time: f32, sunrise: f32, sunset: f32) -> Palette {
    let other = if time >= sunrise && time <= sunset {
        DAY
    } else {
        NIGHT
    };

    let to_sunrise = (time - sunrise).abs();
    let to_sunset = (time - sunset).abs();
    let nearest = to_sunset.min(to_sunrise).min(1.0);

    Palette {
        top: draw::mix(BETWEEN.top, other.top, nearest),
        bottom: draw::mix(BETWEEN.bottom, other.bottom, nearest),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_color() {
        assert_eq!(color_at(12.0, 7.0, 18.0).top, DAY.top);
    }

    #[test]
    fn night_color() {
        assert_eq!(color_at(20.0, 7.0, 18.0).bottom, NIGHT.bottom);
    }

    #[test]
    fn between_color() {
        assert_eq!(color_at(7.0, 7.0, 18.0).top, BETWEEN.top);
    }
}
