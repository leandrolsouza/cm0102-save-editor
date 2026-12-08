use crate::date::Date;

use super::InterestRules;

type MonthAndDay = (u8, u8);
type SeasonDates = (MonthAndDay, MonthAndDay);

// Calendar dates initialized by the game even when a country's league is inactive.
fn season_dates(code: [u8; 3], active: bool) -> SeasonDates {
    let (inactive, active_dates) = match &code {
        b"ARG" => (((8, 9), (7, 19)), ((8, 23), (7, 19))),
        b"AUS" => (((10, 2), (6, 10)), ((10, 2), (6, 10))),
        b"BEL" => (((8, 7), (6, 1)), ((8, 3), (6, 1))),
        b"BRA" => (((1, 18), (12, 14)), ((1, 18), (12, 14))),
        b"CRO" => (((7, 24), (5, 28)), ((7, 24), (5, 14))),
        b"DEN" => (((7, 27), (6, 14)), ((7, 27), (6, 14))),
        b"ENG" | b"ING" => (((8, 10), (5, 31)), ((8, 10), (5, 24))),
        b"FIN" => (((4, 29), (11, 12)), ((4, 29), (11, 12))),
        b"FRA" => (((8, 9), (5, 1)), ((8, 9), (5, 24))),
        b"GER" | b"ALE" => (((7, 29), (5, 26)), ((8, 10), (6, 14))),
        b"GRE" => (((8, 15), (5, 21)), ((8, 15), (5, 21))),
        b"HOL" | b"NED" => (((8, 16), (6, 7)), ((8, 16), (6, 7))),
        b"IRL" => (((8, 1), (5, 20)), ((8, 1), (4, 23))),
        b"ITA" => (((8, 25), (6, 8)), ((9, 6), (6, 8))),
        b"JPN" => (((3, 6), (11, 28)), ((3, 14), (11, 28))),
        b"NIR" => (((8, 12), (5, 8)), ((8, 12), (5, 5))),
        b"NOR" => (((4, 12), (10, 31)), ((4, 12), (10, 31))),
        b"POL" => (((7, 17), (6, 5)), ((7, 17), (5, 27))),
        b"POR" => (((8, 25), (6, 8)), ((8, 25), (6, 8))),
        b"RUS" => (((3, 25), (11, 12)), ((3, 25), (11, 12))),
        b"SCO" => (((8, 2), (5, 24)), ((8, 2), (5, 24))),
        b"KOR" => (((3, 25), (11, 25)), ((3, 25), (11, 25))),
        b"ESP" => (((9, 1), (6, 14)), ((9, 1), (6, 14))),
        b"SWE" => (((4, 6), (10, 26)), ((4, 6), (10, 26))),
        b"TUR" => (((8, 8), (5, 21)), ((8, 8), (5, 21))),
        b"USA" => (((3, 22), (1, 6)), ((3, 22), (1, 6))),
        b"WAL" => (((8, 19), (5, 6)), ((8, 19), (5, 6))),
        _ => (((6, 23), (5, 20)), ((6, 23), (5, 20))),
    };
    if active { active_dates } else { inactive }
}

pub(super) fn youth_season_window(
    code: [u8; 3],
    active: bool,
    today: Date,
    calendar_year: i16,
    rules: InterestRules,
) -> Option<(Date, Date)> {
    let code = match &code {
        b"JAP" => *b"JPN",
        b"SCR" => *b"KOR",
        b"EUA" => *b"USA",
        b"ESC" => *b"SCO",
        _ => code,
    };
    let (start, end) = season_dates(code, active);
    let year = today.year();
    let callback_year = active
        && matches!(
            &code,
            b"BRA" | b"FIN" | b"JPN" | b"NOR" | b"RUS" | b"KOR" | b"SWE" | b"USA"
        );
    let start_year = if callback_year { calendar_year } else { year };
    let end_year = if active {
        match &code {
            b"BRA" | b"JPN" | b"RUS" | b"KOR" | b"SWE" => calendar_year,
            b"USA" => calendar_year + 1,
            b"ARG" | b"AUS" | b"BEL" | b"CRO" | b"DEN" | b"ENG" | b"ING" | b"FIN" | b"FRA"
            | b"GER" | b"ALE" | b"GRE" | b"HOL" | b"NED" | b"IRL" | b"ITA" | b"NIR" | b"NOR"
            | b"POL" | b"POR" | b"SCO" | b"ESP" | b"TUR" | b"WAL" => year + 1,
            _ => year,
        }
    } else {
        year
    };
    let start = ordinal(start, start_year)?;
    let end = ordinal(end, end_year)?;
    let day = u16::from_le_bytes(today.encode()[..2].try_into().unwrap());
    let (start_year, end_year) = match rules {
        InterestRules::Restructures2627 => (year, year + 1),
        InterestRules::Official3968 if start > end && day > start => (year, year + 1),
        InterestRules::Official3968 if start > end && day < end => (year - 1, year),
        InterestRules::Official3968 if start <= end && day > end => (year + 1, year + 1),
        InterestRules::Official3968 if start <= end && day >= start => (year, year),
        InterestRules::Official3968 => return None,
    };
    Some((
        date_from_ordinal(start, start_year)?,
        date_from_ordinal(end, end_year)?,
    ))
}

fn ordinal((month, day): MonthAndDay, year: i16) -> Option<u16> {
    let first = Date::parse(&format!("{year:04}-{month:02}-01")).ok()?;
    let first = u16::from_le_bytes(first.encode()[..2].try_into().unwrap());
    Some(first + u16::from(day - 1))
}

fn date_from_ordinal(ordinal: u16, year: i16) -> Option<Date> {
    let mut date = Date::parse(&format!("{year:04}-01-01")).ok()?.encode();
    date[..2].copy_from_slice(&ordinal.to_le_bytes());
    Date::decode(date)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_same_calendar_for_localized_country_codes() {
        let today = Date::parse("2001-09-01").unwrap();
        for (localized, canonical) in [
            (*b"JAP", *b"JPN"),
            (*b"SCR", *b"KOR"),
            (*b"EUA", *b"USA"),
            (*b"ESC", *b"SCO"),
        ] {
            for rules in [InterestRules::Official3968, InterestRules::Restructures2627] {
                for active in [false, true] {
                    assert_eq!(
                        youth_season_window(localized, active, today, 2001, rules),
                        youth_season_window(canonical, active, today, 2001, rules)
                    );
                }
            }
        }
    }

    #[test]
    fn season_boundaries_use_the_official_and_restructures_paths() {
        let today = Date::parse("2001-07-14").unwrap();
        assert_eq!(
            youth_season_window(*b"ENG", true, today, 2001, InterestRules::Official3968),
            None
        );
        let window = |country, active, today: &str, rules| {
            let today = Date::parse(today).unwrap();
            let (start, end) =
                youth_season_window(country, active, today, today.year(), rules).unwrap();
            (start.iso(), end.iso())
        };
        assert_eq!(
            window(*b"ENG", true, "2001-07-14", InterestRules::Restructures2627),
            ("2001-08-10".into(), "2002-05-24".into())
        );
        assert_eq!(
            window(*b"ENG", true, "2002-03-01", InterestRules::Official3968),
            ("2001-08-10".into(), "2002-05-24".into())
        );
        assert_eq!(
            window(
                *b"ENG",
                false,
                "2027-11-20",
                InterestRules::Restructures2627
            ),
            ("2027-08-10".into(), "2028-05-30".into())
        );
        assert_eq!(
            window(*b"BRA", true, "2027-11-20", InterestRules::Restructures2627),
            ("2027-01-18".into(), "2028-12-13".into())
        );
    }
}
