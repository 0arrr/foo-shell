//! Fechas del calendario gregoriano, sin zonas horarias: aritmética de días, semanas ISO y la fecha de
//! hoy. Las usan la CLI (`foo calendar`), los eventos y los avisos de `food`.

use std::process::Command;

/// Una fecha: año, mes (1 a 12) y día.
pub type Date = (i64, i64, i64);

/// Días desde 1970-01-01 (algoritmo de Howard Hinnant).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// El año, el mes y el día de una cantidad de días desde 1970-01-01.
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// Día de la semana de unos días desde 1970-01-01: 0 es lunes y 6, domingo.
pub fn weekday_of(days: i64) -> i64 {
    // El 1 de enero de 1970 fue jueves.
    (days + 3).rem_euclid(7)
}

pub fn days_in_month(year: i64, month: i64) -> i64 {
    days_from_civil(if month == 12 { year + 1 } else { year }, if month == 12 { 1 } else { month + 1 }, 1)
        - days_from_civil(year, month, 1)
}

/// Número de semana ISO 8601 de unos días desde 1970-01-01 (la semana 1 es la que tiene el primer
/// jueves del año).
pub fn iso_week(days: i64) -> i64 {
    let thursday = days - weekday_of(days) + 3;
    let (year, _, _) = civil_from_days(thursday);
    (thursday - days_from_civil(year, 1, 1)) / 7 + 1
}

/// La fecha de hoy según la zona horaria del sistema (`date`), o la de UTC si `date` no está.
pub fn today() -> (i64, i64, i64) {
    let from_date =
        Command::new("date").arg("+%Y-%m-%d").output().ok().filter(|o| o.status.success()).and_then(|o| {
            let text = String::from_utf8(o.stdout).ok()?;
            parse_ymd(text.trim())
        });
    from_date.unwrap_or_else(|| {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        civil_from_days(secs.div_euclid(86400))
    })
}

pub fn parse_ymd(text: &str) -> Option<(i64, i64, i64)> {
    let mut parts = text.split('-');
    let (y, m, d) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    // El día tiene que existir en ese mes (con los años bisiestos): el 31 de febrero no vale.
    let valid = (1..=9999).contains(&y)
        && (1..=12).contains(&m)
        && (1..=days_in_month(y, m)).contains(&d)
        && parts.next().is_none();
    valid.then_some((y, m, d))
}

/// La fecha de hoy y la hora (en minutos desde la medianoche), según la zona horaria del sistema.
pub fn now_local() -> (Date, i64) {
    let from_date =
        Command::new("date").arg("+%Y-%m-%d %H:%M").output().ok().filter(|o| o.status.success()).and_then(
            |o| {
                let text = String::from_utf8(o.stdout).ok()?;
                let (day, time) = text.trim().split_once(' ')?;
                let (h, m) = time.split_once(':')?;
                Some((parse_ymd(day)?, h.parse::<i64>().ok()? * 60 + m.parse::<i64>().ok()?))
            },
        );
    from_date.unwrap_or_else(|| {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs() as i64);
        (civil_from_days(secs.div_euclid(86400)), secs.rem_euclid(86400) / 60)
    })
}

/// El desfase de la zona horaria del sistema con UTC, en minutos (`date +%z`); 0 si no se sabe.
pub fn utc_offset_minutes() -> i64 {
    Command::new("date")
        .arg("+%z")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|t| parse_offset(t.trim()))
        .unwrap_or(0)
}

/// `-0300` o `+0530` en minutos.
pub fn parse_offset(text: &str) -> Option<i64> {
    let sign = match text.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    let digits = &text[1..];
    if digits.len() != 4 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (h, m): (i64, i64) = (digits[..2].parse().ok()?, digits[2..].parse().ok()?);
    Some(sign * (h * 60 + m))
}

/// Una fecha `n` días después (o antes, si `n` es negativo).
pub fn add_days(date: Date, n: i64) -> Date {
    civil_from_days(days_from_civil(date.0, date.1, date.2) + n)
}

/// Una fecha `n` meses después; si el día no existe en ese mes (31 de enero + 1 mes) cae en el
/// último día del mes.
pub fn add_months(date: Date, n: i64) -> Date {
    let total = date.0 * 12 + (date.1 - 1) + n;
    let (year, month) = (total.div_euclid(12), total.rem_euclid(12) + 1);
    (year, month, date.2.min(days_in_month(year, month)))
}

/// `AAAA-MM-DD`.
pub fn format_ymd(date: Date) -> String {
    format!("{:04}-{:02}-{:02}", date.0, date.1, date.2)
}

/// Días desde 1970-01-01 de una fecha.
pub fn days(date: Date) -> i64 {
    days_from_civil(date.0, date.1, date.2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_round_trip_and_weekdays_are_right() {
        for (y, m, d) in [
            (1970, 1, 1),
            (2000, 2, 29),
            (2024, 12, 31),
            (2026, 11, 28),
            (1969, 12, 31),
            (1900, 3, 1),
            (2100, 2, 28),
        ] {
            assert_eq!(civil_from_days(days_from_civil(y, m, d)), (y, m, d));
        }
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        // 1970-01-01 fue jueves; 2026-11-28 es sábado; 2000-01-01 fue sábado; 2024-02-29 fue jueves.
        let wd = |y, m, d| weekday_of(days_from_civil(y, m, d));
        assert_eq!((wd(1970, 1, 1), wd(2026, 11, 28), wd(2000, 1, 1), wd(2024, 2, 29)), (3, 5, 5, 3));
        assert_eq!((wd(2026, 11, 23), wd(2026, 11, 29)), (0, 6), "lunes y domingo");
    }

    #[test]
    fn month_lengths_include_leap_years() {
        let lengths: Vec<i64> = (1..=12).map(|m| days_in_month(2023, m)).collect();
        assert_eq!(lengths, [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]);
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(1900, 2), 28, "1900 no fue bisiesto");
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2026, 12), 31);
    }

    #[test]
    fn iso_weeks_match_known_dates() {
        let w = |y, m, d| iso_week(days_from_civil(y, m, d));
        // Casos conocidos de la norma ISO 8601.
        assert_eq!(w(2026, 1, 1), 1, "el jueves 1 de enero de 2026 es de la semana 1");
        assert_eq!(w(2024, 12, 30), 1, "el lunes 30/12/2024 ya es la semana 1 de 2025");
        assert_eq!(w(2021, 1, 1), 53, "el 1/1/2021 es de la semana 53 de 2020");
        assert_eq!(w(2020, 12, 31), 53);
        assert_eq!(w(2026, 11, 28), 48);
        assert_eq!(w(2015, 12, 31), 53);
        assert_eq!(w(2016, 1, 3), 53);
        assert_eq!(w(2016, 1, 4), 1);
    }

    #[test]
    fn dates_move_by_days_and_months_without_inventing_days() {
        assert_eq!(add_days((2026, 12, 31), 1), (2027, 1, 1));
        assert_eq!(add_days((2024, 3, 1), -1), (2024, 2, 29));
        assert_eq!(add_months((2026, 1, 31), 1), (2026, 2, 28), "31 de enero más un mes");
        assert_eq!(add_months((2024, 1, 31), 1), (2024, 2, 29));
        assert_eq!(add_months((2026, 11, 15), 3), (2027, 2, 15));
        assert_eq!(add_months((2026, 3, 10), -5), (2025, 10, 10));
        assert_eq!(add_months((2026, 12, 25), 12), (2027, 12, 25));
        assert_eq!(format_ymd((2026, 3, 5)), "2026-03-05");
        assert_eq!(parse_ymd("2026-03-05"), Some((2026, 3, 5)));
        assert_eq!(parse_ymd("2026-13-01"), None);
        assert_eq!(parse_ymd("2026-02-31"), None, "febrero no tiene 31");
        assert_eq!(parse_ymd("2026-02-29"), None, "2026 no es bisiesto");
        assert_eq!(parse_ymd("2024-02-29"), Some((2024, 2, 29)));
        assert_eq!(parse_ymd("2026-04-31"), None);
        assert_eq!(parse_ymd("2026-04-30"), Some((2026, 4, 30)));
        assert_eq!(parse_ymd("0000-01-01"), None);
        assert_eq!(parse_ymd("2026-11-28-1"), None);
        assert_eq!(parse_ymd("hoy"), None);
        assert_eq!(days((1970, 1, 2)), 1);
    }

    #[test]
    fn utc_offsets_are_read_in_minutes() {
        assert_eq!(parse_offset("-0300"), Some(-180));
        assert_eq!(parse_offset("+0530"), Some(330));
        assert_eq!(parse_offset("+0000"), Some(0));
        for bad in ["", "0300", "-03", "-03:00", "+abcd", "x"] {
            assert_eq!(parse_offset(bad), None, "{bad:?}");
        }
        let ((y, m, d), minutes) = now_local();
        assert!((1..=12).contains(&m) && (1..=31).contains(&d) && y >= 2024 && (0..1440).contains(&minutes));
    }
}
