use chrono::{DateTime, Local, NaiveDate, Timelike};
use sunrise::{Coordinates, SolarDay, SolarEvent};

pub fn to_hours(time: DateTime<Local>) -> f32 {
    time.hour() as f32 + time.minute() as f32 / 60.0
}

pub fn get_sunrise_sunset(lat: f64, lon: f64, date: NaiveDate) -> Option<(f32, f32)> {
    let day = SolarDay::new(Coordinates::new(lat, lon)?, date);
    let sunrise = day.event_time(SolarEvent::Sunrise)?.with_timezone(&Local);
    let sunset = day.event_time(SolarEvent::Sunset)?.with_timezone(&Local);
    Some((to_hours(sunrise), to_hours(sunset)))
}
