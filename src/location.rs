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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_sofia_complete() {
        let table = "AW	+1230-06958	America/Aruba
AX	+6006+01957	Europe/Mariehamn
AZ	+4023+04951	Asia/Baku
BA	+4352+01825	Europe/Sarajevo
BB	+1306-05937	America/Barbados
BD	+2343+09025	Asia/Dhaka
BE	+5050+00420	Europe/Brussels
BF	+1222-00131	Africa/Ouagadougou
BG	+4241+02319	Europe/Sofia
BH	+2623+05035	Asia/Bahrain
BI	-0323+02922	Africa/Bujumbura
BJ	+0629+00237	Africa/Porto-Novo
BL	+1753-06251	America/St_Barthelemy
BM	+3217-06446	Atlantic/Bermuda
BN	+0456+11455	Asia/Brunei
";
        let (lat, lon) = find_zone(table, "Europe/Sofia").unwrap();

        assert!((lat - 42.68).abs() < 0.1);
        assert!((lon - 23.32).abs() < 0.1);
    }

    #[test]
    fn degree_calc() {
        let degrees = degrees_to_num("-01234", 3).unwrap();
        assert!((degrees + 12.567).abs() < 0.001);
    }
}
