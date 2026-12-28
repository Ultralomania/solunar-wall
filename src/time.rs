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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn to_hours_correct() {
        let time = Local.with_ymd_and_hms(2026, 12, 12, 12, 30, 12).unwrap();
        assert_eq!(to_hours(time), 12.5);
    }

    #[test]
    fn summer_vs_winter() {
        let summer = NaiveDate::from_ymd_opt(2026, 6, 20).unwrap();
        let winter = NaiveDate::from_ymd_opt(2026, 12, 20).unwrap();
        let (sum1, sum2) = get_sunrise_sunset(42.70, 23.32, summer).unwrap();
        let (win1, win2) = get_sunrise_sunset(42.70, 23.32, winter).unwrap();
        let win_len = win2 - win1;
        let sum_len = sum2 - sum1;
        assert!(win_len < sum_len);
    }

    #[test]
    fn unexistant_zone() {
        let date = NaiveDate::from_ymd_opt(2026, 6, 20).unwrap();
        assert_eq!(get_sunrise_sunset(100.12, 67.42, date), None);
    }
}
