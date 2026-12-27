use std::fs;

pub fn location() -> Option<(f64, f64)> {
    let time_zone = iana_time_zone::get_timezone().ok()?;
    let table = fs::read_to_string("/usr/share/zoneinfo/zone.tab").ok()?;
    find_zone(&table, &time_zone)
}

fn find_zone(table: &str, zone: &str) -> Option<(f64, f64)> {
    for line in table.lines() {
        let mut data = line.split('\t').skip(1);
        let (Some(coordinates), Some(zone_name)) = (data.next(), data.next()) else {
            continue;
        };
        if zone_name == zone {
            let split = coordinates[1..].find(['+', '-'])? + 1;
            let (lat, lon) = coordinates.split_at(split);
            return Some((degrees_to_num(lat, 2)?, degrees_to_num(lon, 3)?));
        }
    }
    None
}

fn degrees_to_num(text: &str, digits: usize) -> Option<f64> {
    let sign = if text.starts_with('+') { 1.0 } else { -1.0 };
    let degrees: f64 = text.get(1..1 + digits)?.parse().ok()?;
    let minutes: f64 = text.get(1 + digits..3 + digits)?.parse().ok()?;
    Some(sign * (degrees + minutes / 60.0))
}
